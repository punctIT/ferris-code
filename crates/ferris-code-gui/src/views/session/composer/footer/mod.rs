mod mode_picker;
mod model_picker;
mod thinking;
mod workspace_menu;

use eframe::egui::{
    Align, CursorIcon, Id, Layout, Rect, RectAlign, Response, Role, Sense, Ui, UiBuilder, Vec2,
    WidgetInfo, vec2,
};

use common::SessionKind;

use crate::state::Action;
use crate::ui::icons::{self, Icon};
use crate::ui::theme::color;
use crate::ui::widgets;
use crate::views::ViewContext;
use crate::views::session::composer::Options;
use crate::views::session::composer::footer::mode_picker::mode_picker;
use crate::views::session::composer::footer::model_picker::model_picker;
use crate::views::session::composer::footer::thinking::Bulb;
use crate::views::session::composer::footer::workspace_menu::Chip;
use crate::views::session::composer::lists::attachments;

const HEIGHT: f32 = 34.0;
const GAP: f32 = 4.0;
const ADD: f32 = 34.0;
const ROOM_TO_ADD: f32 = 300.0;
const MODEL_LEAST: f32 = 110.0;
const MODEL_MOST: f32 = 200.0;
const FOLDER_LEAST: f32 = 110.0;
const BRANCH_LEAST: f32 = 190.0;
const BRANCH_SHARE: f32 = 0.4;

struct Wishes {
    model: f32,
    bulb: f32,
    bulb_grows: f32,
    mode_short: f32,
    mode_full: f32,
}

#[derive(Debug, PartialEq)]
struct Shares {
    model: f32,
    mode_text: bool,
    bulb_grows: bool,
    left: f32,
}

impl Shares {
    fn new(width: f32, wishes: &Wishes) -> Self {
        let beside = |part: f32| if part > 0.0 { part + GAP } else { 0.0 };
        let add = if width >= ROOM_TO_ADD { ADD + GAP } else { 0.0 };
        let free = width - add - HEIGHT - 2.0 * GAP - beside(wishes.bulb);
        let mode_text = free - beside(wishes.mode_full) >= MODEL_LEAST;
        let mode = beside(if mode_text {
            wishes.mode_full
        } else {
            wishes.mode_short
        });
        let model = wishes.model.min(MODEL_MOST).min((free - mode).max(0.0));
        let left = free - mode - model;
        let spare = (model - MODEL_LEAST).max(0.0);
        Self {
            model,
            mode_text,
            bulb_grows: left + spare >= wishes.bulb_grows,
            left,
        }
    }

    fn with_bulb(self, grown: f32) -> Self {
        let from_model = grown.min((self.model - MODEL_LEAST).max(0.0));
        Self {
            model: self.model - from_model,
            left: self.left - (grown - from_model),
            ..self
        }
    }
}

pub(super) fn footer(ui: &mut Ui, cx: &mut ViewContext<'_>, opts: &Options<'_>) {
    ui.spacing_mut().item_spacing.x = GAP;
    let size = vec2(ui.available_width(), HEIGHT);
    let (row, _) = ui.allocate_exact_size(size, Sense::hover());
    let bulb = Bulb::of(ui, cx);
    let modes = opts.kind == SessionKind::Code;
    let mode = |with_text| {
        if modes {
            mode_picker::width(ui, cx, with_text)
        } else {
            0.0
        }
    };
    let wishes = Wishes {
        model: model_picker::width(ui, cx),
        bulb: bulb.as_ref().map_or(0.0, |_| Bulb::WIDTH),
        bulb_grows: bulb.as_ref().map_or(0.0, |bulb| bulb.grows),
        mode_short: mode(false),
        mode_full: mode(true),
    };
    let shares = Shares::new(row.width(), &wishes);
    let grown = match &bulb {
        Some(bulb) if shares.bulb_grows => bulb.grown(ui, cx),
        _ => 0.0,
    };
    let settled = shares.left;
    let shares = shares.with_bulb(grown);
    let (start, end) = if opts.menu_down {
        (RectAlign::BOTTOM_START, RectAlign::BOTTOM_END)
    } else {
        (RectAlign::TOP_START, RectAlign::TOP_END)
    };

    side(ui, row, "left", |ui| {
        if row.width() >= ROOM_TO_ADD {
            attachments::add_button(ui, cx, start);
        }
        where_to_work(ui, cx, opts, start, [settled, shares.left]);
    });
    side(ui, row, "right", |ui| {
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            send_button(ui, cx, opts.busy);
            ui.add_space(GAP);
            model_picker(ui, cx, end, shares.model);
            if let Some(bulb) = bulb {
                bulb.show(ui, cx, end, grown);
            }
            if modes {
                mode_picker(ui, cx, end, shares.mode_text);
            }
        });
    });
}

fn side(ui: &mut Ui, row: Rect, name: &str, add: impl FnOnce(&mut Ui)) {
    let builder = UiBuilder::new()
        .scope_id(Id::unique(("composer-footer", name)))
        .max_rect(row)
        .layout(Layout::left_to_right(Align::Center));
    ui.scope_builder(builder, add);
}

fn where_to_work(
    ui: &mut Ui,
    cx: &mut ViewContext<'_>,
    opts: &Options<'_>,
    place: RectAlign,
    [settled, room]: [f32; 2],
) {
    let Some(workspace) = opts.workspace.filter(|_| settled >= FOLDER_LEAST) else {
        return;
    };
    let branch = workspace.branch.as_ref();
    let branch = branch.filter(|_| settled >= BRANCH_LEAST);
    let for_branch = branch.map_or(0.0, |branch| {
        widgets::chip_width(ui, branch).min(room * BRANCH_SHARE) + GAP
    });
    let mut chip = Chip {
        workspace,
        fixed: opts.fixed_workspace,
        place,
        max_width: room - for_branch,
    };
    let from = ui.cursor().left();
    chip.folder(ui, cx);
    if let Some(branch) = branch {
        chip.max_width = room - (ui.cursor().left() - from);
        chip.branch(ui, cx, branch);
    }
}

fn send_button(ui: &mut Ui, cx: &mut ViewContext<'_>, busy: bool) {
    let online = cx.store.online();
    let ready = !cx.state.composer.is_empty() && online;
    let stops = busy && !ready;
    let mark = send_mark(ui, 34.0, stops, ready);
    let mark = if online || stops {
        mark
    } else {
        mark.on_hover_text("Service unavailable")
    };
    if mark.clicked() {
        cx.act(if stops {
            Action::Interrupt
        } else {
            Action::Send
        });
    }
}

pub fn send_mark(ui: &mut Ui, size: f32, stops: bool, ready: bool) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
    let label = if stops { "Stop (Esc)" } else { "Send (Enter)" };
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, stops || ready, label));
    let fill = if stops || ready {
        if resp.hovered() {
            color::accent_hover()
        } else {
            color::accent()
        }
    } else {
        color::accent().gamma_multiply(0.45)
    };
    ui.painter().rect_filled(rect, 9, fill);
    let icon = if stops { Icon::Stop } else { Icon::ArrowUp };
    icons::paint(
        ui.painter(),
        Rect::from_center_size(rect.center(), Vec2::splat(size / 2.0)),
        icon,
        color::on_accent(),
    );
    resp.on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text(label)
}

#[cfg(test)]
mod tests {
    use super::*;

    const LONG: Wishes = Wishes {
        model: 330.0,
        bulb: 30.0,
        bulb_grows: 70.0,
        mode_short: 49.0,
        mode_full: 184.0,
    };

    fn used(width: f32, wishes: &Wishes) -> f32 {
        let shares = Shares::new(width, wishes);
        let add = if width >= ROOM_TO_ADD { ADD + GAP } else { 0.0 };
        let mode = if shares.mode_text {
            wishes.mode_full
        } else {
            wishes.mode_short
        };
        let bulb = wishes.bulb + GAP;
        add + shares.left + mode + GAP + bulb + shares.model + 2.0 * GAP + HEIGHT
    }

    #[test]
    fn nothing_in_the_row_covers_something_else() {
        for width in (200..900).step_by(10) {
            let width = width as f32;
            let shares = Shares::new(width, &LONG);
            assert!(shares.left >= 0.0, "{width}: {shares:?}");
            assert!((used(width, &LONG) - width).abs() < 0.01, "{width}");
            if shares.bulb_grows {
                let before = shares.left + shares.model;
                let open = shares.with_bulb(LONG.bulb_grows);
                assert!(open.left >= 0.0 && open.model > 0.0, "{width}: {open:?}");
                let taken = before - open.left - open.model;
                assert!((taken - LONG.bulb_grows).abs() < 0.01, "{width}");
            }
        }
    }

    #[test]
    fn a_long_model_name_leaves_room_for_the_folder() {
        let shares = Shares::new(736.0, &LONG);
        assert_eq!(shares.model, MODEL_MOST);
        assert!(shares.mode_text && shares.bulb_grows);
        assert!(shares.left >= BRANCH_LEAST);
        let short = Wishes {
            model: 90.0,
            ..LONG
        };
        assert_eq!(Shares::new(736.0, &short).model, 90.0);
        assert!(!Shares::new(320.0, &LONG).mode_text);
    }

    #[test]
    fn a_growing_bulb_takes_room_from_a_long_name_first() {
        let shares = Shares::new(736.0, &LONG);
        let left = shares.left;
        let open = shares.with_bulb(70.0);
        assert_eq!((open.model, open.left), (MODEL_MOST - 70.0, left));
        let short = Wishes {
            model: 90.0,
            ..LONG
        };
        let open = Shares::new(736.0, &short).with_bulb(70.0);
        assert_eq!((open.model, open.left), (90.0, left + 110.0 - 70.0));
    }
}
