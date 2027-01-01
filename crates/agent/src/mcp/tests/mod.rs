mod addresses;
mod programs;

use std::collections::BTreeMap;
use std::future::Future;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use common::Origin;
use serde_json::{Value, json};
use tokio::runtime::{Builder, Runtime};
use tokio::time::timeout;

use super::*;
use crate::fake::{FakeModel, Reply, TestFolder, mcp};
use crate::provider::{Key, Provider};

const PATIENCE: Duration = Duration::from_secs(30);

#[test]
fn pretends_to_be_a_server() {
    let _ = mcp::pretends();
}

pub fn pretended(kind: &str) -> Place {
    let this = std::env::current_exe().unwrap();
    let args = [
        "--exact",
        "mcp::tests::pretends_to_be_a_server",
        "--nocapture",
    ];
    let env = [(mcp::KIND, kind), ("NOTE", "here")];
    Place::Program {
        command: this.display().to_string(),
        args: args.map(str::to_owned).into(),
        env: env.map(|(n, v)| (n.to_owned(), Key::new(v))).into(),
    }
}

fn runtime() -> Runtime {
    Builder::new_current_thread().enable_all().build().unwrap()
}

fn soon<T>(runtime: &Runtime, work: impl Future<Output = T>) -> T {
    let done = runtime.block_on(async { timeout(PATIENCE, work).await });
    done.expect("it takes too long")
}

fn wanted(place: Place, allowance: Allowance) -> Wanted {
    Wanted {
        definition: Definition {
            name: "notes".into(),
            origin: Origin::Personal,
            place,
        },
        allowance,
    }
}

pub(super) struct Scene {
    pub(super) servers: Servers,
    told: Arc<AtomicUsize>,
    runtime: Runtime,
}

impl Scene {
    fn new(folder: Option<PathBuf>, place: Place, allowance: Allowance) -> Self {
        Self::with(Logins::default(), folder, place, allowance)
    }

    pub(super) fn with(
        logins: Logins,
        folder: Option<PathBuf>,
        place: Place,
        allowance: Allowance,
    ) -> Self {
        let runtime = runtime();
        let told = Arc::new(AtomicUsize::new(0));
        let tell = told.clone();
        let tell = move || {
            tell.fetch_add(1, Ordering::SeqCst);
        };
        let provider = Provider::new().unwrap();
        let servers = Servers::new(folder, &provider, logins, runtime.handle().clone(), tell);
        servers.update(vec![wanted(place, allowance)]);
        Self {
            servers,
            told,
            runtime,
        }
    }

    pub(super) fn server(&self) -> Arc<Server> {
        self.servers.all()[0].clone()
    }

    pub(super) fn started(&self) -> State {
        let server = self.server();
        server.start();
        self.settled(|state| !matches!(state, State::Starting))
    }

    pub(super) fn settled(&self, wanted: impl FnMut(&State) -> bool) -> State {
        let mut news = self.server().news();
        soon(&self.runtime, async {
            news.wait_for(wanted).await.unwrap().clone()
        })
    }

    pub(super) fn names(&self) -> Vec<String> {
        let tools = self.servers.tools();
        tools.iter().map(|tool| tool.name.clone()).collect()
    }

    pub(super) fn call(&self, name: &str, input: &Value) -> Result<Answer, Problem> {
        let tools = self.servers.tools();
        let tool = tools.iter().find(|tool| tool.name == name).unwrap();
        soon(&self.runtime, self.server().call(tool, input))
    }
}

fn said(text: &str) -> Result<Answer, Problem> {
    Ok(Answer {
        text: text.into(),
        failed: false,
        pictures: Vec::new(),
    })
}

const TOOLS: [&str; 5] = ["find_note", "add_note", "learn", "crash", "wait"];

pub(super) fn at(url: String, headers: &[(&str, &str)]) -> Place {
    let headers = headers.iter();
    Place::Address {
        url,
        headers: headers.map(|(n, v)| (n.to_string(), Key::new(v))).collect(),
    }
}
