//! Python-compatible text helpers: `str.splitlines`, `str.strip`, character
//! counting, append-only truncation, `repr(str)` and path/URL helpers.

pub fn is_py_space(c: char) -> bool {
    c.is_whitespace() || matches!(c, '\u{1c}'..='\u{1f}')
}

/// Python `str.strip()` (no arguments).
pub fn py_strip(text: &str) -> &str {
    text.trim_matches(is_py_space)
}

/// Python `str.splitlines()` (no keepends): splits on `\n`, `\r`, `\r\n`,
/// `\v`, `\f`, `\x1c`–`\x1e`, `\x85`, `\u2028`, `\u2029`. No trailing empty line.
pub fn splitlines(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut start = 0usize;
    let mut iter = text.char_indices().peekable();
    while let Some((idx, ch)) = iter.next() {
        let is_break = matches!(
            ch,
            '\n' | '\r'
                | '\u{b}'
                | '\u{c}'
                | '\u{1c}'
                | '\u{1d}'
                | '\u{1e}'
                | '\u{85}'
                | '\u{2028}'
                | '\u{2029}'
        );
        if is_break {
            out.push(&text[start..idx]);
            let next_start = if ch == '\r' {
                if let Some(&(nidx, '\n')) = iter.peek() {
                    iter.next();
                    nidx + 1
                } else {
                    idx + 1
                }
            } else {
                idx + ch.len_utf8()
            };
            start = next_start;
        }
    }
    if start < text.len() {
        out.push(&text[start..]);
    }
    out
}

/// Python `len(str)` — counts Unicode code points.
pub fn char_len(text: &str) -> usize {
    text.chars().count()
}

/// Python `text[:limit - 3] + "..."` clipping used by the lint renderer.
pub fn clip_with_dots(text: &str, limit: usize) -> String {
    if char_len(text) <= limit {
        return text.to_string();
    }
    let kept: String = text.chars().take(limit.saturating_sub(3)).collect();
    format!("{}...", kept)
}

/// Python `repr(str)` (printable strings).
pub fn py_repr_str(s: &str) -> String {
    let quote = if s.contains('\'') && !s.contains('"') {
        '"'
    } else {
        '\''
    };
    let mut out = String::with_capacity(s.len() + 2);
    out.push(quote);
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c == quote => {
                out.push('\\');
                out.push(c);
            }
            c if (c as u32) < 0x20 || (c as u32) == 0x7f => {
                out.push_str(&format!("\\x{:02x}", c as u32));
            }
            c => out.push(c),
        }
    }
    out.push(quote);
    out
}

/// Minimal Python `pathlib.Path` string normalisation.
pub fn normalize_path_str(raw: &str) -> String {
    if raw.is_empty() {
        return ".".to_string();
    }
    let absolute = raw.starts_with('/');
    let mut parts: Vec<&str> = Vec::new();
    for part in raw.split('/') {
        if part.is_empty() || part == "." {
            continue;
        }
        parts.push(part);
    }
    if absolute {
        format!("/{}", parts.join("/"))
    } else if parts.is_empty() {
        ".".to_string()
    } else {
        parts.join("/")
    }
}

/// Python `urllib.parse.quote(text, safe='')`.
pub fn quote_safe_none(text: &str) -> String {
    let mut out = String::new();
    for &byte in text.as_bytes() {
        let c = byte as char;
        if c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-' | '~') {
            out.push(c);
        } else {
            out.push_str(&format!("%{:02X}", byte));
        }
    }
    out
}

/// `strerror` text for the errno values that can surface in normal use.
pub fn strerror(code: i32) -> String {
    match code {
        1 => "Operation not permitted",
        2 => "No such file or directory",
        13 => "Permission denied",
        17 => "File exists",
        20 => "Not a directory",
        21 => "Is a directory",
        22 => "Invalid argument",
        28 => "No space left on device",
        30 => "Read-only file system",
        36 => "File name too long",
        _ => "Unknown error",
    }
    .to_string()
}

/// Python `exc.strerror or exc` (used by the `--output` error message).
pub fn strerror_only(err: &std::io::Error) -> String {
    match err.raw_os_error() {
        Some(code) => strerror(code),
        None => err.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splitlines_matches_python() {
        assert_eq!(splitlines(""), Vec::<&str>::new());
        assert_eq!(splitlines("a\nb\n"), vec!["a", "b"]);
        assert_eq!(splitlines("a\r\nb\rc"), vec!["a", "b", "c"]);
    }

    #[test]
    fn clip_with_dots_matches_lint_clip() {
        assert_eq!(clip_with_dots("short", 72), "short");
        let long = "x".repeat(120);
        let clipped = clip_with_dots(&long, 72);
        assert_eq!(clipped.chars().count(), 72);
        assert!(clipped.ends_with("..."));
    }

    #[test]
    fn quote_encodes_like_python() {
        assert_eq!(quote_safe_none("v1.0.0"), "v1.0.0");
        assert_eq!(quote_safe_none("feature/x"), "feature%2Fx");
        assert_eq!(quote_safe_none("a b~c_d-e.f"), "a%20b~c_d-e.f");
        assert_eq!(quote_safe_none("가"), "%EA%B0%80");
    }

    #[test]
    fn path_normalisation() {
        assert_eq!(normalize_path_str("workspace"), "workspace");
        assert_eq!(normalize_path_str("."), ".");
        assert_eq!(normalize_path_str(""), ".");
        assert_eq!(normalize_path_str("repo/"), "repo");
        assert_eq!(normalize_path_str("/tmp/repo//"), "/tmp/repo");
    }

    #[test]
    fn repr_and_strerror() {
        assert_eq!(py_repr_str("--stat"), "'--stat'");
        assert_eq!(
            strerror_only(&std::io::Error::from_raw_os_error(21)),
            "Is a directory"
        );
        assert_eq!(
            strerror_only(&std::io::Error::from_raw_os_error(2)),
            "No such file or directory"
        );
    }
}
