use crate::content::EMAIL;

/// Canned replies used until a real model is connected (see CHAT_ENDPOINT in content.rs).
pub fn scripted(text: &str) -> String {
    let t = text.to_lowercase();
    let has = |words: &[&str]| words.iter().any(|w| t.contains(w));
    let first = t.split(|c: char| !c.is_alphanumeric()).next().unwrap_or("");

    if matches!(first, "hi" | "hey" | "hello" | "yo" | "hola" | "namaste") {
        "Hi. This is a scripted stand-in, not the real model yet. Ask about HackTVM, projects or contact.".into()
    } else if has(&["hacktvm", "hackathon", "hack club"]) {
        "HackTVM is India's first interschool hackathon, run under Hack Club. Sid founded it.".into()
    } else if has(&["build", "project", "working on", "made"]) {
        "Run the projects command for the list. Backlight is a good place to start.".into()
    } else if has(&["reach", "contact", "email", "hire", "mail"]) {
        format!("Email: {}. The contact command lists the rest.", EMAIL)
    } else if has(&["secur", "systems", "cyber"]) {
        "Systems engineering and cybersecurity are the current focus.".into()
    } else {
        "No scripted answer for that. Try HackTVM, projects or contact.".into()
    }
}
