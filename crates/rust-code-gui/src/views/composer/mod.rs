mod attachments;
mod commands;
mod mode_picker;
mod model_picker;
mod thinking;
mod workspace_menu;

use eframe::egui::{
    Align, Align2, CursorIcon, Frame, Id, Key, Layout, Margin, Modifiers, Rect, RectAlign,
    RichText, Role, Sense, Shadow, Stroke, TextEdit, Ui, Vec2, WidgetInfo,
    text::{CCursor, CCursorRange},
};

use common::{SessionKind, Workspace};

use crate::state::Action;
use crate::state::commands::missing_arguments;
use crate::ui::icons::{self, Icon};
use crate::ui::theme::{self, color};
use crate::views::ViewContext;
use crate::views::composer::mode_picker::mode_picker;
use crate::views::composer::model_picker::model_picker;
use crate::views::composer::thinking::thinking;
use crate::views::composer::workspace_menu::Chip;

const FOLDER_SHARE: f32 = 0.6;

pub struct Options<'a> {
    pub kind: SessionKind,
    pub rows: usize,
    pub menu_down: bool,
    pub busy: bool,
    pub workspace: Option<&'a Workspace>,
    pub fixed_workspace: bool,
}

pub fn show(ui: &mut Ui, cx: &mut ViewContext<'_>, opts: Options<'_>) -> Rect {
    let id = ui.make_persistent_id("composer-input");
    let focused = ui.memory(|m| m.has_focus(id));
    let entries = commands::entries(cx, focused);
    commands::keys(ui, cx, &entries);
    let placeholder = match opts.kind {
        SessionKind::Code => "Ask rust-code to build, fix or explain something…",
        SessionKind::Chat => "Reply to rust-code…",
    };
    let rect = Frame::new()
        .fill(color::surface())
        .stroke(Stroke::new(1.0, color::input_border()))
        .corner_radius(14)
        .inner_margin(Margin {
            left: 14,
            right: 10,
            top: 14,
            bottom: 10,
        })
        .shadow(Shadow {
            offset: [0, 8],
            blur: 24,
            spread: 0,
            color: theme::shadow(90),
        })
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 8.0;
            attachments::list(ui, cx);
            input(ui, cx, id, placeholder, &opts);
            footer(ui, cx, &opts);
        })
        .response
        .rect;
    commands::list(ui, cx, &entries, rect, opts.menu_down);
    rect
}

fn input(ui: &mut Ui, cx: &mut ViewContext<'_>, id: Id, placeholder: &str, opts: &Options<'_>) {
    let focused = ui.memory(|m| m.has_focus(id));
    let send = if cx.state.prefs.send_with_enter {
        Modifiers::NONE
    } else {
        Modifiers::COMMAND
    };
    if focused && ui.input_mut(|i| i.consume_key(send, Key::Enter)) && !opts.busy {
        cx.act(Action::Send);
    }
    let mut output = TextEdit::multiline(&mut cx.state.composer.text)
        .id(id)
        .frame(Frame::NONE)
        .margin(Margin::symmetric(4, 2))
        .hint_text(RichText::new(placeholder).color(color::muted()))
        .font(theme::sans(15.0))
        .text_color(color::text())
        .desired_rows(opts.rows)
        .desired_width(f32::INFINITY)
        .lock_focus(true)
        .show(ui);
    let end = CCursor::new(cx.state.composer.text.chars().count());
    if std::mem::take(&mut cx.state.composer.commands.completed) {
        let range = Some(CCursorRange::one(end));
        output.state.cursor.set_char_range(range);
        output.state.clone().store(ui.ctx(), id);
    }
    let skills = cx.store.skills(cx.state.folder(cx.store));
    if let Some(hint) = missing_arguments(&cx.state.composer.text, skills) {
        let place = output.galley.pos_from_cursor(end);
        let at = output.galley_pos + place.left_top().to_vec2();
        let font = theme::sans(15.0);
        ui.painter()
            .text(at, Align2::LEFT_TOP, hint, font, color::muted());
    }
    let resp = output.response.response;
    resp.widget_info(|| WidgetInfo::labeled(Role::TextInput, true, "Message rust-code"));
    if !ui.memory(|m| m.focused().is_some()) && !resp.lost_focus() {
        resp.request_focus();
    }
}

fn footer(ui: &mut Ui, cx: &mut ViewContext<'_>, opts: &Options<'_>) {
    let width = ui.available_width();
    let (left, right) = if opts.menu_down {
        (RectAlign::BOTTOM_START, RectAlign::BOTTOM_END)
    } else {
        (RectAlign::TOP_START, RectAlign::TOP_END)
    };
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        if width >= 300.0 {
            attachments::add_button(ui, cx, left);
        }
        if let Some(workspace) = opts.workspace.filter(|_| width >= 520.0) {
            let branch = workspace.branch.as_ref().filter(|_| width >= 620.0);
            let room = width - 410.0;
            let mut chip = Chip {
                workspace,
                fixed: opts.fixed_workspace,
                place: left,
                max_width: if branch.is_some() {
                    room * FOLDER_SHARE
                } else {
                    room
                },
            };
            chip.folder(ui, cx);
            if let Some(branch) = branch {
                chip.max_width = room - chip.max_width;
                chip.branch(ui, cx, branch);
            }
        }

        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            send_button(ui, cx, opts.busy);
            ui.add_space(4.0);
            model_picker(ui, cx, right);
            thinking(ui, cx);
            if opts.kind == SessionKind::Code {
                mode_picker(ui, cx, right, width >= 420.0);
            }
        });
    });
}

fn send_button(ui: &mut Ui, cx: &mut ViewContext<'_>, busy: bool) {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(34.0), Sense::click());
    let online = cx.store.online();
    let empty = cx.state.composer.is_empty() || !online;
    let label = if busy {
        "Stop (Esc)"
    } else if online {
        "Send (Enter)"
    } else {
        "Service unavailable"
    };
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, busy || !empty, label));
    let fill = if busy || !empty {
        if resp.hovered() {
            color::accent_hover()
        } else {
            color::accent()
        }
    } else {
        color::accent().gamma_multiply(0.45)
    };
    ui.painter().rect_filled(rect, 9, fill);
    let icon = if busy { Icon::Stop } else { Icon::ArrowUp };
    icons::paint(
        ui.painter(),
        Rect::from_center_size(rect.center(), Vec2::splat(17.0)),
        icon,
        color::on_accent(),
    );
    let resp = resp
        .on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text(label);
    if resp.clicked() {
        cx.act(if busy {
            Action::Interrupt
        } else {
            Action::Send
        });
    }
}
