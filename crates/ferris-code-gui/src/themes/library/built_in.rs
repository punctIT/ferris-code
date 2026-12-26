use std::sync::{Arc, LazyLock};

use crate::themes::Theme;
use crate::ui::theme::Palette;

pub const USUAL: &str = "ferris";

macro_rules! built_in {
    ($($id:literal)*) => {
        [$((
            $id,
            include_str!(concat!("../../../../../assets/themes/", $id, "/theme.toml")),
        ),)*]
    };
}

const WRITTEN: [(&str, &str); 6] =
    built_in!["ferris" "deep-sea" "forest" "berry" "graphite" "paper"];

static ALL: LazyLock<Vec<Arc<Theme>>> = LazyLock::new(|| {
    let read = |(id, text): &(&str, &str)| Theme::read(id, text, None).ok().map(Arc::new);
    WRITTEN.iter().filter_map(read).collect()
});

static PALETTES: LazyLock<[Palette; 2]> = LazyLock::new(|| {
    let ferris = usual_theme();
    [&ferris.dark, &ferris.light].map(|colors| colors.clone().unwrap_or_default().whole())
});

pub fn all() -> &'static [Arc<Theme>] {
    &ALL
}

pub fn usual_theme() -> Arc<Theme> {
    ALL[0].clone()
}

pub fn usual(light: bool) -> &'static Palette {
    &PALETTES[usize::from(light)]
}

#[cfg(test)]
pub(super) fn written() -> &'static [(&'static str, &'static str)] {
    &WRITTEN
}
