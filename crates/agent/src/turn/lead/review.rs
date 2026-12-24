use crate::provider::Call;
use crate::tools::{
    SHARE_TASKS, SPAWN_AGENT, TELL_AGENT, WRITE_FILE, changed_file, checks, steps_in, touches,
};
use crate::turn::step::Done;

const MANY_EDITS: usize = 3;
const MANY_FILES: usize = 2;
const MOST_NAMED: usize = 6;
const PROSE: [&str; 6] = ["md", "txt", "rst", "adoc", "csv", "log"];

const HEAD: &str = "[The app looked back at your work before you end. The user doesn't see this.]";
const NO_AGENTS: &str = "The user asked for agents and you started none. A file or a script is no agent: start them now with spawn_agent or share_tasks. If they meant something else, just end.";
const AGENTS_FIRST: &str = "Not written yet. The user asked for agents and none is at work: a file or a script is no agent. Start them first, with spawn_agent or share_tasks. If the user wants this very file, write it again.";
const PLAN_FIRST: &str = "Not started. Plan mode is on, so nobody works yet. Show your plan with propose_plan and say in it which agent does what: they start after the user says yes. Only if your plan needs something looked up in the project, send an agent for that, with a task that only looks.";
const FOR_THE_USER: &str = "Then end with only what is new: the user has already read what you wrote. If the user has to decide something first, ask that.";
const FOR_THE_REPORT: &str = "Then write your whole report again, with what is new.";

#[derive(Default)]
pub struct Review {
    open: Vec<String>,
    changed: Vec<String>,
    unchecked: Vec<String>,
    edits: usize,
    failing: Option<String>,
    refused: bool,
    wants_agents: bool,
    held_files: bool,
    held_agents: bool,
    only_plans: bool,
    is_done: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Holds {
    Nothing,
    Files,
    Agents,
}

impl Holds {
    pub fn instead_of(self, call: &Call) -> Option<Done> {
        match self {
            Self::Files if plays_agents(call) => Some(Done::badly(AGENTS_FIRST)),
            Self::Agents if call.name == SPAWN_AGENT => Some(Done::badly(PLAN_FIRST)),
            _ => None,
        }
    }
}

fn plays_agents(call: &Call) -> bool {
    call.name == WRITE_FILE && call.arguments.to_lowercase().contains("agent")
}

impl Review {
    pub fn of(wants_agents: bool) -> Self {
        Self {
            wants_agents,
            ..Self::default()
        }
    }

    pub fn starts_over(&mut self, wants_agents: bool) {
        self.is_done = false;
        self.wants_agents |= wants_agents;
        self.held_files &= !wants_agents;
        self.held_agents &= !wants_agents;
    }

    pub fn holds(&mut self, calls: &[Call], only_plans: bool) -> Holds {
        self.only_plans = only_plans;
        let writes = calls.iter().any(plays_agents);
        let sends = calls
            .iter()
            .any(|call| [SPAWN_AGENT, SHARE_TASKS].contains(&&*call.name));
        if !self.wants_agents {
            Holds::Nothing
        } else if only_plans && sends && !self.held_agents {
            self.held_agents = true;
            Holds::Agents
        } else if !only_plans && writes && !sends && !self.held_files {
            self.held_files = true;
            Holds::Files
        } else {
            Holds::Nothing
        }
    }

    pub fn saw(&mut self, call: &Call, done: &Done) {
        self.refused = done.refused;
        if !self.only_plans && [SPAWN_AGENT, SHARE_TASKS, TELL_AGENT].contains(&&*call.name) {
            self.wants_agents &= done.failed;
        }
        if let Some(steps) = steps_in(call).filter(|_| !done.failed) {
            let open = steps.lines().filter(|step| !step.starts_with("done: "));
            self.open = open.map(str::to_owned).collect();
        }
        if let Some(path) = changed_file(call) {
            if !done.failed && !is_prose(&path) {
                self.edits += 1;
                keep(&mut self.changed, &path);
                keep(&mut self.unchecked, &path);
            }
        } else if let Some(command) = checks(call) {
            self.failing = done.failed.then_some(command);
            self.is_checked();
        } else if !done.failed && touches(call, &self.unchecked) {
            self.is_checked();
        }
    }

    fn is_checked(&mut self) {
        self.unchecked.clear();
        self.edits = 0;
    }

    pub fn before_the_end(&mut self, said: &str, to_the_user: bool) -> Option<String> {
        let said = said.trim_end();
        if self.is_done || self.refused || said.ends_with('?') {
            return None;
        }
        let left: Vec<String> = [
            self.wants_agents.then(|| NO_AGENTS.to_owned()),
            self.announced(said),
            self.fails(),
            self.not_checked(),
            self.not_done(),
        ]
        .into_iter()
        .flatten()
        .collect();
        if left.is_empty() {
            return None;
        }
        self.is_done = true;
        let end = match to_the_user {
            true => FOR_THE_USER,
            false => FOR_THE_REPORT,
        };
        Some(format!("{HEAD}\n- {}\n{end}", left.join("\n- ")))
    }

    fn announced(&self, said: &str) -> Option<String> {
        said.ends_with(':').then(|| {
            "Your last words announce something that you didn't do. Do it now, with your tools."
                .into()
        })
    }

    fn fails(&self) -> Option<String> {
        let command = self.failing.as_ref().filter(|_| !self.changed.is_empty())?;
        Some(format!(
            "This command failed when you last ran it: {command}\n  Find out why, repair it and run it again. If it can't work here, say why."
        ))
    }

    fn not_checked(&self) -> Option<String> {
        let is_much = self.edits >= MANY_EDITS || self.unchecked.len() >= MANY_FILES;
        let wanted = self.failing.is_none() && is_much;
        wanted.then(|| {
            let named = self.unchecked.iter().take(MOST_NAMED);
            let named: Vec<&str> = named.map(String::as_str).collect();
            format!(
                "Nothing was checked since you changed {}. Check it the quickest way that proves it: a test, the build, a run, or the page itself. Repair what you find.",
                named.join(", ")
            )
        })
    }

    fn not_done(&self) -> Option<String> {
        let waits = self.open.iter().any(|step| step.starts_with("pending: "));
        waits.then(|| {
            format!(
                "Your list still has these steps:\n  {}\n  Do what is left. If they are done, or no longer needed, bring the list up to date with update_tasks.",
                self.open.join("\n  ")
            )
        })
    }
}

fn keep(paths: &mut Vec<String>, path: &str) {
    if !paths.iter().any(|known| known == path) {
        paths.push(path.to_owned());
    }
}

fn is_prose(path: &str) -> bool {
    let end = path.rsplit('.').next().unwrap_or_default();
    PROSE.contains(&end.to_lowercase().as_str())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};

    fn call(name: &str, input: &Value) -> Call {
        Call {
            id: "1".into(),
            name: name.into(),
            arguments: input.to_string(),
        }
    }

    fn change(path: &str) -> Call {
        call("edit_file", &json!({ "path": path }))
    }

    fn after(seen: &[(Call, Done)]) -> Review {
        let mut review = Review::default();
        for (call, done) in seen {
            review.saw(call, done);
        }
        review
    }

    fn well(call: Call) -> (Call, Done) {
        (call, Done::well("ok"))
    }

    fn run(command: &str) -> Call {
        call("run_command", &json!({ "command": command }))
    }

    #[test]
    fn small_work_ends_without_a_question() {
        let looked = well(call("read_file", &json!({ "path": "a.js" })));
        for seen in [
            vec![],
            vec![looked.clone()],
            vec![looked, well(change("a.js"))],
            vec![well(change("a.md")), well(change("b.txt"))],
        ] {
            assert_eq!(after(&seen).before_the_end("Done.", true), None);
        }
    }

    #[test]
    fn changes_without_a_check_are_sent_back_once() {
        let two = [well(change("a.js")), well(change("b.js"))];
        let mut review = after(&two);
        let left = review.before_the_end("Done.", true).unwrap();
        assert!(left.contains("since you changed a.js, b.js.") && left.contains("already read"));
        assert_eq!(review.before_the_end("Done.", true), None);
        review.starts_over(false);
        let left = review.before_the_end("Done.", false).unwrap();
        assert!(left.ends_with(FOR_THE_REPORT));

        for check in [
            run("npm test"),
            call("read_file", &json!({ "path": "b.js" })),
            call("see_page", &json!({ "address": "a.html" })),
        ] {
            let seen = [&two[..], &[well(check)]].concat();
            assert_eq!(after(&seen).before_the_end("Done.", true), None);
        }
        let other = well(call("read_file", &json!({ "path": "c.js" })));
        let seen = [&two[..], &[other]].concat();
        assert!(after(&seen).before_the_end("Done.", true).is_some());
    }

    #[test]
    fn a_command_that_failed_is_not_forgotten() {
        let failed = (run("npm test"), Done::badly("Exit code 1"));
        let seen = [well(change("a.js")), failed.clone(), well(change("a.js"))];
        let left = after(&seen).before_the_end("Done.", true).unwrap();
        assert!(left.contains("last ran it: npm test"));
        let seen = [&seen[..], &[well(run("npm test"))]].concat();
        assert_eq!(after(&seen).before_the_end("Done.", true), None);
        assert_eq!(after(&[failed]).before_the_end("Done.", true), None);
    }

    #[test]
    fn open_steps_and_empty_promises_are_noticed() {
        let steps = |state: &str| {
            let input = json!({ "tasks": [
                { "label": "Read", "state": "done" },
                { "label": "Write", "state": state },
            ] });
            well(call("update_tasks", &input))
        };
        let left = after(&[steps("pending")]).before_the_end("Done.", true);
        assert!(left.unwrap().contains("\n  pending: Write\n"));
        for state in ["active", "done"] {
            assert_eq!(after(&[steps(state)]).before_the_end("Done.", true), None);
        }
        let left = after(&[]).before_the_end("I will start the agents:\n", true);
        assert!(left.unwrap().contains("announce"));
    }

    #[test]
    fn agents_that_were_asked_for_have_to_start() {
        let mut review = Review::of(true);
        review.saw(&change("sender.ps1"), &Done::well("ok"));
        let left = review.before_the_end("Done.", true).unwrap();
        assert!(left.contains(NO_AGENTS));
        let spawn = call(SPAWN_AGENT, &json!({ "kind": "general" }));
        let script = call(
            WRITE_FILE,
            &json!({ "path": "sender.ps1", "content": "echo 'Agentul 1: salut'" }),
        );
        let mut review = Review::of(true);
        let both = [script.clone(), spawn.clone()];
        assert_eq!(review.holds(&both, false), Holds::Nothing);
        let files = [script.clone()];
        assert_eq!(review.holds(&files, false), Holds::Files);
        assert_eq!(review.holds(&files, false), Holds::Nothing);
        assert!(Holds::Files.instead_of(&script).is_some());
        assert!(Holds::Files.instead_of(&spawn).is_none());
        let page = [call(WRITE_FILE, &json!({ "path": "index.html" }))];
        assert_eq!(Review::of(true).holds(&page, false), Holds::Nothing);
        assert!(Holds::Files.instead_of(&page[0]).is_none());
        assert_eq!(Review::of(false).holds(&files, false), Holds::Nothing);
        let mut review = Review::of(true);
        review.saw(&spawn, &Done::badly("No"));
        assert!(review.before_the_end("Done.", true).is_some());
        review.starts_over(true);
        review.saw(&spawn, &Done::well("It is at work now"));
        assert_eq!(review.before_the_end("Done.", true), None);
    }

    #[test]
    fn in_plan_mode_the_plan_comes_before_the_agents() {
        let spawn = [call(SPAWN_AGENT, &json!({ "kind": "explore" }))];
        let mut review = Review::of(true);
        assert_eq!(review.holds(&spawn, true), Holds::Agents);
        assert!(Holds::Agents.instead_of(&spawn[0]).is_some());
        assert_eq!(review.holds(&spawn, true), Holds::Nothing);
        review.saw(&spawn[0], &Done::well("It is at work now"));
        let left = review.before_the_end("Done.", true).unwrap();
        assert!(left.contains(NO_AGENTS));
        assert_eq!(Review::of(false).holds(&spawn, true), Holds::Nothing);
    }

    #[test]
    fn the_user_has_the_last_word() {
        let steps = json!({ "tasks": [{ "label": "Write", "state": "pending" }] });
        let steps = well(call("update_tasks", &steps));
        let asks = after(std::slice::from_ref(&steps)).before_the_end("Blue or red?", true);
        assert_eq!(asks, None);
        let mut denied = Done::badly("The user didn't allow this.");
        denied.refused = true;
        let seen = [steps, (run("npm test"), denied)];
        assert_eq!(after(&seen).before_the_end("I stopped.", true), None);
    }
}
