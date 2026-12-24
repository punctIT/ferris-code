use std::time::Duration;

use common::{LimitOf, Sight};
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
const FOR_ONE_AGENT: u64 = 30_000;
const MOST_AT_ONCE: u64 = 4;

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

pub(crate) fn agents_at_once(tokens_per_minute: Option<u64>) -> usize {
    let agents = tokens_per_minute.unwrap_or_default() / FOR_ONE_AGENT;
    agents.clamp(1, MOST_AT_ONCE) as usize
}

pub struct Patience {
    pace: Pace,
    tokens_per_minute: Option<u64>,
    cant_see: bool,
}

impl Patience {
    pub fn new(pace: Pace, tokens_per_minute: Option<u64>) -> Self {
        Self {
            pace,
            tokens_per_minute,
            cant_see: false,
        }
    }

    pub fn agents_at_once(&self) -> usize {
        agents_at_once(self.tokens_per_minute)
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
        loop {
            let mut spoke = false;
            let known = &mut self.tokens_per_minute;
            let mut hear = |heard: Heard| match heard {
                Heard::Started { limits } => {
                    host.report(Progress::Thinking);
                    let mut minutes = limits.iter();
                    let minute = minutes.find(|limit| limit.of == LimitOf::TokensPerMinute);
                    *known = minute.map(|limit| limit.most).or(*known);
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
            let wait = self.wait(&failure, &mut troubles, Some(window));
            if spoke && (wait.is_some() || failure == Failure::Declined) {
                host.report(Progress::StartedOver);
            }
            let Some(wait) = wait else {
                return Err(failure);
            };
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
            Failure::TooLarge => {
                let shrunk = window.is_some_and(Window::shrink);
                let again = shrunk && another(&mut troubles.shrinks, MOST_SHRINKS);
                (Duration::ZERO, again)
            }
            Failure::LimitReached { wait } => {
                let asked = wait.unwrap_or(WAIT_IF_UNKNOWN);
                let again = asked <= LONGEST_WAIT;
                let again = again && another(&mut troubles.limits, MOST_LIMITS);
                (asked + self.pace.0 / 4, again)
            }
            Failure::KeyRejected | Failure::Declined | Failure::NoTools | Failure::Refused(_) => {
                (Duration::ZERO, false)
            }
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
