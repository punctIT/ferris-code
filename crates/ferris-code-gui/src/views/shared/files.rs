use std::path::Path;

use common::FileKind;

use crate::ui::icons::Icon;

pub(in crate::views) fn icon_of(path: &str) -> Icon {
    match FileKind::of(path) {
        FileKind::Text => Icon::FileCode,
        FileKind::Picture => Icon::Image,
        FileKind::Page => Icon::Globe,
        FileKind::Markdown | FileKind::Word | FileKind::Pdf => Icon::File,
    }
}

pub(in crate::views) fn tidy(folder: &str) -> String {
    let home = std::env::home_dir().unwrap_or_default();
    shorten(folder, &home)
}

fn shorten(folder: &str, home: &Path) -> String {
    match Path::new(folder).strip_prefix(home) {
        Ok(rest) if !home.as_os_str().is_empty() => {
            format!("~/{}", rest.to_string_lossy().replace('\\', "/"))
        }
        _ => folder.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folders_at_home_are_shown_short() {
        let home = Path::new("/home/me");
        assert_eq!(shorten("/home/me/work/app", home), "~/work/app");
        assert_eq!(shorten("/srv/app", home), "/srv/app");
        assert_eq!(shorten("/srv/app", Path::new("")), "/srv/app");
    }
}
