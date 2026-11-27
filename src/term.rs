use std::collections::VecDeque;

use crate::content::*;
use crate::fs::Dir;
use crate::fmt::{byte_from_utf16, esc, esc_into, fmt, json_escape, utf16_len};
use crate::{chat, commands, host};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mode {
    Shell,
    Chat,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Key {
    Enter = 1,
    Up,
    Down,
    Tab,
    CtrlL,
    CtrlC,
}

impl Key {
    pub fn from_code(c: u32) -> Option<Key> {
        Some(match c {
            1 => Key::Enter,
            2 => Key::Up,
            3 => Key::Down,
            4 => Key::Tab,
            5 => Key::CtrlL,
            6 => Key::CtrlC,
            _ => return None,
        })
    }
}

/// Queued output. Boot and chat replies stream out with per-step pacing instead of blocking.
enum Job {
    Print { html: String, cls: &'static str, wait_ms: u32 },
    Slot { empty: String, done: String, wait_ms: u32 },
    MarkOk { idx: usize, wait_ms: u32 },
    Progress { row: Option<u32>, steps: VecDeque<(u8, u32)> },
    Type { row: Option<u32>, text: String, shown: usize },
    Booted,
}

const TYPE_CHUNK: usize = 16; // characters per frame
const TYPE_MS: u32 = 28; // delay between reply chunks

fn progress_html(pct: u8) -> String {
    let filled = (pct as usize) / 5;
    let pct_tag = if pct == 100 { "white" } else { "dim" };
    fmt(&format!(
        "{{dim}}loading{{/}} {{red}}{}{{/}}{{dim}}{}{{/}} {{{}}}{:>3}%{{/}}",
        "█".repeat(filled),
        "░".repeat(20 - filled),
        pct_tag,
        pct
    ))
}

fn build_progress_steps(seed: u64) -> VecDeque<(u8, u32)> {
    let mut s = seed ^ 0x9e37_79b9_7f4a_7c15;
    let mut next_u32 = || {
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        (s >> 32) as u32
    };

    let mut steps = VecDeque::new();
    let mut pct: u8 = 1 + (next_u32() % 3) as u8;
    while pct < 100 {
        let r = next_u32() % 100;
        let (delta, delay) = if pct < 8 {
            (2 + (next_u32() % 3) as u8, 160 + (next_u32() % 90))
        } else if pct >= 95 {
            let d = 1 + (next_u32() % 2) as u8;
            let ms = if pct + d >= 100 { 380 } else { 180 + (next_u32() % 120) };
            (d, ms)
        } else if r < 22 {
            (1 + (next_u32() % 2) as u8, 280 + (next_u32() % 200))
        } else if r < 60 {
            (4 + (next_u32() % 4) as u8, 100 + (next_u32() % 75))
        } else {
            (7 + (next_u32() % 6) as u8, 50 + (next_u32() % 50))
        };
        steps.push_back((pct, delay));
        pct = pct.saturating_add(delta).min(100);
    }
    steps.push_back((100, 320));
    steps
}

pub struct Term {
    pub touch: bool,
    pub reduced: bool,
    pub mode: Mode,
    pub booted: bool,
    pub cwd: Dir,
    input: String,
    caret: usize, // byte offset, always on a char boundary
    hist: Vec<String>,
    hist_i: usize,
    draft: String,
    chat: Vec<(bool, String)>, // (is_user, text)
    q: VecDeque<Job>,
    boot_slots: Vec<(u32, String)>,
    waiting: Option<u32>,
}

impl Term {
    pub fn new(touch: bool, reduced: bool) -> Term {
        Term {
            touch,
            reduced,
            mode: Mode::Shell,
            booted: false,
            cwd: Dir::Home,
            input: String::new(),
            caret: 0,
            hist: Vec::new(),
            hist_i: 0,
            draft: String::new(),
            chat: Vec::new(),
            q: VecDeque::new(),
            boot_slots: Vec::new(),
            waiting: None,
        }
    }

    // ---------- output ----------
    pub fn print(&mut self, markup: &str) {
        host::row(&fmt(markup), "");
    }
    pub fn print_cls(&mut self, markup: &str, cls: &'static str) {
        host::row(&fmt(markup), cls);
    }
    pub fn print_text(&mut self, text: &str) {
        host::row(&esc(text), "");
    }
    pub fn blank(&mut self) {
        host::row("", "");
    }
    pub fn clear(&mut self) {
        host::clear();
    }

    pub fn q_print(&mut self, markup: &str, wait_ms: u32) {
        self.q.push_back(Job::Print { html: fmt(markup), cls: "", wait_ms });
    }
    pub fn reset_boot_slots(&mut self) {
        self.boot_slots.clear();
    }
    pub fn q_slot(&mut self, empty_markup: &str, done_markup: &str, wait_ms: u32) {
        self.q.push_back(Job::Slot {
            empty: fmt(empty_markup),
            done: fmt(done_markup),
            wait_ms,
        });
    }
    pub fn q_mark_ok(&mut self, idx: usize, wait_ms: u32) {
        self.q.push_back(Job::MarkOk { idx, wait_ms });
    }
    pub fn q_progress(&mut self) {
        let mut seed = (self.hist.len() as u64).wrapping_mul(0x517c_c1b7_2722_0a95);
        for b in host::date().bytes() {
            seed = seed.rotate_left(7) ^ (b as u64);
        }
        self.q.push_back(Job::Progress { row: None, steps: build_progress_steps(seed) });
    }
    pub fn q_booted(&mut self) {
        self.q.push_back(Job::Booted);
    }
    /// Start playing the queue. Reduced-motion users get it all at once.
    pub fn kick(&mut self) {
        if self.reduced {
            self.flush();
        } else {
            host::frame(0);
        }
    }

    pub fn busy(&self) -> bool {
        !self.q.is_empty() || self.waiting.is_some()
    }

    fn exec(&mut self, job: Job, instant: bool) -> (u32, Option<Job>) {
        match job {
            Job::Print { html, cls, wait_ms } => {
                host::row(&html, cls);
                (if instant { 0 } else { wait_ms }, None)
            }
            Job::Booted => {
                self.booted = true;
                (0, None)
            }
            Job::Slot { empty, done, wait_ms } => {
                let id = host::row(&empty, "");
                self.boot_slots.push((id, done));
                (if instant { 0 } else { wait_ms }, None)
            }
            Job::MarkOk { idx, wait_ms } => {
                if let Some((id, done)) = self.boot_slots.get(idx) {
                    host::set_row(*id, done);
                }
                (if instant { 0 } else { wait_ms }, None)
            }
            Job::Progress { row, mut steps } => {
                let (pct, wait_ms) = if instant {
                    steps.clear();
                    (100, 0)
                } else {
                    steps.pop_front().unwrap_or((100, 0))
                };
                let html = progress_html(pct);
                let id = match row {
                    Some(id) => {
                        host::set_row(id, &html);
                        id
                    }
                    None => host::row(&html, ""),
                };
                let rest = (!steps.is_empty()).then_some(Job::Progress { row: Some(id), steps });
                (if instant { 0 } else { wait_ms }, rest)
            }
            Job::Type { row, text, shown } => {
                let total = text.chars().count();
                let shown = if instant { total } else { (shown + TYPE_CHUNK).min(total) };
                let mut html = fmt("{red}sid>{/} ");
                esc_into(&mut html, &text.chars().take(shown).collect::<String>());
                let id = match row {
                    Some(id) => {
                        host::set_row(id, &html);
                        id
                    }
                    None => host::row(&html, ""),
                };
                let next = (shown < total).then_some(Job::Type { row: Some(id), text, shown });
                (if next.is_some() && !instant { TYPE_MS } else { 0 }, next)
            }
        }
    }

    /// Advance the queue by one step.
    pub fn tick(&mut self) {
        let was_busy = !self.q.is_empty();
        let mut next_wait = 0u32;
        while let Some(job) = self.q.pop_front() {
            let (wait_ms, rest) = self.exec(job, false);
            if let Some(r) = rest {
                self.q.push_front(r);
            }
            if wait_ms > 0 {
                next_wait = wait_ms;
                break;
            }
        }
        if !self.q.is_empty() {
            host::frame(next_wait);
        } else if was_busy {
            self.sync_ui();
        }
    }

    /// Finish every running animation right now.
    pub fn flush(&mut self) {
        if self.q.is_empty() {
            return;
        }
        while let Some(job) = self.q.pop_front() {
            self.exec(job, true);
        }
        self.sync_ui();
    }

    // ---------- the input line ----------
    pub fn prompt_html(&self) -> String {
        match self.mode {
            Mode::Shell => fmt(&format!("{{red}}{}{{/}}{{dim}}@{{/}}{{white}}{}{{/}}{{dim}}:{}${{/}} ", USER, HOST, self.cwd.label())),
            Mode::Chat => fmt("{white}you{/}{red}>{/} "),
        }
    }

    fn render_line(&self) {
        let (before, rest) = self.input.split_at(self.caret);
        let mut it = rest.chars();
        let cur = it.next();
        let mut h = self.prompt_html();
        esc_into(&mut h, before);
        h.push_str("<span class=\"c\">");
        match cur {
            Some(c) => esc_into(&mut h, &c.to_string()),
            None => h.push(' '),
        }
        h.push_str("</span>");
        esc_into(&mut h, it.as_str());
        host::line(&h);
    }

    pub fn sync_ui(&mut self) {
        let busy = self.busy();
        host::line_visible(!busy);
        if !busy {
            self.render_line();
        }
        if !self.touch {
            host::focus();
        }
    }

    fn set_input(&mut self, s: String) {
        self.caret = s.len();
        self.input = s;
        host::input(&self.input, utf16_len(&self.input));
        self.render_line();
    }

    // ---------- events ----------
    pub fn on_input(&mut self, value: &str, caret16: usize) {
        self.input = value.to_string();
        self.caret = byte_from_utf16(value, caret16);
        if !self.busy() {
            self.render_line();
        }
    }

    pub fn on_key(&mut self, key: Key) -> bool {
        match key {
            Key::Enter => {
                let line = std::mem::take(&mut self.input);
                self.caret = 0;
                self.submit(&line);
            }
            Key::Up | Key::Down => {
                if self.hist.is_empty() {
                    return true;
                }
                if self.hist_i == self.hist.len() {
                    self.draft = self.input.clone();
                }
                self.hist_i = if key == Key::Up { self.hist_i.saturating_sub(1) } else { (self.hist_i + 1).min(self.hist.len()) };
                let s = if self.hist_i == self.hist.len() { self.draft.clone() } else { self.hist[self.hist_i].clone() };
                self.set_input(s);
            }
            Key::Tab => {
                if self.mode == Mode::Shell {
                    self.complete();
                }
            }
            Key::CtrlL => host::clear(),
            Key::CtrlC => {
                let mut h = self.prompt_html();
                esc_into(&mut h, &self.input);
                h.push_str("^C");
                host::row(&h, "");
                self.set_input(String::new());
            }
        }
        true
    }

    fn complete(&mut self) {
        let (base, last, opts) = commands::completions(self.booted, self.cwd, &self.input);
        if opts.len() == 1 {
            let sep = if opts[0].ends_with('/') { "" } else { " " };
            self.set_input(format!("{}{}{}", base, opts[0], sep));
        } else if opts.len() > 1 {
            let mut p = opts[0].clone();
            for o in &opts {
                while !o.starts_with(&p) {
                    p.pop();
                }
            }
            if p.len() > last.len() {
                self.set_input(format!("{}{}", base, p));
            } else {
                let mut h = self.prompt_html();
                esc_into(&mut h, &self.input);
                host::row(&h, "");
                self.print_cls(&format!("{{dim}}{}{{/}}", opts.join("  ")), "");
            }
        }
    }

    pub fn submit(&mut self, raw: &str) {
        self.flush();
        let mut echo = self.prompt_html();
        esc_into(&mut echo, raw);
        host::row(&echo, "");
        self.input.clear();
        self.caret = 0;
        host::input("", 0);
        if !raw.trim().is_empty() {
            self.hist.push(raw.to_string());
        }
        self.hist_i = self.hist.len();

        match self.mode {
            Mode::Shell => commands::dispatch(self, raw),
            Mode::Chat => self.chat_turn(raw.trim()),
        }
        self.sync_ui();
    }

    // ---------- chat ----------
    pub fn enter_chat(&mut self) {
        self.mode = Mode::Chat;
        self.print("{red}chat{/}  type /exit to leave");
        if CHAT_ENDPOINT.is_empty() {
            self.print("{dim}Replies are scripted until the model is connected.{/}");
        }
        self.print("{dim}Try: what is hacktvm?{/}");
    }

    fn chat_turn(&mut self, text: &str) {
        if text.is_empty() {
            return;
        }
        if matches!(text.to_lowercase().as_str(), "/exit" | "exit" | "quit" | "/quit" | "bye") {
            self.mode = Mode::Shell;
            self.print("{dim}chat closed.{/}");
            return;
        }
        self.chat.push((true, text.to_string()));
        if CHAT_ENDPOINT.is_empty() {
            let r = chat::scripted(text);
            self.reply(r);
        } else {
            self.waiting = Some(host::row("{dim}...{/}", ""));
            host::chat(CHAT_ENDPOINT, &self.chat_body());
        }
    }

    fn chat_body(&self) -> String {
        let start = self.chat.len().saturating_sub(20);
        let items: Vec<String> = self.chat[start..]
            .iter()
            .map(|(u, t)| format!("{{\"role\":\"{}\",\"content\":\"{}\"}}", if *u { "user" } else { "assistant" }, json_escape(t)))
            .collect();
        format!("{{\"messages\":[{}]}}", items.join(","))
    }

    fn reply(&mut self, text: String) {
        self.chat.push((false, text.clone()));
        self.q.push_back(Job::Type { row: None, text, shown: 0 });
        self.kick();
    }

    pub fn on_chat_reply(&mut self, text: &str, ok: bool) {
        if let Some(id) = self.waiting.take() {
            host::rm_row(id);
        }
        let t = if ok && !text.trim().is_empty() { text.trim().to_string() } else { "Connection dropped. Try again.".to_string() };
        self.reply(t);
        if self.q.is_empty() {
            self.sync_ui();
        }
    }

    // ---------- start ----------
    pub fn banner(&mut self) {
        for row in BANNER {
            self.print_cls(&format!("{{red}}{}{{/}}", row), "banner");
        }
        self.blank();
        self.print(&format!("{{dim}}{}{{/}}", TAGLINE));
        let cmd = if self.booted { "help" } else { "init" };
        let verb = if self.booted { "for commands" } else { "to boot" };
        if self.touch {
            self.print(&format!("Tap anywhere to type. Type {{white}}{}{{/}} {}.", cmd, verb));
        } else {
            self.print(&format!("Type {{white}}{}{{/}} {}.", cmd, verb));
        }
        self.blank();
    }

    pub fn start(&mut self, _hash: &str) {
        self.banner();
        self.sync_ui();
    }
}
