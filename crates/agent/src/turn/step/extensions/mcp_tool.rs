use common::{ToolCall, ToolKind, ToolOutput, ToolStatus};
use serde_json::Value;

use crate::mcp::{ServedTool, shown_input};
use crate::prompts::markdown::shorten;
use crate::tools::{Report, in_one_line};
use crate::turn::step::tool_card::{Card, Yes};
use crate::turn::step::{Desk, Done, apart};
use crate::turn::{Host, Progress};

const MOST_LINES: usize = 400;

impl<H: Host> Desk<'_, H> {
    pub(in crate::turn::step) fn find_served(&self, words: &str) -> Done {
        self.host.report(Progress::ToolStarted(ToolCall {
            kind: ToolKind::Mcp,
            target: format!("looks for: {}", in_one_line(words)),
            status: ToolStatus::Passed,
            note: None,
            output: ToolOutput::None,
        }));
        Done::well(self.tools.offer().search(words, self.most_bytes))
    }

    pub(in crate::turn::step) async fn use_served(&self, tool: &ServedTool, input: &Value) -> Done {
        let permissions = &self.tools.kit.permissions;
        let mut card = Card::new(ToolKind::Mcp, tool.title(), self.host);
        let given = shown_input(input);
        let preview = ToolOutput::Text(given.clone());
        let verdict = permissions.serve(tool);
        match card.agree(verdict, tool.title(), preview).await {
            Ok(Yes::InSession | Yes::Always) => permissions.always_allow_served(tool),
            Ok(Yes::ByRule | Yes::Once) => {}
            Err(done) => return done,
        }
        card.show(ToolStatus::Running);
        let servers = &self.tools.servers;
        let answer = match servers.named(&tool.server) {
            Some(server) => server.call(tool, input).await,
            None => return card.finish(Report::failed("This MCP server was removed.")),
        };
        let (text, failed, shown) = match answer {
            Ok(answer) => (answer.text, answer.failed, answer.pictures),
            Err(problem) => (problem.to_string(), true, Vec::new()),
        };
        let (album, name) = (self.tools.kit.album.clone(), tool.title());
        let pictures = apart(move || {
            let kept = shown.iter().map(|bytes| album.keep(&name, bytes));
            Ok(kept.filter_map(Result::ok).collect::<Vec<_>>())
        });
        let pictures = pictures.await.unwrap_or_default();
        let mut lines = given;
        if !lines.is_empty() {
            lines.push(String::new());
        }
        lines.extend(text.lines().take(MOST_LINES).map(str::to_owned));
        card.finish(Report {
            content: shorten(&text, self.most_bytes),
            failed,
            note: None,
            output: match pictures.first() {
                Some(picture) if text.is_empty() => ToolOutput::Picture(picture.clone()),
                _ => ToolOutput::Text(lines),
            },
            pictures,
        })
    }
}
