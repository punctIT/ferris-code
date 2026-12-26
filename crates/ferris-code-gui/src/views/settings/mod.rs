mod app;
mod controls;
pub(super) mod mcp;
mod prompts;
pub(super) mod providers;
pub(super) mod usage;

use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, CursorIcon, Frame, Id, Key, Layout, Margin, Modal,
    Modifiers, Rect, Role, ScrollArea, Sense, Stroke, Ui, UiBuilder, Vec2, WidgetInfo, pos2, vec2,
};

use crate::state::{Action, SettingsPage};
use crate::ui::icons::{self, Icon};
use crate::ui::motion;
use crate::ui::surfaces::glass;
use crate::ui::theme::{self, color};
use crate::ui::widgets::{self, IconButton};
use crate::views::ViewContext;
use crate::views::settings::app::{about, appearance, general, shortcuts};

const WIDTH: f32 = 900.0;
const HEIGHT: f32 = 620.0;
const NAV: f32 = 212.0;

pub fn openness(ctx: &egui::Context, cx: &ViewContext<'_>) -> f32 {
    let (open, still) = (cx.state.settings.open, cx.state.reduce_motion);
    motion::openness(ctx, Id::unique("settings-open"), open, still)
}

pub fn show(ctx: &egui::Context, cx: &mut ViewContext<'_>) {
    let reduce = cx.state.reduce_motion;
    let t = openness(ctx, cx);
    let page = cx.state.settings.page;
    let fades: Vec<f32> = SettingsPage::ALL
        .iter()
        .map(|p| {
            motion::openness(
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
    if cx.state.settings.is_inside()
        && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape))
    {
        cx.state.settings.back();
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
        .frame(glass::large(16))
        .backdrop_color(glass::scrim(false, t))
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
                color::sidebar().gamma_multiply(0.5),
            );
            p.vline(
                nav_rect.right(),
                rect.y_range(),
                Stroke::new(1.0, color::border()),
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

fn breadcrumb(ui: &mut Ui, head: Rect, root: &str, name: &str) -> bool {
    let font = theme::medium(21.0);
    let cy = head.center().y + 2.0;
    let p = ui.painter().clone();
    let label = format!("Back to {root}");
    let root = p.layout_no_wrap(root.to_owned(), font.clone(), Color32::PLACEHOLDER);
    let at = pos2(head.left() + 34.0, cy - root.size().y / 2.0);
    let hit = Rect::from_min_size(at, root.size()).expand2(vec2(6.0, 4.0));
    let back = ui
        .interact(hit, Id::unique("settings-back"), Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand);
    back.widget_info(|| WidgetInfo::labeled(Role::Button, true, &label));
    let next = at.x + root.size().x;
    let tint = if back.hovered() {
        color::text()
    } else {
        color::muted()
    };
    p.galley(at, root, tint);
    let arrow = Rect::from_center_size(pos2(next + 16.0, cy + 1.0), Vec2::splat(13.0));
    icons::paint(&p, arrow, Icon::ChevronRight, color::disabled());
    let left = next + 32.0;
    let name = widgets::truncated(&p, name, font, color::text(), head.right() - 60.0 - left);
    p.galley(pos2(left, cy - name.size().y / 2.0), name, color::text());
    back.clicked()
}

fn page_icon(page: SettingsPage) -> Icon {
    match page {
        SettingsPage::General => Icon::Settings,
        SettingsPage::Appearance => Icon::Palette,
        SettingsPage::Providers => Icon::Key,
        SettingsPage::Usage => Icon::Usage,
        SettingsPage::WebSearch => Icon::Globe,
        SettingsPage::McpServers => Icon::Plug,
        SettingsPage::Agents => Icon::At,
        SettingsPage::Skills => Icon::Skill,
        SettingsPage::Shortcuts => Icon::Keyboard,
        SettingsPage::About => Icon::Info,
    }
}

fn nav(ui: &mut Ui, cx: &mut ViewContext<'_>) {
    ui.spacing_mut().item_spacing.y = 2.0;
    let width = ui.available_width();
    let (title, _) = ui.allocate_exact_size(vec2(width, 44.0), Sense::hover());
    ui.painter().text(
        pos2(title.left() + 10.0, title.center().y),
        Align2::LEFT_CENTER,
        "Settings",
        theme::medium(18.0),
        color::text(),
    );
    ui.add_space(6.0);
    for page in SettingsPage::ALL {
        let on = cx.state.settings.page == page;
        let (rect, resp) = ui.allocate_exact_size(vec2(width, 38.0), Sense::click());
        resp.widget_info(|| WidgetInfo::selected(Role::Tab, true, on, page.label()));
        let p = ui.painter();
        if on {
            p.rect_filled(rect, 9, color::selected());
        } else if resp.hovered() {
            p.rect_filled(rect, 9, color::tasks_bg());
        }
        icons::paint(
            p,
            Rect::from_center_size(pos2(rect.left() + 20.0, rect.center().y), Vec2::splat(17.0)),
            page_icon(page),
            if on {
                color::accent_text()
            } else {
                color::muted()
            },
        );
        p.text(
            pos2(rect.left() + 40.0, rect.center().y),
            Align2::LEFT_CENTER,
            page.label(),
            theme::sans(14.0),
            if on { color::text() } else { color::text_row() },
        );
        if page == SettingsPage::About && cx.store.releases.newer.is_some() {
            let dot = pos2(rect.right() - 16.0, rect.center().y);
            p.circle_filled(dot, 3.5, color::accent());
        }
        if resp.on_hover_cursor(CursorIcon::PointingHand).clicked()
            && (!on || cx.state.settings.is_inside())
        {
            cx.act(Action::OpenSettings(Some(page)));
        }
    }
    let bottom = ui.max_rect().bottom();
    ui.painter().text(
        pos2(ui.max_rect().left() + 10.0, bottom - 8.0),
        Align2::LEFT_BOTTOM,
        concat!("ferris-code v", env!("CARGO_PKG_VERSION")),
        theme::mono(11.5),
        color::muted(),
    );
}

fn content(ui: &mut Ui, cx: &mut ViewContext<'_>, fade: f32) -> bool {
    let width = ui.available_width();
    let (head, _) = ui.allocate_exact_size(vec2(width, 66.0), Sense::hover());
    let page = cx.state.settings.page;
    let title = providers::title(&cx.state.settings, cx.store);
    let title = title.or_else(|| mcp::title(&cx.state.settings));
    let inside = cx.state.settings.is_inside();
    let deep = motion::openness(
        ui.ctx(),
        Id::unique("settings-inside"),
        inside,
        cx.state.reduce_motion,
    );
    let fade = fade * if inside { deep } else { 1.0 - deep };
    if let Some(name) = &title {
        if breadcrumb(ui, head, page.label(), name) {
            cx.state.settings.back();
        }
    } else {
        ui.painter().text(
            pos2(head.left() + 34.0, head.center().y + 2.0),
            Align2::LEFT_CENTER,
            page.label(),
            theme::medium(21.0),
            color::text(),
        );
    }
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
        .id_salt((
            "settings-body",
            page as usize,
            title.is_some(),
            cx.state.settings.editing,
            mcp::title(&cx.state.settings),
        ))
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
                        SettingsPage::General => general::show(ui, cx),
                        SettingsPage::Appearance => appearance::show(ui, cx),
                        SettingsPage::Providers => providers::show(ui, cx),
                        SettingsPage::Usage => usage::show(ui, cx),
                        SettingsPage::WebSearch => app::web_search::show(ui, cx),
                        SettingsPage::McpServers => mcp::show(ui, cx),
                        SettingsPage::Agents => prompts::agents(ui, cx),
                        SettingsPage::Skills => prompts::skills(ui, cx),
                        SettingsPage::Shortcuts => shortcuts::show(ui, cx),
                        SettingsPage::About => about::show(ui, cx),
                    }
                });
        });
    close
}
