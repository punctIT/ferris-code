use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::str::FromStr;
use std::sync::{Arc, LazyLock, Mutex};

use eframe::egui::{
    Color32,
    text::{LayoutJob, TextFormat},
};
use syntect::easy::HighlightLines;
use syntect::highlighting::{
    Color, FontStyle, ScopeSelectors, Style, StyleModifier, Theme, ThemeItem, ThemeSettings,
};
use syntect::parsing::{SyntaxReference, SyntaxSet};

use crate::theme::{self, color};

static SYNTAXES: LazyLock<SyntaxSet> = LazyLock::new(two_face::syntax::extra_newlines);
static THEME: LazyLock<Theme> = LazyLock::new(build_theme);
static CACHE: LazyLock<Mutex<Cache>> = LazyLock::new(Mutex::default);

const MAX_BYTES: usize = 2 << 20;
const MAX_LINE: usize = 4_000;
const CACHE_SIZE: usize = 256;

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
        LazyLock::force(&THEME);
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

fn lock() -> std::sync::MutexGuard<'static, Cache> {
    CACHE.lock().unwrap_or_else(|e| e.into_inner())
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
    let mut highlighter = HighlightLines::new(syntax, &THEME);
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
        color: color::CODE_TEXT,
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
                format(color::CODE_TEXT, false, size, line_height),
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
                format(faded(color::CODE_TEXT, fade), false, size, lh),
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
            format(faded(color::CODE_TEXT, fade), false, size, lh),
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

#[derive(Default)]
struct Cache {
    entries: HashMap<u64, (Lines, u64)>,
    tick: u64,
}

impl Cache {
    fn get(&mut self, key: u64) -> Option<Lines> {
        self.tick += 1;
        let tick = self.tick;
        self.entries.get_mut(&key).map(|(lines, used)| {
            *used = tick;
            lines.clone()
        })
    }

    fn put(&mut self, key: u64, lines: Lines) {
        if self.entries.len() >= CACHE_SIZE
            && let Some(oldest) = self
                .entries
                .iter()
                .min_by_key(|(_, (_, used))| *used)
                .map(|(k, _)| *k)
        {
            self.entries.remove(&oldest);
        }
        self.tick += 1;
        self.entries.insert(key, (lines, self.tick));
    }
}

fn build_theme() -> Theme {
    let rgb = |c: Color32| Color {
        r: c.r(),
        g: c.g(),
        b: c.b(),
        a: 0xFF,
    };
    let rule = |scopes: &str, c: Color32, italic: bool| ThemeItem {
        scope: ScopeSelectors::from_str(scopes).unwrap_or_default(),
        style: StyleModifier {
            foreground: Some(rgb(c)),
            background: None,
            font_style: italic.then_some(FontStyle::ITALIC),
        },
    };
    Theme {
        name: Some("rust-code".into()),
        author: None,
        settings: ThemeSettings {
            foreground: Some(rgb(color::CODE_TEXT)),
            ..Default::default()
        },
        scopes: vec![
            rule(
                "comment, punctuation.definition.comment",
                color::MUTED,
                true,
            ),
            rule(
                "string, punctuation.definition.string",
                color::DIFF_ADD_TEXT,
                false,
            ),
            rule(
                "constant, support.constant, constant.character.escape, constant.other.placeholder, string.regexp",
                color::NUMBER,
                false,
            ),
            rule(
                "keyword, storage, keyword.operator.word, keyword.operator.logical.python, variable.language",
                color::ACCENT_TEXT,
                false,
            ),
            rule(
                "keyword.operator, punctuation.separator, punctuation.accessor",
                color::SECONDARY,
                false,
            ),
            rule(
                "entity.name.type, entity.name.class, entity.name.struct, entity.name.enum, entity.name.trait, entity.name.interface, entity.name.impl, entity.other.inherited-class, support.type, support.class, storage.type.primitive, storage.type.numeric, storage.type.builtin, storage.type.string",
                color::BLUE,
                false,
            ),
            rule(
                "storage.modifier.lifetime, entity.name.lifetime, punctuation.definition.lifetime",
                color::BLUE,
                true,
            ),
            rule(
                "entity.name.function, support.function, variable.function, support.macro, entity.name.macro, meta.function-call.identifier",
                color::FUNCTION,
                false,
            ),
            rule(
                "entity.name.tag, punctuation.definition.tag, entity.name.section, entity.name.table, markup.heading",
                color::ACCENT_TEXT,
                false,
            ),
            rule(
                "entity.other.attribute-name, meta.mapping.key string, support.type.property-name",
                color::BLUE,
                false,
            ),
            rule(
                "meta.annotation, meta.attribute, punctuation.definition.annotation",
                color::SECONDARY,
                false,
            ),
            rule("markup.inserted", color::GREEN, false),
            rule("markup.deleted, invalid", color::RED, false),
            rule("markup.italic", color::CODE_TEXT, true),
            rule(
                "markup.raw, markup.underline.link",
                color::INLINE_CODE,
                false,
            ),
        ],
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
        assert_eq!(color_of(&found, "fn"), Some(color::ACCENT_TEXT));
        assert_eq!(color_of(&found, "main"), Some(color::FUNCTION));
        assert_eq!(color_of(&found, "// note"), Some(color::MUTED));
        assert_eq!(color_of(&found, "42"), Some(color::NUMBER));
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
                color: color::CODE_TEXT,
                italic: false
            }]
        );
    }
}
