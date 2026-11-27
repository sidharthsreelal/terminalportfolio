//! sidterm: a portfolio that is a terminal. Everything lives here; the page only forwards events
//! in and applies the DOM changes this crate asks for (see host.rs).

pub mod chat;
pub mod commands;
pub mod content;
pub mod fmt;
pub mod fs;
pub mod host;
pub mod term;

/// The functions the page calls. Compiled natively too so the ABI can be tested.
pub mod exports {
    use crate::term::{Key, Term};
    use std::cell::RefCell;

    thread_local!(static APP: RefCell<Option<Term>> = const { RefCell::new(None) });

    fn with(f: impl FnOnce(&mut Term)) {
        APP.with(|a| {
            if let Some(t) = a.borrow_mut().as_mut() {
                f(t)
            }
        })
    }

    unsafe fn text<'a>(p: *const u8, n: usize) -> std::borrow::Cow<'a, str> {
        String::from_utf8_lossy(std::slice::from_raw_parts(p, n))
    }

    #[no_mangle]
    pub extern "C" fn alloc(n: usize) -> *mut u8 {
        let mut v = Vec::<u8>::with_capacity(n);
        let p = v.as_mut_ptr();
        std::mem::forget(v);
        p
    }

    /// # Safety
    /// `p` and `n` must come from a matching `alloc(n)`.
    #[no_mangle]
    pub unsafe extern "C" fn dealloc(p: *mut u8, n: usize) {
        drop(Vec::from_raw_parts(p, 0, n));
    }

    /// # Safety
    /// `hash`/`hl` must describe a readable byte range.
    #[no_mangle]
    pub unsafe extern "C" fn start(touch: u32, reduced: u32, hash: *const u8, hl: usize) {
        let hash = text(hash, hl).into_owned();
        APP.with(|a| *a.borrow_mut() = Some(Term::new(touch != 0, reduced != 0)));
        with(|t| t.start(&hash));
    }

    /// # Safety
    /// `p`/`n` must describe a readable byte range.
    #[no_mangle]
    pub unsafe extern "C" fn on_input(p: *const u8, n: usize, caret: u32) {
        let v = text(p, n).into_owned();
        with(|t| t.on_input(&v, caret as usize));
    }

    /// Returns 1 when the page should preventDefault.
    #[no_mangle]
    pub extern "C" fn on_key(code: u32) -> u32 {
        let mut handled = 0;
        if let Some(k) = Key::from_code(code) {
            with(|t| handled = t.on_key(k) as u32);
        }
        handled
    }

    #[no_mangle]
    pub extern "C" fn flush() {
        with(|t| t.flush());
    }

    #[no_mangle]
    pub extern "C" fn tick() {
        with(|t| t.tick());
    }

    /// # Safety
    /// `p`/`n` must describe a readable byte range.
    #[no_mangle]
    pub unsafe extern "C" fn on_chat_reply(p: *const u8, n: usize, ok: u32) {
        let v = text(p, n).into_owned();
        with(|t| t.on_chat_reply(&v, ok != 0));
    }
}
