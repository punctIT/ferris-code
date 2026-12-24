pub(super) mod connect_servers;
mod final_review;
mod repetition_guard;
mod shared_tasks;
mod user_messages;

use crate::context::Window;
use crate::provider::{Answer, Call, ChatMessage, Failure, Provider, ToolSpec};
use crate::subagent::Team;
use crate::tools::{MAKE_PICTURE, SHARE_TASKS, SPAWN_AGENT, Toolbox};
use crate::turn::agent_loop::connect_servers::connect;
use crate::turn::agent_loop::final_review::Review;
use crate::turn::agent_loop::repetition_guard::Guard;
use crate::turn::agent_loop::shared_tasks::mail_on_the_list;
use crate::turn::agent_loop::user_messages::{aloud, asks_for_agents, is_answered, listen};
use crate::turn::model_calls::draw_picture::Easel;
use crate::turn::model_calls::retry::Patience;
use crate::turn::model_calls::summarize::summarize;
use crate::turn::step::{self, Done};
use crate::turn::{Halt, Host, MOST_STEPS, Outcome, Pace, Progress, Task};

pub use user_messages::Words;

const FOR_THE_TEAM: &str =
    "Do what your team asks if it is part of your task, then report only what is new.";

pub(super) struct Lead<'a, H: Host> {
    provider: &'a Provider,
    task: &'a Task,
    host: &'a H,
    team: Team<'a, H>,
    window: Window,
    specs: Vec<ToolSpec>,
    patience: Patience,
    guard: Guard,
    review: Review,
    steps: usize,
    may_summarize: bool,
    may_ask_again: bool,
    unproven: Vec<ChatMessage>,
    outcome: Outcome,
}

impl<'a, H: Host> Lead<'a, H> {
    pub async fn begin(
        provider: &'a Provider,
        task: &'a Task,
        pace: Pace,
        host: &'a H,
        team: Team<'a, H>,
    ) -> Self {
        let mut history = task.talk();
        if let Some(tools) = &task.tools {
            connect(tools, &mut history, host).await;
        }
        let wants_agents = team.may_send() && asks_for_agents(&history);
        if wants_agents && let Some(tools) = &task.tools {
            tools.mail().expect_a_team();
        }
        let specs = task.specs();
        let window = Window::new(history, task.model.budget, &specs);
        Self {
            provider,
            task,
            host,
            specs,
            patience: Patience::new(pace),
            guard: Guard::default(),
            review: Review::of(wants_agents),
            team,
            window,
            steps: 0,
            may_summarize: !task.is_aside,
            may_ask_again: true,
            unproven: Vec::new(),
            outcome: Outcome::default(),
        }
    }

    pub async fn work(mut self) -> Result<Outcome, Failure> {
        let ended = self.go_on().await;
        self.team.come_back().await;
        self.read_reports();
        ended.map(|halt| Outcome {
            halt,
            ..self.outcome
        })
    }

    pub async fn assist(mut self, title: &str) -> Result<Outcome, Failure> {
        self.team.call(title);
        while self.team.is_out() || self.team.settles() {
            self.team.wait().await;
            self.read_reports();
            if self.listen().await {
                return self.work().await;
            }
        }
        Ok(self.outcome)
    }

    async fn go_on(&mut self) -> Result<Option<Halt>, Failure> {
        if mail_on_the_list(self.task).is_some() && !self.next_task().await {
            return Ok(None);
        }
        loop {
            if self.steps >= MOST_STEPS {
                let halt = Some(Halt::TooManySteps);
                if self.ends_a_task(halt).await {
                    continue;
                }
                return Ok(halt);
            }
            self.steps += 1;
            self.hear().await;
            self.meet();
            self.renew_tools();
            self.make_room().await;
            let answer = self.ask().await?;
            let silent = answer.content.trim().is_empty();
            let (calls, cut_short) = (answer.calls.clone(), answer.cut_short);
            let says_nothing = silent && calls.is_empty();
            if says_nothing && !cut_short && self.may_ask_again && !self.team.is_out() {
                self.may_ask_again = false;
                continue;
            }
            if !says_nothing {
                self.say(answer);
            }
            if calls.is_empty() {
                self.answer_letters(cut_short || silent);
                if self.wait_for_news().await || (!silent && !cut_short && self.looks_back()) {
                    continue;
                }
                let halt = match cut_short {
                    true => Some(Halt::CutShort),
                    false => silent.then_some(Halt::SaidNothing),
                };
                if self.ends_a_task(halt).await {
                    continue;
                }
                return Ok(halt);
            }
            let understood = self.take(&calls).await;
            let halt = self.guard.check(&calls, understood);
            if halt.is_some() {
                if self.ends_a_task(halt).await {
                    continue;
                }
                return Ok(halt);
            }
        }
    }

    async fn hear(&mut self) -> bool {
        let reported = self.read_reports();
        let spoken_to = self.listen().await;
        reported || spoken_to
    }

    async fn listen(&mut self) -> bool {
        let heard = listen(self.task, &mut self.window, self.host).await;
        if heard {
            self.steps = 1;
            self.guard = Guard::default();
            let wants_agents = asks_for_agents(self.window.messages());
            self.review.starts_over(wants_agents);
            if let Some(news) = self.team.news_so_far() {
                self.note(news);
            }
            if wants_agents && let Some(tools) = &self.task.tools {
                tools.mail().expect_a_team();
            }
        }
        heard
    }

    fn read_reports(&mut self) -> bool {
        let reports = self.team.reports();
        let any = reports.is_some();
        if let Some(reports) = reports {
            self.note(reports);
        }
        self.read_letters() || any
    }

    fn read_letters(&mut self) -> bool {
        let Some(mail) = self.task.tools.as_ref().map(Toolbox::mail) else {
            return false;
        };
        let letters = mail.open();
        if letters.is_empty() {
            return false;
        }
        let mut whole = aloud(&letters, mail.owes());
        if is_answered(&self.window) && !self.leads() {
            whole += &format!("\n\n[{FOR_THE_TEAM}]");
        }
        for letter in letters {
            self.host.report(Progress::Read(letter));
        }
        self.note(ChatMessage::report(whole));
        self.guard = Guard::default();
        true
    }

    fn answer_letters(&self, has_no_answer: bool) {
        let Some(mail) = self.task.tools.as_ref().map(Toolbox::mail) else {
            return;
        };
        if has_no_answer {
            mail.answers_nobody();
        } else {
            for letter in mail.answer(&self.outcome.said) {
                self.host.report(Progress::Wrote(letter));
            }
        }
    }

    fn leads(&self) -> bool {
        let tools = self.task.tools.as_ref();
        tools.is_none_or(Toolbox::talks_to_the_user)
    }

    fn meet(&mut self) {
        let tools = self.task.tools.as_ref();
        if let Some(team) = tools.and_then(|tools| tools.mail().meets()) {
            self.note(ChatMessage::report(team));
        }
    }

    async fn wait_for_news(&mut self) -> bool {
        while self.team.is_out() || self.team.settles() {
            self.team.wait().await;
            if self.hear().await {
                return true;
            }
        }
        false
    }

    fn looks_back(&mut self) -> bool {
        if self.task.tools.is_none() || self.only_plans() || self.task.is_aside {
            return false;
        }
        let whose = self.leads();
        let left = self.review.before_the_end(&self.outcome.said, whose);
        let any = left.is_some();
        if let Some(left) = left {
            self.note(ChatMessage::report(left));
        }
        any
    }

    fn only_plans(&self) -> bool {
        let tools = self.task.tools.as_ref();
        tools.is_some_and(|tools| tools.kit.permissions.only_plans())
    }

    fn renew_tools(&mut self) {
        let now = self.task.specs();
        if now != self.specs {
            self.window.set_tools(&now);
            self.specs = now;
        }
    }

    async fn make_room(&mut self) {
        let Some(parting) = self.window.parting().filter(|_| self.may_summarize) else {
            return;
        };
        let done = summarize(
            self.provider,
            self.task,
            &mut self.patience,
            &mut self.window,
            parting,
            self.host,
        );
        self.unproven = done.await.ok().flatten().unwrap_or_default();
        self.may_summarize = !self.unproven.is_empty();
    }

    async fn ask(&mut self) -> Result<Answer, Failure> {
        let answer = self
            .patience
            .ask(
                self.provider,
                self.task,
                &self.specs,
                &mut self.window,
                self.host,
            )
            .await?;
        for message in self.unproven.drain(..) {
            self.host.report(Progress::Said(message));
        }
        if let Some(usage) = answer.usage {
            self.window.learn(usage.sent);
            self.outcome.context = Some(usage.total());
            self.host.report(Progress::Used(usage));
        }
        Ok(answer)
    }

    fn say(&mut self, answer: Answer) {
        if !answer.content.trim().is_empty() {
            self.outcome.said.clone_from(&answer.content);
        }
        self.note(ChatMessage::Assistant {
            content: answer.content,
            calls: answer.calls,
            original: answer.original,
        });
    }

    fn note(&mut self, message: ChatMessage) {
        self.window.push(message.clone());
        self.host.report(Progress::Said(message));
    }

    async fn take(&mut self, calls: &[Call]) -> bool {
        let mut understood = false;
        let sends = self.team.may_send();
        let is_errand = |call: &Call| sends && call.name == SPAWN_AGENT;
        let only_plans = self.only_plans();
        let holds = self.review.holds(calls, only_plans);
        for group in calls.chunk_by(|a, b| is_errand(a) && is_errand(b)) {
            let held = group.iter().filter_map(|call| holds.instead_of(call));
            let held: Vec<Done> = held.collect();
            let results = if !held.is_empty() {
                held
            } else if is_errand(&group[0]) {
                let has_more_to_do = group.len() < calls.len();
                let stays = !has_more_to_do && self.sends_all_at_once();
                self.team.send(group, stays).await
            } else if sends && group[0].name == SHARE_TASKS {
                vec![self.team.share(&group[0], calls.len() == 1).await]
            } else {
                vec![self.step(&group[0]).await]
            };
            for (call, done) in group.iter().zip(results) {
                understood |= done.understood;
                self.review.saw(call, &done);
                self.note(ChatMessage::Tool {
                    call: call.id.clone(),
                    content: done.content,
                    failed: done.failed,
                    pictures: done.pictures,
                });
            }
        }
        understood
    }

    fn sends_all_at_once(&self) -> bool {
        let mut said = self.window.messages().iter();
        said.any(|message| message.calls().len() > 1)
    }

    async fn step(&mut self, call: &Call) -> Done {
        let painter = self.task.painter.as_ref();
        if let Some(painter) = painter.filter(|_| call.name == MAKE_PICTURE) {
            let easel = Easel {
                provider: self.provider,
                painter,
                album: &self.task.album,
                host: self.host,
            };
            let talk = self.window.messages();
            return easel.take(call, talk, &mut self.patience).await;
        }
        let (tools, budget) = (self.task.tools.as_ref(), self.task.model.budget);
        step::take(call, tools, budget, self.host).await
    }
}
