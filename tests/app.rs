use sidterm::commands::COMMANDS;
use sidterm::fmt::{fmt, json_escape, visible_len};
use sidterm::term::{Key, Mode, Term};
use sidterm::{content, exports, host};

fn fresh(touch: bool) -> Term {
    host::reset();
    let mut t = Term::new(touch, false);
    t.start("");
    t
}

fn booted(touch: bool) -> Term {
    let mut t = fresh(touch);
    run(&mut t, "init");
    t.flush();
    host::reset();
    t
}

fn type_in(t: &mut Term, s: &str) {
    t.on_input(s, s.encode_utf16().count());
}

fn run(t: &mut Term, cmd: &str) {
    type_in(t, cmd);
    t.on_key(Key::Enter);
}

fn text() -> String {
    host::text_rows().join("\n")
}

/// Plays the queue frame by frame; returns how many frames it took.
fn drain(t: &mut Term) -> u32 {
    let mut n = 0;
    while t.busy() {
        t.tick();
        n += 1;
        assert!(n < 100, "animation never finished");
    }
    n
}

#[test]
fn banner_and_hint() {
    fresh(false);
    let t = text();
    assert!(t.contains("building tools that solve problems i actually have."));
    assert!(t.contains("Type init to boot."));
    assert!(!t.contains("Type help for commands"));
    fresh(true);
    assert!(text().contains("Tap anywhere to type. Type init to boot."));
    assert!(host::FAKE.with(|f| f.borrow().line.contains("guest")), "prompt is shown");
}

#[test]
fn banner_rows_fit_the_scaling_assumption() {
    for r in content::BANNER {
        assert!(r.chars().count() <= 59, "css scales for 59 columns");
    }
}

#[test]
fn commands_are_blocked_until_init() {
    let mut t = fresh(false);
    for cmd in ["help", "projects", "about", "ls", "cd projects", "cat about.txt", "open 1", "chat", "clear", "whoami", "zzzz", "{red}<b>x</b>"] {
        host::reset();
        run(&mut t, cmd);
        assert!(!t.booted, "should stay unbooted after {:?}", cmd);
        assert_eq!(t.mode, Mode::Shell);
        let out = text();
        assert!(out.contains("system not booted. run init first."), "missing gate msg for {:?}: {}", cmd, out);
        for h in host::html_rows() {
            assert!(!h.contains("<b>"), "unescaped html before boot: {}", h);
        }
    }

    // Tab completion before init only knows init.
    type_in(&mut t, "pro");
    t.on_key(Key::Tab);
    let line = host::FAKE.with(|f| f.borrow().line.clone());
    assert!(line.ends_with("pro<span class=\"c\"> </span>"), "unexpected completion: {}", line);

    type_in(&mut t, "");
    t.on_key(Key::Tab);
    assert_eq!(host::FAKE.with(|f| f.borrow().input.0.clone()), "init ");

    t.on_key(Key::Enter);
    t.flush();
    assert!(t.booted);
    run(&mut t, "projects");
    assert!(text().contains("DESCRIPTION"));
}

#[test]
fn every_command_runs_and_never_leaks_markup() {
    let lines = [
        "about", "projects", "open 1", "open 2", "open 7", "open nope", "open", "skills", "contact", "links", "help", "banner",
        "whoami", "pwd", "uname", "date", "echo hi {red} there", "ls", "ls projects", "ls x", "ls -la ~/projects", "cat about.txt",
        "cat skills.txt", "cat contact.txt", "cat projects", "cat projects/backlight", "cat nope", "cat", "cd", "cd x", "cd projects",
        "cd about.txt", "cd ..", "cd ~", "sudo", "sudo ls", "rm", "rm x", "rm -rf /", "exit",
        "zzzz", "{red}x", "   ",
    ];
    for l in lines {
        let mut t = booted(false);
        run(&mut t, l);
        drain(&mut t);
        for h in host::html_rows() {
            for tok in ["{red}", "{white}", "{dim}", "{bold}", "{/}", "{link:"] {
                if !l.contains(tok) {
                    assert!(!h.contains(tok), "markup leaked for {:?}: {}", l, h);
                }
            }
        }
    }
}

#[test]
fn visitor_input_cannot_inject_html() {
    let mut t = booted(false);
    run(&mut t, "{red}<b>x</b>");
    run(&mut t, "echo <img src=x onerror=alert(1)>");
    run(&mut t, "cat \"><script>");
    for h in host::html_rows() {
        assert!(!h.contains("<b>") && !h.contains("<img") && !h.contains("<script"), "unescaped: {}", h);
    }
    assert!(text().contains("command not found: {"));
}

#[test]
fn links_only_https_and_mailto() {
    assert!(!fmt("{link:javascript:alert(1)|x}").contains("<a"));
    assert!(fmt("{link:https://a.b/c?x=\"y\"|label}").contains("href=\"https://a.b/c?x=&quot;y&quot;\""));
    assert!(fmt("{link:mailto:a@b.c|mail}").contains("<a href=\"mailto:a@b.c\">"));
    assert_eq!(fmt("{red}unclosed"), "<span class=\"r\">unclosed</span>");
    assert_eq!(visible_len("{red}a&b{/}"), 3);
}

#[test]
fn help_lists_every_visible_command() {
    let mut t = booted(false);
    run(&mut t, "help");
    let out = text();
    for c in COMMANDS.iter().filter(|c| !c.hidden) {
        assert!(out.contains(if c.usage.is_empty() { c.name } else { c.usage }), "{}", c.name);
    }
}

#[test]
fn typo_suggestion() {
    let mut t = booted(false);
    run(&mut t, "abuot");
    assert!(text().contains("Did you mean 'about'?"));
}

#[test]
fn open_resolves_number_slug_prefix() {
    for q in ["2", "backlight", "back", "BACKLIGHT"] {
        let mut t = booted(false);
        run(&mut t, &format!("open {}", q));
        assert!(text().contains("4-7-8"), "open {}", q);
    }
    let mut t = booted(false);
    run(&mut t, "open 1");
    let rows = host::text_rows();
    let gh = rows.iter().position(|r| r.starts_with("github ") && r.contains("github.com/sidharthsreelal/RedTeam")).unwrap();
    let dm = rows.iter().position(|r| r.starts_with("demo   ") && r.contains("redteam-beta.vercel.app")).unwrap();
    assert!(gh < dm, "github row should appear before demo row");

    let mut t = booted(false);
    run(&mut t, "open 3");
    let out = text();
    assert!(out.contains("github github.com/sidharthsreelal/Plinth"));
    assert!(!out.contains("demo   "));

    let mut t = booted(false);
    run(&mut t, "open 99");
    assert!(text().contains("no such project: 99"));
    run(&mut t, "open 0");
    assert!(text().contains("no such project: 0"));
}

#[test]
fn projects_are_listed_in_the_requested_order() {
    let mut t = booted(false);
    run(&mut t, "projects");
    let rows = host::text_rows();
    let names: Vec<&str> = ["redteam", "backlight", "plinth", "imprint", "threatdeskos", "passcli", "vaultpad"].to_vec();
    let mut last = 0;
    for (i, n) in names.iter().enumerate() {
        let pos = rows.iter().position(|r| r.starts_with(&format!("{:<4}{}", i + 1, n))).unwrap_or_else(|| panic!("missing {}", n));
        assert!(pos >= last);
        last = pos;
    }
}

#[test]
fn boot_is_fast_and_complete() {
    let mut t = fresh(false);
    run(&mut t, "init");
    assert!(t.busy());
    assert!(!host::FAKE.with(|f| f.borrow().line_visible), "prompt hidden while streaming");
    let frames = drain(&mut t);
    let ms = host::FAKE.with(|f| f.borrow().frame_ms);
    println!("boot: {} ticks, {}ms scheduled", frames, ms);
    assert!(frames <= 85 && (4800..=9500).contains(&ms), "boot took {} ticks / {}ms", frames, ms);
    assert!(t.booted);
    let out = text();
    assert!(
        out.contains("rootfs /home/guest")
            && out.contains("[  OK  ] mounted about.txt, skills.txt")
            && out.contains("[  OK  ] mounted contact.txt")
            && out.contains("[  OK  ] loaded projects (7)")
            && out.contains("[  OK  ] started sidsh 1.0.0 (tty1)")
            && out.contains("[  OK  ] started chatd (local)")
            && out.contains("[  OK  ] attached completion + history")
            && out.contains("loading ████████████████████ 100%")
            && out.contains("session guest@sid ready.")
            && out.contains("type help for commands.")
    );
    assert_eq!(out.matches("Type init to boot.").count(), 1, "banner stays in place once");
    assert!(out.find("Type init to boot.").unwrap() < out.find("guest@sid:~$ init").unwrap());
    assert!(!out.contains("[      ]"), "all empty brackets should be filled with OK");
    assert!(host::FAKE.with(|f| f.borrow().line_visible), "prompt back after boot");
}

#[test]
fn flush_gives_the_same_result_instantly() {
    let mut a = fresh(false);
    run(&mut a, "init");
    drain(&mut a);
    let slow = text();
    let mut b = fresh(false);
    run(&mut b, "init");
    b.flush();
    assert!(!b.busy());
    assert_eq!(slow, text());
}

#[test]
fn typing_during_animation_flushes_first() {
    let mut t = fresh(false);
    run(&mut t, "init");
    run(&mut t, "about"); // Enter while booting: finishes the boot, then runs
    assert!(!t.busy());
    let out = text();
    assert!(out.contains("ready.") && out.contains("Founder of HackTVM"));
}

#[test]
fn reduced_motion_never_animates() {
    host::reset();
    let mut t = Term::new(false, true);
    t.start("");
    run(&mut t, "init");
    assert!(!t.busy());
    assert!(text().contains("ready."));
}

#[test]
fn input_line_has_a_block_cursor_on_the_next_char() {
    let mut t = fresh(false);
    type_in(&mut t, "abc");
    let line = host::FAKE.with(|f| f.borrow().line.clone());
    assert!(line.ends_with("abc<span class=\"c\"> </span>"), "{}", line);
    t.on_input("abc", 1);
    let line = host::FAKE.with(|f| f.borrow().line.clone());
    assert!(line.ends_with("a<span class=\"c\">b</span>c"), "{}", line);
}

#[test]
fn caret_math_handles_utf16() {
    let mut t = fresh(false);
    t.on_input("a😀b", 3); // after the emoji (2 UTF-16 units)
    let line = host::FAKE.with(|f| f.borrow().line.clone());
    assert!(line.ends_with("a😀<span class=\"c\">b</span>"), "{}", line);
}

#[test]
fn history_and_draft() {
    let mut t = booted(false);
    run(&mut t, "about");
    run(&mut t, "skills");
    type_in(&mut t, "dra");
    t.on_key(Key::Up);
    assert_eq!(host::FAKE.with(|f| f.borrow().input.0.clone()), "skills");
    t.on_key(Key::Up);
    assert_eq!(host::FAKE.with(|f| f.borrow().input.0.clone()), "about");
    t.on_key(Key::Down);
    t.on_key(Key::Down);
    assert_eq!(host::FAKE.with(|f| f.borrow().input.0.clone()), "dra");
}

#[test]
fn tab_completion() {
    let mut t = booted(false);
    type_in(&mut t, "pro");
    t.on_key(Key::Tab);
    assert_eq!(host::FAKE.with(|f| f.borrow().input.0.clone()), "projects ");
    type_in(&mut t, "open b");
    t.on_key(Key::Tab);
    assert_eq!(host::FAKE.with(|f| f.borrow().input.0.clone()), "open backlight ");
    type_in(&mut t, "c");
    t.on_key(Key::Tab); // ambiguous: lists candidates
    assert!(text().contains("contact") && text().contains("chat"));
}

#[test]
fn ctrl_c_and_ctrl_l() {
    let mut t = fresh(false);
    type_in(&mut t, "half typed");
    t.on_key(Key::CtrlC);
    assert!(text().contains("half typed^C"));
    t.on_key(Key::CtrlL);
    assert!(host::text_rows().is_empty());
}

#[test]
fn chat_flow() {
    let mut t = booted(false);
    run(&mut t, "chat");
    assert_eq!(t.mode, Mode::Chat);
    run(&mut t, "what is hacktvm?");
    assert!(t.busy(), "reply streams in");
    let frames = drain(&mut t);
    println!("chat reply: {} frames", frames);
    assert!(frames <= 10, "reply took {} frames", frames);
    assert!(text().contains("sid> HackTVM is India's first interschool hackathon"));
    run(&mut t, "/exit");
    assert_eq!(t.mode, Mode::Shell);
}

#[test]
fn chat_reply_failure_message() {
    let mut t = booted(false);
    run(&mut t, "chat");
    t.on_chat_reply("", false);
    drain(&mut t);
    assert!(text().contains("Connection dropped."));
}

#[test]
fn deep_links() {
    host::reset();
    let mut t = Term::new(false, false);
    t.start("projects");
    assert!(!t.booted && !text().contains("DESCRIPTION"));
    host::reset();
    let mut t = Term::new(false, false);
    t.start("init");
    assert!(!t.busy() && !text().contains("sid-os"));
    host::reset();
    let mut t = Term::new(false, false);
    t.start("nonsense");
    assert!(!text().contains("not found"));
}

#[test]
fn table_rows_fit_a_phone() {
    for cmd in ["help", "projects", "skills", "contact", "init"] {
        let mut t = if cmd == "init" {
            let t = fresh(true);
            host::reset();
            t
        } else {
            booted(true)
        };
        run(&mut t, cmd);
        drain(&mut t);
        for r in host::text_rows() {
            if r.starts_with("guest@") {
                continue;
            }
            assert!(r.chars().count() <= 42, "{}: {:?} is {} cols", cmd, r, r.chars().count());
        }
    }
}

#[test]
fn json_escaping() {
    assert_eq!(json_escape("a\"b\\c\nd\u{1}"), "a\\\"b\\\\c\\nd\\u0001");
}

#[test]
fn wasm_abi_round_trip() {
    // Same calls the page makes: alloc, write UTF-8 into memory, call the export.
    unsafe fn put(s: &str) -> *mut u8 {
        let p = exports::alloc(s.len());
        std::ptr::copy_nonoverlapping(s.as_ptr(), p, s.len());
        p
    }
    host::reset();
    unsafe {
        let h = put("");
        exports::start(0, 0, h, 0);
        exports::dealloc(h, 0);
        let init = put("init");
        exports::on_input(init, 4, 4);
        exports::dealloc(init, 4);
        assert_eq!(exports::on_key(1), 1, "Enter starts init");
        exports::flush();
        let v = put("skills");
        exports::on_input(v, 6, 6);
        exports::dealloc(v, 6);
    }
    assert_eq!(exports::on_key(1), 1, "Enter is handled");
    assert_eq!(exports::on_key(99), 0, "unknown key is not");
    assert!(text().contains("languages"));
    exports::flush();
    exports::tick();
}

fn prompt_of_last_echo() -> String {
    host::text_rows().into_iter().rev().find(|r| r.starts_with("guest@")).unwrap_or_default()
}

#[test]
fn navigation_like_a_real_shell() {
    let mut t = booted(false);
    run(&mut t, "pwd");
    assert!(text().contains("/home/guest\n") || text().ends_with("/home/guest"));
    run(&mut t, "ls");
    assert!(text().contains("about.txt  skills.txt  contact.txt  projects/"));
    run(&mut t, "cd projects");
    run(&mut t, "pwd");
    assert!(prompt_of_last_echo().starts_with("guest@sid:~/projects$ pwd"), "{}", prompt_of_last_echo());
    assert!(host::FAKE.with(|f| f.borrow().line.contains(":~/projects$")), "live prompt shows cwd");
    assert!(text().ends_with("/home/guest/projects"));
    run(&mut t, "ls");
    assert!(text().ends_with("redteam  backlight  plinth  imprint  threatdeskos  passcli  vaultpad"));
    run(&mut t, "cat backlight");
    assert!(text().contains("4-7-8"));
    run(&mut t, "cat ../about.txt");
    assert!(text().contains("Founder of HackTVM"));
    run(&mut t, "cd ..");
    run(&mut t, "ls");
    assert!(prompt_of_last_echo().starts_with("guest@sid:~$ ls"));
    run(&mut t, "cat projects/backlight ~/contact.txt");
    assert!(text().contains("back-light.vercel.app") && text().contains("instagram"));
    run(&mut t, "cd projects");
    run(&mut t, "cd");
    run(&mut t, "pwd");
    assert!(text().ends_with("/home/guest"), "cd with no args goes home");
    run(&mut t, "cd /home/guest/projects");
    run(&mut t, "cd ~");
    run(&mut t, "ls /home/guest/projects/");
    assert!(text().contains("vaultpad"));
}

#[test]
fn navigation_errors_match_a_real_shell() {
    let mut t = booted(false);
    run(&mut t, "cd nope");
    run(&mut t, "cd about.txt");
    run(&mut t, "ls nope");
    run(&mut t, "cat nope");
    run(&mut t, "cat projects");
    run(&mut t, "cat projects/nope");
    run(&mut t, "cd /etc");
    let out = text();
    for want in [
        "sidsh: cd: nope: No such file or directory",
        "sidsh: cd: about.txt: Not a directory",
        "ls: cannot access 'nope': No such file or directory",
        "cat: nope: No such file or directory",
        "cat: projects: Is a directory",
        "cat: projects/nope: No such file or directory",
        "sidsh: cd: /etc: No such file or directory",
    ] {
        assert!(out.contains(want), "missing: {}", want);
    }
    assert!(prompt_of_last_echo().starts_with("guest@sid:~$"), "failed cd leaves cwd alone");
}

#[test]
fn path_completion() {
    let input = || host::FAKE.with(|f| f.borrow().input.0.clone());
    let mut t = booted(false);
    type_in(&mut t, "cd pro");
    t.on_key(Key::Tab);
    assert_eq!(input(), "cd projects/", "directories end in a slash, no space");
    type_in(&mut t, "cat projects/back");
    t.on_key(Key::Tab);
    assert_eq!(input(), "cat projects/backlight ");
    type_in(&mut t, "cat ab");
    t.on_key(Key::Tab);
    assert_eq!(input(), "cat about.txt ");
    type_in(&mut t, "cd ab");
    t.on_key(Key::Tab);
    let line = host::FAKE.with(|f| f.borrow().line.clone());
    assert!(line.ends_with("cd ab<span class=\"c\"> </span>"), "cd only completes directories: {}", line);
    run(&mut t, "cd projects");
    type_in(&mut t, "cat v");
    t.on_key(Key::Tab);
    assert_eq!(input(), "cat vaultpad ");
    type_in(&mut t, "ls ../");
    t.on_key(Key::Tab);
    assert!(text().contains("about.txt") && text().contains("projects/"), "ambiguous: lists candidates");
    type_in(&mut t, "cat ..");
    t.on_key(Key::Tab);
    assert_eq!(input(), "cat ../");
}

#[test]
fn no_quick_access_buttons_anywhere() {
    let html = include_str!("../web/index.html");
    assert!(!html.contains("chips") && !html.contains("<button") && !html.contains("<nav"));
}

#[test]
fn help_mentions_navigation() {
    let mut t = booted(false);
    run(&mut t, "help");
    for want in ["ls [dir]", "cd <dir>", "cat <file>", "cd projects, cat backlight"] {
        assert!(text().contains(want), "{}", want);
    }
}
