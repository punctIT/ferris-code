use eframe::egui::{Align2, Color32, ScrollArea, Sense, Ui, pos2, vec2};

use common::{DiffLineKind, FileView};

use crate::state::store::OpenSession;
use crate::ui::icons::Icon;
use crate::ui::text::syntax;
use crate::ui::theme::{self, color};
use crate::ui::widgets::{self};
use crate::views::ViewContext;
use crate::views::preview::{ROW, header, right_text};

pub(super) fn file(ui: &mut Ui, cx: &ViewContext<'_>, open: &OpenSession, path: &str) {
    let loaded = cx.store.file(open.summary.id, path);
    header(ui, Some(Icon::FileCode), path, |ui, rect| {
        let cy = rect.center().y;
        match loaded {
            Some(f) => {
                let count = |k| f.lines.iter().filter(|l| l.kind == k).count();
                let (a, r) = (count(DiffLineKind::Added), count(DiffLineKind::Removed));
                if a + r == 0 {
                    let name = syntax::language_name(&f.lang).unwrap_or("Plain text");
                    right_text(ui, rect.right() - 8.0, cy, name, color::muted())
                } else {
                    let x = right_text(ui, rect.right() - 8.0, cy, &format!("-{r}"), color::red());
                    right_text(ui, x - 6.0, cy, &format!("+{a}"), color::green())
                }
            }
            None => rect.right() - 8.0,
        }
    });
    let Some(f) = loaded else {
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 48.0), Sense::hover());
        widgets::spinner(
            ui.painter(),
            pos2(rect.left() + 16.0, rect.center().y),
            6.0,
            cx.time,
            cx.state.reduce_motion,
        );
        ui.painter().text(
            pos2(rect.left() + 32.0, rect.center().y),
            Align2::LEFT_CENTER,
            "Loading…",
            theme::sans(13.5),
            color::note(),
        );
        crate::ui::frame_pacing::next_frame(ui.ctx(), crate::ui::frame_pacing::LIVELY);
        return;
    };
    code_view(ui, f);
}

fn code_view(ui: &mut Ui, f: &FileView) {
    let char_w = ui
        .painter()
        .layout_no_wrap("0".into(), theme::mono(12.5), color::text())
        .size()
        .x;
    let digits = f
        .lines
        .iter()
        .map(|l| l.number)
        .max()
        .unwrap_or(1)
        .to_string()
        .len() as f32;
    let gutter = 12.0 + digits * char_w + 10.0;
    let sign_w = 16.0;
    let longest = f
        .lines
        .iter()
        .map(|l| l.text.chars().count())
        .max()
        .unwrap_or(0) as f32;
    let content_w = gutter + sign_w + longest * char_w + 24.0;
    let spans = syntax::lines(&f.lang, f.lines.iter().map(|l| l.text.as_str()));

    ScrollArea::both()
        .id_salt(("preview-file", &f.path))
        .auto_shrink([false, false])
        .show_rows(ui, ROW, f.lines.len(), |ui, range| {
            ui.spacing_mut().item_spacing.y = 0.0;
            let width = ui.available_width().max(content_w);
            for i in range {
                let line = &f.lines[i];
                let (rect, _) = ui.allocate_exact_size(vec2(width, ROW), Sense::hover());
                let p = ui.painter();
                let (bg, gutter_fg, sign) = match line.kind {
                    DiffLineKind::Added => (color::diff_add_bg(), color::diff_add_gutter(), "+"),
                    DiffLineKind::Removed => (color::diff_del_bg(), color::diff_del_gutter(), "-"),
                    DiffLineKind::Context | DiffLineKind::Gap => {
                        (Color32::TRANSPARENT, color::disabled(), "")
                    }
                };
                p.rect_filled(rect, 0, bg);
                let cy = rect.center().y;
                p.text(
                    pos2(rect.left() + gutter - 10.0, cy),
                    Align2::RIGHT_CENTER,
                    line.number.to_string(),
                    theme::mono(12.5),
                    gutter_fg,
                );
                p.text(
                    pos2(rect.left() + gutter + 2.0, cy),
                    Align2::LEFT_CENTER,
                    sign,
                    theme::mono(12.5),
                    gutter_fg,
                );
                let fade = if line.kind == DiffLineKind::Removed {
                    0.7
                } else {
                    1.0
                };
                let line_spans = spans.get(i).map_or(&[][..], |s| s);
                let g = p.layout_job(syntax::line_job(&line.text, line_spans, 12.5, fade));
                p.galley(
                    pos2(rect.left() + gutter + sign_w, cy - g.size().y / 2.0),
                    g,
                    color::code_text(),
                );
            }
        });
}
