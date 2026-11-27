//! Markup to HTML. Every piece of text goes through `esc`, so visitor input can never become markup.

pub fn esc_into(out: &mut String, s: &str) {
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(c),
        }
    }
}

pub fn esc(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    esc_into(&mut o, s);
    o
}

/// Neutralise `{` in untrusted text before it goes into a markup string.
pub fn lit(s: &str) -> String {
    s.replace('{', "{\u{200b}")
}

const CLASSES: [(&str, &str); 5] = [("{red}", "r"), ("{white}", "w"), ("{dim}", "d"), ("{bold}", "b"), ("{amber}", "a")];

fn safe_url(u: &str) -> bool {
    u.starts_with("https://") || u.starts_with("mailto:")
}

pub fn fmt(src: &str) -> String {
    let mut out = String::with_capacity(src.len() * 2);
    let mut depth = 0usize;
    let mut rest = src;
    while let Some(i) = rest.find('{') {
        esc_into(&mut out, &rest[..i]);
        let tail = &rest[i..];
        if let Some(t) = tail.strip_prefix("{/}") {
            if depth > 0 {
                out.push_str("</span>");
                depth -= 1;
            }
            rest = t;
            continue;
        }
        if let Some((tag, cls)) = CLASSES.iter().find(|(t, _)| tail.starts_with(t)) {
            out.push_str("<span class=\"");
            out.push_str(cls);
            out.push_str("\">");
            depth += 1;
            rest = &tail[tag.len()..];
            continue;
        }
        if tail.starts_with("{link:") {
            if let Some(end) = tail.find('}') {
                let body = &tail[6..end];
                if let Some(bar) = body.find('|') {
                    let (url, label) = (&body[..bar], &body[bar + 1..]);
                    if safe_url(url) {
                        out.push_str("<a href=\"");
                        esc_into(&mut out, url);
                        out.push('"');
                        if url.starts_with("https://") {
                            out.push_str(" target=\"_blank\" rel=\"noopener noreferrer\"");
                        }
                        out.push('>');
                        esc_into(&mut out, label);
                        out.push_str("</a>");
                    } else {
                        esc_into(&mut out, label);
                    }
                    rest = &tail[end + 1..];
                    continue;
                }
            }
        }
        out.push('{');
        rest = &tail[1..];
    }
    esc_into(&mut out, rest);
    for _ in 0..depth {
        out.push_str("</span>");
    }
    out
}

/// Visible character count of a markup string.
pub fn visible_len(src: &str) -> usize {
    let html = fmt(src);
    let mut n = 0;
    let mut in_tag = false;
    let mut it = html.chars().peekable();
    while let Some(c) = it.next() {
        match c {
            '<' => in_tag = true,
            '>' => in_tag = false,
            '&' if !in_tag => {
                for d in it.by_ref() {
                    if d == ';' {
                        break;
                    }
                }
                n += 1;
            }
            _ if !in_tag => n += 1,
            _ => {}
        }
    }
    n
}

pub fn json_escape(s: &str) -> String {
    let mut o = String::with_capacity(s.len() + 2);
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '\r' => o.push_str("\\r"),
            '\t' => o.push_str("\\t"),
            c if (c as u32) < 0x20 => o.push_str(&format!("\\u{:04x}", c as u32)),
            c => o.push(c),
        }
    }
    o
}

pub fn utf16_len(s: &str) -> usize {
    s.chars().map(char::len_utf16).sum()
}

/// Convert a UTF-16 offset (what the browser reports) to a byte offset.
pub fn byte_from_utf16(s: &str, idx: usize) -> usize {
    let mut u = 0;
    for (b, c) in s.char_indices() {
        if u >= idx {
            return b;
        }
        u += c.len_utf16();
    }
    s.len()
}
