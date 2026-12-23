use std::str::FromStr;

use eframe::egui::Color32;
use syntect::highlighting::{
    Color, FontStyle, ScopeSelectors, StyleModifier, Theme, ThemeItem, ThemeSettings,
};

use crate::ui::theme::Palette;

pub(super) fn build_theme(palette: &Palette) -> Theme {
    let rgb = |c: Color32| Color {
        r: c.r(),
        g: c.g(),
        b: c.b(),
        a: 0xFF,
    };
    let rule = |scopes: &str, c: Color32, italic: bool| ThemeItem {
        scope: ScopeSelectors::from_str(scopes).unwrap_or_default(),
        style: StyleModifier {
            foreground: Some(rgb(c)),
            background: None,
            font_style: italic.then_some(FontStyle::ITALIC),
        },
    };
    Theme {
        name: Some("ferris-code".into()),
        author: None,
        settings: ThemeSettings {
            foreground: Some(rgb(palette.code_text)),
            ..Default::default()
        },
        scopes: vec![
            rule(
                "comment, punctuation.definition.comment",
                palette.muted,
                true,
            ),
            rule(
                "string, punctuation.definition.string",
                palette.diff_add_text,
                false,
            ),
            rule(
                "constant, support.constant, constant.character.escape, constant.other.placeholder, string.regexp",
                palette.number,
                false,
            ),
            rule(
                "keyword, storage, keyword.operator.word, keyword.operator.logical.python, variable.language",
                palette.accent_text,
                false,
            ),
            rule(
                "keyword.operator, punctuation.separator, punctuation.accessor",
                palette.secondary,
                false,
            ),
            rule(
                "entity.name.type, entity.name.class, entity.name.struct, entity.name.enum, entity.name.trait, entity.name.interface, entity.name.impl, entity.other.inherited-class, support.type, support.class, storage.type.primitive, storage.type.numeric, storage.type.builtin, storage.type.string",
                palette.blue,
                false,
            ),
            rule(
                "storage.modifier.lifetime, entity.name.lifetime, punctuation.definition.lifetime",
                palette.blue,
                true,
            ),
            rule(
                "entity.name.function, support.function, variable.function, support.macro, entity.name.macro, meta.function-call.identifier",
                palette.function,
                false,
            ),
            rule(
                "entity.name.tag, punctuation.definition.tag, entity.name.section, entity.name.table, markup.heading",
                palette.accent_text,
                false,
            ),
            rule(
                "entity.other.attribute-name, meta.mapping.key string, support.type.property-name",
                palette.blue,
                false,
            ),
            rule(
                "meta.annotation, meta.attribute, punctuation.definition.annotation",
                palette.secondary,
                false,
            ),
            rule("markup.inserted", palette.green, false),
            rule("markup.deleted, invalid", palette.red, false),
            rule("markup.italic", palette.code_text, true),
            rule(
                "markup.raw, markup.underline.link",
                palette.inline_code,
                false,
            ),
        ],
    }
}
