use std::io::{self, BufRead, Write};
use std::net::TcpListener;
use std::time::Duration;
use std::{env, thread};

use serde_json::{Value, json};

use crate::fake::Reply;

pub const KIND: &str = "FERRIS_CODE_FAKE_MCP";

const MODERN: &str = "2026-07-28";
const LEGACY: &str = "2025-06-18";

#[must_use]
pub fn pretends() -> bool {
    let Ok(kind) = env::var(KIND) else {
        return false;
    };
    serve(&kind);
    true
}

fn serve(kind: &str) {
    println!("Starting the server…");
    eprintln!("cannot find the settings, going on without them");
    if kind == "broken" {
        std::process::exit(3);
    }
    let mut server = FakeMcp::new(kind);
    for line in io::stdin().lock().lines() {
        let Ok(line) = line else {
            break;
        };
        let Ok(message) = serde_json::from_str(&line) else {
            continue;
        };
        for said in server.hear(&message) {
            let mut out = io::stdout().lock();
            let _ = writeln!(out, "{said}");
            let _ = out.flush();
        }
        if server.leaves {
            return;
        }
    }
}

pub fn online(kind: &str) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").expect("a free port");
    let port = listener.local_addr().expect("an address").port();
    let mut server = FakeMcp::new(kind);
    thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let Ok(asked) = super::read(&stream) else {
                continue;
            };
            let message = serde_json::from_str(&asked.body).unwrap_or_default();
            let said = server.hear(&message).into_iter().next();
            let reply = match said {
                Some(said) => {
                    Reply::status(200, &said.to_string()).header("content-type: application/json")
                }
                None => Reply::status(202, ""),
            };
            let _ = super::answer(&stream, &reply);
        }
    });
    format!("http://127.0.0.1:{port}/mcp")
}

pub struct FakeMcp {
    kind: String,
    greeted: bool,
    more_tools: bool,
    leaves: bool,
}

impl FakeMcp {
    pub fn new(kind: &str) -> Self {
        Self {
            kind: kind.into(),
            greeted: false,
            more_tools: false,
            leaves: false,
        }
    }

    pub fn hear(&mut self, message: &Value) -> Vec<Value> {
        let method = message["method"].as_str().unwrap_or_default();
        let id = &message["id"];
        if self.kind == "strict" && !self.greeted && method != "initialize" {
            self.leaves = true;
            return Vec::new();
        }
        if id.is_null() || method.is_empty() {
            return Vec::new();
        }
        let modern = self.kind == "modern";
        let answer = match method {
            "server/discover" if modern => Ok(json!({
                "resultType": "complete",
                "supportedVersions": [MODERN],
                "capabilities": { "tools": {} },
                "instructions": "Say hello first.",
            })),
            "server/discover" if self.kind == "silent" => return Vec::new(),
            "initialize" if !modern => {
                self.greeted = true;
                Ok(json!({
                    "protocolVersion": LEGACY,
                    "capabilities": { "tools": { "listChanged": true } },
                    "serverInfo": { "name": "fake", "version": "1" },
                }))
            }
            _ if modern && message["params"]["_meta"].is_null() => Err("No _meta"),
            _ if !modern && !self.greeted => Err("Not greeted"),
            "tools/list" => Ok(self.tools(&message["params"]["cursor"])),
            "tools/call" => {
                let answer = self.call(&message["params"]);
                if self.leaves {
                    return Vec::new();
                }
                Ok(answer)
            }
            _ => Err("Method not found"),
        };
        let mut said = vec![match answer {
            Ok(result) => json!({ "jsonrpc": "2.0", "id": id, "result": result }),
            Err(why) => {
                let error = json!({ "code": -32601, "message": why });
                json!({ "jsonrpc": "2.0", "id": id, "error": error })
            }
        }];
        if message["params"]["name"] == "learn" {
            let changed = "notifications/tools/list_changed";
            said.push(json!({ "jsonrpc": "2.0", "method": changed }));
        }
        said
    }

    fn tools(&self, cursor: &Value) -> Value {
        let tool = |name: &str, about: &str, reads: bool| {
            json!({
                "name": name,
                "description": about,
                "inputSchema": {
                    "type": "object",
                    "properties": { "text": { "type": "string" } },
                },
                "annotations": { "readOnlyHint": reads },
            })
        };
        if *cursor == "more" {
            let mut tools = vec![
                tool("learn", "Learns to shout", false),
                tool("crash", "Stops the server", false),
                tool("wait", "Waits for a long time", false),
            ];
            if self.more_tools {
                tools.push(tool("shout", "Shouts a text", false));
            }
            return json!({ "tools": tools });
        }
        let tools = [
            tool("find_note", "Looks for a note", true),
            tool("add_note", "Writes a new note", false),
        ];
        json!({ "tools": tools, "nextCursor": "more" })
    }

    fn call(&mut self, params: &Value) -> Value {
        let text = params["arguments"]["text"].as_str().unwrap_or_default();
        let said = match params["name"].as_str().unwrap_or_default() {
            "find_note" => format!("Found: {text} in {}", self.place()),
            "add_note" if text.is_empty() => {
                let why = json!([{ "type": "text", "text": "A note needs a text." }]);
                return json!({ "content": why, "isError": true });
            }
            "add_note" => format!("Added: {text}"),
            "learn" => {
                self.more_tools = true;
                "Learned".into()
            }
            "crash" => {
                self.leaves = true;
                String::new()
            }
            "wait" => {
                thread::sleep(Duration::from_secs(30));
                "Waited".into()
            }
            other => format!("There is no {other}"),
        };
        json!({ "content": [{ "type": "text", "text": said }] })
    }

    fn place(&self) -> String {
        let folder = env::current_dir().unwrap_or_default();
        let name = folder.file_name().unwrap_or_default();
        let note = env::var("NOTE").unwrap_or_default();
        format!("{} {note}", name.to_string_lossy())
    }
}
