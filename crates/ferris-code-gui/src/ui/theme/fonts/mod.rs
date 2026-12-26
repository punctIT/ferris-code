#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "windows")]
mod windows;

use std::path::{Path, PathBuf};
use std::sync::Arc;

use eframe::egui::{self, FontData, FontDefinitions, FontFamily};

#[cfg(target_os = "linux")]
use linux as system;
#[cfg(target_os = "macos")]
use macos as system;
#[cfg(target_os = "windows")]
use windows as system;

pub const MEDIUM: &str = "medium";

const PROJECT: Option<&str> = match option_env!("FERRIS_CODE_FOR_OTHERS") {
    Some(_) => None,
    None => Some(env!("CARGO_MANIFEST_DIR")),
};

struct Candidates {
    key: &'static str,
    assets: &'static [&'static str],
    system: &'static [&'static str],
}

const SANS: Candidates = Candidates {
    key: "ui-sans",
    assets: &["IBMPlexSans-Regular.ttf", "IBMPlexSans-Regular.otf"],
    system: system::SANS,
};

const SANS_MEDIUM: Candidates = Candidates {
    key: "ui-sans-medium",
    assets: &["IBMPlexSans-Medium.ttf", "IBMPlexSans-Medium.otf"],
    system: system::SANS_MEDIUM,
};

const MONO: Candidates = Candidates {
    key: "ui-mono",
    assets: &["IBMPlexMono-Regular.ttf", "IBMPlexMono-Regular.otf"],
    system: system::MONO,
};

fn asset_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(exe_dir) = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(PathBuf::from))
    {
        dirs.push(exe_dir.join("assets"));
    }
    dirs.extend(PROJECT.map(|project| Path::new(project).join("../../assets")));
    dirs
}

fn load(c: &Candidates) -> Option<(Vec<u8>, PathBuf)> {
    let from_assets = asset_dirs()
        .into_iter()
        .flat_map(|dir| c.assets.iter().map(move |f| dir.join("fonts").join(f)));
    let from_system = c.system.iter().filter_map(|name| system::find(name));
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
