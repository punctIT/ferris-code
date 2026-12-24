use std::sync::Arc;
use std::time::Duration;

use common::{ToolKind, ToolOutput, ToolStatus};
use tokio::time::{Instant, timeout_at};

use crate::mcp::{Server, State};
use crate::provider::ChatMessage;
use crate::tools::{Report, Toolbox};
use crate::turn::Host;
use crate::turn::step::tool_card::{Card, Yes};

const PATIENCE: Duration = Duration::from_secs(20);
const SIGN_IN: &str = "It needs you to sign in. You can do that in Settings, under MCP servers.";

pub(in crate::turn) async fn connect<H: Host>(
    tools: &Toolbox,
    history: &mut [ChatMessage],
    host: &H,
) {
    if tools.talks_to_the_user() && !tools.only_looks() {
        start(tools, host).await;
    }
    if let Some(about) = tools.about_servers()
        && let Some(ChatMessage::System { content }) = history.first_mut()
    {
        *content += &format!("\n\n{about}");
    }
}

async fn start<H: Host>(tools: &Toolbox, host: &H) {
    let mut servers = tools.servers.all();
    servers.retain(|server| match server.state() {
        State::Resting | State::Starting => true,
        State::NeedsSignIn => server.is_signed_in(),
        _ => false,
    });
    for server in &servers {
        server.start();
    }
    let end = Instant::now() + PATIENCE;
    for server in &servers {
        let name = server.definition.name.clone();
        let mut card = Card::new(ToolKind::Connect, name, host);
        let mut end = end;
        if server.has_to_ask() {
            let verdict = tools.kit.permissions.start_server();
            let what = server.definition.whole();
            match card.agree(verdict, what, ToolOutput::None).await {
                Ok(Yes::ByRule | Yes::Once | Yes::InSession | Yes::Always) => {
                    server.allow_for_now();
                    server.start();
                }
                Err(_) => {
                    server.refuse_for_now();
                    continue;
                }
            }
            end = Instant::now() + PATIENCE;
        } else if matches!(server.state(), State::Resting) {
            continue;
        }
        card.show(ToolStatus::Running);
        let state = settled(server, end).await;
        card.finish(report(&state));
    }
}

async fn settled(server: &Arc<Server>, end: Instant) -> State {
    let mut news = server.news();
    let settled = news.wait_for(|state| !matches!(state, State::Starting));
    match timeout_at(end, settled).await {
        Ok(Ok(state)) => state.clone(),
        Ok(Err(_)) | Err(_) => server.state(),
    }
}

fn report(state: &State) -> Report {
    let well = |note: String| Report {
        content: String::new(),
        failed: false,
        note: Some(note),
        pictures: Vec::new(),
        output: ToolOutput::None,
    };
    match state {
        State::Ready(ready) => well(match ready.tools.len() {
            1 => "1 tool".into(),
            count => format!("{count} tools"),
        }),
        State::Starting => well("Still starting".into()),
        State::Resting => Report::failed("It stopped by itself."),
        State::NeedsSignIn | State::SigningIn => Report::failed(SIGN_IN),
        State::Failed { why, words } => {
            let mut lines = vec![why.clone()];
            lines.extend_from_slice(words);
            Report {
                pictures: Vec::new(),
                output: ToolOutput::Text(lines),
                ..Report::failed(why.as_str())
            }
        }
    }
}
