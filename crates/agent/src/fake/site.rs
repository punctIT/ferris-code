use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;

use base64::Engine;
use base64::prelude::BASE64_URL_SAFE_NO_PAD;
use reqwest::Url;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::fake::mcp::FakeMcp;
use crate::fake::{Asked, Reply};

const JSON: &str = "content-type: application/json";

#[derive(Clone)]
pub struct FakeSite {
    origin: String,
    inside: Arc<Mutex<Inside>>,
}

struct Inside {
    mcp: FakeMcp,
    passes: usize,
    knows: bool,
    remembers: bool,
    lasts: u64,
    scope: String,
    challenge: String,
    asked: Vec<Asked>,
}

pub(super) fn pairs(query: &str) -> BTreeMap<String, String> {
    let url = Url::parse(&format!("http://form/?{query}")).expect("a query");
    url.query_pairs().into_owned().collect()
}

pub(super) fn json_reply(status: u16, body: &Value) -> Reply {
    Reply::status(status, &body.to_string()).header(JSON)
}

impl FakeSite {
    pub fn start(kind: &str) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").expect("a free port");
        let port = listener.local_addr().expect("an address").port();
        let site = Self {
            origin: format!("http://127.0.0.1:{port}"),
            inside: Arc::new(Mutex::new(Inside {
                mcp: FakeMcp::new(kind),
                passes: 0,
                knows: false,
                remembers: false,
                lasts: 3600,
                scope: "read".into(),
                challenge: String::new(),
                asked: Vec::new(),
            })),
        };
        let here = site.clone();
        thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                if let Ok(asked) = super::read(&stream) {
                    let reply = here.reply(asked);
                    let _ = super::answer(&stream, &reply);
                }
            }
        });
        site
    }

    fn inside(&self) -> MutexGuard<'_, Inside> {
        self.inside.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn server(&self) -> String {
        format!("{}/mcp", self.origin)
    }

    pub fn asked(&self, path: &str) -> Vec<Asked> {
        let asked = self.inside().asked.clone();
        asked.into_iter().filter(|a| a.path == path).collect()
    }

    pub fn end_the_pass(&self) {
        self.inside().knows = false;
    }

    pub fn forget_everyone(&self) {
        let mut inside = self.inside();
        (inside.knows, inside.remembers) = (false, false);
    }

    pub fn give_short_passes(&self) {
        self.inside().lasts = 1;
    }

    pub fn want_more(&self, scope: &str) {
        self.inside().scope = scope.into();
    }

    pub fn let_in(&self, page: &str) -> String {
        let page = Url::parse(page).expect("a page");
        let given = pairs(page.query().unwrap_or_default());
        self.inside().challenge.clone_from(&given["code_challenge"]);
        let issuer = format!("{}/site", self.origin);
        let answer = [
            ("code", "c0de"),
            ("state", &given["state"]),
            ("iss", &issuer),
        ];
        go_back(&given["redirect_uri"], &answer)
    }

    pub fn turn_away(&self, page: &str) -> String {
        let page = Url::parse(page).expect("a page");
        let given = pairs(page.query().unwrap_or_default());
        let answer = [("error", "access_denied"), ("state", &given["state"])];
        go_back(&given["redirect_uri"], &answer)
    }

    fn reply(&self, asked: Asked) -> Reply {
        let origin = &self.origin;
        let mut inside = self.inside();
        inside.asked.push(asked.clone());
        match asked.path.as_str() {
            "/mcp" => inside.serve(&asked, origin),
            "/about" => json_reply(
                200,
                &json!({
                    "resource": format!("{origin}/mcp"),
                    "authorization_servers": [format!("{origin}/site")],
                    "scopes_supported": ["read"],
                }),
            ),
            "/.well-known/oauth-authorization-server/site" => json_reply(
                200,
                &json!({
                    "issuer": format!("{origin}/site"),
                    "authorization_endpoint": format!("{origin}/site/sign-in?lang=en"),
                    "token_endpoint": format!("{origin}/site/token"),
                    "registration_endpoint": format!("{origin}/site/register"),
                    "revocation_endpoint": format!("{origin}/site/revoke"),
                    "response_types_supported": ["code"],
                    "code_challenge_methods_supported": ["S256"],
                    "token_endpoint_auth_methods_supported": ["none"],
                    "authorization_response_iss_parameter_supported": true,
                }),
            ),
            "/site/register" => json_reply(201, &json!({ "client_id": "app-1" })),
            "/site/token" => inside.trade(&pairs(&asked.body)),
            "/site/revoke" => {
                (inside.knows, inside.remembers) = (false, false);
                Reply::status(200, "")
            }
            _ => Reply::status(404, ""),
        }
    }
}

impl Inside {
    fn serve(&mut self, asked: &Asked, origin: &str) -> Reply {
        let pass = format!("Bearer pass-{}", self.passes);
        let about = format!("resource_metadata=\"{origin}/about\"");
        if !self.knows || asked.header("authorization") != Some(&pass) {
            return Reply::status(401, "").header(&format!("www-authenticate: Bearer {about}"));
        }
        let message: Value = serde_json::from_str(&asked.body).unwrap_or_default();
        if self.scope != "read" && message["method"] == "tools/call" {
            let more = format!("error=\"insufficient_scope\", scope=\"{}\"", self.scope);
            let header = format!("www-authenticate: Bearer {more}, {about}");
            return Reply::status(403, "").header(&header);
        }
        match self.mcp.hear(&message).into_iter().next() {
            Some(said) => json_reply(200, &said),
            None => Reply::status(202, ""),
        }
    }

    fn trade(&mut self, given: &BTreeMap<String, String>) -> Reply {
        let has = |name: &str, value: &str| given.get(name).is_some_and(|known| known == value);
        let proof = given.get("code_verifier").map(Sha256::digest);
        let proof = proof.map(|proof| BASE64_URL_SAFE_NO_PAD.encode(proof));
        let known = match given.get("grant_type").map(String::as_str) {
            Some("authorization_code") => {
                has("code", "c0de") && proof.as_ref() == Some(&self.challenge)
            }
            Some("refresh_token") => {
                self.remembers && has("refresh_token", &format!("again-{}", self.passes))
            }
            _ => false,
        };
        if !known || !has("client_id", "app-1") {
            let why = json!({ "error": "invalid_grant", "error_description": "Not known" });
            return json_reply(400, &why);
        }
        self.passes += 1;
        (self.knows, self.remembers) = (true, true);
        self.scope = "read".into();
        json_reply(
            200,
            &json!({
                "access_token": format!("pass-{}", self.passes),
                "refresh_token": format!("again-{}", self.passes),
                "token_type": "Bearer",
                "expires_in": self.lasts,
            }),
        )
    }
}

pub(super) fn go_back(address: &str, answer: &[(&str, &str)]) -> String {
    let url = Url::parse_with_params(address, answer).expect("an address");
    let port = url.port().expect("a port");
    let place = format!("{}?{}", url.path(), url.query().unwrap_or_default());
    let mut page = String::new();
    let mut stream = TcpStream::connect(("127.0.0.1", port)).expect("somebody waits");
    write!(stream, "GET {place} HTTP/1.1\r\nhost: 127.0.0.1\r\n\r\n").expect("it listens");
    stream.read_to_string(&mut page).expect("it answers");
    page
}
