use agent::mcp::{Allowance, Place, Server, State};
use common::{McpPlace, McpServer, McpStatus, McpTool};

const LONGEST_DESCRIPTION: usize = 240;

pub fn shown(server: &Server) -> McpServer {
    let definition = &server.definition;
    let text = definition.shown();
    let (place, secrets, wrong) = match &definition.place {
        Place::Program { env, .. } => (McpPlace::Program(text), env.keys(), None),
        Place::Address { headers, .. } => (McpPlace::Address(text), headers.keys(), None),
        Place::Wrong(why) => (
            McpPlace::Program(String::new()),
            Default::default(),
            Some(why),
        ),
    };
    let secrets = secrets.cloned().collect();
    let state = server.state();
    let status = match (server.allowance(), &state) {
        (Allowance::Off, _) => McpStatus::Off,
        _ if wrong.is_some() => McpStatus::Failed {
            why: wrong.cloned().unwrap_or_default(),
            words: Vec::new(),
        },
        (Allowance::Wanted, _) => McpStatus::NeedsYes,
        (Allowance::Given, State::Resting) => McpStatus::Resting,
        (Allowance::Given, State::Starting) => McpStatus::Starting,
        (Allowance::Given, State::Ready(_)) => McpStatus::Ready,
        (Allowance::Given, State::NeedsSignIn) => McpStatus::NeedsSignIn,
        (Allowance::Given, State::SigningIn) => McpStatus::SigningIn,
        (Allowance::Given, State::Failed { why, words }) => McpStatus::Failed {
            why: why.clone(),
            words: words.clone(),
        },
    };
    let tools = server.tools().into_iter().map(|tool| McpTool {
        name: tool.name.clone(),
        description: first_words(&tool.description),
        only_reads: tool.only_reads,
    });
    McpServer {
        name: definition.name.clone(),
        origin: definition.origin,
        place,
        secrets,
        status,
        signed_in: server.is_signed_in(),
        tools: tools.collect(),
    }
}

fn first_words(description: &str) -> String {
    let words = description.split_whitespace().collect::<Vec<_>>().join(" ");
    match words.char_indices().nth(LONGEST_DESCRIPTION) {
        Some((end, _)) => format!("{}…", words[..end].trim_end()),
        None => words,
    }
}
