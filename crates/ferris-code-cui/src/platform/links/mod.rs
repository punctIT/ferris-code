#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "windows")]
#[allow(unsafe_code)]
mod windows;

use std::path::Path;

use common::client::markdown::is_address;
use common::is_picture;
use url::Url;

#[cfg(target_os = "linux")]
use linux as system;
#[cfg(target_os = "macos")]
use macos as system;
#[cfg(target_os = "windows")]
use windows as system;

const PAGES: [&str; 3] = ["html", "htm", "pdf"];

pub fn open(link: &str) -> bool {
    can_be_opened(link) && !cfg!(test) && system::open(link)
}

fn can_be_opened(link: &str) -> bool {
    if is_address(link) {
        let address = Url::parse(link);
        return address.is_ok_and(|address| matches!(address.scheme(), "http" | "https"));
    }
    let file = Path::new(link);
    file.is_absolute() && file.is_file() && (is_picture(file) || is_a_page(file))
}

fn is_a_page(file: &Path) -> bool {
    let ending = file.extension().and_then(|ending| ending.to_str());
    ending.is_some_and(|ending| PAGES.iter().any(|page| ending.eq_ignore_ascii_case(page)))
}

#[cfg(test)]
mod tests {
    use common::fake::TestFolder;

    use super::*;

    #[test]
    fn only_pages_and_pictures_are_opened() {
        assert!(can_be_opened("https://example.com/a?b=c"));
        assert!(!can_be_opened("mailto:someone@example.com"));
        assert!(!can_be_opened("file:///etc/passwd"));
        assert!(!can_be_opened("src/main.rs"));
        let folder = TestFolder::new("links");
        let is_opened = |name: &str| {
            folder.write(name, "");
            can_be_opened(&folder.path().join(name).display().to_string())
        };
        assert!(is_opened("page.HTML") && is_opened("shot.png"));
        assert!(!is_opened("run.bat") && !is_opened("run.sh") && !is_opened("notes"));
    }
}
