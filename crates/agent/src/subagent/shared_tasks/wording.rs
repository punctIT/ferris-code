use common::{TeamTask, TeamTaskState};

use crate::prompts::markdown::shorten;
use crate::tools::clip;

const FAILED: &str = "failed";
const LONGEST_LABEL: usize = 100;
const MOST_LEFT: usize = 12;
const LEAST_OF_EACH: usize = 160;

const FOR_ALL: &str = "You take tasks from a list that you share with other agents. The app gives you one at a time, the first right after this. Do only that one, then end with what came out of it, in a few sentences: the next one comes then, until none is left.";
const HOW: &str = "If it can't be done, begin your last words with FAILED and say why.";
const NOBODY: &str =
    "[This comes from the app, not from the user: nobody works on the shared list any more.]";
const DONE: &str = "[This comes from the app, not from the user: the agents are done with the shared list. Tell the user what matters.]";
const SO_FAR: &str = "[This comes from the app, not from the user: what came out of the shared list so far. The agents go on with the rest.]";

pub fn at_first(about: Option<&str>) -> String {
    let about = about.map(|about| format!("\n\n{about}"));
    format!("{FOR_ALL}{}", about.unwrap_or_default())
}

pub fn says_failed(said: &str) -> bool {
    let said = said.trim_start_matches(|c: char| !c.is_alphanumeric());
    let start = said.get(..FAILED.len());
    start.is_some_and(|start| start.eq_ignore_ascii_case(FAILED))
}

pub fn for_worker(tasks: &[TeamTask], number: u32, most_bytes: usize) -> String {
    let find = |number: u32| tasks.iter().find(|task| task.number == number);
    let Some(task) = find(number) else {
        return String::new();
    };
    let before: Vec<&TeamTask> = task.after.iter().filter_map(|n| find(*n)).collect();
    let share = most_bytes / 2 / before.len().max(1);
    let mut whole = format!(
        "[Task {number} of {}, yours alone. {HOW}]\n{}",
        tasks.len(),
        task.text
    );
    for task in before {
        whole += &format!("\n\n[{}]\n{}", who_did(task), result_of(task, share));
    }
    whole
}

fn who_did(task: &TeamTask) -> String {
    let who = task.who.as_deref().unwrap_or("an agent");
    let label = clip(task.label(), LONGEST_LABEL);
    format!("Task {}, \"{label}\", was done by \"{who}\"", task.number)
}

fn result_of(task: &TeamTask, most_bytes: usize) -> String {
    let result = task
        .result
        .as_deref()
        .unwrap_or("It said nothing about it.");
    shorten(result, most_bytes)
}

pub fn news(over: &[&TeamTask], left: &[&TeamTask], is_over: bool, most_bytes: usize) -> String {
    let mut whole = String::from(match is_over {
        true if over.is_empty() => NOBODY,
        true => DONE,
        false => SO_FAR,
    });
    let share = (most_bytes / over.len().max(1)).max(LEAST_OF_EACH);
    for task in over {
        let how = match task.state {
            TeamTaskState::Failed => ", FAILED",
            _ => "",
        };
        let who = task.who.as_deref().unwrap_or("an agent");
        whole += &format!(
            "\n\n[Task {}, by \"{who}\"{how}: {}]\n{}",
            task.number,
            clip(task.label(), LONGEST_LABEL),
            result_of(task, share)
        );
    }
    if let Some(left) = left_in_words(left) {
        whole += &format!("\n\n[{left}]");
    }
    whole
}

pub fn left_over(tasks: &[TeamTask]) -> Option<String> {
    let left: Vec<&TeamTask> = tasks.iter().filter(|task| !task.state.is_over()).collect();
    left_in_words(&left)
}

fn left_in_words(left: &[&TeamTask]) -> Option<String> {
    let named = left.iter().take(MOST_LEFT).map(|task| {
        let label = clip(task.label(), LONGEST_LABEL);
        match (task.state, &task.after[..]) {
            (TeamTaskState::Waits, [_, ..]) => {
                let after: Vec<String> = task.after.iter().map(u32::to_string).collect();
                format!("{} \"{label}\", after {}", task.number, after.join(", "))
            }
            _ => format!("{} \"{label}\"", task.number),
        }
    });
    let named = named.collect::<Vec<_>>().join("; ");
    let more = left.len().saturating_sub(MOST_LEFT);
    let more = if more > 0 {
        format!(" and {more} more")
    } else {
        String::new()
    };
    (!left.is_empty()).then(|| {
        format!(
            "Not done: {named}{more}. If they are still needed, do them yourself or give them again with share_tasks."
        )
    })
}
