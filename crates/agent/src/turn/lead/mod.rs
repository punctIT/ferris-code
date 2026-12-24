mod guard;
mod listen;

use crate::context::Window;
use crate::provider::{Answer, Call, ChatMessage, Failure, Provider, ToolSpec};
use crate::subagent::Team;
use crate::tools::{MAKE_PICTURE, SPAWN_AGENT, Toolbox};
use crate::turn::connect::connect;
use crate::turn::draw::Easel;
use crate::turn::lead::guard::Guard;
use crate::turn::lead::listen::{aloud, is_answered, listen};
use crate::turn::patience::Patience;
use crate::turn::step::{self, Done};
use crate::turn::summarize::summarize;
use crate::turn::{Halt, Host, MOST_STEPS, Outcome, Pace, Progress, Task};

pub use listen::Words;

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
        let specs = task.specs();
        Self {
            provider,
            task,
            host,
            team,
            window: Window::new(history, task.model.budget, &specs),
            specs,
            patience: Patience::new(pace),
            guard: Guard::default(),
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
        while self.team.is_out() {
            self.team.wait().await;
            self.read_reports();
            if self.listen().await {
                return self.work().await;
            }
        }
        Ok(self.outcome)
    }

    async fn go_on(&mut self) -> Result<Option<Halt>, Failure> {
        while self.steps < MOST_STEPS {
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
                if self.wait_for_news().await {
                    continue;
                }
                return Ok(match cut_short {
                    true => Some(Halt::CutShort),
                    false => silent.then_some(Halt::SaidNothing),
                });
            }
            let understood = self.take(&calls).await;
            let halt = self.guard.check(&calls, understood);
            if halt.is_some() {
                return Ok(halt);
            }
        }
        Ok(Some(Halt::TooManySteps))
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
        let tools = self.task.tools.as_ref();
        let letters = tools.map(|tools| tools.mail().open()).unwrap_or_default();
        if letters.is_empty() {
            return false;
        }
        let mut whole = aloud(&letters);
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
        while self.team.is_out() {
            self.team.wait().await;
            if self.hear().await {
                return true;
            }
        }
        false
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
        for group in calls.chunk_by(|a, b| is_errand(a) && is_errand(b)) {
            let results = if is_errand(&group[0]) {
                let has_more_to_do = group.len() < calls.len();
                let stays = !has_more_to_do && self.sends_all_at_once();
                self.team.send(group, stays).await
            } else {
                vec![self.step(&group[0]).await]
            };
            for (call, done) in group.iter().zip(results) {
                understood |= done.understood;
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
