//! Guesses what a piece of text is, to choose its icon. Never changes the text.

use crate::store::Kind;

pub fn classify(text: &str) -> Kind {
    let text = text.trim();
    if is_link(text) {
        Kind::Link
    } else if is_color(text) {
        Kind::Color
    } else if is_code(text) {
        Kind::Code
    } else {
        Kind::Text
    }
}

/// Only signs that are rare in ordinary writing count, so prose is not mistaken for code.
fn is_code(text: &str) -> bool {
    const COMMANDS: [&str; 14] = [
        "npm ", "npx ", "pnpm ", "yarn ", "git ", "cargo ", "docker ", "kubectl ", "pip ", "curl ",
        "sudo ", "ssh ", "winget ", "rustup ",
    ];
    const SYMBOLS: [&str; 8] = ["=>", "::", "&&", "||", "!=", "</", "/>", "();"];
    let is_sql = [("SELECT ", "FROM "), ("INSERT INTO ", "VALUES"), ("UPDATE ", "SET ")]
        .iter()
        .any(|(start, then)| text.starts_with(start) && text.contains(then));
    let ends_like_code = text.lines().map(str::trim_end).any(|line| {
        line.ends_with('{') || line.ends_with(");") || (line.ends_with(';') && line.contains('='))
    });
    COMMANDS.iter().any(|c| text.starts_with(c))
        || SYMBOLS.iter().any(|s| text.contains(s))
        || is_sql
        || ends_like_code
}

fn is_color(text: &str) -> bool {
    if let Some(hex) = text.strip_prefix('#') {
        return matches!(hex.len(), 3 | 4 | 6 | 8) && hex.chars().all(|c| c.is_ascii_hexdigit());
    }
    let values = ["rgb(", "rgba(", "hsl(", "hsla("]
        .iter()
        .find_map(|name| text.strip_prefix(name))
        .and_then(|rest| rest.strip_suffix(')'));
    values.is_some_and(|v| {
        v.contains(|c: char| c.is_ascii_digit())
            && v.chars().all(|c| c.is_ascii_digit() || " ,.%/".contains(c))
    })
}

fn is_link(text: &str) -> bool {
    let address = text.strip_prefix("https://").or_else(|| text.strip_prefix("http://"));
    address.is_some_and(|a| !a.is_empty() && !a.contains(char::is_whitespace))
}
