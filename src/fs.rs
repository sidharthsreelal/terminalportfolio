//! A tiny read-only file tree so `ls`, `cd` and `cat` behave like a real shell.
//!
//!   ~/
//!     about.txt  skills.txt  contact.txt
//!     projects/
//!       redteam  backlight  ...

use crate::content::PROJECTS;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Dir {
    Home,
    Projects,
}

impl Dir {
    pub fn label(self) -> &'static str {
        match self {
            Dir::Home => "~",
            Dir::Projects => "~/projects",
        }
    }
    pub fn abs(self) -> &'static str {
        match self {
            Dir::Home => "/home/guest",
            Dir::Projects => "/home/guest/projects",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Node {
    Dir(Dir),
    About,
    Skills,
    Contact,
    Project(usize),
}

/// Names inside a directory: (name, is_dir).
pub fn entries(d: Dir) -> Vec<(String, bool)> {
    match d {
        Dir::Home => vec![
            ("about.txt".into(), false),
            ("skills.txt".into(), false),
            ("contact.txt".into(), false),
            ("projects".into(), true),
        ],
        Dir::Projects => PROJECTS.iter().map(|p| (p.slug.to_string(), false)).collect(),
    }
}

/// Resolve a path the way a shell would: `~`, `/home/guest/...`, `.`, `..`, relative to `cwd`.
pub fn resolve(cwd: Dir, path: &str) -> Option<Node> {
    let (start, rest) = if let Some(r) = path.strip_prefix("/home/guest") {
        if !(r.is_empty() || r.starts_with('/')) {
            return None;
        }
        (Dir::Home, r)
    } else if path == "~" || path.starts_with("~/") {
        (Dir::Home, &path[1..])
    } else if path.starts_with('/') {
        return None;
    } else {
        (cwd, path)
    };

    let mut node = Node::Dir(start);
    for part in rest.split('/').filter(|p| !p.is_empty() && *p != ".") {
        node = match (node, part) {
            (Node::Dir(Dir::Projects), "..") | (Node::Dir(Dir::Home), "..") => Node::Dir(Dir::Home),
            (Node::Dir(Dir::Home), "about.txt") => Node::About,
            (Node::Dir(Dir::Home), "skills.txt") => Node::Skills,
            (Node::Dir(Dir::Home), "contact.txt") => Node::Contact,
            (Node::Dir(Dir::Home), "projects") => Node::Dir(Dir::Projects),
            (Node::Dir(Dir::Projects), name) => Node::Project(PROJECTS.iter().position(|p| p.slug == name)?),
            _ => return None,
        };
    }
    Some(node)
}

/// Tab completion for a path word: returns full replacement words for `word`.
pub fn complete_path(cwd: Dir, word: &str, dirs_only: bool) -> Vec<String> {
    let (dir_part, name_part) = match word.rfind('/') {
        Some(i) => (&word[..=i], &word[i + 1..]),
        None => ("", word),
    };
    let dir = if dir_part.is_empty() {
        Some(Node::Dir(cwd))
    } else {
        resolve(cwd, dir_part)
    };
    let Some(Node::Dir(d)) = dir else { return vec![] };
    let mut out: Vec<String> = entries(d)
        .into_iter()
        .filter(|(n, is_dir)| n.starts_with(name_part) && (*is_dir || !dirs_only))
        .map(|(n, is_dir)| format!("{}{}{}", dir_part, n, if is_dir { "/" } else { "" }))
        .collect();
    if !name_part.is_empty() && name_part.starts_with('.') && "..".starts_with(name_part) {
        out.push(format!("{}../", dir_part));
    }
    out
}
