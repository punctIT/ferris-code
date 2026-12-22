use std::pin::Pin;

use futures_util::future::join_all;
use tokio::select;
use tokio::sync::Semaphore;

use crate::provider::{Call, ChatMessage, Failure, Provider};
use crate::subagent::crew::Member;
use crate::subagent::report::report;
use crate::subagent::{Crew, Errand, Helper};
use crate::tools::{SpawnAgent, Toolbox, most_bytes};
use crate::turn::{Done, Host, Model, Outcome, Pace, Task, agents_at_once, run};

const TOO_MANY: &str = "You have started enough agents for one request. Do the rest yourself.";
const STOPPED: &str =
    "The user stopped this agent. Go on without it, and don't start it again unless they ask.";

pub(crate) struct Dispatch<'a, H> {
    pub provider: &'a Provider,
    pub task: &'a Task,
    pub tools: &'a Toolbox,
    pub crew: &'a Crew,
    pub pace: Pace,
    pub host: &'a H,
}

struct Hand<T> {
    errand: Errand,
    member: Member,
    helper: T,
}

struct Turns<'a> {
    seats: Semaphore,
    seats_elsewhere: Vec<(&'a Model, Semaphore)>,
    hands: Semaphore,
}

impl<'a> Turns<'a> {
    fn new(at_once: usize, models: impl Iterator<Item = &'a Model>) -> Self {
        let mut elsewhere: Vec<(&Model, Semaphore)> = Vec::new();
        for model in models {
            if seats_of(&elsewhere, model).is_none() {
                let at_once = agents_at_once(model.tokens_per_minute);
                elsewhere.push((model, Semaphore::new(at_once)));
            }
        }
        Self {
            seats: Semaphore::new(at_once),
            seats_elsewhere: elsewhere,
            hands: Semaphore::new(1),
        }
    }

    fn seats(&self, model: Option<&Model>) -> &Semaphore {
        let elsewhere = model.and_then(|model| seats_of(&self.seats_elsewhere, model));
        elsewhere.unwrap_or(&self.seats)
    }
}

fn seats_of<'s>(all: &'s [(&Model, Semaphore)], model: &Model) -> Option<&'s Semaphore> {
    let mut all = all.iter();
    let known = all.find(|(known, _)| known.shares_its_limit_with(model));
    known.map(|(_, seats)| seats)
}

type Work<'a> = Pin<Box<dyn Future<Output = Result<Outcome, Failure>> + Send + 'a>>;

fn work<'a, H: Host>(
    provider: &'a Provider,
    task: &'a Task,
    pace: Pace,
    helper: &'a H,
) -> Work<'a> {
    Box::pin(run(provider, task, pace, helper))
}

impl<H: Host> Dispatch<'_, H> {
    pub async fn send(&self, calls: &[Call], room: usize, at_once: usize) -> Vec<Done> {
        let mut hired = Vec::with_capacity(calls.len());
        for (i, call) in calls.iter().enumerate() {
            hired.push(if i < room {
                self.hire(call).await
            } else {
                Err(Done::badly(TOO_MANY))
            });
        }
        let helpers = hired.iter().flatten();
        let turns = &Turns::new(at_once, helpers.filter_map(|hand| hand.helper.model()));
        let sent = hired.iter().map(|hired| async move {
            match hired {
                Ok(hand) => self.follow(hand, turns).await,
                Err(done) => done.clone(),
            }
        });
        join_all(sent).await
    }

    async fn hire(&self, call: &Call) -> Result<Hand<H::Helper>, Done> {
        let asked = SpawnAgent::read(call).map_err(Done::unclear)?;
        let only_plans = self.tools.kit.permissions.only_plans();
        let member = self.crew.member(&asked.kind).ok_or_else(|| {
            let known = self.crew.names(only_plans).join(", ");
            Done::unclear(format!(
                "There is no agent {}. There are: {known}.",
                asked.kind
            ))
        })?;
        let member = member.ready(only_plans).map_err(Done::badly)?;
        let errand = Errand {
            kind: member.kind.clone(),
            title: asked.title,
            task: asked.task,
            model: member.model.clone(),
        };
        let helper = self.host.helper(&errand).await.map_err(Done::badly)?;
        Ok(Hand {
            errand,
            member,
            helper,
        })
    }

    async fn follow(&self, hand: &Hand<H::Helper>, turns: &Turns<'_>) -> Done {
        let helper = &hand.helper;
        let result = select! {
            biased;
            () = helper.stopped() => return Done::badly(STOPPED),
            result = self.carry_out(hand, turns) => result,
        };
        let done = report(&result, most_bytes(self.task.model.budget.most));
        helper.finished(result);
        done
    }

    async fn carry_out(
        &self,
        hand: &Hand<H::Helper>,
        turns: &Turns<'_>,
    ) -> Result<Outcome, Failure> {
        let (helper, allowed) = (&hand.helper, &hand.member.allowed);
        let _hands = if allowed.only_looks() {
            None
        } else {
            Some(turns.hands.acquire().await)
        };
        let model = helper.model();
        let _seat = turns.seats(model).acquire().await;
        helper.begins();
        let model = model.unwrap_or(&self.task.model).clone();
        let budget = model.budget;
        let task = Task {
            history: vec![
                self.crew.brief(&hand.member, most_bytes(model.budget.most)),
                ChatMessage::user(&hand.errand.task),
            ],
            model,
            tools: Some(self.tools.for_helper(allowed.clone(), budget)),
        };
        work(self.provider, &task, self.pace, helper).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::context::Budget;
    use crate::provider::{Api, Endpoint};

    #[test]
    fn every_model_has_its_own_seats() {
        let model = |name: &str, tokens_per_minute| Model {
            endpoint: Endpoint {
                api: Api::Gemini,
                base_url: "http://localhost/v1".into(),
                key: None,
                own_network: false,
            },
            name: name.into(),
            budget: Budget { most: 8000 },
            tokens_per_minute,
            longest_answer: None,
            thought: None,
        };
        let quick = model("quick", Some(90_000));
        let (again, slow) = (quick.clone(), model("slow", None));
        let turns = Turns::new(2, [&quick, &slow, &again].into_iter());
        let seats = |model: Option<&Model>| turns.seats(model).available_permits();
        assert_eq!(turns.seats_elsewhere.len(), 2);
        assert_eq!(
            (seats(None), seats(Some(&quick)), seats(Some(&slow))),
            (2, 3, 1)
        );
        let _taken = turns.seats(Some(&quick)).try_acquire().unwrap();
        assert_eq!((seats(Some(&again)), seats(Some(&slow))), (2, 1));
    }
}
