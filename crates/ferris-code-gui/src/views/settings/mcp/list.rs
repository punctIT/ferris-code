use std::path::Path;

use common::{McpServer, McpStatus, Origin};
use eframe::egui::{
    Align2, CursorIcon, Id, Label, Rect, RichText, Role, Sense, Ui, UiBuilder, Vec2, WidgetInfo,
    pos2, vec2,
};

use crate::state::{Action, McpForm, McpPage};
use crate::ui::icons::{self, Icon};
use crate::ui::theme::{self, color};
use crate::ui::widgets;
use crate::views::ViewContext;
use crate::views::settings::controls::section;
use crate::views::settings::controls::{hairline, note};
use crate::views::settings::mcp::{mark, words};

const ROW: f32 = 58.0;
const BLEED: f32 = 14.0;
const TEXT: f32 = 26.0;

pub(super) fn show(ui: &mut Ui, cx: &mut ViewContext<'_>) {
    let about = "MCP servers give the model more tools: your issues, a database, a browser. You are asked before a tool is used, unless you always allow it.";
    let about = RichText::new(about).font(theme::sans(13.5));
    ui.add(Label::new(about.color(color::secondary())).wrap());
    ui.add_space(10.0);
    if widgets::Button::strong("Add a server").show(ui).clicked() {
        cx.state.settings.mcp = McpPage::Form(McpForm::empty());
    }
    let store = cx.store;
    let folder = cx.state.folder(store);
    let servers = store.servers(folder);
    let name = folder.and_then(|folder| Path::new(folder).file_name());
    let project = name.map(|name| format!("in {}", name.to_string_lossy()));
    for (origin, title) in [
        (Origin::Project, project.as_deref()),
        (Origin::Personal, Some("in every project")),
    ] {
        let of = servers.iter().filter(|server| server.origin == origin);
        let of: Vec<&McpServer> = of.collect();
        let Some(title) = title.filter(|_| !of.is_empty()) else {
            continue;
        };
        ui.add_space(8.0);
        section(ui, title);
        ui.scope(|ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            for (i, server) in of.iter().enumerate() {
                row(ui, cx, server, i + 1 == of.len());
            }
        });
    }
    ui.add_space(12.0);
    note(
        ui,
        "A project can bring its own servers in a file named .mcp.json. They never start before you say yes.",
    );
}

fn row(ui: &mut Ui, cx: &mut ViewContext<'_>, server: &McpServer, last: bool) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::hover());
    let wide = rect.expand2(vec2(BLEED, 0.0));
    let id = Id::unique(("mcp-server", server.origin, &server.name));
    let resp = ui.interact(wide, id, Sense::click());
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, &server.name));
    let hot = resp.contains_pointer();
    let cy = rect.center().y;
    let p = ui.painter().clone();
    if hot {
        p.rect_filled(wide.shrink2(vec2(0.0, 2.0)), 10, color::selected());
    }
    if !last {
        hairline(&p, rect);
    }
    let tint = if hot {
        color::secondary()
    } else {
        color::disabled()
    };
    let arrow = Rect::from_center_size(pos2(rect.right() - 6.0, cy), Vec2::splat(13.0));
    icons::paint(&p, arrow, Icon::ChevronRight, tint);

    let right = rect.right() - 28.0;
    let right = if server.status == McpStatus::NeedsYes {
        let font = theme::medium(13.0);
        let look = p.text(
            pos2(right, cy),
            Align2::RIGHT_CENTER,
            "Look at it",
            font,
            color::accent_text(),
        );
        look.left()
    } else {
        let on = server.status != McpStatus::Off;
        let area = Rect::from_min_size(pos2(right - 38.0, cy - 11.0), vec2(38.0, 22.0));
        let mut spot = ui.new_child(UiBuilder::new().max_rect(area));
        let label = format!("Use {}", server.name);
        if widgets::toggle(&mut spot, on, &label).clicked() {
            cx.act(Action::SwitchMcpServer {
                name: server.name.clone(),
                on: !on,
            });
        }
        area.left()
    };

    mark(&p, cx, &server.status, pos2(rect.left() + 7.0, cy - 10.0));
    let left = rect.left() + TEXT;
    let words = words(server);
    let place = server.place.text();
    let name = if server.status == McpStatus::Off {
        color::muted()
    } else {
        color::text()
    };
    let name = widgets::truncated(&p, &server.name, theme::medium(14.5), name, right - left);
    let after = left + name.size().x + 10.0;
    let at = pos2(left, cy - 10.0 - name.size().y / 2.0);
    p.galley(at, name, color::text());
    let room = right - 24.0 - after;
    if room > 40.0 && !place.is_empty() {
        let place = widgets::truncated(&p, place, theme::mono(12.0), color::muted(), room);
        let at = pos2(after, cy - 9.0 - place.size().y / 2.0);
        p.galley(at, place, color::muted());
    }
    let tint = match server.status {
        McpStatus::Failed { .. } | McpStatus::NeedsYes | McpStatus::NeedsSignIn => words.tint,
        _ => color::muted(),
    };
    let room = right - 24.0 - left;
    let line = widgets::truncated(&p, &words.long, theme::sans(12.5), tint, room);
    p.galley(pos2(left, cy + 11.0 - line.size().y / 2.0), line, tint);

    if resp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
        cx.state.settings.mcp = McpPage::Server(server.name.clone());
    }
}
