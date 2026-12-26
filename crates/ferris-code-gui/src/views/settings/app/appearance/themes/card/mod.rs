mod preview;

use eframe::egui::{
    Align, CursorIcon, Layout, Painter, Rect, Role, Sense, Stroke, StrokeKind, Ui, UiBuilder, Vec2,
    WidgetInfo, pos2, vec2,
};

use crate::themes::library::Entry;
use crate::themes::{Look, LookChoice};
use crate::ui::icons::{self, Icon};
use crate::ui::theme::{self, color};
use crate::ui::widgets::{IconButton, truncated};

const PREVIEW: f32 = 98.0;
const LABEL: f32 = 32.0;
const ROUND: u8 = 9;
const BUTTON: f32 = 24.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Wish {
    Wear,
    Open,
    Remove,
}

pub(super) struct Card<'a> {
    pub(super) entry: &'a Entry<'a>,
    pub(super) is_own: bool,
    pub(super) is_worn: bool,
    pub(super) width: f32,
    pub(super) moves: bool,
}

impl Card<'_> {
    fn name(&self) -> &str {
        match self.entry {
            Entry::Theme(theme) => &theme.name,
            Entry::Broken { id, .. } => id,
        }
    }

    pub(super) fn show(&self, ui: &mut Ui) -> Option<Wish> {
        let size = vec2(self.width, PREVIEW + LABEL);
        let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
        resp.widget_info(|| {
            WidgetInfo::selected(Role::RadioButton, true, self.is_worn, self.name())
        });
        if !ui.is_rect_visible(rect) {
            return None;
        }
        let p = ui.painter();
        let hovered = ui.rect_contains_pointer(rect);
        let preview = rect.with_max_y(rect.top() + PREVIEW);
        match self.entry {
            Entry::Theme(theme) => {
                let look = Look::of(theme, &LookChoice::default());
                let light = look.is_light(theme::is_light());
                preview::paint(p, preview, &look, light, hovered && self.moves);
            }
            Entry::Broken { .. } => {
                p.rect_filled(preview, ROUND, color::sidebar());
                let mark = Rect::from_center_size(preview.center(), Vec2::splat(20.0));
                icons::paint(p, mark, Icon::Info, color::red());
            }
        }
        let border = match self.is_worn {
            true => Stroke::new(2.0, color::accent()),
            false if hovered => Stroke::new(1.0, color::muted()),
            false => Stroke::new(1.0, color::input_border()),
        };
        p.rect_stroke(preview, ROUND, border, StrokeKind::Outside);
        self.label(p, rect.with_min_y(preview.bottom()));

        let corner = if hovered && self.is_own {
            self.corner(ui, preview)
        } else {
            None
        };
        let is_broken = matches!(self.entry, Entry::Broken { .. });
        if is_broken {
            return corner;
        }
        let clicked = resp.on_hover_cursor(CursorIcon::PointingHand).clicked();
        corner.or(clicked.then_some(Wish::Wear))
    }

    fn label(&self, p: &Painter, row: Rect) {
        let mark = if self.is_worn { 20.0 } else { 0.0 };
        let ink = match self.is_worn {
            true => color::text(),
            false => color::secondary(),
        };
        let room = row.width() - 4.0 - mark;
        let name = truncated(p, self.name(), theme::sans(13.5), ink, room);
        let y = row.center().y + 2.0;
        let at = pos2(row.left() + 2.0, y - name.size().y / 2.0);
        let right = at.x + name.size().x;
        p.galley(at, name, ink);
        if self.is_worn {
            let mark = Rect::from_center_size(pos2(right + 13.0, y), Vec2::splat(14.0));
            icons::paint(p, mark, Icon::Check, color::accent_text());
        }
    }

    fn corner(&self, ui: &mut Ui, preview: Rect) -> Option<Wish> {
        let size = vec2(2.0 * BUTTON + 8.0, BUTTON + 6.0);
        let at = Rect::from_min_size(
            pos2(preview.right() - size.x - 6.0, preview.top() + 6.0),
            size,
        );
        ui.painter().rect_filled(at, 8, color::surface());
        let layout = Layout::left_to_right(Align::Center);
        let inside = UiBuilder::new().max_rect(at.shrink(3.0)).layout(layout);
        ui.scope_builder(inside, |ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            let button = |icon, label| IconButton::new(icon, label).size(BUTTON, 14.0);
            let open = ui.add(button(Icon::Folder, "Open its folder")).clicked();
            let remove = ui.add(button(Icon::Trash, "Remove this theme")).clicked();
            match (open, remove) {
                (true, _) => Some(Wish::Open),
                (_, true) => Some(Wish::Remove),
                _ => None,
            }
        })
        .inner
    }
}
