pub mod choice;
#[cfg(test)]
mod tests;

use std::sync::Arc;

use crate::mascot::OwnMascot;
use crate::themes::format::background::{Background, Scene};
use crate::themes::format::colors::{Colors, parse};
use crate::themes::format::mascot::chosen;
use crate::themes::format::text::{SIZES, Text};
use crate::themes::library::built_in;
use crate::themes::look::choice::{BackgroundChoice, LookChoice, MascotChoice};
use crate::themes::{Theme, usual};
use crate::ui::theme::Palette;

#[derive(Debug, Clone, PartialEq)]
pub struct Look {
    dark: Palette,
    light: Palette,
    only: Option<bool>,
    pub text: Text,
    pub background: Background,
    pub mascot: Option<Arc<OwnMascot>>,
}

impl Default for Look {
    fn default() -> Self {
        Self {
            dark: *usual(false),
            light: *usual(true),
            only: None,
            text: Text::default(),
            background: Background::of_scene(Scene::Beach),
            mascot: None,
        }
    }
}

impl Look {
    pub fn of(theme: &Theme, choice: &LookChoice) -> Self {
        let accent = choice.accent.as_deref().and_then(parse);
        let palette = |colors: &Option<Colors>, light| {
            let colors = match (colors, accent) {
                (Some(colors), Some(accent)) => colors.with_accent(accent),
                (Some(colors), None) => colors.clone(),
                (None, accent) => {
                    let usual = built_in::usual_theme();
                    let colors = if light { &usual.light } else { &usual.dark };
                    let colors = colors.clone().unwrap_or_default();
                    accent.map_or(colors.clone(), |accent| colors.with_accent(accent))
                }
            };
            colors.palette(light)
        };
        Self {
            dark: palette(&theme.dark, false),
            light: palette(&theme.light, true),
            only: theme.only(),
            text: text(theme, choice),
            background: background(theme, choice),
            mascot: mascot(theme, choice),
        }
    }

    pub fn is_light(&self, wanted: bool) -> bool {
        self.only.unwrap_or(wanted)
    }

    pub fn only(&self) -> Option<bool> {
        self.only
    }

    pub fn palette(&self, light: bool) -> &Palette {
        if light { &self.light } else { &self.dark }
    }

    pub fn mascot_name(&self) -> &str {
        self.mascot
            .as_ref()
            .map_or("Ferris", |mascot| mascot.name())
    }
}

fn text(theme: &Theme, choice: &LookChoice) -> Text {
    let mut text = theme.text.clone();
    if let Some(font) = &choice.text_font {
        text.fonts.text = Some(font.text.clone());
        text.fonts.strong.clone_from(&font.strong);
    }
    if let Some(font) = &choice.code_font {
        text.fonts.code = Some(font.text.clone());
    }
    let size = |own: Option<u32>, usual: u32| {
        let size = own.unwrap_or(usual);
        size.clamp(*SIZES.start(), *SIZES.end())
    };
    text.size = size(choice.text_size, text.size);
    text.code_size = size(choice.code_size, text.code_size);
    text
}

fn mascot(theme: &Theme, choice: &LookChoice) -> Option<Arc<OwnMascot>> {
    let own = match choice.mascot {
        MascotChoice::Ferris => return None,
        MascotChoice::Theme => None,
        MascotChoice::Own => choice.own_mascot.as_deref(),
    };
    let own = own.and_then(|own| chosen(own).ok()).map(Arc::new);
    own.or_else(|| theme.mascot.clone())
}

fn background(theme: &Theme, choice: &LookChoice) -> Background {
    match (choice.background, &choice.picture) {
        (BackgroundChoice::Beach, _) => Background::of_scene(Scene::Beach),
        (BackgroundChoice::Lights, _) => Background::of_scene(Scene::Lights),
        (BackgroundChoice::Plain, _) => Background::of_scene(Scene::None),
        (BackgroundChoice::Picture, Some(picture)) => Background::of_picture(picture.clone()),
        (BackgroundChoice::Theme | BackgroundChoice::Picture, _) => theme.background.clone(),
    }
}
