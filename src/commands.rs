use crate::content::*;
use crate::fmt::lit;
use crate::fs::{complete_path, entries, resolve, Dir, Node};
use crate::{host, term::Term};

type Run = fn(&mut Term, &[&str]);

pub struct Cmd {
    pub name: &'static str,
    pub aliases: &'static [&'static str],
    pub usage: &'static str, // shown in help; empty means the name
    pub desc: &'static str,
    pub hidden: bool,
    pub run: Run,
}

const fn cmd(name: &'static str, desc: &'static str, run: Run) -> Cmd {
    Cmd { name, aliases: &[], usage: "", desc, hidden: false, run }
}
const fn hidden(name: &'static str, run: Run) -> Cmd {
    Cmd { name, aliases: &[], usage: "", desc: "", hidden: true, run }
}

pub static COMMANDS: &[Cmd] = &[
    cmd("about", "about me", |t, _| print_about(t)),
    cmd("projects", "list projects", |t, _| print_projects(t)),
    Cmd { usage: "open <n>", ..cmd("open", "show a project", open) },
    cmd("skills", "languages and tools", |t, _| print_skills(t)),
    Cmd { aliases: &["links", "email"], ..cmd("contact", "email and links", |t, _| print_contact(t)) },
    Cmd { usage: "ls [dir]", ..cmd("ls", "list files", ls) },
    Cmd { usage: "cd <dir>", ..cmd("cd", "change directory", cd) },
    Cmd { usage: "cat <file>", ..cmd("cat", "print a file", cat) },
    cmd("chat", "talk to me", |t, _| t.enter_chat()),
    Cmd { aliases: &["reboot"], ..cmd("init", "run the boot sequence", boot) },
    Cmd { aliases: &["cls"], ..cmd("clear", "clear the screen", |t, _| t.clear()) },
    Cmd { aliases: &["?", "commands"], ..cmd("help", "show this list", help) },
    hidden("banner", |t, _| t.banner()),
    hidden("whoami", |t, _| t.print(USER)),
    hidden("pwd", |t, _| {
        let p = t.cwd.abs();
        t.print_text(p)
    }),
    hidden("uname", |t, _| t.print("sid-os 1.0.0 wasm32 rust")),
    hidden("date", |t, _| t.print_text(&host::date())),
    hidden("echo", |t, a| t.print_text(&a.join(" "))),
    hidden("sudo", |t, a| {
        if a.is_empty() {
            t.print("usage: sudo command");
        } else {
            t.print("guest is not in the sudoers file. This incident will be reported.");
        }
    }),
    hidden("rm", |t, a| {
        if a.is_empty() {
            t.print("rm: missing operand");
        } else if a.contains(&"/") {
            t.print("rm: it is dangerous to operate recursively on '/'\nrm: use --no-preserve-root to override this failsafe");
        } else {
            let f = a.iter().find(|x| !x.starts_with('-')).copied().unwrap_or("");
            t.print(&format!("rm: cannot remove '{}': Read-only file system", lit(f)));
        }
    }),
    Cmd { aliases: &["logout"], ..hidden("exit", |t, _| t.print("logout")) },
];

pub fn find(name: &str) -> Option<&'static Cmd> {
    let n = name.to_lowercase();
    COMMANDS.iter().find(|c| c.name == n || c.aliases.contains(&n.as_str()))
}

fn all_names() -> Vec<&'static str> {
    let mut v = Vec::new();
    for c in COMMANDS {
        v.push(c.name);
        v.extend_from_slice(c.aliases);
    }
    v
}

fn distance(a: &str, b: &str) -> usize {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    for i in 1..=a.len() {
        let mut cur = vec![i];
        for j in 1..=b.len() {
            let sub = prev[j - 1] + usize::from(a[i - 1] != b[j - 1]);
            cur.push(sub.min(prev[j] + 1).min(cur[j - 1] + 1));
        }
        prev = cur;
    }
    prev[b.len()]
}

pub fn dispatch(t: &mut Term, line: &str) {
    let parts: Vec<&str> = line.split_whitespace().collect();
    let Some(first) = parts.first() else { return };
    if !t.booted {
        if let Some(c) = find(first).filter(|c| c.name == "init") {
            (c.run)(t, &parts[1..]);
        } else {
            t.print("{dim}system not booted. run {white}init{/} first.{/}");
        }
        return;
    }
    if let Some(c) = find(first) {
        (c.run)(t, &parts[1..]);
        return;
    }
    t.print(&format!("sidsh: command not found: {}", lit(first)));
    let name = first.to_lowercase();
    let near = all_names().into_iter().filter(|k| k.len() > 2 && distance(&name, k) <= 2).min_by_key(|k| distance(&name, k));
    if let Some(n) = near {
        t.print(&format!("Did you mean '{}'?", n));
    }
}

/// Tab completion: (text before the word, the word, candidates).
pub fn completions(booted: bool, cwd: Dir, value: &str) -> (String, String, Vec<String>) {
    let mut parts: Vec<&str> = value.split(' ').collect();
    let last_raw = parts.pop().unwrap_or("");
    let mut opts: Vec<String> = if !booted {
        if parts.is_empty() && "init".starts_with(&last_raw.to_lowercase()) {
            vec!["init".into()]
        } else {
            vec![]
        }
    } else {
        match parts.first().copied() {
            None => all_names().into_iter().filter(|n| n.starts_with(&last_raw.to_lowercase())).map(String::from).collect(),
            Some("open") => PROJECTS.iter().map(|p| p.slug).filter(|n| n.starts_with(&last_raw.to_lowercase())).map(String::from).collect(),
            Some("cd") => complete_path(cwd, last_raw, true),
            Some("ls") | Some("cat") => complete_path(cwd, last_raw, false),
            _ => vec![],
        }
    };
    opts.sort();
    opts.dedup();
    let base = if parts.is_empty() { String::new() } else { format!("{} ", parts.join(" ")) };
    (base, last_raw.to_string(), opts)
}

// ---------- the portfolio ----------

fn print_about(t: &mut Term) {
    for l in ABOUT {
        t.print(l);
    }
}

fn print_skills(t: &mut Term) {
    for (k, v) in SKILLS {
        t.print(&format!("{{red}}{:<11}{{/}}{}", k, v));
    }
}

fn print_contact(t: &mut Term) {
    for (k, shown, url) in CONTACT {
        t.print(&format!("{{red}}{:<11}{{/}}{{link:{}|{}}}", k, url, shown));
    }
}

fn print_projects(t: &mut Term) {
    t.print(&format!("{{dim}}{:<4}{:<14}{}{{/}}", "ID", "NAME", "DESCRIPTION"));
    for (i, p) in PROJECTS.iter().enumerate() {
        t.print(&format!("{{red}}{:<4}{{/}}{:<14}{{dim}}{}{{/}}", i + 1, p.slug, p.short));
    }
    t.blank();
    t.print("{dim}open <n> for details{/}");
}

fn find_project(q: &str) -> Option<&'static Project> {
    let q = q.to_lowercase();
    if let Ok(n) = q.parse::<usize>() {
        return PROJECTS.get(n.wrapping_sub(1));
    }
    PROJECTS.iter().find(|p| p.slug == q).or_else(|| PROJECTS.iter().find(|p| p.slug.starts_with(&q)))
}

fn short_url(u: &str) -> &str {
    u.trim_start_matches("https://").trim_start_matches("http://").trim_end_matches('/')
}

fn kv(t: &mut Term, k: &str, v: &str) {
    t.print_cls(&format!("{{dim}}{:<7}{{/}}{}", k, v), "kv");
}

fn kv_link(t: &mut Term, k: &str, url: &str) {
    if !url.is_empty() {
        kv(t, k, &format!("{{link:{}|{}}}", url, short_url(url)));
    }
}

fn show_project(t: &mut Term, p: &Project) {
    kv(t, "name", &format!("{{white}}{}{{/}}", p.slug));
    if !p.status.is_empty() {
        kv(t, "status", p.status);
    }
    if !p.stack.is_empty() {
        kv(t, "stack", &p.stack.join(", "));
    }
    kv_link(t, "github", p.github);
    kv_link(t, "demo", p.demo);
    if !p.summary.is_empty() {
        t.blank();
        t.print(p.summary);
    } else if p.points.is_empty() {
        t.blank();
        t.print("{dim}No description yet.{/}");
    }
    if !p.points.is_empty() {
        t.blank();
        for pt in p.points {
            t.print_cls(&format!("- {}", pt), "hang");
        }
    }
}

fn open(t: &mut Term, a: &[&str]) {
    let Some(q) = a.first() else {
        t.print("usage: open <number|name>");
        return;
    };
    match find_project(q) {
        Some(p) => show_project(t, p),
        None => t.print(&format!("open: no such project: {}", lit(q))),
    }
}

fn help(t: &mut Term, _: &[&str]) {
    for c in COMMANDS.iter().filter(|c| !c.hidden) {
        let u = if c.usage.is_empty() { c.name } else { c.usage };
        t.print(&format!("{{red}}{:<10}{{/}} {}", u, c.desc));
    }
    t.blank();
    t.print("{dim}Files: ls, cd projects, cat backlight.{/}");
    if !t.touch {
        t.print("{dim}Tab completes. Up and down recall history.{/}");
    }
}

fn boot(t: &mut Term, _: &[&str]) {
    t.reset_boot_slots();
    t.q_print("{white}sid-os 1.0.0{/} {dim}(tty1, wasm32){/}", 350);
    t.q_print("{dim}[ 0.000] kernel: sid-os 1.0.0-wasm{/}", 90);
    t.q_print("{dim}[ 0.004] mem: linear 64KiB pages ok{/}", 75);
    t.q_print("{dim}[ 0.009] tty1: raw input line attached{/}", 85);
    t.q_print("{dim}[ 0.015] fs: rootfs /home/guest (ro){/}", 350);

    let chat_mode = if CHAT_ENDPOINT.is_empty() { "local" } else { "remote" };
    let units = [
        ("mounted {white}about.txt{/}, {white}skills.txt{/}", 100, 210),
        ("mounted {white}contact.txt{/}", 100, 160),
        (&format!("loaded {{white}}projects{{/}} ({})", PROJECTS.len()), 100, 290),
        ("started {white}sidsh{/} 1.0.0 ({white}tty1{/})", 100, 190),
        (&format!("started chatd ({})", chat_mode), 100, 240),
        ("attached completion + history", 300, 240),
    ];
    let empty = "{dim}[      ]{/} ";
    let ok = "{dim}[{/}  {red}OK{/}  {dim}]{/} ";

    // Phase 1: print all lines with empty [      ] brackets
    for (msg, wait_ms, _) in &units {
        t.q_slot(&format!("{}{}", empty, msg), &format!("{}{}", ok, msg), *wait_ms);
    }
    // Phase 2: fill OK into each [] one by one
    for (idx, (_, _, ok_wait)) in units.iter().enumerate() {
        t.q_mark_ok(idx, *ok_wait);
    }

    // Phase 3: variable-speed 1-100% progress bar, then session ready
    t.q_progress();
    t.q_print(&format!("{}session {{white}}{}@{}{{/}} ready.", ok, USER, HOST), 180);
    t.q_print("{dim}type {white}help{/} for commands.{/}", 0);
    t.q_booted();
    t.kick();
}

// ---------- the file tree ----------

fn paths<'a>(a: &[&'a str]) -> Vec<&'a str> {
    a.iter().copied().filter(|x| !x.starts_with('-')).collect()
}

fn list_dir(t: &mut Term, d: Dir) {
    let names: Vec<String> = entries(d).into_iter().map(|(n, dir)| if dir { format!("{{red}}{}/{{/}}", n) } else { n }).collect();
    t.print(&names.join("  "));
}

fn ls(t: &mut Term, a: &[&str]) {
    let targets = paths(a);
    if targets.is_empty() {
        list_dir(t, t.cwd);
        return;
    }
    let many = targets.len() > 1;
    for (i, p) in targets.iter().enumerate() {
        match resolve(t.cwd, p) {
            Some(Node::Dir(d)) => {
                if many {
                    if i > 0 {
                        t.blank();
                    }
                    t.print_text(&format!("{}:", p));
                }
                list_dir(t, d);
            }
            Some(_) => t.print_text(p),
            None => t.print(&format!("ls: cannot access '{}': No such file or directory", lit(p))),
        }
    }
}

fn cd(t: &mut Term, a: &[&str]) {
    let Some(p) = paths(a).first().copied() else {
        t.cwd = Dir::Home;
        return;
    };
    match resolve(t.cwd, p) {
        Some(Node::Dir(d)) => t.cwd = d,
        Some(_) => t.print(&format!("sidsh: cd: {}: Not a directory", lit(p))),
        None => t.print(&format!("sidsh: cd: {}: No such file or directory", lit(p))),
    }
}

fn cat(t: &mut Term, a: &[&str]) {
    let targets = paths(a);
    if targets.is_empty() {
        t.print("usage: cat file");
        return;
    }
    for p in targets {
        match resolve(t.cwd, p) {
            Some(Node::About) => print_about(t),
            Some(Node::Skills) => print_skills(t),
            Some(Node::Contact) => print_contact(t),
            Some(Node::Project(i)) => show_project(t, &PROJECTS[i]),
            Some(Node::Dir(_)) => t.print(&format!("cat: {}: Is a directory", lit(p))),
            None => t.print(&format!("cat: {}: No such file or directory", lit(p))),
        }
    }
}
