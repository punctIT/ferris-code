//! Composer-ul: câmpul de text, folderul și branch-ul, modul de permisiuni, modelul și Send.

use eframe::egui::{
    self, Align, Align2, Color32, CursorIcon, Frame, Key, Layout, Margin, Modifiers, Popup,
    PopupCloseBehavior, Pos2, Rect, RectAlign, RichText, Role, Sense, Shadow, Stroke, TextEdit, Ui,
    Vec2, WidgetInfo,
};

use common::{ModelInfo, PermissionMode, ProviderKind, SessionKind, Workspace};

use super::{Ctx, popup_frame};
use crate::icons::{self, Icon};
use crate::state::Action;
use crate::theme::{self, color};
use crate::widgets::{self, IconButton};

pub struct Options<'a> {
    pub kind: SessionKind,
    /// Câte rânduri are câmpul de text gol.
    pub rows: usize,
    /// Meniul de modele se deschide în jos (pe ecranul gol) sau în sus (în conversație).
    pub menu_down: bool,
    /// Agentul lucrează: Send devine Stop.
    pub busy: bool,
    /// Folderul sesiunii; `None` pentru chat.
    pub workspace: Option<&'a Workspace>,
}

pub fn show(ui: &mut Ui, cx: &mut Ctx<'_>, opts: Options<'_>) {
    let placeholder = match opts.kind {
        SessionKind::Code => "Ask rust-code to build, fix or explain something…",
        SessionKind::Chat => "Reply to rust-code…",
    };
    Frame::new()
        .fill(color::SURFACE)
        .stroke(Stroke::new(1.0, color::INPUT_BORDER))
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
            color: Color32::from_black_alpha(90),
        })
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 8.0;
            input(ui, cx, placeholder, opts.rows, opts.busy);
            footer(ui, cx, &opts);
        });
}

fn input(ui: &mut Ui, cx: &mut Ctx<'_>, placeholder: &str, rows: usize, busy: bool) {
    let id = ui.make_persistent_id("composer-input");
    // Enter trimite, Shift+Enter face rând nou
    let focused = ui.memory(|m| m.has_focus(id));
    if focused && ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter)) && !busy {
        cx.act(Action::Send);
    }
    let resp = ui.add(
        TextEdit::multiline(&mut cx.state.composer.text)
            .id(id)
            .frame(Frame::NONE)
            .margin(Margin::symmetric(4, 2))
            .hint_text(RichText::new(placeholder).color(color::MUTED))
            .font(theme::sans(15.0))
            .text_color(color::TEXT)
            .desired_rows(rows)
            .desired_width(f32::INFINITY)
            .lock_focus(true),
    );
    resp.widget_info(|| WidgetInfo::labeled(Role::TextInput, true, "Message rust-code"));
    // focus pe câmp când nu e altceva activ
    if !ui.memory(|m| m.focused().is_some()) && !resp.lost_focus() {
        resp.request_focus();
    }
}

fn footer(ui: &mut Ui, cx: &mut Ctx<'_>, opts: &Options<'_>) {
    // când e îngust (panouri deschise în dreapta), renunțăm întâi la branch, apoi la folder
    let width = ui.available_width();
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        ui.add(IconButton::new(Icon::Plus, "Add files").size(34.0, 18.0));
        if let Some(ws) = opts.workspace.filter(|_| width >= 520.0) {
            let name = ws.short_name();
            widgets::chip(ui, Icon::Folder, &name, &format!("Folder: {}", ws.folder));
            if let Some(branch) = ws.branch.as_ref().filter(|_| width >= 620.0) {
                widgets::chip(ui, Icon::Branch, branch, &format!("Branch: {branch}"));
            }
        }

        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            send_button(ui, cx, opts.busy);
            ui.add_space(4.0);
            model_picker(ui, cx, opts.menu_down);
            if opts.kind == SessionKind::Code {
                let mode = cx.state.composer.mode;
                let fg = match mode {
                    PermissionMode::AskBeforeEdits => color::SECONDARY,
                    PermissionMode::AutoAcceptEdits => color::ACCENT_TEXT,
                    PermissionMode::Plan => color::BLUE,
                };
                if widgets::text_button(
                    ui,
                    mode.label(),
                    theme::mono(12.5),
                    fg,
                    "Permission mode (Shift Tab)",
                )
                .clicked()
                {
                    cx.act(Action::CycleMode);
                }
            }
        });
    });
}

fn send_button(ui: &mut Ui, cx: &mut Ctx<'_>, busy: bool) {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(34.0), Sense::click());
    let empty = cx.state.composer.text.trim().is_empty();
    let label = if busy { "Stop (Esc)" } else { "Send (Enter)" };
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, busy || !empty, label));
    let fill = if busy || !empty {
        if resp.hovered() {
            color::ACCENT_HOVER
        } else {
            color::ACCENT
        }
    } else {
        color::ACCENT.gamma_multiply(0.45)
    };
    ui.painter().rect_filled(rect, 9, fill);
    let icon = if busy { Icon::Stop } else { Icon::ArrowUp };
    icons::paint(
        ui.painter(),
        Rect::from_center_size(rect.center(), Vec2::splat(17.0)),
        icon,
        color::ON_ACCENT,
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

fn model_picker(ui: &mut Ui, cx: &mut Ctx<'_>, menu_down: bool) {
    let current = cx
        .store
        .model(&cx.state.composer.model)
        .map_or_else(|| cx.state.composer.model.clone(), |m| m.short.clone());
    let galley = ui
        .painter()
        .layout_no_wrap(current, theme::mono(12.5), color::SECONDARY);
    let size = Vec2::new(10.0 + galley.size().x + 5.0 + 11.0 + 8.0, 30.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    // un buton (nu ComboBox): așa îl pot deschide și cititoarele de ecran / UI Automation
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, "Choose a model"));
    let popup_id = ui.make_persistent_id("model-menu");
    let open = Popup::is_id_open(ui.ctx(), popup_id);
    if open || resp.hovered() {
        ui.painter().rect_filled(rect, 8, color::SELECTED);
    }
    let text_pos = Pos2::new(rect.left() + 10.0, rect.center().y - galley.size().y / 2.0);
    let chevron_x = text_pos.x + galley.size().x + 5.0 + 5.5;
    ui.painter().galley(text_pos, galley, color::SECONDARY);
    icons::paint(
        ui.painter(),
        Rect::from_center_size(Pos2::new(chevron_x, rect.center().y), Vec2::splat(11.0)),
        Icon::ChevronDown,
        color::SECONDARY,
    );
    let resp = resp.on_hover_cursor(CursorIcon::PointingHand);

    Popup::from_toggle_button_response(&resp)
        .id(popup_id)
        .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
        .align(if menu_down {
            RectAlign::BOTTOM_END
        } else {
            RectAlign::TOP_END
        })
        .gap(8.0)
        .width(272.0)
        .frame(popup_frame())
        .show(|ui| model_menu(ui, cx));
}

fn model_menu(ui: &mut Ui, cx: &mut Ctx<'_>) {
    ui.spacing_mut().item_spacing.y = 1.0;
    for provider in [
        ProviderKind::Anthropic,
        ProviderKind::Google,
        ProviderKind::Local,
    ] {
        let models: Vec<&ModelInfo> = cx
            .store
            .models
            .iter()
            .filter(|m| m.provider == provider)
            .collect();
        if models.is_empty() {
            continue;
        }
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.add_space(10.0);
            ui.label(
                RichText::new(provider.label())
                    .font(theme::mono(11.5))
                    .color(color::MUTED),
            );
        });
        ui.add_space(2.0);
        for m in models {
            let selected = m.id == cx.state.composer.model;
            if model_row(ui, m, selected).clicked() && m.available {
                cx.act(Action::SelectModel(m.id.clone()));
                ui.close();
            }
        }
    }
    widgets::divider(ui, 6.0);
    if super::menu_item(ui, "Manage API keys", None).clicked() {
        cx.act(Action::OpenSettings);
        ui.close();
    }
}

fn model_row(ui: &mut Ui, m: &ModelInfo, selected: bool) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(
        Vec2::new(ui.available_width(), 36.0),
        if m.available {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    resp.widget_info(|| WidgetInfo::selected(Role::RadioButton, m.available, selected, &m.name));
    let p = ui.painter();
    if selected {
        p.rect_filled(rect, 8, color::SELECTED);
    } else if m.available && resp.hovered() {
        p.rect_filled(rect, 8, color::SURFACE.gamma_multiply(1.4));
    }
    let fg = if m.available {
        color::TEXT
    } else {
        color::DISABLED
    };
    p.text(
        Pos2::new(rect.left() + 10.0, rect.center().y),
        Align2::LEFT_CENTER,
        &m.name,
        theme::sans(13.5),
        fg,
    );
    let mut right = rect.right() - 10.0;
    if selected {
        icons::paint(
            p,
            Rect::from_center_size(Pos2::new(right - 7.5, rect.center().y), Vec2::splat(15.0)),
            Icon::Check,
            color::ACCENT_TEXT,
        );
        right -= 15.0 + 10.0;
    }
    if let Some(note) = &m.note {
        p.text(
            Pos2::new(right, rect.center().y),
            Align2::RIGHT_CENTER,
            note,
            theme::sans(12.0),
            color::NOTE,
        );
    }
    if m.available {
        resp.on_hover_cursor(CursorIcon::PointingHand)
    } else {
        resp
    }
}
