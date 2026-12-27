mod code;
mod pdf;
mod picture;
pub(super) mod plan;
mod written;
mod zoom;

use eframe::egui::Ui;

use common::{FileContent, FileView, NoFile};

use crate::state::Action;
use crate::state::store::OpenSession;
use crate::ui::icons::Icon;
use crate::ui::text::{markdown, syntax};
use crate::ui::theme::color;
use crate::ui::widgets::Button;
use crate::views::ViewContext;
use crate::views::shared::content::files::icon_of;
pub use crate::views::side_panels::preview::document::code::line_note_input;

use crate::views::side_panels::preview::document::code::{Shown, code};
use crate::views::side_panels::preview::document::pdf::pdf;
use crate::views::side_panels::preview::document::picture::picture;
use crate::views::side_panels::preview::document::written::written;
use crate::views::side_panels::preview::top::header::{Buttons, header, right_text};
use crate::views::side_panels::preview::{loading, note};

pub(super) fn document(ui: &mut Ui, cx: &mut ViewContext<'_>, open: &OpenSession, path: &str) {
    let known = cx.store.file(open.summary.id, path);
    let raw = cx.state.preview.as_written.contains(path);
    let mut asked = None;
    header(ui, Some(icon_of(path)), path, |ui, rect| {
        let Some(Ok(file)) = known else {
            return rect.right() - 8.0;
        };
        let mut place = Buttons::of(rect);
        buttons(ui, &mut place, file, raw, &mut asked);
        match about(ui, file, raw) {
            Some(about) => {
                let right = place.right - 6.0;
                right_text(ui, right, place.middle, &about, color::muted())
            }
            None => place.right,
        }
    });
    if let Some(action) = asked {
        cx.act(action);
    }
    match known {
        None => loading(ui, cx),
        Some(Err(NoFile::Because(why))) => note(ui, why),
        Some(Err(NoFile::Outside)) => outside(ui, cx, path),
        Some(Ok(file)) => shown(ui, cx, open, file, raw),
    }
}

fn shown(ui: &mut Ui, cx: &mut ViewContext<'_>, open: &OpenSession, file: &FileView, raw: bool) {
    let place = Shown::of(open, &file.path, file.version);
    match &file.content {
        FileContent::Code { lang, lines } => {
            code(ui, cx, &place, lang, lines.iter().map(String::as_str));
        }
        FileContent::Markdown(text) if raw => code(ui, cx, &place, "md", text.lines()),
        FileContent::Markdown(text) => {
            let folder = file.path.rsplit_once(['/', '\\']).map_or("", |(to, _)| to);
            let pieces = markdown::read_in(ui.ctx(), text, folder);
            written(ui, cx, file, &pieces);
        }
        FileContent::Page(text) => code(ui, cx, &place, "html", text.lines()),
        FileContent::Word(pieces) => written(ui, cx, file, pieces),
        FileContent::Pdf => pdf(ui, cx, file),
        FileContent::Picture => picture(ui, file),
    }
}

fn about(ui: &Ui, file: &FileView, raw: bool) -> Option<String> {
    match &file.content {
        FileContent::Code { lang, .. } => {
            Some(syntax::language_name(lang).unwrap_or("Plain text").into())
        }
        FileContent::Markdown(_) if raw => Some("Markdown".into()),
        FileContent::Page(_) => Some("HTML".into()),
        FileContent::Pdf => pdf::pages_seen(ui.ctx(), file),
        FileContent::Markdown(_) | FileContent::Word(_) | FileContent::Picture => None,
    }
}

fn buttons(
    ui: &mut Ui,
    place: &mut Buttons,
    file: &FileView,
    raw: bool,
    asked: &mut Option<Action>,
) {
    let whole = || file.place.clone();
    match &file.content {
        FileContent::Code { .. } | FileContent::Markdown(_) => {
            if place.button(ui, Icon::Folder, "Show in its folder") {
                *asked = Some(Action::ShowInFolder(whole()));
            }
        }
        FileContent::Page(_) | FileContent::Word(_) | FileContent::Pdf | FileContent::Picture => {
            if place.button(ui, Icon::Outside, "Open in its own program") {
                *asked = Some(Action::OpenInProgram(whole()));
            }
        }
    }
    if matches!(file.content, FileContent::Page(_))
        && place.button(ui, Icon::Palette, "Show in Ferris Studio")
    {
        *asked = Some(Action::OpenBoard(Some(file.path.clone())));
    }
    if matches!(file.content, FileContent::Markdown(_)) {
        let (icon, label) = if raw {
            (Icon::Eye, "Show as a page")
        } else {
            (Icon::Code, "Show as it is written")
        };
        if place.button(ui, icon, label) {
            *asked = Some(Action::ToggleAsWritten(file.path.clone()));
        }
    }
}

fn outside(ui: &mut Ui, cx: &mut ViewContext<'_>, path: &str) {
    note(ui, "This file is outside the folder of this session.");
    ui.horizontal(|ui| {
        ui.add_space(8.0);
        if Button::quiet("Open it").show(ui).clicked() {
            cx.act(Action::OpenAnywhere(path.to_owned()));
        }
    });
}
