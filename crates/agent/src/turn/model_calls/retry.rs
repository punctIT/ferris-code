use std::time::Duration;

use common::Sight;
use tokio::time::sleep;

use crate::context::Window;
use crate::provider::{Answer, Drawing, Endpoint, Failure, Heard, Provider, ToolSpec, Wish};
use crate::turn::{Host, Progress, Task};

const PAUSES: [u32; 5] = [1, 2, 4, 8, 15];
const MOST_CUTS: usize = 2;
const MOST_BUSY: usize = 4;
const MOST_BAD_CALLS: usize = 3;
const MOST_SHRINKS: usize = 3;
const MOST_LIMITS: usize = 20;
const WAIT_IF_UNKNOWN: Duration = Duration::from_secs(20);
const LONGEST_WAIT: Duration = Duration::from_secs(150);

#[derive(Debug, Clone, Copy)]
pub struct Pace(pub Duration);

impl Default for Pace {
    fn default() -> Self {
        Self(Duration::from_secs(1))
    }
}

impl Pace {
    fn pause(self, tries: usize) -> Duration {
        self.0 * PAUSES[tries.min(PAUSES.len() - 1)]
    }
}

#[derive(Default)]
struct Troubles {
    offline: usize,
    cuts: usize,
    busy: usize,
    bad_calls: usize,
    shrinks: usize,
    limits: usize,
}

fn another(tries: &mut usize, most: usize) -> bool {
    *tries += 1;
    *tries <= most
}

pub struct Patience {
    pace: Pace,
    cant_see: bool,
}

impl Patience {
    pub fn new(pace: Pace) -> Self {
        Self {
            pace,
            cant_see: false,
        }
    }

    pub async fn ask(
        &mut self,
        provider: &Provider,
        task: &Task,
        tools: &[ToolSpec],
        window: &mut Window,
        host: &impl Host,
    ) -> Result<Answer, Failure> {
        let mut troubles = Troubles::default();
        let line = provider.line(&task.model.endpoint, &task.model.name);
        loop {
            let tell = |left| host.report(Progress::LimitReached(left));
            let mut turn = line.turn(tell).await;
            let mut spoke = false;
            let mut hear = |heard: Heard| match heard {
                Heard::Started { limits } => {
                    if let Some(turn) = turn.take() {
                        turn.passes();
                    }
                    host.report(Progress::Thinking);
                    if !limits.is_empty() {
                        host.report(Progress::Limits(limits));
                    }
                }
                Heard::Thought(thought) => {
                    spoke = true;
                    host.report(Progress::Thought(thought));
                }
                Heard::Text(text) => {
                    spoke = true;
                    host.report(Progress::Text(text));
                }
            };
            let sees = task.model.sight != Sight::No && !self.cant_see;
            let question = task.question(window, tools, sees);
            let answer = provider
                .ask(&task.model.endpoint, question, &mut hear)
                .await;
            let failure = match answer {
                Ok(answer) => return Ok(answer),
                Err(failure) => failure,
            };
            let may_be_blind = matches!(failure, Failure::Refused(_) | Failure::Busy);
            if sees && may_be_blind && task.model.sight == Sight::Unknown && window.has_pictures() {
                self.cant_see = true;
                continue;
            }
            if let Failure::TooLarge { most: Some(tokens) } = failure {
                host.report(Progress::WindowIs(tokens));
            }
            let wait = self.wait(&failure, &mut troubles, Some(window));
            if spoke && (wait.is_some() || failure == Failure::Declined) {
                host.report(Progress::StartedOver);
            }
            let Some(wait) = wait else {
                return Err(failure);
            };
            if matches!(failure, Failure::LimitReached { .. }) {
                line.hold(wait);
                continue;
            }
            drop(turn);
            rest(&failure, wait, host).await;
        }
    }

    pub async fn draw(
        &self,
        provider: &Provider,
        endpoint: &Endpoint,
        wish: Wish<'_>,
        host: &impl Host,
    ) -> Result<Drawing, Failure> {
        let mut troubles = Troubles::default();
        loop {
            let failure = match provider.draw(endpoint, wish).await {
                Ok(drawing) => return Ok(drawing),
                Err(failure) => failure,
            };
            let Some(wait) = self.wait(&failure, &mut troubles, None) else {
                return Err(failure);
            };
            rest(&failure, wait, host).await;
        }
    }

    fn wait(
        &self,
        failure: &Failure,
        troubles: &mut Troubles,
        window: Option<&mut Window>,
    ) -> Option<Duration> {
        let pause = |tries: usize| self.pace.pause(tries);
        let (wait, again) = match failure {
            Failure::Unreachable => {
                let wait = pause(troubles.offline);
                (wait, another(&mut troubles.offline, usize::MAX))
            }
            Failure::Cut => {
                let wait = pause(troubles.cuts);
                (wait, another(&mut troubles.cuts, MOST_CUTS))
            }
            Failure::Busy => {
                let wait = pause(troubles.busy);
                (wait, another(&mut troubles.busy, MOST_BUSY))
            }
            Failure::BadCall => {
                let again = another(&mut troubles.bad_calls, MOST_BAD_CALLS);
                (Duration::ZERO, again)
            }
            Failure::TooLarge { most } => {
                let fits = |window: &mut Window| {
                    most.is_some_and(|most| window.fit_in(most)) || window.shrink()
                };
                let shrunk = window.is_some_and(fits);
                let again = shrunk && another(&mut troubles.shrinks, MOST_SHRINKS);
                (Duration::ZERO, again)
            }
            Failure::LimitReached { wait } => {
                let asked = wait.unwrap_or(WAIT_IF_UNKNOWN);
                let again = asked <= LONGEST_WAIT;
                let again = again && another(&mut troubles.limits, MOST_LIMITS);
                (asked + self.pace.0 / 4, again)
            }
            Failure::KeyRejected
            | Failure::SignInNeeded
            | Failure::PlanUsedUp
            | Failure::Declined
            | Failure::NoTools
            | Failure::Refused(_) => (Duration::ZERO, false),
        };
        again.then_some(wait)
    }
}

async fn rest(failure: &Failure, wait: Duration, host: &impl Host) {
    match failure {
        Failure::Unreachable => host.report(Progress::Offline),
        Failure::LimitReached { .. } => host.report(Progress::LimitReached(wait)),
        _ => {}
    }
    sleep(wait).await;
}
