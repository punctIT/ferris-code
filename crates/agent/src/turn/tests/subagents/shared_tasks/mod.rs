mod taking_tasks;
mod with_the_main_agent;

use common::{Correspondent, PermissionMode, TeamTask, TeamTaskState};

use crate::subagent::{Crew as Members, OwnAgents};
use crate::turn::tests::conversation::user_messages::says;
use crate::turn::tests::project::changing::{Bench, write};
use crate::turn::tests::subagents::running::{
    Assistant, errand, leading, reports, results, tools_in,
};
use crate::turn::tests::*;

use TeamTaskState::{Done as Ended, Failed, Free, Waits};

fn share(input: Value) -> (&'static str, Value) {
    ("share_tasks", input)
}

fn told(task: &str) -> String {
    format!("and say why.]\\n{task}")
}

fn list(person: &Person) -> Vec<TeamTask> {
    let mut list = Vec::new();
    let hired = person.crew.hired.lock().unwrap();
    let mut seen = person.seen();
    for assistant in hired.iter() {
        seen.extend(assistant.seen.lock().unwrap().clone());
    }
    let changes = seen.into_iter().filter_map(|progress| match progress {
        Progress::Shared(change) => Some(change),
        _ => None,
    });
    let mut changes: Vec<_> = changes.collect();
    let how_far = |task: &TeamTask| task.state as usize;
    changes.sort_by_key(|change| change.tasks.iter().map(how_far).max());
    for change in changes {
        change.apply(&mut list);
    }
    list
}

fn states(person: &Person) -> Vec<TeamTaskState> {
    list(person).iter().map(|task| task.state).collect()
}

fn names(person: &Person) -> Vec<String> {
    let hired = person.crew.hired.lock().unwrap();
    hired.iter().map(|a| a.title().to_owned()).collect()
}

fn tasks_of(assistant: &Assistant) -> Vec<String> {
    let seen = assistant.seen.lock().unwrap().clone().into_iter();
    let tasks = seen.filter_map(|progress| match progress {
        Progress::Read(letter) if letter.from == Correspondent::Main => Some(letter.text),
        _ => None,
    });
    tasks.collect()
}

fn soon(reply: Reply) -> Reply {
    reply.slowly(Duration::from_millis(40))
}
