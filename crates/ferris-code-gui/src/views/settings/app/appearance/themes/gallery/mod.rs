mod place;

use eframe::egui::scroll_area::{DragScroll, ScrollSource};
use eframe::egui::style::ScrollAnimation;
use eframe::egui::{Align, Id, Layout, Margin, Rect, ScrollArea, Ui, UiBuilder, pos2, vec2};

use crate::ui::icons::Icon;
use crate::ui::motion;
use crate::ui::theme::{self, color};
use crate::ui::widgets::{self, IconButton};
use crate::views::settings::app::appearance::themes::gallery::place::{GAP, Place, SHOWN};
use crate::views::settings::controls::section;

const HEAD: f32 = 30.0;
const ARROW: f32 = 28.0;
const EDGE: f32 = 3.0;
const BAR: f32 = 8.0;
const TURN_SECS: f32 = 0.35;

pub(super) struct Gallery {
    pub(super) title: &'static str,
    pub(super) count: usize,
    pub(super) worn: Option<usize>,
    pub(super) is_still: bool,
}

#[derive(Debug, Clone, Copy, Default)]
struct Kept {
    all: bool,
    pass: u64,
    last: Last,
}

#[derive(Debug, Clone, Copy, Default)]
enum Last {
    #[default]
    Nothing,
    All,
    Row {
        offset: f32,
        worn: Option<usize>,
    },
}

impl Last {
    fn offset(self) -> f32 {
        match self {
            Self::Row { offset, .. } => offset,
            Self::Nothing | Self::All => 0.0,
        }
    }
}

impl Gallery {
    pub(super) fn show(&self, ui: &mut Ui, mut card: impl FnMut(&mut Ui, usize, f32)) {
        let id = Id::unique("themes-gallery");
        let place = Place::new(self.count, ui.available_width());
        let pass = ui.ctx().cumulative_pass_nr();
        let mut kept: Kept = ui.data(|data| data.get_temp(id)).unwrap_or_default();
        let is_opened = kept.pass + 1 < pass;
        if is_opened {
            kept = Kept::default();
        }
        kept.pass = pass;
        let turned = self.head(ui, &place, &mut kept);
        ui.add_space(8.0);
        let all = kept.all && !place.fits();
        let openness = motion::unfolded(ui.ctx(), id.with("all"), all, self.is_still || is_opened);
        ui.scope(|ui| {
            ui.spacing_mut().item_spacing = vec2(GAP, 4.0);
            if openness > 0.0 {
                kept.last = Last::All;
                line(ui, 0..SHOWN, place.card, &mut card);
                widgets::fold(ui, id.with("rest"), openness, |ui| {
                    for first in (SHOWN..self.count).step_by(SHOWN) {
                        let last = (first + SHOWN).min(self.count);
                        line(ui, first..last, place.card, &mut card);
                    }
                });
            } else {
                self.row(ui, &place, &mut kept, turned, &mut card);
            }
        });
        ui.data_mut(|data| data.insert_temp(id, kept));
    }

    fn head(&self, ui: &mut Ui, place: &Place, kept: &mut Kept) -> Option<f32> {
        let width = ui.available_width();
        let title = section(ui, self.title);
        if place.fits() {
            return None;
        }
        let middle = pos2(title.left() + 0.75 * width, title.center().y);
        let row = Rect::from_center_size(middle, vec2(width / 2.0, HEAD));
        let layout = Layout::right_to_left(Align::Center);
        let inside = UiBuilder::new().max_rect(row).layout(layout);
        let mut turned = None;
        ui.scope_builder(inside, |ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            let text = match kept.all {
                true => "Show less".to_owned(),
                false => format!("Show all {}", self.count),
            };
            let font = theme::sans(13.0);
            if widgets::text_button(ui, &text, font, color::secondary(), &text).clicked() {
                kept.all = !kept.all;
            }
            if kept.all {
                return;
            }
            let offset = kept.last.offset();
            let mut arrow = |icon, label, can_turn, to| {
                let button = IconButton::new(icon, label).size(ARROW, 15.0);
                if ui.add_enabled(can_turn, button).clicked() {
                    turned = Some(to);
                }
            };
            let has_more = offset < place.end() - 1.0;
            arrow(Icon::Forward, "Next themes", has_more, place.after(offset));
            let has_less = offset > 1.0;
            arrow(Icon::Back, "Themes before", has_less, place.before(offset));
        });
        turned
    }

    fn row(
        &self,
        ui: &mut Ui,
        place: &Place,
        kept: &mut Kept,
        turned: Option<f32>,
        card: &mut impl FnMut(&mut Ui, usize, f32),
    ) {
        let to_worn = |offset| self.worn.map_or(offset, |worn| place.with(worn, offset));
        let (start, offset, to) = match kept.last {
            Last::Nothing => (Some(to_worn(0.0)), to_worn(0.0), to_worn(0.0)),
            Last::All => (Some(0.0), 0.0, to_worn(0.0)),
            Last::Row { offset, worn } if worn != self.worn => (None, offset, to_worn(offset)),
            Last::Row { offset, .. } => (None, offset, turned.unwrap_or(offset)),
        };
        let animation = match self.is_still {
            true => ScrollAnimation::none(),
            false => ScrollAnimation::duration(TURN_SECS),
        };

        let room = ui.available_rect_before_wrap().expand2(vec2(EDGE, 0.0));
        ui.style_mut().always_scroll_the_only_direction = true;
        let shown = ui.scope_builder(UiBuilder::new().max_rect(room), |ui| {
            let mut area = ScrollArea::horizontal()
                .id_salt("themes-row")
                .auto_shrink([false, true])
                .content_margin(Margin::symmetric(EDGE as i8, 0))
                .scroll_source(ScrollSource {
                    drag: DragScroll::Always,
                    ..ScrollSource::default()
                });
            if let Some(start) = start {
                area = area.horizontal_scroll_offset(start);
            }
            area.show(ui, |ui| {
                if (to - offset).abs() > 0.5 {
                    ui.scroll_with_delta_animation(vec2(offset - to, 0.0), animation);
                }
                line(ui, 0..place.count, place.card, card);
                ui.add_space(BAR);
            })
        });
        kept.last = Last::Row {
            offset: shown.inner.state.clamped_offset().x,
            worn: self.worn,
        };
    }
}

fn line(
    ui: &mut Ui,
    cards: std::ops::Range<usize>,
    width: f32,
    card: &mut impl FnMut(&mut Ui, usize, f32),
) {
    ui.horizontal(|ui| {
        for index in cards {
            card(ui, index, width);
        }
    });
}
