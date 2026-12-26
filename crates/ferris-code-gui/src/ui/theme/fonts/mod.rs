mod file;
pub mod installed;
mod system;
#[cfg(test)]
mod tests;

use std::path::{Path, PathBuf};
use std::sync::Arc;

use eframe::egui::{self, FontData, FontDefinitions, FontFamily};

pub use file::{FontFile, Kind, load};

pub const MEDIUM: &str = "medium";

const PROJECT: Option<&str> = match option_env!("FERRIS_CODE_FOR_OTHERS") {
    Some(_) => None,
    None => Some(env!("CARGO_MANIFEST_DIR")),
};

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Fonts {
    pub text: Option<FontFile>,
    pub strong: Option<FontFile>,
    pub code: Option<FontFile>,
}

struct Usual {
    key: &'static str,
    assets: &'static [&'static str],
    system: &'static [&'static str],
}

const SANS: Usual = Usual {
    key: "ui-sans",
    assets: &["IBMPlexSans-Regular.ttf", "IBMPlexSans-Regular.otf"],
    system: system::SANS,
};

const SANS_MEDIUM: Usual = Usual {
    key: "ui-sans-medium",
    assets: &["IBMPlexSans-Medium.ttf", "IBMPlexSans-Medium.otf"],
    system: system::SANS_MEDIUM,
};

const MONO: Usual = Usual {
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

impl Usual {
    fn load(&self) -> Option<FontData> {
        let from_assets = asset_dirs()
            .into_iter()
            .flat_map(|dir| self.assets.iter().map(move |f| dir.join("fonts").join(f)));
        let from_system = self.system.iter().filter_map(|name| system::find(name));
        let mut all = from_assets.chain(from_system);
        all.find_map(|path| load(&FontFile::at(path)))
    }
}

pub fn install(ctx: &egui::Context, fonts: &Fonts) {
    let mut defs = FontDefinitions::default();
    let medium = FontFamily::Name(MEDIUM.into());
    add(&mut defs, &SANS, None, &FontFamily::Proportional);
    add(&mut defs, &MONO, None, &FontFamily::Monospace);
    let usual = defs.families.get(&FontFamily::Proportional).cloned();
    defs.families
        .insert(medium.clone(), usual.unwrap_or_default());
    add(&mut defs, &SANS_MEDIUM, None, &medium);
    if let Some(text) = &fonts.text {
        add(&mut defs, &SANS, Some(text), &FontFamily::Proportional);
        let strong = fonts.strong.as_ref().unwrap_or(text);
        add(&mut defs, &SANS_MEDIUM, Some(strong), &medium);
    }
    if let Some(code) = &fonts.code {
        add(&mut defs, &MONO, Some(code), &FontFamily::Monospace);
    }
    ctx.set_fonts(defs);
}

fn add(defs: &mut FontDefinitions, usual: &Usual, own: Option<&FontFile>, family: &FontFamily) {
    let (data, key) = match own {
        Some(own) => (load(own), format!("own-{}", usual.key)),
        None => (usual.load(), usual.key.to_owned()),
    };
    let Some(data) = data else {
        eprintln!("ferris-code: font `{key}` not found, using the usual one");
        return;
    };
    defs.font_data.insert(key.clone(), Arc::new(data));
    let list = defs.families.entry(family.clone()).or_default();
    list.insert(0, key);
}
