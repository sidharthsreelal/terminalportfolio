//! The only door to the browser. On wasm32 these are imports provided by the page's loader;
//! natively they record into a fake DOM so the whole app can be tested with `cargo test`.

#[cfg(target_arch = "wasm32")]
mod sys {
    extern "C" {
        pub fn h_row(html: *const u8, hl: usize, cls: *const u8, cl: usize) -> u32;
        pub fn h_set_row(id: u32, html: *const u8, hl: usize);
        pub fn h_rm_row(id: u32);
        pub fn h_clear();
        pub fn h_line(html: *const u8, hl: usize);
        pub fn h_line_visible(v: u32);
        pub fn h_input(v: *const u8, vl: usize, caret16: u32);
        pub fn h_focus();
        pub fn h_frame(ms: u32);
        pub fn h_chat(url: *const u8, ul: usize, body: *const u8, bl: usize);
        pub fn h_date(buf: *mut u8, cap: usize) -> u32;
    }
}

#[cfg(target_arch = "wasm32")]
mod imp {
    use super::sys;
    pub fn row(html: &str, cls: &str) -> u32 {
        unsafe { sys::h_row(html.as_ptr(), html.len(), cls.as_ptr(), cls.len()) }
    }
    pub fn set_row(id: u32, html: &str) {
        unsafe { sys::h_set_row(id, html.as_ptr(), html.len()) }
    }
    pub fn rm_row(id: u32) {
        unsafe { sys::h_rm_row(id) }
    }
    pub fn clear() {
        unsafe { sys::h_clear() }
    }
    pub fn line(html: &str) {
        unsafe { sys::h_line(html.as_ptr(), html.len()) }
    }
    pub fn line_visible(v: bool) {
        unsafe { sys::h_line_visible(v as u32) }
    }
    pub fn input(v: &str, caret16: usize) {
        unsafe { sys::h_input(v.as_ptr(), v.len(), caret16 as u32) }
    }
    pub fn focus() {
        unsafe { sys::h_focus() }
    }
    pub fn frame(ms: u32) {
        unsafe { sys::h_frame(ms) }
    }
    pub fn chat(url: &str, body: &str) {
        unsafe { sys::h_chat(url.as_ptr(), url.len(), body.as_ptr(), body.len()) }
    }
    pub fn date() -> String {
        let mut buf = [0u8; 128];
        let n = unsafe { sys::h_date(buf.as_mut_ptr(), buf.len()) } as usize;
        String::from_utf8_lossy(&buf[..n.min(128)]).into_owned()
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod imp {
    use std::cell::RefCell;

    #[derive(Default)]
    pub struct Fake {
        pub rows: Vec<Option<(String, String)>>, // (class, html)
        pub line: String,
        pub line_visible: bool,
        pub input: (String, usize),
        pub frames: u32,
        pub frame_ms: u32,
        pub chat: Option<(String, String)>,
        pub focus: u32,
    }
    thread_local!(pub static FAKE: RefCell<Fake> = RefCell::new(Fake::default()));

    pub fn row(html: &str, cls: &str) -> u32 {
        FAKE.with(|f| {
            let mut f = f.borrow_mut();
            f.rows.push(Some((cls.to_string(), html.to_string())));
            (f.rows.len() - 1) as u32
        })
    }
    pub fn set_row(id: u32, html: &str) {
        FAKE.with(|f| {
            if let Some(Some(r)) = f.borrow_mut().rows.get_mut(id as usize) {
                r.1 = html.to_string();
            }
        })
    }
    pub fn rm_row(id: u32) {
        FAKE.with(|f| {
            if let Some(r) = f.borrow_mut().rows.get_mut(id as usize) {
                *r = None;
            }
        })
    }
    pub fn clear() {
        // keep ids stable, like the page does
        FAKE.with(|f| f.borrow_mut().rows.iter_mut().for_each(|r| *r = None))
    }
    pub fn line(html: &str) {
        FAKE.with(|f| f.borrow_mut().line = html.to_string())
    }
    pub fn line_visible(v: bool) {
        FAKE.with(|f| f.borrow_mut().line_visible = v)
    }
    pub fn input(v: &str, caret16: usize) {
        FAKE.with(|f| f.borrow_mut().input = (v.to_string(), caret16))
    }
    pub fn focus() {
        FAKE.with(|f| f.borrow_mut().focus += 1)
    }
    pub fn frame(ms: u32) {
        FAKE.with(|f| {
            let mut f = f.borrow_mut();
            f.frames += 1;
            f.frame_ms += ms;
        })
    }
    pub fn chat(url: &str, body: &str) {
        FAKE.with(|f| f.borrow_mut().chat = Some((url.to_string(), body.to_string())))
    }
    pub fn date() -> String {
        "Sat Nov 21 2026 15:17:00".to_string()
    }

    /// Test helper: the visible text of every row, tags stripped.
    pub fn text_rows() -> Vec<String> {
        FAKE.with(|f| {
            f.borrow()
                .rows
                .iter()
                .flatten()
                .map(|(_, h)| strip(h))
                .collect()
        })
    }
    pub fn html_rows() -> Vec<String> {
        FAKE.with(|f| f.borrow().rows.iter().flatten().map(|(_, h)| h.clone()).collect())
    }
    pub fn reset() {
        FAKE.with(|f| *f.borrow_mut() = Fake::default())
    }
    fn strip(h: &str) -> String {
        let mut o = String::new();
        let mut tag = false;
        let mut ent = false;
        let mut e = String::new();
        for c in h.chars() {
            match c {
                '<' => tag = true,
                '>' => tag = false,
                '&' if !tag => {
                    ent = true;
                    e.clear();
                }
                ';' if ent => {
                    ent = false;
                    o.push(match e.as_str() {
                        "amp" => '&',
                        "lt" => '<',
                        "gt" => '>',
                        "quot" => '"',
                        _ => '?',
                    });
                }
                _ if ent => e.push(c),
                _ if !tag => o.push(c),
                _ => {}
            }
        }
        o
    }
}

pub use imp::*;
