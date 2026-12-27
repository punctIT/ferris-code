use crate::provider::Call;
use crate::tools::{RUN_COMMAND, may_repeat};
use crate::turn::Halt;

const LONGEST_CIRCLE: usize = 3;
const MOST_ROUNDS: usize = 3;
const WRONG_IN_A_ROW: usize = 4;
const SAME_TROUBLE: usize = 3;
const TRY_ANOTHER_WAY: &str = "commands ended exactly like this, so more of the same won't help. Find out why first, do it another way, or ask the user.";

type Made = Vec<(String, String)>;

#[derive(Default)]
pub struct Guard {
    steps: Vec<Made>,
    wrong: usize,
    trouble: String,
    met: usize,
}

impl Guard {
    pub fn check(&mut self, calls: &[Call], understood: bool) -> Option<Halt> {
        self.wrong = if understood { 0 } else { self.wrong + 1 };
        if calls.iter().all(may_repeat) {
            self.steps.clear();
        } else {
            let made = calls.iter();
            let made = made.map(|call| (call.name.clone(), call.arguments.clone()));
            self.steps.push(made.collect());
        }
        if self.steps.len() > LONGEST_CIRCLE * MOST_ROUNDS {
            self.steps.remove(0);
        }
        if self.wrong >= WRONG_IN_A_ROW {
            Some(Halt::Confused)
        } else if self.goes_in_circles() {
            Some(Halt::Repeating)
        } else {
            None
        }
    }

    pub fn advice(&mut self, call: &Call, result: &str, failed: bool) -> Option<String> {
        if !failed || call.name != RUN_COMMAND {
            return None;
        }
        if self.trouble != result {
            (self.trouble, self.met) = (result.to_owned(), 0);
        }
        self.met += 1;
        (self.met >= SAME_TROUBLE).then(|| format!("\n[{} {TRY_ANOTHER_WAY}]", self.met))
    }

    fn goes_in_circles(&self) -> bool {
        (1..=LONGEST_CIRCLE).any(|size| {
            let start = self.steps.len().checked_sub(size * MOST_ROUNDS);
            start.is_some_and(|start| {
                let steps = &self.steps[start..];
                steps[size..] == steps[..steps.len() - size]
            })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stops_after(steps: &[&str]) -> Option<usize> {
        let mut guard = Guard::default();
        let stop = steps.iter().position(|name| {
            let call = Call {
                id: "1".into(),
                name: (*name).into(),
                arguments: "{}".into(),
            };
            guard.check(&[call], true) == Some(Halt::Repeating)
        });
        stop.map(|last| last + 1)
    }

    #[test]
    fn circles_are_noticed_even_when_they_have_a_few_steps() {
        assert_eq!(stops_after(&["a", "a", "a", "a"]), Some(3));
        assert_eq!(stops_after(&["x", "a", "b", "a", "b", "a", "b"]), Some(7));
        let three = ["a", "b", "c"].repeat(3);
        assert_eq!(stops_after(&three), Some(9));
        assert_eq!(stops_after(&["a", "a", "b", "a", "a", "c", "a"]), None);
    }

    #[test]
    fn the_same_trouble_again_and_again_is_pointed_out() {
        let mut guard = Guard::default();
        let mut told = |name: &str, result: &str, failed: bool| {
            let call = Call {
                id: "1".into(),
                name: name.into(),
                arguments: "{}".into(),
            };
            guard.advice(&call, result, failed)
        };
        assert_eq!(told(RUN_COMMAND, "no python", true), None);
        assert_eq!(told(RUN_COMMAND, "fine", false), None);
        assert_eq!(told(RUN_COMMAND, "no python", true), None);
        assert_eq!(told("read_file", "no python", true), None);
        let advice = told(RUN_COMMAND, "no python", true).unwrap();
        assert!(advice.starts_with("\n[3 commands"));
        assert_eq!(told(RUN_COMMAND, "no node", true), None);
    }

    #[test]
    fn waiting_for_a_command_is_no_circle() {
        assert_eq!(stops_after(&["check_command"; 9]), None);
        let wait = ["a", "check_command"].repeat(5);
        assert_eq!(stops_after(&wait), None);
    }
}
