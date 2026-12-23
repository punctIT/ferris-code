use std::path::PathBuf;
use std::sync::Arc;

use eframe::egui::{self, FontData, FontDefinitions, FontFamily};

pub const MEDIUM: &str = "medium";

struct Candidates {
    key: &'static str,
    assets: &'static [&'static str],
    system: &'static [&'static str],
}

const SANS: Candidates = Candidates {
    key: "ui-sans",
    assets: &["IBMPlexSans-Regular.ttf", "IBMPlexSans-Regular.otf"],
    system: &[
        "C:/Windows/Fonts/segoeui.ttf",
        "/System/Library/Fonts/SFNS.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
    ],
};

const SANS_MEDIUM: Candidates = Candidates {
    key: "ui-sans-medium",
    assets: &["IBMPlexSans-Medium.ttf", "IBMPlexSans-Medium.otf"],
    system: &[
        "C:/Windows/Fonts/seguisb.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
    ],
};

const MONO: Candidates = Candidates {
    key: "ui-mono",
    assets: &["IBMPlexMono-Regular.ttf", "IBMPlexMono-Regular.otf"],
    system: &[
        "C:/Windows/Fonts/CascadiaMono.ttf",
        "C:/Windows/Fonts/consola.ttf",
        "/System/Library/Fonts/SFNSMono.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
    ],
};

fn asset_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(exe_dir) = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(PathBuf::from))
    {
        dirs.push(exe_dir.join("assets"));
    }
    dirs.push(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets"));
    dirs
}

fn load(c: &Candidates) -> Option<(Vec<u8>, PathBuf)> {
    let from_assets = asset_dirs()
        .into_iter()
        .flat_map(|dir| c.assets.iter().map(move |f| dir.join("fonts").join(f)));
    let from_system = c.system.iter().map(PathBuf::from);
    from_assets
        .chain(from_system)
        .find_map(|path| std::fs::read(&path).ok().map(|bytes| (bytes, path)))
}

pub fn install(ctx: &egui::Context) {
    let mut defs = FontDefinitions::default();
    add(&mut defs, &SANS, &[FontFamily::Proportional]);
    add(&mut defs, &MONO, &[FontFamily::Monospace]);

    let mut medium_list = defs
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    if add(&mut defs, &SANS_MEDIUM, &[]) {
        medium_list.insert(0, SANS_MEDIUM.key.to_owned());
    }
    defs.families
        .insert(FontFamily::Name(MEDIUM.into()), medium_list);

    ctx.set_fonts(defs);
}

fn add(defs: &mut FontDefinitions, c: &Candidates, families: &[FontFamily]) -> bool {
    let Some((bytes, path)) = load(c) else {
        eprintln!(
            "ferris-code: font `{}` not found, using egui's default",
            c.key
        );
        return false;
    };
    eprintln!("ferris-code: font `{}` <- {}", c.key, path.display());
    defs.font_data
        .insert(c.key.to_owned(), Arc::new(FontData::from_owned(bytes)));
    for fam in families {
        defs.families
            .entry(fam.clone())
            .or_default()
            .insert(0, c.key.to_owned());
    }
    true
}
