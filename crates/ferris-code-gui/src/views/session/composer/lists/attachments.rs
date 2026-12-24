use eframe::egui::{
    CursorIcon, Popup, Pos2, Rect, RectAlign, RichText, Role, Sense, Stroke, StrokeKind, Ui, Vec2,
    WidgetInfo,
};

use common::{Sight, is_picture};

use crate::state::{Action, Pick};
use crate::ui::icons::{self, Icon};
use crate::ui::images::pictures::{self, Detail};
use crate::ui::theme::{self, color};
use crate::ui::widgets::{self, IconButton, MenuRow};
use crate::views::ViewContext;

const MOST_WIDTH: f32 = 220.0;
const PICTURE: f32 = 60.0;

pub(in crate::views::session::composer) fn add_button(
    ui: &mut Ui,
    cx: &mut ViewContext<'_>,
    place: RectAlign,
) {
    let id = ui.make_persistent_id("attach-menu");
    let open = Popup::is_id_open(ui.ctx(), id);
    let button = ui.add(
        IconButton::new(Icon::Plus, "Add files")
            .size(34.0, 18.0)
            .active(open),
    );
    widgets::dropdown(&button, id, place, 260.0, |ui| {
        widgets::menu_label(ui, "add to the message");
        for (icon, title, pick) in [
            (Icon::File, "Files…", Pick::Files),
            (Icon::Image, "Images…", Pick::Images),
            (Icon::Folder, "A folder…", Pick::Folder),
        ] {
            let row = MenuRow::new(title).icon(icon, color::secondary());
            if row.show(ui).clicked() {
                cx.act(Action::Browse(pick));
                ui.close();
            }
        }
    });
}

pub(in crate::views::session::composer) fn list(ui: &mut Ui, cx: &mut ViewContext<'_>) {
    if cx.state.composer.attachments.is_empty() {
        return;
    }
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::splat(6.0);
        for (i, path) in cx.state.composer.attachments.iter().enumerate() {
            let removed = if is_picture(path.as_ref()) {
                picture(ui, path)
            } else {
                attachment(ui, path)
            };
            if removed {
                cx.actions.push(Action::Detach(i));
            }
        }
    });
}

pub(in crate::views::session::composer) fn warning(ui: &mut Ui, cx: &ViewContext<'_>) {
    if !cx.state.composer.shows_pictures() {
        return;
    }
    let model = cx.store.model(&cx.choice().model);
    let Some(model) = model.filter(|model| model.sight == Sight::No) else {
        return;
    };
    let text = format!("{} can't see pictures. Choose another model.", model.short);
    let text = RichText::new(text).font(theme::sans(13.0));
    ui.label(text.color(color::yellow()));
}

fn picture(ui: &mut Ui, path: &str) -> bool {
    let name = path.rsplit(['/', '\\']).next().unwrap_or(path);
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(PICTURE), Sense::hover());
    let line = Stroke::new(1.0, color::input_border());
    pictures::paint(ui.painter(), rect, Some(path.as_ref()), Detail::Small, 9);
    (ui.painter()).rect_stroke(rect, 9, line, StrokeKind::Inside);

    let corner = rect.right_top() + Vec2::new(-11.0, 11.0);
    let cross = Rect::from_center_size(corner, Vec2::splat(18.0));
    let remove = ui.interact(cross, ui.scope_id().with(("detach", path)), Sense::click());
    remove.widget_info(|| WidgetInfo::labeled(Role::Button, true, format!("Remove {name}")));
    if resp.contains_pointer() || remove.hovered() || remove.has_focus() {
        let p = ui.painter();
        p.circle_filled(corner, 9.0, color::surface());
        p.circle_stroke(corner, 9.0, line);
        let tint = if remove.hovered() {
            color::text()
        } else {
            color::secondary()
        };
        let mark = Rect::from_center_size(corner, Vec2::splat(10.0));
        icons::paint(p, mark, Icon::Close, tint);
    }
    remove.on_hover_cursor(CursorIcon::PointingHand).clicked()
}

fn attachment(ui: &mut Ui, path: &str) -> bool {
    let name = path.rsplit(['/', '\\']).next().unwrap_or(path);
    let icon = if name.contains('.') {
        Icon::File
    } else {
        Icon::Folder
    };
    let galley = widgets::truncated(
        ui.painter(),
        name,
        theme::sans(13.0),
        color::text(),
        MOST_WIDTH,
    );
    let size = Vec2::new(9.0 + 14.0 + 7.0 + galley.size().x + 4.0 + 24.0, 30.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::hover());
    resp.on_hover_text(path);
    let p = ui.painter();
    p.rect(
        rect,
        8,
        color::selected(),
        Stroke::new(1.0, color::input_border()),
        StrokeKind::Inside,
    );
    let y = rect.center().y;
    let at = Pos2::new(rect.left() + 9.0 + 7.0, y);
    icons::paint(
        p,
        Rect::from_center_size(at, Vec2::splat(14.0)),
        icon,
        color::secondary(),
    );
    let text = Pos2::new(at.x + 7.0 + 7.0, y - galley.size().y / 2.0);
    p.galley(text, galley, color::text());

    let cross = Rect::from_center_size(Pos2::new(rect.right() - 14.0, y), Vec2::splat(22.0));
    let remove = ui.interact(cross, ui.scope_id().with(("detach", path)), Sense::click());
    remove.widget_info(|| WidgetInfo::labeled(Role::Button, true, format!("Remove {name}")));
    let tint = if remove.hovered() {
        color::text()
    } else {
        color::muted()
    };
    icons::paint(
        ui.painter(),
        Rect::from_center_size(cross.center(), Vec2::splat(12.0)),
        Icon::Close,
        tint,
    );
    remove.on_hover_cursor(CursorIcon::PointingHand).clicked()
}
