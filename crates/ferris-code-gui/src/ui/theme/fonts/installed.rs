use std::sync::{Arc, OnceLock};
use std::thread;

use eframe::egui::{Context, ViewportId};
use fontique::{
    Collection, CollectionOptions, FamilyInfo, FontInfo, FontStyle, FontWeight, FontWidth,
    SourceKind,
};

use crate::ui::theme::fonts::file::{FontFile, Kind, kind};

const STRONG: f32 = 600.0;
const LEAST_STRONG: f32 = 500.0;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Family {
    pub name: String,
    pub text: FontFile,
    pub strong: Option<FontFile>,
    pub kind: Kind,
}

#[derive(Clone, Default)]
pub struct Installed(Option<Arc<OnceLock<Vec<Family>>>>);

impl Installed {
    pub fn look(&mut self, ctx: &Context) {
        if self.0.is_some() {
            return;
        }
        let found = Arc::new(OnceLock::new());
        self.0 = Some(found.clone());
        let ctx = ctx.clone();
        thread::spawn(move || {
            let _ = found.set(families());
            ctx.request_repaint_of(ViewportId::ROOT);
        });
    }

    pub fn families(&self) -> Option<&[Family]> {
        self.0.as_ref()?.get().map(Vec::as_slice)
    }
}

pub(super) fn families() -> Vec<Family> {
    let mut all = Collection::new(CollectionOptions {
        shared: false,
        system_fonts: true,
    });
    let names: Vec<String> = all.family_names().map(str::to_owned).collect();
    let shown = names
        .into_iter()
        .filter(|name| !name.starts_with(['.', '@']));
    let mut families: Vec<Family> = shown
        .filter_map(|name| described(&all.family_by_name(&name)?))
        .collect();
    families.sort_by_cached_key(|family| family.name.to_lowercase());
    families.dedup_by(|a, b| a.name == b.name);
    families
}

fn described(family: &FamilyInfo) -> Option<Family> {
    let find = |weight: f32| {
        let weight = FontWeight::new(weight);
        family.match_font(FontWidth::NORMAL, FontStyle::Normal, weight, false)
    };
    let text = find(FontWeight::NORMAL.value())?;
    let strong =
        find(STRONG).filter(|font| font.has_weight_axis() || font.weight().value() >= LEAST_STRONG);
    Some(Family {
        name: family.name().to_owned(),
        text: file(text, FontWeight::NORMAL.value())?,
        strong: strong.and_then(|font| file(font, STRONG)),
        kind: kind(text.load(None)?.as_ref(), text.index())?,
    })
}

fn file(font: &FontInfo, weight: f32) -> Option<FontFile> {
    let SourceKind::Path(path) = font.source().kind() else {
        return None;
    };
    Some(FontFile {
        path: path.to_path_buf(),
        index: font.index(),
        weight: font.has_weight_axis().then_some(weight as u16),
    })
}
