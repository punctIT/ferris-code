use common::{McpServer, McpStatus, McpTool, Origin, SignInStep};
use eframe::egui::{Frame, Id, Label, Margin, RichText, Sense, Stroke, Ui, pos2, vec2};

use crate::state::{Action, McpForm, McpPage};
use crate::ui::text::selection;
use crate::ui::theme::{self, color};
use crate::ui::widgets;
use crate::views::ViewContext;
use crate::views::settings::controls::{hairline, note};
use crate::views::settings::controls::{section, setting};
use crate::views::settings::mcp::{mark, words};

const TOOL: f32 = 50.0;

pub(super) fn show(ui: &mut Ui, cx: &mut ViewContext<'_>, name: &str) {
    let store = cx.store;
    let servers = store.servers(cx.state.folder(store));
    let Some(server) = servers.iter().find(|server| server.name == name) else {
        note(ui, "This server isn't here anymore.");
        return;
    };
    let asks = server.status == McpStatus::NeedsYes;
    if asks {
        question(ui, cx, server);
    } else {
        switch(ui, cx, server);
    }
    if !server.place.text().is_empty() {
        ui.add_space(8.0);
        let title = if server.place.is_program() {
            "command"
        } else {
            "link"
        };
        section(ui, title);
        words_box(ui, server.place.text());
    }
    if !server.secrets.is_empty() {
        secrets(ui, server);
    }
    if let McpStatus::Failed { words, .. } = &server.status
        && !words.is_empty()
    {
        section(ui, "what it said");
        words_box(ui, &words.join("\n"));
    }
    if !asks {
        ui.add_space(12.0);
        actions(ui, cx, server);
    }
    if !server.tools.is_empty() {
        ui.add_space(14.0);
        section(ui, "tools");
        ui.spacing_mut().item_spacing.y = 0.0;
        for (i, tool) in server.tools.iter().enumerate() {
            tool_row(ui, tool, i + 1 == server.tools.len());
        }
    }
}

fn switch(ui: &mut Ui, cx: &mut ViewContext<'_>, server: &McpServer) {
    let on = server.status != McpStatus::Off;
    let title = format!("Use {}", server.name);
    let about = match server.origin {
        Origin::Project => {
            "This project asks for it. When it is off, the model works here without its tools."
        }
        _ => "When it is off, the model works without its tools. What you set here stays saved.",
    };
    setting(ui, &title, about, 60.0, |ui| {
        if widgets::toggle(ui, on, &title).clicked() {
            cx.act(Action::SwitchMcpServer {
                name: server.name.clone(),
                on: !on,
            });
        }
    });
}

fn question(ui: &mut Ui, cx: &mut ViewContext<'_>, server: &McpServer) {
    let about = if server.place.is_program() {
        "This project wants to start the program below. It would run with your rights, so allow it only if you know what it is. If the project changes it, you are asked again."
    } else {
        "This project wants to connect to the link below. What the model asks its tools is sent there. If the project changes it, you are asked again."
    };
    let about = RichText::new(about).font(theme::sans(13.5));
    ui.add(Label::new(about.color(color::secondary())).wrap());
    ui.add_space(12.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        for (label, on) in [("Allow in this project", true), ("Don't use it", false)] {
            let button = if on {
                widgets::Button::strong(label)
            } else {
                widgets::Button::quiet(label)
            };
            if button.show(ui).clicked() {
                cx.act(Action::SwitchMcpServer {
                    name: server.name.clone(),
                    on,
                });
            }
        }
    });
}

fn words_box(ui: &mut Ui, text: &str) {
    Frame::new()
        .fill(color::code_bg())
        .stroke(Stroke::new(1.0, color::border()))
        .corner_radius(10)
        .inner_margin(Margin::symmetric(14, 10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            let text = RichText::new(text).font(theme::mono(12.5));
            let text = text.color(color::secondary());
            selection::label(ui, Label::new(text).wrap());
        });
}

fn secrets(ui: &mut Ui, server: &McpServer) {
    let title = if server.place.is_program() {
        "variables"
    } else {
        "headers"
    };
    section(ui, title);
    for name in &server.secrets {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            let name = RichText::new(name).font(theme::mono(12.5));
            ui.label(name.color(color::text()));
            let value = RichText::new("••••••").font(theme::mono(12.5));
            ui.label(value.color(color::muted()));
        });
    }
}

fn actions(ui: &mut Ui, cx: &mut ViewContext<'_>, server: &McpServer) {
    let sure = Id::unique(("remove-mcp-server", &server.name));
    let removing = ui.data(|data| data.get_temp(sure)).unwrap_or(false);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        let name = || server.name.clone();
        let sign_in = |step| Action::SignInMcpServer { name: name(), step };
        let next = match server.status {
            McpStatus::Resting => Some(("Start now", Action::StartMcpServer(name()))),
            McpStatus::Failed { .. } => Some(("Try again", Action::StartMcpServer(name()))),
            McpStatus::NeedsSignIn => Some(("Sign in", sign_in(SignInStep::Start))),
            _ => None,
        };
        if let Some((label, action)) = next
            && widgets::Button::strong(label).show(ui).clicked()
        {
            cx.act(action);
        }
        if server.status == McpStatus::SigningIn
            && widgets::Button::quiet("Stop waiting").show(ui).clicked()
        {
            cx.act(sign_in(SignInStep::GiveUp));
        }
        if server.signed_in && widgets::Button::quiet("Sign out").show(ui).clicked() {
            cx.act(sign_in(SignInStep::Leave));
        }
        if server.origin == Origin::Personal {
            if widgets::Button::quiet("Change").show(ui).clicked() {
                cx.state.settings.mcp = McpPage::Form(McpForm::of(server));
            }
            if removing {
                if widgets::Button::danger("Remove it and its keys")
                    .show(ui)
                    .clicked()
                {
                    ui.data_mut(|data| data.remove::<bool>(sure));
                    cx.act(Action::RemoveMcpServer(name()));
                    cx.state.settings.mcp = McpPage::List;
                }
                if widgets::Button::quiet("Keep it").show(ui).clicked() {
                    ui.data_mut(|data| data.remove::<bool>(sure));
                }
            } else if widgets::Button::quiet("Remove").show(ui).clicked() {
                ui.data_mut(|data| data.insert_temp(sure, true));
            }
        }
        ui.add_space(6.0);
        status(ui, cx, server);
    });
}

fn status(ui: &mut Ui, cx: &ViewContext<'_>, server: &McpServer) {
    if server.status == McpStatus::Off {
        return;
    }
    let words = words(server);
    let tint = match server.status {
        McpStatus::Failed { .. } | McpStatus::NeedsSignIn => words.tint,
        _ => color::secondary(),
    };
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 34.0), Sense::hover());
    let p = ui.painter();
    mark(
        p,
        cx,
        &server.status,
        pos2(rect.left() + 7.0, rect.center().y),
    );
    let left = rect.left() + 24.0;
    let font = theme::sans(13.0);
    let line = widgets::truncated(p, &words.long, font, tint, rect.right() - left);
    let cut = line.elided;
    p.galley(
        pos2(left, rect.center().y - line.size().y / 2.0),
        line,
        tint,
    );
    if cut {
        let hover = ui.interact(rect, ui.scope_id().with("status"), Sense::hover());
        hover.on_hover_text(words.long);
    }
}

fn tool_row(ui: &mut Ui, tool: &McpTool, last: bool) {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), TOOL), Sense::hover());
    let p = ui.painter();
    let mut right = rect.right();
    if tool.only_reads {
        let looks = p.layout_no_wrap("only looks".into(), theme::mono(12.0), color::muted());
        right -= looks.size().x;
        let at = pos2(right, rect.top() + 16.0 - looks.size().y / 2.0);
        p.galley(at, looks, color::muted());
        right -= 12.0;
    }
    let name = theme::mono(13.0);
    let name = widgets::truncated(p, &tool.name, name, color::text(), right - rect.left());
    let at = pos2(rect.left(), rect.top() + 16.0 - name.size().y / 2.0);
    p.galley(at, name, color::text());
    let about = theme::sans(12.5);
    let about = widgets::truncated(p, &tool.description, about, color::muted(), rect.width());
    let cut = about.elided;
    let at = pos2(rect.left(), rect.top() + 35.0 - about.size().y / 2.0);
    p.galley(at, about, color::muted());
    if !last {
        hairline(p, rect);
    }
    if cut {
        resp.on_hover_text(&tool.description);
    }
}
