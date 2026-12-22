use std::fs::File;
use std::io::Read;
use std::path::PathBuf;

use crate::markdown::FrontMatter;
use crate::workspace::{Boundary, may_hold_secrets};

const BIGGEST_FILE: u64 = 256 * 1024;
const MOST_HOPS: usize = 4;
const PUNCTUATION: [char; 6] = ['.', ',', ';', ':', ')', '!'];

pub struct Source<'a>(&'a Boundary);

impl<'a> Source<'a> {
    pub fn new(boundary: &'a Boundary) -> Self {
        Self(boundary)
    }

    pub fn place(&self, path: &str) -> Option<PathBuf> {
        let place = self.0.locate(path).ok()?;
        (place.inside && !may_hold_secrets(&place.path)).then_some(place.path)
    }

    pub fn read(&self, path: &str) -> Option<String> {
        let mut bytes = Vec::new();
        let file = File::open(self.place(path)?).ok()?;
        file.take(BIGGEST_FILE + 1).read_to_end(&mut bytes).ok()?;
        let small = bytes.len() as u64 <= BIGGEST_FILE;
        String::from_utf8(bytes).ok().filter(|_| small)
    }
}

pub fn whole(source: &Source<'_>, file: &str) -> Option<String> {
    let mut reader = Reader {
        source,
        seen: source.place(file).into_iter().collect(),
    };
    let text = reader.expand(&source.read(file)?, file, MOST_HOPS);
    let text = text.trim();
    (!text.is_empty()).then(|| text.to_owned())
}

struct Reader<'a> {
    source: &'a Source<'a>,
    seen: Vec<PathBuf>,
}

impl Reader<'_> {
    fn expand(&mut self, text: &str, file: &str, hops: usize) -> String {
        let (_, body) = FrontMatter::split(text);
        let folder = file.rsplit_once('/').map_or("", |(folder, _)| folder);
        let mut out = String::new();
        let (mut in_code, mut in_comment) = (false, false);
        for line in body.lines() {
            let start = line.trim_start();
            if in_comment || (!in_code && start.starts_with("<!--")) {
                in_comment = !line.contains("-->");
                continue;
            }
            out += line;
            out.push('\n');
            if start.starts_with("```") || start.starts_with("~~~") {
                in_code = !in_code;
            } else if !in_code && hops > 0 {
                for path in imports(line) {
                    let path = match folder {
                        "" => path.to_owned(),
                        folder => format!("{folder}/{path}"),
                    };
                    out += &self.import(&path, hops - 1).unwrap_or_default();
                }
            }
        }
        out
    }

    fn import(&mut self, path: &str, hops: usize) -> Option<String> {
        let place = self.source.place(path)?;
        if self.seen.contains(&place) {
            return None;
        }
        self.seen.push(place);
        let text = self.expand(&self.source.read(path)?, path, hops);
        Some(format!("\n{}\n\n", text.trim()))
    }
}

fn imports(line: &str) -> impl Iterator<Item = &str> {
    let words = line.split('`').step_by(2).flat_map(str::split_whitespace);
    let paths = words.filter_map(|word| word.strip_prefix('@'));
    let paths = paths.map(|path| path.trim_end_matches(PUNCTUATION));
    paths.filter(|path| !path.is_empty())
}
