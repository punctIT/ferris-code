use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, CursorIcon, Frame, Id, Label, Layout, Margin,
    Modal, Popup, Rect, Response, RichText, Role, ScrollArea, Sense, Stroke, StrokeKind, TextEdit,
    Ui, UiBuilder, Vec2, WidgetInfo, collapsing_header::CollapsingState, pos2, vec2,
};

use common::{PermissionMode, ProviderInfo, ProviderKind, ProviderStatus, ProviderUpdate};

use super::{Ctx, menu_item, popup_frame};
use crate::anim;
use crate::icons::{self, Icon};
use crate::mascot::{Mascot, MascotState};
use crate::state::{Action, SettingsPage};
use crate::text::syntax;
use crate::theme::{self, color};
use crate::widgets::{self, IconButton};

const WIDTH: f32 = 900.0;
const HEIGHT: f32 = 620.0;
const NAV: f32 = 212.0;
const ZOOMS: [f32; 4] = [0.9, 1.0, 1.1, 1.25];

pub fn show(ctx: &egui::Context, cx: &mut Ctx<'_>) {
    let reduce = cx.state.reduce_motion;
    let t = anim::openness(
        ctx,
        Id::unique("settings-open"),
        cx.state.settings.open,
        reduce,
    );
    let page = cx.state.settings.page;
    let fades: Vec<f32> = SettingsPage::ALL
        .iter()
        .map(|p| {
            anim::openness(
                ctx,
                Id::unique(("settings-page", *p as usize)),
                page == *p,
                reduce,
            )
        })
        .collect();
    if !cx.state.settings.open {
        return;
    }
    let screen = ctx.content_rect();
    let size = vec2(
        WIDTH.min(screen.width() - 48.0),
        HEIGHT.min(screen.height() - 48.0),
    );
    let area = Modal::default_area(Id::unique("settings-modal"))
        .anchor(Align2::CENTER_CENTER, vec2(0.0, 14.0 * (1.0 - t)));
    let modal = Modal::new(Id::unique("settings-modal"))
        .area(area)
        .frame(popup_frame().inner_margin(Margin::ZERO).corner_radius(16))
        .backdrop_color(Color32::from_black_alpha((140.0 * t) as u8))
        .show(ctx, |ui| {
            ui.multiply_opacity(t);
            let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
            let nav_rect = Rect::from_min_size(rect.min, vec2(NAV, size.y));
            let p = ui.painter();
            p.rect_filled(
                nav_rect,
                CornerRadius {
                    nw: 16,
                    sw: 16,
                    ne: 0,
                    se: 0,
                },
                color::SIDEBAR,
            );
            p.vline(
                nav_rect.right(),
                rect.y_range(),
                Stroke::new(1.0, color::BORDER),
            );
            ui.scope_builder(
                UiBuilder::new()
                    .max_rect(nav_rect.shrink2(vec2(10.0, 14.0)))
                    .layout(Layout::top_down(Align::Min)),
                |ui| nav(ui, cx),
            );
            let body = Rect::from_min_max(pos2(nav_rect.right() + 1.0, rect.top()), rect.max);
            ui.scope_builder(
                UiBuilder::new()
                    .max_rect(body)
                    .layout(Layout::top_down(Align::Min)),
                |ui| content(ui, cx, fades[page as usize]),
            )
            .inner
        });
    if modal.inner || modal.should_close() {
        cx.state.settings.open = false;
    }
}

fn page_icon(page: SettingsPage) -> Icon {
    match page {
        SettingsPage::General => Icon::Settings,
        SettingsPage::Appearance => Icon::Palette,
        SettingsPage::Providers => Icon::Key,
        SettingsPage::Shortcuts => Icon::Keyboard,
        SettingsPage::About => Icon::Info,
    }
}

fn nav(ui: &mut Ui, cx: &mut Ctx<'_>) {
    ui.spacing_mut().item_spacing.y = 2.0;
    let width = ui.available_width();
    let (title, _) = ui.allocate_exact_size(vec2(width, 44.0), Sense::hover());
    ui.painter().text(
        pos2(title.left() + 10.0, title.center().y),
        Align2::LEFT_CENTER,
        "Settings",
        theme::medium(18.0),
        color::TEXT,
    );
    ui.add_space(6.0);
    for page in SettingsPage::ALL {
        let on = cx.state.settings.page == page;
        let (rect, resp) = ui.allocate_exact_size(vec2(width, 38.0), Sense::click());
        resp.widget_info(|| WidgetInfo::selected(Role::Tab, true, on, page.label()));
        let p = ui.painter();
        if on {
            p.rect_filled(rect, 9, color::SELECTED);
        } else if resp.hovered() {
            p.rect_filled(rect, 9, color::TASKS_BG);
        }
        icons::paint(
            p,
            Rect::from_center_size(pos2(rect.left() + 20.0, rect.center().y), Vec2::splat(17.0)),
            page_icon(page),
            if on { color::ACCENT_TEXT } else { color::MUTED },
        );
        p.text(
            pos2(rect.left() + 40.0, rect.center().y),
            Align2::LEFT_CENTER,
            page.label(),
            theme::sans(14.0),
            if on { color::TEXT } else { color::TEXT_ROW },
        );
        if resp.on_hover_cursor(CursorIcon::PointingHand).clicked() && !on {
            cx.state.settings.page = page;
            cx.state.settings.edit(None, "");
        }
    }
    let bottom = ui.max_rect().bottom();
    ui.painter().text(
        pos2(ui.max_rect().left() + 10.0, bottom - 8.0),
        Align2::LEFT_BOTTOM,
        concat!("rust-code v", env!("CARGO_PKG_VERSION")),
        theme::mono(11.5),
        color::MUTED,
    );
}

fn content(ui: &mut Ui, cx: &mut Ctx<'_>, fade: f32) -> bool {
    let width = ui.available_width();
    let (head, _) = ui.allocate_exact_size(vec2(width, 66.0), Sense::hover());
    let page = cx.state.settings.page;
    ui.painter().text(
        pos2(head.left() + 34.0, head.center().y + 2.0),
        Align2::LEFT_CENTER,
        page.label(),
        theme::medium(21.0),
        color::TEXT,
    );
    let close = ui
        .put(
            Rect::from_center_size(
                pos2(head.right() - 30.0, head.center().y),
                Vec2::splat(32.0),
            ),
            IconButton::new(Icon::Close, "Close settings").size(32.0, 16.0),
        )
        .clicked();
    ScrollArea::vertical()
        .id_salt(("settings-body", page as usize))
        .auto_shrink([false, false])
        .show(ui, |ui| {
            Frame::new()
                .inner_margin(Margin {
                    left: 34,
                    right: 34,
                    top: 0,
                    bottom: 28,
                })
                .show(ui, |ui| {
                    ui.set_width(width - 68.0);
                    ui.multiply_opacity(fade);
                    ui.add_space((1.0 - fade) * 12.0);
                    match page {
                        SettingsPage::General => general(ui, cx),
                        SettingsPage::Appearance => appearance(ui, cx),
                        SettingsPage::Providers => providers(ui, cx),
                        SettingsPage::Shortcuts => shortcuts(ui, cx),
                        SettingsPage::About => about(ui),
                    }
                });
        });
    close
}

fn section(ui: &mut Ui, title: &str) {
    ui.add_space(10.0);
    ui.label(
        RichText::new(title)
            .font(theme::mono(12.0))
            .color(color::MUTED),
    );
    ui.add_space(2.0);
}

fn setting(ui: &mut Ui, title: &str, desc: &str, control_w: f32, control: impl FnOnce(&mut Ui)) {
    ui.add_space(12.0);
    let width = ui.available_width();
    let text = ui
        .scope(|ui| {
            ui.set_max_width(width - control_w - 28.0);
            ui.spacing_mut().item_spacing.y = 3.0;
            ui.label(
                RichText::new(title)
                    .font(theme::sans(14.5))
                    .color(color::TEXT),
            );
            ui.add(
                Label::new(
                    RichText::new(desc)
                        .font(theme::sans(12.5))
                        .color(color::MUTED),
                )
                .wrap(),
            );
        })
        .response
        .rect;
    let left = text.left();
    let area = Rect::from_min_max(
        pos2(left + width - control_w, text.top()),
        pos2(left + width, text.bottom()),
    );
    ui.scope_builder(
        UiBuilder::new()
            .max_rect(area)
            .layout(Layout::right_to_left(Align::Center)),
        control,
    );
    ui.add_space(12.0);
    widgets::divider(ui, 0.0);
}

fn general(ui: &mut Ui, cx: &mut Ctx<'_>) {
    section(ui, "models");
    setting(
        ui,
        "Default model",
        "Used for new messages. You can still switch from the composer.",
        240.0,
        |ui| model_select(ui, cx),
    );
    setting(
        ui,
        "Permission mode",
        "How freely the agent edits files in code sessions. Shift+Tab cycles it.",
        320.0,
        |ui| {
            let modes = PermissionMode::ALL;
            let selected = modes
                .iter()
                .position(|m| *m == cx.state.composer.mode)
                .unwrap_or(0);
            if let Some(i) = widgets::choice(ui, "mode", &["Ask", "Auto-accept", "Plan"], selected)
            {
                cx.act(Action::SetMode(modes[i]));
            }
        },
    );
    section(ui, "window");
    let tray = cx.state.tray;
    setting(
        ui,
        "Keep running in the tray",
        if tray {
            "Closing the window hides rust-code next to the clock. Quit it from the tray menu or with Ctrl+Q."
        } else {
            "There is no system tray here, so closing the window quits rust-code."
        },
        60.0,
        |ui| {
            ui.add_enabled_ui(tray, |ui| {
                let on = cx.state.prefs.close_to_tray;
                if widgets::toggle(ui, on && tray, "Keep running in the tray").clicked() {
                    cx.state.prefs.close_to_tray = !on;
                }
            });
        },
    );
    section(ui, "composer");
    setting(
        ui,
        "Send messages with",
        "The other combination adds a new line.",
        240.0,
        |ui| {
            let prefs = &mut cx.state.prefs;
            let selected = usize::from(!prefs.send_with_enter);
            if let Some(i) = widgets::choice(ui, "send", &["Enter", "Ctrl+Enter"], selected) {
                prefs.send_with_enter = i == 0;
            }
        },
    );
}

fn model_select(ui: &mut Ui, cx: &mut Ctx<'_>) {
    let current = cx
        .store
        .model(&cx.state.composer.model)
        .map_or_else(|| cx.state.composer.model.clone(), |m| m.name.clone());
    let resp = select_button(ui, &current, 230.0);
    Popup::menu(&resp)
        .frame(popup_frame())
        .width(260.0)
        .show(|ui| {
            for m in cx.store.models.iter().filter(|m| m.available) {
                if menu_item(ui, &m.name, Some(m.provider.label())).clicked() {
                    cx.act(Action::SelectModel(m.id.clone()));
                    ui.close();
                }
            }
        });
}

fn select_button(ui: &mut Ui, text: &str, width: f32) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(width, 34.0), Sense::click());
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, text));
    let p = ui.painter();
    p.rect_filled(
        rect,
        9,
        if resp.hovered() {
            color::SELECTED
        } else {
            color::SIDEBAR
        },
    );
    p.rect_stroke(rect, 9, Stroke::new(1.0, color::BORDER), StrokeKind::Inside);
    let g = widgets::truncated(p, text, theme::sans(13.5), color::TEXT, width - 44.0);
    p.galley(
        pos2(rect.left() + 12.0, rect.center().y - g.size().y / 2.0),
        g,
        color::TEXT,
    );
    icons::paint(
        p,
        Rect::from_center_size(
            pos2(rect.right() - 16.0, rect.center().y),
            Vec2::splat(13.0),
        ),
        Icon::ChevronDown,
        color::MUTED,
    );
    resp.on_hover_cursor(CursorIcon::PointingHand)
}

fn appearance(ui: &mut Ui, cx: &mut Ctx<'_>) {
    section(ui, "interface");
    setting(
        ui,
        "Interface size",
        "Scales all text and controls.",
        300.0,
        |ui| {
            let zoom = ui.ctx().zoom_factor();
            let selected = ZOOMS
                .iter()
                .position(|z| (z - zoom).abs() < 0.01)
                .unwrap_or(1);
            if let Some(i) = widgets::choice(ui, "zoom", &["90%", "100%", "110%", "125%"], selected)
            {
                cx.act(Action::SetZoom(ZOOMS[i]));
            }
        },
    );
    setting(
        ui,
        "Reduce motion",
        "Panels open instantly, spinners and Ferris stand still.",
        60.0,
        |ui| {
            let on = cx.state.reduce_motion;
            if widgets::toggle(ui, on, "Reduce motion").clicked() {
                cx.state.reduce_motion = !on;
            }
        },
    );
    section(ui, "ferris");
    ferris_card(ui, cx);
    setting(
        ui,
        "Show Ferris",
        "Next to the title on an empty session and while the agent works.",
        60.0,
        |ui| {
            let on = cx.state.prefs.show_mascot;
            if widgets::toggle(ui, on, "Show Ferris").clicked() {
                cx.state.prefs.show_mascot = !on;
            }
        },
    );
    let walks = cx.state.tray && cx.state.prefs.close_to_tray;
    setting(
        ui,
        "Ferris on the desktop",
        if walks {
            "While rust-code is in the tray, Ferris walks along the bottom of your screen. Click him to open rust-code, drag him to move him."
        } else {
            "Needs “Keep running in the tray” from General."
        },
        60.0,
        |ui| {
            ui.add_enabled_ui(walks, |ui| {
                let on = cx.state.prefs.desktop_ferris;
                if widgets::toggle(ui, on && walks, "Ferris on the desktop").clicked() {
                    cx.state.prefs.desktop_ferris = !on;
                }
            });
        },
    );
    let show = cx.state.prefs.show_mascot;
    setting(
        ui,
        "Let Ferris nap",
        "Ferris falls asleep after a minute without input, and now and then on the desktop.",
        60.0,
        |ui| {
            ui.add_enabled_ui(show, |ui| {
                let on = cx.state.prefs.mascot_naps;
                if widgets::toggle(ui, on, "Let Ferris nap").clicked() {
                    cx.state.prefs.mascot_naps = !on;
                }
            });
        },
    );
}

fn ferris_card(ui: &mut Ui, cx: &Ctx<'_>) {
    const STATES: [(MascotState, &str); 4] = [
        (MascotState::Idle, "Waiting for you"),
        (MascotState::Thinking, "Thinking"),
        (MascotState::Working, "Working"),
        (MascotState::Done, "Done"),
    ];
    ui.add_space(10.0);
    Frame::new()
        .fill(color::SIDEBAR)
        .stroke(Stroke::new(1.0, color::BORDER))
        .corner_radius(12)
        .inner_margin(Margin::symmetric(18, 24))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 18.0;
                let i = if cx.state.reduce_motion {
                    0
                } else {
                    (cx.time / 3.0) as usize % STATES.len()
                };
                let (state, label) = STATES[i];
                if cx.state.prefs.show_mascot {
                    ui.add(Mascot::new(state).size(110.0));
                } else {
                    ui.allocate_exact_size(vec2(110.0, 55.0), Sense::hover());
                }
                ui.vertical(|ui| {
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(label)
                            .font(theme::medium(14.5))
                            .color(color::TEXT),
                    );
                    ui.label(
                        RichText::new("Ferris shows what the agent is doing.")
                            .font(theme::sans(12.5))
                            .color(color::MUTED),
                    );
                });
            });
        });
    ui.ctx()
        .request_repaint_after(std::time::Duration::from_millis(500));
}

fn providers(ui: &mut Ui, cx: &mut Ctx<'_>) {
    ui.add(
        Label::new(
            RichText::new(
                "Connect the model APIs rust-code can use. Keys go to the local service and are only shown masked after that.",
            )
            .font(theme::sans(13.0))
            .color(color::NOTE),
        )
        .wrap(),
    );
    ui.add_space(14.0);
    ui.spacing_mut().item_spacing.y = 10.0;
    for kind in ProviderKind::ALL {
        let info = cx
            .store
            .provider(kind)
            .cloned()
            .unwrap_or_else(|| ProviderInfo::new(kind));
        provider_card(ui, cx, &info);
    }
}

fn status_of(info: &ProviderInfo) -> (String, Color32) {
    if !info.enabled {
        return ("Disabled".into(), color::MUTED);
    }
    match &info.status {
        ProviderStatus::Connected { models: 1 } => ("Connected · 1 model".into(), color::GREEN),
        ProviderStatus::Connected { models } => {
            (format!("Connected · {models} models"), color::GREEN)
        }
        ProviderStatus::Checking => ("Checking…".into(), color::SECONDARY),
        ProviderStatus::NotConfigured if info.kind.needs_key() => {
            ("No API key".into(), color::MUTED)
        }
        ProviderStatus::NotConfigured => ("Not set up".into(), color::MUTED),
        ProviderStatus::Failed(msg) => (msg.clone(), color::RED),
    }
}

fn provider_card(ui: &mut Ui, cx: &mut Ctx<'_>, info: &ProviderInfo) {
    let kind = info.kind;
    let expanded = cx.state.settings.editing == Some(kind);
    let configured = info.key_hint.is_some() || !kind.needs_key();
    Frame::new()
        .fill(if expanded {
            color::TASKS_BG
        } else {
            color::SIDEBAR
        })
        .stroke(Stroke::new(
            1.0,
            if expanded {
                color::INPUT_BORDER
            } else {
                color::BORDER
            },
        ))
        .corner_radius(12)
        .inner_margin(Margin::symmetric(14, 6))
        .show(ui, |ui| {
            let width = ui.available_width();
            ui.set_width(width);
            let (rect, _) = ui.allocate_exact_size(vec2(width, 50.0), Sense::hover());
            let head = ui.interact(
                rect,
                Id::unique(("provider", kind as usize)),
                Sense::click(),
            );
            head.widget_info(|| WidgetInfo::labeled(Role::Button, true, kind.name()));
            let cy = rect.center().y;
            let p = ui.painter();
            let badge = pos2(rect.left() + 17.0, cy);
            p.circle_filled(badge, 17.0, color::SELECTED);
            p.text(
                badge,
                Align2::CENTER_CENTER,
                &kind.name()[..1],
                theme::medium(15.0),
                color::TEXT,
            );
            if info.is_connected() {
                p.circle_filled(badge + vec2(12.0, 12.0), 5.0, color::SIDEBAR);
                p.circle_filled(badge + vec2(12.0, 12.0), 3.5, color::GREEN);
            }
            p.text(
                pos2(rect.left() + 46.0, cy - 9.0),
                Align2::LEFT_CENTER,
                kind.name(),
                theme::medium(14.5),
                color::TEXT,
            );
            let (status, status_c) = status_of(info);
            let mut sx = rect.left() + 46.0;
            if info.enabled && info.status == ProviderStatus::Checking {
                widgets::spinner(
                    p,
                    pos2(sx + 5.0, cy + 10.0),
                    4.5,
                    cx.time,
                    cx.state.reduce_motion,
                );
                sx += 16.0;
            }
            let g = widgets::truncated(p, &status, theme::sans(12.5), status_c, width - 200.0);
            p.galley(pos2(sx, cy + 10.0 - g.size().y / 2.0), g, status_c);
            icons::paint(
                p,
                Rect::from_center_size(pos2(rect.right() - 12.0, cy), Vec2::splat(14.0)),
                if expanded {
                    Icon::ChevronDown
                } else {
                    Icon::ChevronRight
                },
                color::MUTED,
            );
            if configured {
                let area = Rect::from_center_size(pos2(rect.right() - 54.0, cy), vec2(38.0, 22.0));
                let toggled = ui
                    .scope_builder(UiBuilder::new().max_rect(area), |ui| {
                        widgets::toggle(ui, info.enabled, kind.name()).clicked()
                    })
                    .inner;
                if toggled {
                    cx.act(Action::UpdateProvider(ProviderUpdate {
                        kind,
                        enabled: !info.enabled,
                        api_key: None,
                        base_url: info.base_url.clone(),
                    }));
                }
            }
            if head.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                if expanded {
                    cx.state.settings.edit(None, "");
                } else {
                    cx.state.settings.edit(Some(kind), &info.base_url);
                }
            }
            let mut body = CollapsingState::load_with_default_open(
                ui.ctx(),
                Id::unique(("provider-body", kind as usize)),
                false,
            );
            body.set_open(expanded);
            body.show_body_unindented(ui, |ui| editor(ui, cx, info));
        });
}

fn editor(ui: &mut Ui, cx: &mut Ctx<'_>, info: &ProviderInfo) {
    let kind = info.kind;
    ui.spacing_mut().item_spacing.y = 6.0;
    widgets::divider(ui, 0.0);
    ui.add_space(6.0);
    if kind.needs_key() {
        field_label(ui, "API key");
        let hint = match (&info.key_hint, kind.key_placeholder()) {
            (Some(saved), _) => format!("Saved: {saved}  ·  paste a new key to replace it"),
            (None, "") => "Paste your API key".to_owned(),
            (None, prefix) => format!("Paste your API key ({prefix})"),
        };
        ui.horizontal(|ui| {
            let settings = &mut cx.state.settings;
            let show = settings.show_key;
            let width = ui.available_width() - 44.0;
            field(ui, &mut settings.key, &hint, !show, width, "API key");
            let eye = if show { Icon::EyeOff } else { Icon::Eye };
            let label = if show { "Hide key" } else { "Show key" };
            if ui
                .add(IconButton::new(eye, label).size(36.0, 17.0))
                .clicked()
            {
                settings.show_key = !show;
            }
        });
        ui.add_space(4.0);
    }
    field_label(ui, "Endpoint");
    let settings = &mut cx.state.settings;
    let width = ui.available_width();
    field(
        ui,
        &mut settings.url,
        kind.default_url(),
        false,
        width,
        "Endpoint",
    );
    ui.add_space(8.0);
    let key = settings.key.trim().to_owned();
    let url = match settings.url.trim() {
        "" => kind.default_url().to_owned(),
        url => url.to_owned(),
    };
    let url_changed = url != info.base_url;
    let can_save = !key.is_empty() || url_changed || !kind.needs_key();
    let can_test = info.key_hint.is_some() || !kind.needs_key();
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        let save_label = if kind.needs_key() { "Save key" } else { "Save" };
        if button(ui, save_label, true, can_save).clicked() {
            cx.act(Action::UpdateProvider(ProviderUpdate {
                kind,
                enabled: true,
                api_key: (!key.is_empty()).then(|| key.clone()),
                base_url: url.clone(),
            }));
            cx.state.settings.key.clear();
            cx.state.settings.show_key = false;
        }
        if button(ui, "Test connection", false, can_test).clicked() {
            cx.act(Action::TestProvider(kind));
        }
        if info.key_hint.is_some() {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if widgets::text_button(
                    ui,
                    "Remove key",
                    theme::sans(13.0),
                    color::RED,
                    "Remove key",
                )
                .clicked()
                {
                    cx.act(Action::ForgetProviderKey(kind));
                }
            });
        }
    });
    ui.add_space(8.0);
}

fn field_label(ui: &mut Ui, text: &str) {
    ui.label(
        RichText::new(text)
            .font(theme::sans(12.5))
            .color(color::SECONDARY),
    );
}

fn field(ui: &mut Ui, text: &mut String, hint: &str, password: bool, width: f32, label: &str) {
    let (rect, _) = ui.allocate_exact_size(vec2(width, 38.0), Sense::hover());
    ui.painter().rect_filled(rect, 8, color::BG);
    let inner = Rect::from_center_size(rect.center(), vec2(width - 24.0, 20.0));
    let resp = ui
        .scope_builder(
            UiBuilder::new()
                .max_rect(inner)
                .layout(Layout::left_to_right(Align::Center)),
            |ui| {
                ui.spacing_mut().interact_size.y = 0.0;
                ui.add(
                    TextEdit::singleline(text)
                        .frame(Frame::NONE)
                        .margin(Margin::ZERO)
                        .password(password)
                        .hint_text(RichText::new(hint).color(color::DISABLED))
                        .font(theme::mono(13.0))
                        .text_color(color::TEXT)
                        .desired_width(inner.width()),
                )
            },
        )
        .inner;
    resp.widget_info(|| WidgetInfo::labeled(Role::TextInput, true, label));
    let border = if resp.has_focus() {
        color::ACCENT
    } else {
        color::INPUT_BORDER
    };
    ui.painter().rect(
        rect,
        8,
        Color32::TRANSPARENT,
        Stroke::new(1.0, border),
        StrokeKind::Inside,
    );
}

fn button(ui: &mut Ui, text: &str, primary: bool, enabled: bool) -> Response {
    let g = ui
        .painter()
        .layout_no_wrap(text.to_owned(), theme::medium(13.0), color::TEXT);
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, resp) = ui.allocate_exact_size(vec2(g.size().x + 28.0, 34.0), sense);
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, text));
    let hovered = enabled && resp.hovered();
    let (fill, fg) = match (primary, hovered) {
        (true, false) => (color::ACCENT, color::ON_ACCENT),
        (true, true) => (color::ACCENT_HOVER, color::ON_ACCENT),
        (false, false) => (color::SELECTED, color::TEXT),
        (false, true) => (color::SEGMENT_ON, color::TEXT),
    };
    let alpha = if enabled { 1.0 } else { 0.4 };
    let p = ui.painter();
    p.rect_filled(rect, 8, fill.gamma_multiply(alpha));
    p.text(
        rect.center(),
        Align2::CENTER_CENTER,
        text,
        theme::medium(13.0),
        fg.gamma_multiply(alpha),
    );
    if enabled {
        resp.on_hover_cursor(CursorIcon::PointingHand)
    } else {
        resp
    }
}

fn shortcuts(ui: &mut Ui, cx: &Ctx<'_>) {
    let send: &[&str] = if cx.state.prefs.send_with_enter {
        &["Enter"]
    } else {
        &["Ctrl", "Enter"]
    };
    let newline: &[&str] = if cx.state.prefs.send_with_enter {
        &["Shift", "Enter"]
    } else {
        &["Enter"]
    };
    let rows: [(&str, &[&str]); 9] = [
        ("Search sessions", &["Ctrl", "K"]),
        ("New session", &["Ctrl", "N"]),
        ("Show or hide the sidebar", &["Ctrl", "B"]),
        ("Open settings", &["Ctrl", ","]),
        ("Send a message", send),
        ("New line in a message", newline),
        ("Cycle permission mode", &["Shift", "Tab"]),
        ("Stop the agent", &["Esc"]),
        ("Quit", &["Ctrl", "Q"]),
    ];
    for (label, keys) in rows {
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 46.0), Sense::hover());
        let p = ui.painter();
        p.text(
            pos2(rect.left(), rect.center().y),
            Align2::LEFT_CENTER,
            label,
            theme::sans(14.0),
            color::TEXT,
        );
        let mut right = rect.right();
        for key in keys.iter().rev() {
            let g = p.layout_no_wrap((*key).to_owned(), theme::mono(12.0), color::SECONDARY);
            let cap = Rect::from_min_max(
                pos2(right - g.size().x - 16.0, rect.center().y - 12.0),
                pos2(right, rect.center().y + 12.0),
            );
            p.rect_filled(cap, 6, color::SIDEBAR);
            p.rect_stroke(
                cap,
                6,
                Stroke::new(1.0, color::INPUT_BORDER),
                StrokeKind::Inside,
            );
            p.galley(
                pos2(cap.left() + 8.0, cap.center().y - g.size().y / 2.0),
                g,
                color::SECONDARY,
            );
            right = cap.left() - 5.0;
        }
        p.hline(
            rect.x_range(),
            rect.bottom() - 0.5,
            Stroke::new(1.0, color::DIVIDER),
        );
    }
}

fn about(ui: &mut Ui) {
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 20.0;
        ui.add(Mascot::new(MascotState::Idle).size(140.0));
        ui.vertical(|ui| {
            ui.add_space(14.0);
            ui.label(
                RichText::new("rust-code")
                    .font(theme::medium(26.0))
                    .color(color::TEXT),
            );
            ui.label(
                RichText::new(concat!("version ", env!("CARGO_PKG_VERSION")))
                    .font(theme::mono(12.5))
                    .color(color::MUTED),
            );
        });
    });
    ui.add_space(14.0);
    ui.add(
        Label::new(
            RichText::new(
                "A desktop coding agent that works with several model providers, written in Rust.",
            )
            .font(theme::sans(14.0))
            .color(color::SECONDARY),
        )
        .wrap(),
    );
    ui.add_space(14.0);
    let languages = format!("syntect · {} languages", syntax::language_count());
    let rows = [
        ("Interface", "egui 0.38 · wgpu"),
        ("Syntax highlighting", languages.as_str()),
        ("Backend", "Mock service, until the real one is ready"),
        (
            "License",
            option_env!("CARGO_PKG_LICENSE").unwrap_or("not set"),
        ),
    ];
    for (name, value) in rows {
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 42.0), Sense::hover());
        let p = ui.painter();
        p.text(
            pos2(rect.left(), rect.center().y),
            Align2::LEFT_CENTER,
            name,
            theme::sans(13.5),
            color::MUTED,
        );
        p.text(
            pos2(rect.right(), rect.center().y),
            Align2::RIGHT_CENTER,
            value,
            theme::mono(12.5),
            color::TEXT,
        );
        p.hline(
            rect.x_range(),
            rect.bottom() - 0.5,
            Stroke::new(1.0, color::DIVIDER),
        );
    }
}
