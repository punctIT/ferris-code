use common::PICTURE_ENDINGS;

const ENDINGS: [&str; 50] = [
    "bat", "c", "cc", "conf", "cpp", "cs", "css", "csv", "dart", "docx", "go", "h", "hpp", "htm",
    "html", "ini", "java", "js", "json", "jsx", "kt", "less", "log", "lua", "markdown", "md",
    "mjs", "pdf", "php", "ps1", "py", "rb", "rs", "sass", "scala", "scss", "sh", "sql", "svelte",
    "svg", "swift", "tex", "toml", "ts", "tsx", "txt", "vue", "xml", "yaml", "yml",
];
const LONGEST: usize = 260;

pub fn written_as_code(code: &str) -> Option<String> {
    let path = without_line(code.trim());
    let strange = |c: char| c.is_whitespace() || "()<>{}[]*?|\"'`=;,$&!%^~".contains(c);
    if path.contains(strange) || !could_be_a_path(path) {
        return None;
    }
    let ending = path.rsplit_once('.')?.1.to_ascii_lowercase();
    let mut known = ENDINGS.iter().chain(&PICTURE_ENDINGS);
    let is_known = known.any(|known| *known == ending);
    is_known.then(|| path.to_owned())
}

pub fn linked(address: &str, folder: &str) -> Option<String> {
    let path = address.split(['#', '?']).next().unwrap_or(address);
    let path = decoded(path)?;
    let path = without_line(&path);
    if !could_be_a_path(path) {
        return None;
    }
    let is_whole = path.starts_with('/') || path.chars().nth(1) == Some(':');
    Some(if folder.is_empty() || is_whole {
        path.to_owned()
    } else {
        format!("{folder}/{}", path.trim_start_matches("./"))
    })
}

fn could_be_a_path(path: &str) -> bool {
    let name = path.rsplit(['/', '\\']).next().unwrap_or(path);
    let on_a_network = path.starts_with(r"\\") || path.starts_with("//");
    let drive = path.char_indices().nth(1) == Some((1, ':'));
    let after_drive = if drive { &path[2..] } else { path };
    let has_ending = name
        .rsplit_once('.')
        .is_some_and(|(stem, ending)| !stem.is_empty() && !ending.is_empty());
    has_ending
        && !on_a_network
        && path.len() <= LONGEST
        && !after_drive.contains(':')
        && !path.contains(char::is_control)
}

fn without_line(path: &str) -> &str {
    let Some((before, line)) = path.rsplit_once(':') else {
        return path;
    };
    let is_line = !line.is_empty() && line.chars().all(|c| c.is_ascii_digit() || c == '-');
    if is_line { without_line(before) } else { path }
}

fn decoded(address: &str) -> Option<String> {
    let mut bytes = Vec::with_capacity(address.len());
    let mut rest = address.bytes();
    while let Some(byte) = rest.next() {
        if byte != b'%' {
            bytes.push(byte);
            continue;
        }
        let digit = |byte: Option<u8>| char::from(byte?).to_digit(16);
        let (high, low) = (digit(rest.next())?, digit(rest.next())?);
        bytes.push(u8::try_from(high * 16 + low).ok()?);
    }
    String::from_utf8(bytes).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_of_files_are_told_from_other_code() {
        let path = |code: &str| written_as_code(code);
        assert_eq!(path("out/Report.PDF").as_deref(), Some("out/Report.PDF"));
        assert_eq!(path("src/app.py:42").as_deref(), Some("src/app.py"));
        assert_eq!(path("src/app.py:42:7").as_deref(), Some("src/app.py"));
        assert_eq!(path(r"C:\docs\a.docx").as_deref(), Some(r"C:\docs\a.docx"));
        for code in [
            "list.len",
            "open('a.txt')",
            "npm run build",
            ".env",
            "https://example.com/a.pdf",
            r"\\server\share\a.pdf",
            "1.5",
            "a::b.rs",
        ] {
            assert_eq!(path(code), None, "{code}");
        }
    }

    #[test]
    fn links_lead_to_files_next_to_the_document() {
        let link = |address: &str| linked(address, "docs");
        assert_eq!(link("using/a.md#top").as_deref(), Some("docs/using/a.md"));
        assert_eq!(link("./my%20file.pdf").as_deref(), Some("docs/my file.pdf"));
        assert_eq!(linked("a.md", "").as_deref(), Some("a.md"));
        assert_eq!(link("C:/work/a.md").as_deref(), Some("C:/work/a.md"));
        for address in [
            "#top",
            "file:///C:/Windows/System32/calc.exe",
            "javascript:alert(1).md",
            "//server/share/a.md",
            "%zz.md",
            "folder/",
        ] {
            assert_eq!(link(address), None, "{address}");
        }
    }
}
