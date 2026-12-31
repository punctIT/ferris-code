use std::str::FromStr;

use syntect::highlighting::{
    Color, FontStyle, ScopeSelectors, StyleModifier, Theme, ThemeItem, ThemeSettings,
};

pub type Rgb = [u8; 3];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct CodeColors {
    pub text: Rgb,
    pub comment: Rgb,
    pub string: Rgb,
    pub number: Rgb,
    pub keyword: Rgb,
    pub operator: Rgb,
    pub name: Rgb,
    pub function: Rgb,
    pub added: Rgb,
    pub removed: Rgb,
    pub raw: Rgb,
}

pub(super) fn build_theme(colors: &CodeColors) -> Theme {
    let rgb = |[r, g, b]: Rgb| Color { r, g, b, a: 0xFF };
    let rule = |scopes: &str, c: Rgb, italic: bool| ThemeItem {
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
            foreground: Some(rgb(colors.text)),
            ..Default::default()
        },
        scopes: vec![
            rule(
                "comment, punctuation.definition.comment",
                colors.comment,
                true,
            ),
            rule(
                "string, punctuation.definition.string",
                colors.string,
                false,
            ),
            rule(
                "constant, support.constant, constant.character.escape, constant.other.placeholder, string.regexp",
                colors.number,
                false,
            ),
            rule(
                "keyword, storage, keyword.operator.word, keyword.operator.logical.python, variable.language",
                colors.keyword,
                false,
            ),
            rule(
                "keyword.operator, punctuation.separator, punctuation.accessor",
                colors.operator,
                false,
            ),
            rule(
                "entity.name.type, entity.name.class, entity.name.struct, entity.name.enum, entity.name.trait, entity.name.interface, entity.name.impl, entity.other.inherited-class, support.type, support.class, storage.type.primitive, storage.type.numeric, storage.type.builtin, storage.type.string",
                colors.name,
                false,
            ),
            rule(
                "storage.modifier.lifetime, entity.name.lifetime, punctuation.definition.lifetime",
                colors.name,
                true,
            ),
            rule(
                "entity.name.function, support.function, variable.function, support.macro, entity.name.macro, meta.function-call.identifier",
                colors.function,
                false,
            ),
            rule(
                "entity.name.tag, punctuation.definition.tag, entity.name.section, entity.name.table, markup.heading",
                colors.keyword,
                false,
            ),
            rule(
                "entity.other.attribute-name, meta.mapping.key string, support.type.property-name",
                colors.name,
                false,
            ),
            rule(
                "meta.annotation, meta.attribute, punctuation.definition.annotation",
                colors.operator,
                false,
            ),
            rule("markup.inserted", colors.added, false),
            rule("markup.deleted, invalid", colors.removed, false),
            rule("markup.italic", colors.text, true),
            rule("markup.raw, markup.underline.link", colors.raw, false),
        ],
    }
}
