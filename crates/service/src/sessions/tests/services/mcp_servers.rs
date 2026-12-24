use agent::fake::mcp;
use common::{Concern, McpDraft, McpPlace, McpSecret, McpServer, McpStatus, Origin};
use serde_json::json;

use crate::sessions::tests::project::changing::Work;
use crate::sessions::tests::*;

#[test]
fn pretends_to_be_a_server() {
    let _ = mcp::pretends();
}

fn command() -> String {
    let this = std::env::current_exe().unwrap();
    let name = "sessions::tests::services::mcp_servers::pretends_to_be_a_server";
    format!("\"{}\" --exact {name} --nocapture", this.display())
}

fn draft(name: &str, place: McpPlace, kind: &str) -> McpDraft {
    let secret = |name: &str, value: &str| McpSecret {
        name: name.into(),
        value: Some(value.into()),
    };
    McpDraft {
        instead_of: None,
        name: name.into(),
        place,
        key: None,
        secrets: vec![secret(mcp::KIND, kind), secret("NOTE", "hunter2")],
    }
}

impl App {
    #[track_caller]
    fn servers_until(
        &self,
        folder: Option<&str>,
        mut wanted: impl FnMut(&[McpServer]) -> bool,
    ) -> Vec<McpServer> {
        self.wait_for(|event| match event {
            ServerEvent::McpServers {
                folder: of,
                servers,
            } => (of.as_deref() == folder && wanted(&servers)).then_some(servers),
            _ => None,
        })
    }

    fn switch(&self, folder: Option<&str>, name: &str, on: bool) {
        self.ask(ClientRequest::SwitchMcpServer {
            folder: folder.map(str::to_owned),
            name: name.into(),
            on,
        });
    }
}

fn all_are(status: McpStatus) -> impl Fn(&[McpServer]) -> bool {
    move |servers| !servers.is_empty() && servers.iter().all(|s| s.status == status)
}

#[test]
fn a_server_added_by_hand_starts_and_comes_back_after_a_restart() {
    let test = TestFolder::new("serving-own");
    let keys = MemoryKeys::default();
    let app = App::start(test.path().into(), &keys);
    app.ask(ClientRequest::ReadMcpServers(None));
    app.servers_until(None, <[_]>::is_empty);
    let local = draft("notes", McpPlace::Program(command()), "modern");
    let link = McpDraft {
        secrets: Vec::new(),
        ..draft("web", McpPlace::Address(mcp::online("legacy")), "")
    };
    for draft in [local.clone(), link] {
        app.ask(ClientRequest::SaveMcpServer {
            folder: None,
            draft,
        });
    }
    let ready = app.servers_until(None, |servers| {
        servers.len() == 2 && all_are(McpStatus::Ready)(servers)
    });
    let tools: Vec<_> = ready.iter().map(|server| server.tools.len()).collect();
    assert_eq!(tools, [5, 5]);
    assert_eq!(ready[0].secrets, [mcp::KIND, "NOTE"]);
    assert!(ready[0].tools[0].only_reads && !ready[0].tools[1].only_reads);
    app.ask(ClientRequest::SaveMcpServer {
        folder: None,
        draft: local,
    });
    let problem = app.wait_for(|event| match event {
        ServerEvent::McpServerRefused(problem) => Some(problem),
        _ => None,
    });
    assert_eq!(problem, "You already have a server named notes.");
    app.switch(None, "web", false);
    app.servers_until(None, |servers| servers[1].status == McpStatus::Off);
    app.quit();

    let app = App::start(test.path().into(), &keys);
    app.ask(ClientRequest::ReadMcpServers(None));
    let back = app.servers_until(None, |servers| servers.len() == 2);
    assert_eq!(back[0].status, McpStatus::Resting);
    assert_eq!(back[1].status, McpStatus::Off);
    app.ask(ClientRequest::StartMcpServer {
        folder: None,
        name: "notes".into(),
    });
    app.servers_until(None, |servers| servers[0].status == McpStatus::Ready);
    app.ask(ClientRequest::RemoveMcpServer("notes".into()));
    app.servers_until(None, |servers| servers.len() == 1);
    app.quit();
}

fn project_with_a_server(work: &Work) -> String {
    let this = std::env::current_exe().unwrap();
    let args = [
        "--exact",
        "sessions::tests::services::mcp_servers::pretends_to_be_a_server",
        "--nocapture",
    ];
    let server = json!({ "command": this, "args": args, "env": { mcp::KIND: "modern" } });
    let file = json!({ "mcpServers": { "notes": server } });
    work.folder.write("app/.mcp.json", &file.to_string());
    work.folder.path().join("app").display().to_string()
}

fn add(text: &str) -> Reply {
    Reply::calls(&[], &[("mcp__notes__add_note", json!({ "text": text }))])
}

#[test]
fn a_server_of_the_project_asks_once_when_it_is_always_allowed() {
    let replies = vec![
        add("milk"),
        Reply::answer(&["Added"]),
        add("eggs"),
        Reply::answer(&["Again"]),
    ];
    let work = Work::new("serving-project", replies);
    let folder = project_with_a_server(&work);
    work.app
        .ask(ClientRequest::ReadMcpServers(Some(folder.clone())));
    let waiting = work.app.servers_until(Some(&folder), |s| !s.is_empty());
    assert_eq!(waiting[0].status, McpStatus::NeedsYes);
    assert_eq!(waiting[0].origin, Origin::Project);
    work.say(PermissionMode::AskBeforeEdits);
    assert_eq!(work.reply(AskReply::AllowAlways), Concern::StartsServer);
    assert_eq!(work.reply(AskReply::AllowAlways), Concern::UsesServer);
    work.app.wait_until(Activity::Done);
    let work = work.start_again();
    work.say(PermissionMode::AskBeforeEdits);
    work.app.wait_until(Activity::Done);
    let messages = work.app.messages(work.session);
    use ToolStatus::Passed;
    let expected = [
        ("notes".to_owned(), Passed),
        ("notes: add_note".to_owned(), Passed),
    ];
    assert_eq!(tools(&messages), [expected.clone(), expected].concat());
    work.app
        .ask(ClientRequest::ReadMcpServers(Some(folder.clone())));
    let ready = work
        .app
        .servers_until(Some(&folder), all_are(McpStatus::Ready));
    assert_eq!(ready[0].tools.len(), 5);
    work.app.switch(Some(&folder), "notes", false);
    work.app
        .servers_until(Some(&folder), all_are(McpStatus::Off));
    work.app.quit();
}

#[test]
fn a_folder_that_is_not_trusted_starts_nothing() {
    let test = TestFolder::new("serving-untrusted");
    test.write("app/.mcp.json", r#"{"notes": {"command": "node"}}"#);
    let folder = test.path().join("app").display().to_string();
    let app = App::start(test.path().join("data"), &MemoryKeys::default());
    app.ask(ClientRequest::ReadMcpServers(Some(folder.clone())));
    app.servers_until(Some(&folder), <[_]>::is_empty);
    app.ask(ClientRequest::TrustFolder(folder.clone()));
    app.ask(ClientRequest::ReadMcpServers(Some(folder.clone())));
    app.servers_until(Some(&folder), all_are(McpStatus::NeedsYes));
    app.switch(Some(&folder), "notes", false);
    app.servers_until(Some(&folder), all_are(McpStatus::Off));
    app.quit();
}

#[test]
fn a_site_that_is_always_allowed_is_not_asked_about_again() {
    let open = |page: &str| {
        let input = json!({ "address": format!("https://docs.site.invalid/{page}") });
        Reply::calls(&[], &[("read_web_page", input)])
    };
    let done = || Reply::answer(&["Done"]);
    let replies = vec![open("a"), done(), open("b"), done()];
    let work = Work::new("serving-sites", replies);
    work.say(PermissionMode::AskBeforeEdits);
    assert_eq!(work.reply(AskReply::AllowAlways), Concern::OpensSite);
    work.app.wait_until(Activity::Done);
    let work = work.start_again();
    work.say(PermissionMode::AskBeforeEdits);
    work.app.wait_until(Activity::Done);
    let expected = ["a", "b"].map(|page| {
        let target = format!("docs.site.invalid/{page}");
        (target, ToolStatus::Failed)
    });
    assert_eq!(tools(&work.app.messages(work.session)), expected);
    let kept = work.folder.path().join("data/allowed-sites.toml");
    let kept = std::fs::read_to_string(kept).unwrap();
    assert!(kept.contains("docs.site.invalid") && !kept.contains("https"));
    work.app.quit();
}
