use std::time::Duration;

use common::{McpServer, McpStatus};
use eframe::egui::Ui;

use crate::state::store::OpenSession;
use crate::state::{Action, DetailsList, McpPage};
use crate::ui::theme;
use crate::views::ViewContext;
use crate::views::details::entry::{Clicked, Entry};
use crate::views::details::more::More;
use crate::views::details::section::section;
use crate::views::settings::mcp::{mark, words};

pub(super) fn servers(ui: &mut Ui, cx: &mut ViewContext<'_>, open: &OpenSession) {
    let Some(workspace) = &open.summary.workspace else {
        return;
    };
    let servers = cx.store.servers(Some(&workspace.folder));
    let list = DetailsList::Servers;
    section(ui, cx, list, &summary(servers), |ui, cx| {
        let more = More::new(list, open.summary.id, servers.len());
        for server in &servers[..more.shown(ui)] {
            row(ui, cx, server);
        }
        more.show(ui);
        if servers.iter().any(|s| s.status == McpStatus::Starting) {
            ui.ctx().request_repaint_after(Duration::from_millis(500));
        }
    });
}

fn summary(servers: &[McpServer]) -> String {
    let has = |status: McpStatus| servers.iter().any(|server| server.status == status);
    let ready = servers.iter().filter(|s| s.status == McpStatus::Ready);
    let failed = |s: &McpServer| matches!(s.status, McpStatus::Failed { .. });
    match ready.count() {
        _ if servers.is_empty() => "none".to_owned(),
        _ if has(McpStatus::NeedsYes) => "asks you".to_owned(),
        _ if has(McpStatus::Starting) => "starting".to_owned(),
        0 if servers.iter().any(failed) => "failed".to_owned(),
        0 => "not started".to_owned(),
        count => format!("{count} connected"),
    }
}

fn row(ui: &mut Ui, cx: &mut ViewContext<'_>, server: &McpServer) {
    let words = words(server);
    let detail = match &server.status {
        McpStatus::Failed { why, .. } => (why.as_str(), theme::sans(12.0)),
        _ => (server.place.text(), theme::mono(11.5)),
    };
    let entry = Entry {
        title: (&server.name, theme::sans(13.5)),
        detail: Some(detail),
        status: (&words.short, words.tint),
        can_stop: false,
        hint: "Show its tools and settings",
    };
    let clicked = entry.show(ui, |p, at| mark(p, cx, &server.status, at));
    if let Some(Clicked::Open) = clicked {
        cx.act(Action::ShowMcp(McpPage::Server(server.name.clone())));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use common::{McpPlace, Origin};

    #[test]
    fn the_title_says_what_matters_most() {
        let with = |all: &[McpStatus]| {
            let servers = all.iter().map(|status| McpServer {
                name: "x".into(),
                origin: Origin::Project,
                place: McpPlace::Program("x".into()),
                secrets: Vec::new(),
                status: status.clone(),
                tools: Vec::new(),
            });
            summary(&servers.collect::<Vec<_>>())
        };
        use McpStatus::{NeedsYes, Off, Ready, Resting, Starting};
        let failed = McpStatus::Failed {
            why: String::new(),
            words: Vec::new(),
        };
        assert_eq!(with(&[]), "none");
        assert_eq!(with(&[Off, Resting]), "not started");
        assert_eq!(with(&[Ready, NeedsYes]), "asks you");
        assert_eq!(with(&[Ready, Starting]), "starting");
        assert_eq!(with(&[Ready, failed.clone(), Ready]), "2 connected");
        assert_eq!(with(&[Off, failed]), "failed");
    }
}
