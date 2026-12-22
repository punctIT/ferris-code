mod attachments;
mod mode_picker;
mod model_picker;
mod workspace_menu;

use eframe::egui::{
    Align, CursorIcon, Frame, Key, Layout, Margin, Modifiers, Rect, RectAlign, RichText, Role,
    Sense, Shadow, Stroke, TextEdit, Ui, Vec2, WidgetInfo,
};

use common::{SessionKind, Workspace};

use crate::state::Action;
use crate::ui::icons::{self, Icon};
use crate::ui::theme::{self, color};
use crate::views::ViewContext;
use crate::views::composer::mode_picker::mode_picker;
use crate::views::composer::model_picker::model_picker;
use crate::views::composer::workspace_menu::Chip;

pub struct Options<'a> {
    pub kind: SessionKind,
    pub rows: usize,
    pub menu_down: bool,
    pub busy: bool,
    pub workspace: Option<&'a Workspace>,
    pub fixed_workspace: bool,
}

pub fn show(ui: &mut Ui, cx: &mut ViewContext<'_>, opts: Options<'_>) -> Rect {
    let placeholder = match opts.kind {
        SessionKind::Code => "Ask rust-code to build, fix or explain something…",
        SessionKind::Chat => "Reply to rust-code…",
    };
    Frame::new()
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
            input(ui, cx, placeholder, opts.rows, opts.busy);
            footer(ui, cx, &opts);
        })
        .response
        .rect
}

fn input(ui: &mut Ui, cx: &mut ViewContext<'_>, placeholder: &str, rows: usize, busy: bool) {
    let id = ui.make_persistent_id("composer-input");
    let focused = ui.memory(|m| m.has_focus(id));
    let send = if cx.state.prefs.send_with_enter {
        Modifiers::NONE
    } else {
        Modifiers::COMMAND
    };
    if focused && ui.input_mut(|i| i.consume_key(send, Key::Enter)) && !busy {
        cx.act(Action::Send);
    }
    let resp = ui.add(
        TextEdit::multiline(&mut cx.state.composer.text)
            .id(id)
            .frame(Frame::NONE)
            .margin(Margin::symmetric(4, 2))
            .hint_text(RichText::new(placeholder).color(color::muted()))
            .font(theme::sans(15.0))
            .text_color(color::text())
            .desired_rows(rows)
            .desired_width(f32::INFINITY)
            .lock_focus(true),
    );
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
            let room = width - 370.0;
            let chip = Chip {
                workspace,
                fixed: opts.fixed_workspace,
                place: left,
                max_width: if branch.is_some() { room / 2.0 } else { room },
            };
            chip.folder(ui, cx);
            if let Some(branch) = branch {
                chip.branch(ui, cx, branch);
            }
        }

        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            send_button(ui, cx, opts.busy);
            ui.add_space(4.0);
            model_picker(ui, cx, right);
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
