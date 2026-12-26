use eframe::egui::{
    self, Align2, CursorIcon, Id, Rect, Role, Sense, Stroke, StrokeKind, Ui, Vec2, WidgetInfo,
    pos2, vec2,
};

use crate::state::{Action, SettingsPage};
use crate::ui::icons::{self, Icon};
use crate::ui::motion;
use crate::ui::theme::{self, color};
use crate::ui::widgets::{self, IconButton};
use crate::views::ViewContext;

const HEIGHT: f32 = 50.0;
const NEWS: f32 = 36.0;
const AFTER: f32 = 8.0;

fn openness(ctx: &egui::Context, cx: &ViewContext<'_>) -> f32 {
    let id = Id::unique("new-version");
    motion::openness(
        ctx,
        id,
        cx.unseen_release().is_some(),
        cx.state.reduce_motion,
    )
}

pub(super) fn height(ctx: &egui::Context, cx: &ViewContext<'_>) -> f32 {
    HEIGHT + (NEWS + AFTER) * openness(ctx, cx)
}

pub(super) fn show(ui: &mut Ui, cx: &mut ViewContext<'_>) {
    let rect = ui.available_rect_before_wrap();
    let line = Stroke::new(1.0, color::divider());
    ui.painter().hline(rect.x_range(), rect.top(), line);
    ui.add_space(8.0);
    let news = cx.unseen_release().map(|release| release.version.clone());
    if let Some(version) = news {
        let openness = openness(ui.ctx(), cx);
        ui.scope(|ui| {
            ui.multiply_opacity(openness);
            new_version(ui, cx, &version, NEWS * openness);
        });
        ui.add_space(AFTER * openness);
    }
    if widgets::nav_row(ui, Icon::Settings, color::secondary(), "Settings", None).clicked() {
        cx.act(Action::OpenSettings(None));
    }
}

fn new_version(ui: &mut Ui, cx: &mut ViewContext<'_>, version: &str, height: f32) {
    let size = vec2(ui.available_width(), height);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let text = format!("Version {version} is out");
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, &text));
    let tint = color::accent();
    let fill = tint.gamma_multiply(if resp.hovered() { 0.2 } else { 0.12 });
    let border = Stroke::new(1.0, tint.gamma_multiply(0.4));
    let p = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
    p.rect(rect, 9, fill, border, StrokeKind::Inside);
    let middle = rect.center().y;
    let arrow = Rect::from_center_size(pos2(rect.left() + 19.0, middle), Vec2::splat(15.0));
    icons::paint(&p, arrow, Icon::ArrowUp, color::accent_text());
    let left = rect.left() + 36.0;
    let font = theme::sans(13.0);
    let text = widgets::truncated(&p, &text, font, color::text(), rect.right() - 36.0 - left);
    p.galley(
        Align2::LEFT_CENTER
            .anchor_size(pos2(left, middle), text.size())
            .min,
        text,
        color::text(),
    );
    let close = Rect::from_center_size(pos2(rect.right() - 18.0, middle), Vec2::splat(24.0));
    let hide = IconButton::new(Icon::Close, "Hide").size(24.0, 11.0);
    if ui.put(close, hide).clicked() {
        cx.state.prefs.seen_release = version.to_owned();
    } else if resp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
        cx.act(Action::OpenSettings(Some(SettingsPage::About)));
    }
}
