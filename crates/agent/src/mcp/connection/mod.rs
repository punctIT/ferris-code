pub(super) mod messages;

use std::path::Path;
use std::pin::pin;
use std::sync::Arc;
use std::time::Duration;

use reqwest::Client;
use serde_json::{Value, json};
use tokio::select;
use tokio::sync::{Notify, watch};
use tokio::time::timeout;

use crate::mcp::connection::messages::{LEGACY, MODERN, NO_METHOD, OTHER_VERSION, Refusal};
use crate::mcp::definition::Place;
use crate::mcp::login::Logins;
use crate::mcp::tool::ServedTool;
use crate::mcp::transport::{Line, Problem, Question, encoded};

pub const LONGEST_START: Duration = Duration::from_secs(120);
const LONGEST_LIST: Duration = Duration::from_secs(60);
const LONGEST_CALL: Duration = Duration::from_secs(600);
const FIRST_LOOK: Duration = Duration::from_secs(5);
const MOST_PAGES: usize = 20;
const META: &str = "_meta";
const OTHER_MCP: &str = "It works with a version of MCP that ferris-code doesn't know.";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Era {
    Modern,
    Legacy,
}

pub struct Connection {
    line: Line,
    era: Era,
    pub about: Option<String>,
}

type Greeting = Result<(Era, Option<String>), Problem>;

impl Connection {
    pub async fn open(
        place: &Place,
        folder: Option<&Path>,
        http: &Client,
        logins: &Logins,
    ) -> Result<Self, Problem> {
        let mut line = Line::open(place, folder, http, logins)?;
        let greeting = match greet(&line).await {
            Err(Problem::Closed(_)) => {
                line = Line::open(place, folder, http, logins)?;
                hello(&line).await
            }
            greeting => greeting,
        };
        let (era, about) = greeting?;
        Ok(Self { line, era, about })
    }

    pub fn mirrors_input(&self) -> bool {
        self.era == Era::Modern && !self.line.is_program()
    }

    pub async fn tools(&self) -> Result<Vec<Value>, Problem> {
        let mut found = Vec::new();
        let mut params = json!({});
        for _ in 0..MOST_PAGES {
            let page = self.ask("tools/list", &params, &[], LONGEST_LIST).await;
            let page = match page {
                Err(Problem::Refused(refusal)) if refusal.code == NO_METHOD => break,
                page => page?,
            };
            if let Some(tools) = page["tools"].as_array() {
                found.extend(tools.iter().cloned());
            }
            match page["nextCursor"].as_str() {
                Some(next) if !next.is_empty() => params = json!({ "cursor": next }),
                _ => break,
            }
        }
        Ok(found)
    }

    pub async fn call(&self, tool: &ServedTool, input: &Value) -> Result<Value, Problem> {
        let mut headers = vec![("Mcp-Name".to_owned(), encoded(&tool.name))];
        if self.mirrors_input() {
            headers.extend(tool.mirrored(input));
        }
        let params = json!({ "name": tool.name, "arguments": input });
        self.ask("tools/call", &params, &headers, LONGEST_CALL)
            .await
    }

    async fn ask(
        &self,
        method: &str,
        params: &Value,
        headers: &[(String, String)],
        longest: Duration,
    ) -> Result<Value, Problem> {
        let question = || match self.era {
            Era::Modern => modern(method, params, headers, longest),
            Era::Legacy => Question {
                method,
                params: params.clone(),
                headers: Vec::new(),
                longest,
            },
        };
        match self.line.ask(question()).await {
            Err(Problem::NewTalkNeeded) => {
                hello(&self.line).await?;
                self.line.ask(question()).await
            }
            answer => answer,
        }
    }

    pub fn tools_changed(&self) -> Arc<Notify> {
        self.line.tools_changed()
    }

    pub fn closed(&self) -> Option<watch::Receiver<bool>> {
        self.line.closed()
    }
}

fn who() -> Value {
    json!({ "name": "ferris-code", "version": env!("CARGO_PKG_VERSION") })
}

fn modern<'a>(
    method: &'a str,
    params: &Value,
    headers: &[(String, String)],
    longest: Duration,
) -> Question<'a> {
    let mut params = params.clone();
    params[META] = json!({
        "io.modelcontextprotocol/protocolVersion": MODERN,
        "io.modelcontextprotocol/clientCapabilities": {},
        "io.modelcontextprotocol/clientInfo": who(),
    });
    let mut all = vec![("Mcp-Method".to_owned(), method.to_owned())];
    all.extend_from_slice(headers);
    Question {
        method,
        params,
        headers: all,
        longest,
    }
}

async fn greet(line: &Line) -> Greeting {
    line.agree_on(MODERN);
    let question = modern("server/discover", &json!({}), &[], LONGEST_START);
    let mut finding = pin!(line.ask(question));
    if !line.is_program() {
        return found(line, finding.await).await;
    }
    if let Ok(answer) = timeout(FIRST_LOOK, &mut finding).await {
        return found(line, answer).await;
    }
    let mut greeting = pin!(hello(line));
    select! {
        answer = &mut finding => match answer {
            Ok(_) => found(line, answer).await,
            Err(_) => greeting.await,
        },
        greeted = &mut greeting => match greeted {
            Err(Problem::Refused(_)) => found(line, finding.await).await,
            greeted => greeted,
        },
    }
}

async fn found(line: &Line, answer: Result<Value, Problem>) -> Greeting {
    let knows_an_old_one = |refusal: &Refusal| LEGACY.iter().any(|v| refusal.knows(v));
    match answer {
        Ok(answer) => {
            let versions = answer["supportedVersions"].as_array();
            let has = |version: &str| versions.is_some_and(|all| all.iter().any(|v| v == version));
            if versions.is_none() || has(MODERN) {
                Ok((Era::Modern, about(&answer)))
            } else if LEGACY.iter().any(|version| has(version)) {
                hello(line).await
            } else {
                Err(Problem::Other(OTHER_MCP.into()))
            }
        }
        Err(Problem::Refused(refusal)) if refusal.is_modern() => {
            if refusal.code == OTHER_VERSION && knows_an_old_one(&refusal) {
                hello(line).await
            } else {
                Err(Problem::Refused(refusal))
            }
        }
        Err(Problem::Refused(_) | Problem::Status(_) | Problem::Other(_)) => hello(line).await,
        Err(problem) => Err(problem),
    }
}

async fn hello(line: &Line) -> Greeting {
    line.start_over();
    let answer = line.ask(Question {
        method: "initialize",
        params: json!({
            "protocolVersion": LEGACY[0],
            "capabilities": {},
            "clientInfo": who(),
        }),
        headers: Vec::new(),
        longest: LONGEST_START,
    });
    let answer = answer.await?;
    let version = answer["protocolVersion"].as_str().unwrap_or_default();
    if !LEGACY.contains(&version) {
        return Err(Problem::Other(OTHER_MCP.into()));
    }
    line.agree_on(version);
    let _ = line.tell("notifications/initialized").await;
    Ok((Era::Legacy, about(&answer)))
}

fn about(answer: &Value) -> Option<String> {
    let text = answer["instructions"].as_str()?.trim();
    (!text.is_empty()).then(|| text.to_owned())
}
