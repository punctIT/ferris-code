//! Colorare simplă de sintaxă pentru blocurile de cod (Rust, TOML și limbaje asemănătoare).
//! Nu e un parser: recunoaște comentarii, șiruri, numere, cuvinte cheie, tipuri și lifetimes.

use eframe::egui::{
    Color32,
    text::{LayoutJob, TextFormat},
};

use crate::theme::{self, color};

const RUST_KEYWORDS: &[&str] = &[
    "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum", "extern",
    "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub",
    "ref", "return", "self", "Self", "static", "struct", "super", "trait", "true", "type",
    "unsafe", "use", "where", "while",
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Token {
    Plain,
    Keyword,
    Type,
    Lifetime,
    Str,
    Number,
    Comment,
    Section,
}

impl Token {
    fn color(self) -> Color32 {
        match self {
            Self::Plain => color::CODE_TEXT,
            Self::Keyword | Self::Section => color::ACCENT_TEXT,
            Self::Type | Self::Lifetime => color::BLUE,
            Self::Str => color::DIFF_ADD_TEXT,
            Self::Number => color::NUMBER,
            Self::Comment => color::MUTED,
        }
    }
}

/// Codul colorat, ca `LayoutJob` (fără împărțire pe rânduri).
pub fn highlight(code: &str, lang: &str, size: f32, line_height: f32) -> LayoutJob {
    let mut job = LayoutJob::default();
    job.wrap.max_width = f32::INFINITY;
    for (range, token) in tokens(code, lang) {
        job.append(
            &code[range],
            0.0,
            TextFormat {
                font_id: theme::mono(size),
                color: token.color(),
                line_height: Some(size * line_height),
                ..Default::default()
            },
        );
    }
    job
}

/// Împarte codul în bucăți colorate. Bucățile acoperă tot textul, în ordine.
pub fn tokens(code: &str, lang: &str) -> Vec<(std::ops::Range<usize>, Token)> {
    let toml = matches!(lang, "toml" | "ini");
    let hash_comments = toml || matches!(lang, "sh" | "bash" | "python" | "py" | "yaml");
    let bytes = code.as_bytes();
    let mut out: Vec<(std::ops::Range<usize>, Token)> = Vec::new();
    let mut push = |range: std::ops::Range<usize>, t: Token| {
        if let Some((last, lt)) = out.last_mut()
            && *lt == t
            && last.end == range.start
        {
            last.end = range.end;
            return;
        }
        out.push((range, t));
    };

    let mut i = 0;
    let mut line_start = true;
    while i < bytes.len() {
        let c = bytes[i];
        let start = i;
        let rest = &code[i..];

        // comentarii până la capătul rândului
        if rest.starts_with("//") || (hash_comments && c == b'#') {
            i = rest.find('\n').map_or(bytes.len(), |n| i + n);
            push(start..i, Token::Comment);
            continue;
        }
        // [secțiune] la început de rând în TOML
        if toml && line_start && c == b'[' {
            i = rest.find('\n').map_or(bytes.len(), |n| i + n);
            push(start..i, Token::Section);
            continue;
        }
        if c == b'"' {
            i += 1;
            while i < bytes.len() && bytes[i] != b'"' && bytes[i] != b'\n' {
                i += if bytes[i] == b'\\' { 2 } else { 1 };
            }
            i = (i + 1).min(bytes.len());
            push(start..i, Token::Str);
            line_start = false;
            continue;
        }
        if c == b'\'' && !toml {
            // 'a (lifetime) sau 'x' (caracter)
            let close = rest[1..].char_indices().take(3).find(|&(_, ch)| ch == '\'');
            if let Some((n, _)) = close
                && n > 0
            {
                i += 1 + n + 1;
                push(start..i, Token::Str);
            } else {
                i += 1;
                while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                    i += 1;
                }
                push(start..i, Token::Lifetime);
            }
            line_start = false;
            continue;
        }
        if c.is_ascii_digit() {
            while i < bytes.len()
                && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_' || bytes[i] == b'.')
            {
                i += 1;
            }
            push(start..i, Token::Number);
            line_start = false;
            continue;
        }
        if c.is_ascii_alphabetic() || c == b'_' {
            while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                i += 1;
            }
            let word = &code[start..i];
            let token = if toml {
                Token::Plain
            } else if RUST_KEYWORDS.contains(&word) {
                Token::Keyword
            } else if word.starts_with(|ch: char| ch.is_ascii_uppercase()) {
                Token::Type
            } else {
                Token::Plain
            };
            push(start..i, token);
            line_start = false;
            continue;
        }
        // orice alt caracter (inclusiv UTF-8 întreg)
        let ch_len = rest.chars().next().map_or(1, char::len_utf8);
        i += ch_len;
        if c == b'\n' {
            line_start = true;
        } else if !c.is_ascii_whitespace() {
            line_start = false;
        }
        push(start..i, Token::Plain);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(code: &str, lang: &str) -> Vec<(String, Token)> {
        tokens(code, lang)
            .into_iter()
            .filter(|(_, t)| *t != Token::Plain)
            .map(|(r, t)| (code[r].to_owned(), t))
            .collect()
    }

    #[test]
    fn rust_tokens() {
        let k = kinds(
            "fn longest<'a>(a: &'a str) -> String { \"x\" } // hi",
            "rust",
        );
        assert!(k.contains(&("fn".into(), Token::Keyword)));
        assert!(k.contains(&("'a".into(), Token::Lifetime)));
        assert!(k.contains(&("String".into(), Token::Type)));
        assert!(k.contains(&("\"x\"".into(), Token::Str)));
        assert!(k.contains(&("// hi".into(), Token::Comment)));
    }

    #[test]
    fn covers_everything() {
        let code = "[package]\nname = \"service\" # comment\nversion = 1.0\nă";
        let toks = tokens(code, "toml");
        let joined: String = toks.iter().map(|(r, _)| &code[r.clone()]).collect();
        assert_eq!(joined, code);
        assert_eq!(toks[0].1, Token::Section);
    }
}
