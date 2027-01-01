use eframe::egui::{Color32, Context, ViewportId};

use common::client::code::{self, CodeColors, Lines};

use crate::ui::theme::{self, Palette};

pub fn install(ctx: &Context) {
    let ctx = ctx.clone();
    code::install(move || ctx.request_repaint_of(ViewportId::ROOT));
}

pub fn lines<'a, I>(lang: &str, lines: I) -> Lines
where
    I: IntoIterator<Item = &'a str> + Clone,
{
    code::lines(lang, lines, &code_colors(&theme::chosen()))
}

fn code_colors(palette: &Palette) -> CodeColors {
    let rgb = |c: Color32| [c.r(), c.g(), c.b()];
    CodeColors {
        text: rgb(palette.code_text),
        comment: rgb(palette.muted),
        string: rgb(palette.diff_add_text),
        number: rgb(palette.number),
        keyword: rgb(palette.accent_text),
        operator: rgb(palette.secondary),
        name: rgb(palette.blue),
        function: rgb(palette.function),
        added: rgb(palette.green),
        removed: rgb(palette.red),
        raw: rgb(palette.inline_code),
    }
}
