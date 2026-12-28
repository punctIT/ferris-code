mod between_agents;
mod with_the_user;

use common::Correspondent;

use crate::turn::tests::project::changing::Bench;
use crate::turn::tests::subagents::running::{
    Assistant, asked_of, asked_to, errand, leading, reports, results, slowly, tools_in,
};
use crate::turn::tests::*;

const WRITE: &str = "Write the sum";
const TEST: &str = "Test the sum";
const LOOK: &str = "Find the sum";

fn tell(to: &str, text: &str) -> (&'static str, Value) {
    ("tell_agent", json!({ "to": to, "text": text }))
}

fn soon(reply: Reply, pause: u64) -> Reply {
    reply.slowly(Duration::from_millis(pause))
}

fn messages(model: &FakeModel, request: usize) -> Vec<Value> {
    let body = body(model, request);
    body["messages"].as_array().unwrap().clone()
}

fn hired(person: &Person, title: &str) -> Assistant {
    let hired = person.crew.hired.lock().unwrap();
    hired.iter().find(|a| a.title() == title).unwrap().clone()
}

fn read_by(assistant: &Assistant) -> Vec<Letter> {
    let seen = assistant.seen.lock().unwrap().clone().into_iter();
    let read = seen.filter_map(|progress| match progress {
        Progress::Read(letter) => Some(letter),
        _ => None,
    });
    read.collect()
}
