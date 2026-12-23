mod cache;
mod colors;

use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::{Arc, LazyLock};

use eframe::egui::{
    Color32,
    text::{LayoutJob, TextFormat},
};
use syntect::easy::HighlightLines;
use syntect::highlighting::{FontStyle, Style, Theme};
use syntect::parsing::{SyntaxReference, SyntaxSet};

use crate::ui::text::syntax::cache::lock;
use crate::ui::text::syntax::colors::build_theme;
use crate::ui::theme::{self, color};

static SYNTAXES: LazyLock<SyntaxSet> = LazyLock::new(two_face::syntax::extra_newlines);
static DARK: LazyLock<Theme> = LazyLock::new(|| build_theme(&theme::DARK));
static LIGHT: LazyLock<Theme> = LazyLock::new(|| build_theme(&theme::LIGHT));
const MAX_BYTES: usize = 2 << 20;
const MAX_LINE: usize = 4_000;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Span {
    pub start: usize,
    pub end: usize,
    pub color: Color32,
    pub italic: bool,
}

pub type Lines = Arc<Vec<Vec<Span>>>;

pub fn warm_up() {
    std::thread::spawn(|| {
        LazyLock::force(&SYNTAXES);
        LazyLock::force(&DARK);
    });
}

pub fn language_count() -> usize {
    SYNTAXES.syntaxes().len().saturating_sub(1)
}

pub fn language_name(lang: &str) -> Option<&'static str> {
    find(lang).map(|s| s.name.as_str())
}

fn find(lang: &str) -> Option<&'static SyntaxReference> {
    let lang = lang.trim().trim_start_matches('.');
    if lang.is_empty() {
        return None;
    }
    let set: &'static SyntaxSet = &SYNTAXES;
    set.find_syntax_by_token(lang)
        .or_else(|| set.find_syntax_by_token(alias(&lang.to_ascii_lowercase())))
        .filter(|s| s.name != "Plain Text")
}

fn alias(lang: &str) -> &str {
    match lang {
        "shell" | "zsh" | "console" | "shellscript" | "sh" => "bash",
        "c++" => "cpp",
        "c#" | "csharp" => "cs",
        "f#" | "fsharp" => "fs",
        "golang" => "go",
        "js" | "node" => "javascript",
        "ts" => "typescript",
        "py" | "python3" => "python",
        "rb" => "ruby",
        "kt" => "kotlin",
        "yml" => "yaml",
        "md" => "markdown",
        "ps1" | "pwsh" => "powershell",
        "objc" | "objective-c" => "m",
        "docker" => "Dockerfile",
        "make" => "Makefile",
        "gitignore" => "Git Ignore",
        other => other,
    }
}

pub fn lines<'a, I>(lang: &str, lines: I) -> Lines
where
    I: IntoIterator<Item = &'a str> + Clone,
{
    let mut hasher = DefaultHasher::new();
    lang.hash(&mut hasher);
    theme::is_light().hash(&mut hasher);
    for line in lines.clone() {
        line.hash(&mut hasher);
    }
    let key = hasher.finish();
    if let Some(hit) = lock().get(key) {
        return hit;
    }
    let computed = Arc::new(compute(lang, lines.into_iter().collect()));
    lock().put(key, computed.clone());
    computed
}

fn compute(lang: &str, lines: Vec<&str>) -> Vec<Vec<Span>> {
    let total: usize = lines.iter().map(|l| l.len() + 1).sum();
    let syntax = find(lang).or_else(|| {
        lines
            .first()
            .and_then(|l| SYNTAXES.find_syntax_by_first_line(l))
            .filter(|s| s.name != "Plain Text")
    });
    let Some(syntax) = syntax.filter(|_| total <= MAX_BYTES) else {
        return lines.iter().map(|l| plain(l)).collect();
    };
    let mut highlighter =
        HighlightLines::new(syntax, if theme::is_light() { &LIGHT } else { &DARK });
    let mut buf = String::new();
    lines
        .iter()
        .map(|line| {
            if line.len() > MAX_LINE {
                return plain(line);
            }
            buf.clear();
            buf.push_str(line);
            buf.push('\n');
            match highlighter.highlight_line(&buf, &SYNTAXES) {
                Ok(regions) => spans(&regions, line.len()),
                Err(_) => plain(line),
            }
        })
        .collect()
}

fn plain(line: &str) -> Vec<Span> {
    vec![Span {
        start: 0,
        end: line.len(),
        color: theme::current().code_text,
        italic: false,
    }]
}

fn spans(regions: &[(Style, &str)], len: usize) -> Vec<Span> {
    let mut out: Vec<Span> = Vec::new();
    let mut at = 0;
    for (style, text) in regions {
        let start = at.min(len);
        at += text.len();
        let end = at.min(len);
        if start == end {
            continue;
        }
        let c = style.foreground;
        let span = Span {
            start,
            end,
            color: Color32::from_rgb(c.r, c.g, c.b),
            italic: style.font_style.contains(FontStyle::ITALIC),
        };
        match out.last_mut() {
            Some(last) if last.color == span.color && last.italic == span.italic => {
                last.end = end;
            }
            _ => out.push(span),
        }
    }
    out
}

pub fn highlight(code: &str, lang: &str, size: f32, line_height: f32) -> LayoutJob {
    let spans = lines(lang, code.lines());
    let mut job = LayoutJob::default();
    job.wrap.max_width = f32::INFINITY;
    for (i, (line, line_spans)) in code.lines().zip(spans.iter()).enumerate() {
        if i > 0 {
            job.append(
                "\n",
                0.0,
                format(color::code_text(), false, size, line_height),
            );
        }
        append(&mut job, line, line_spans, size, line_height, 1.0);
    }
    job
}

pub fn line_job(text: &str, spans: &[Span], size: f32, fade: f32) -> LayoutJob {
    let mut job = LayoutJob::default();
    job.wrap.max_width = f32::INFINITY;
    append(&mut job, text, spans, size, 1.0, fade);
    job
}

fn append(job: &mut LayoutJob, text: &str, spans: &[Span], size: f32, lh: f32, fade: f32) {
    let mut at = 0;
    for span in spans {
        let (start, end) = (span.start.min(text.len()), span.end.min(text.len()));
        if start > at {
            job.append(
                &text[at..start],
                0.0,
                format(faded(color::code_text(), fade), false, size, lh),
            );
        }
        if end > start && text.is_char_boundary(start) && text.is_char_boundary(end) {
            job.append(
                &text[start..end],
                0.0,
                format(faded(span.color, fade), span.italic, size, lh),
            );
        }
        at = at.max(end);
    }
    if at < text.len() {
        job.append(
            &text[at..],
            0.0,
            format(faded(color::code_text(), fade), false, size, lh),
        );
    }
}

fn faded(c: Color32, fade: f32) -> Color32 {
    if fade >= 1.0 {
        c
    } else {
        c.gamma_multiply(fade)
    }
}

fn format(color: Color32, italics: bool, size: f32, line_height: f32) -> TextFormat {
    TextFormat {
        font_id: theme::mono(size),
        color,
        italics,
        line_height: Some(size * line_height),
        ..Default::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn colors(lang: &str, code: &str) -> Vec<(String, Color32)> {
        let spans = lines(lang, code.lines());
        code.lines()
            .zip(spans.iter())
            .flat_map(|(line, s)| {
                s.iter()
                    .map(move |s| (line[s.start..s.end].to_owned(), s.color))
            })
            .collect()
    }

    fn color_of(found: &[(String, Color32)], text: &str) -> Option<Color32> {
        found
            .iter()
            .find(|(t, _)| t.trim() == text)
            .map(|(_, c)| *c)
    }

    #[test]
    fn knows_many_languages() {
        for lang in [
            "rust",
            "rs",
            "toml",
            "py",
            "ts",
            "tsx",
            "go",
            "c",
            "cpp",
            "java",
            "kotlin",
            "swift",
            "zig",
            "bash",
            "sh",
            "sql",
            "yaml",
            "json",
            "html",
            "css",
            "Dockerfile",
            "lua",
            "haskell",
            "elixir",
        ] {
            assert!(language_name(lang).is_some(), "{lang}");
        }
        assert_eq!(language_name("text"), None);
    }

    #[test]
    fn colors_rust() {
        let found = colors(
            "rust",
            "fn main() {\n    let s = \"hi\"; // note\n    println!(\"{s}\", 42);\n}",
        );
        assert_eq!(color_of(&found, "fn"), Some(color::accent_text()));
        assert_eq!(color_of(&found, "main"), Some(color::function()));
        assert_eq!(color_of(&found, "// note"), Some(color::muted()));
        assert_eq!(color_of(&found, "42"), Some(color::number()));
    }

    #[test]
    fn covers_every_byte() {
        let code = "def f(x):\n    return x * 2  # double\n\nprint(f(\"é\"))";
        let spans = lines("python", code.lines());
        for (line, s) in code.lines().zip(spans.iter()) {
            let covered: usize = s.iter().map(|s| s.end - s.start).sum();
            assert_eq!(covered, line.len());
        }
    }

    #[test]
    fn unknown_language_is_plain() {
        let spans = lines("no-such-language", ["a b c"]);
        assert_eq!(
            spans[0],
            vec![Span {
                start: 0,
                end: 5,
                color: color::code_text(),
                italic: false
            }]
        );
    }
}
