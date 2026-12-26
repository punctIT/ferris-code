use std::pin::Pin;

use tokio::select;

use crate::provider::{Call, ChatMessage, Failure, Provider};
use crate::subagent::crew::Member;
use crate::subagent::post_office::Leaves;
use crate::subagent::running::report::report;
use crate::subagent::{Crew, Errand, Former, Helper, Mailbox};
use crate::tools::{SpawnAgent, Toolbox, most_bytes};
use crate::turn::{Done, Host, Outcome, Pace, Progress, Task, run};

const STOPPED: &str =
    "The user stopped this agent. Go on without it, and don't start it again unless they ask.";
const GONE: &str = "This kind of agent is no longer there.";

pub(crate) struct Dispatch<'a, H> {
    provider: &'a Provider,
    task: &'a Task,
    tools: &'a Toolbox,
    crew: &'a Crew,
    pace: Pace,
    host: &'a H,
}

pub(in crate::subagent) struct Hand<T> {
    pub title: String,
    pub mail: Mailbox,
    pub was_here: bool,
    pub(in crate::subagent) helper: T,
    member: Member,
    history: Vec<ChatMessage>,
}

impl<T: Helper> Hand<T> {
    pub fn rests(&self) {
        self.helper.finished(Ok(Outcome::default()));
    }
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

impl<'a, H: Host> Dispatch<'a, H> {
    pub fn of(provider: &'a Provider, task: &'a Task, pace: Pace, host: &'a H) -> Option<Self> {
        let tools = task.tools.as_ref().filter(|tools| !tools.only_looks())?;
        Some(Self {
            provider,
            task,
            tools,
            crew: tools.crew()?,
            pace,
            host,
        })
    }

    pub fn mail(&self) -> &'a Mailbox {
        self.tools.mail()
    }

    pub fn only_plans(&self) -> bool {
        self.tools.kit.permissions.only_plans()
    }

    pub fn has_kind(&self, name: &str) -> bool {
        self.crew.member(name).is_some()
    }

    pub fn tell_changes(&self) {
        let host = self.host;
        let post = self.mail().post();
        post.tell_changes(|change| host.report(Progress::Shared(change)));
    }

    pub(in crate::subagent) async fn sent(&self, call: &Call) -> Result<Hand<H::Helper>, Done> {
        let asked = SpawnAgent::read(call).map_err(Done::unclear)?;
        self.hire(asked, false).await
    }

    pub(in crate::subagent) async fn hire(
        &self,
        asked: SpawnAgent,
        on_list: bool,
    ) -> Result<Hand<H::Helper>, Done> {
        let only_plans = self.only_plans();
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
            title: self.mail().post().name_for(&asked.title),
            task: asked.task,
            model: member.model.clone(),
            asked_model: asked.model,
            effort: member.effort,
        };
        let helper = self.host.helper(&errand).await.map_err(Done::badly)?;
        let works = !member.allowed.only_looks();
        Ok(Hand {
            mail: self.mail().post().join(&errand.title, works, on_list),
            title: errand.title,
            was_here: false,
            helper,
            member,
            history: vec![ChatMessage::user(errand.task)],
        })
    }

    pub(in crate::subagent) async fn call_back(
        &self,
        who: usize,
    ) -> Result<Hand<H::Helper>, String> {
        let post = self.mail().post();
        let title = post.name_of(who);
        let former = self.host.call_back(&title).await?;
        let Former {
            helper,
            kind,
            history,
        } = former;
        let member = self.crew.member(kind.name()).ok_or(GONE);
        let only_plans = self.only_plans();
        match member.and_then(|member| member.again(only_plans)) {
            Ok(member) => Ok(Hand {
                mail: post.comes_back(who, !member.allowed.only_looks()),
                title,
                was_here: true,
                helper,
                member,
                history,
            }),
            Err(why) => {
                helper.finished(Err(Failure::Refused(why.into())));
                Err(why.into())
            }
        }
    }

    pub(in crate::subagent) async fn follow(&self, hand: &Hand<H::Helper>) -> (Done, Leaves) {
        let helper = &hand.helper;
        let result = select! {
            biased;
            () = helper.stopped() => None,
            result = self.carry_out(hand) => Some(result),
        };
        let commands = &self.tools.kit.commands;
        commands.take_over(hand.mail.whose(), self.mail().whose());
        let Some(result) = result else {
            return (Done::badly(STOPPED), Leaves::Stopped);
        };
        let done = report(&result, most_bytes(self.task.model.budget.most));
        helper.finished(result);
        (done, Leaves::Done)
    }

    async fn carry_out(&self, hand: &Hand<H::Helper>) -> Result<Outcome, Failure> {
        let (helper, allowed) = (&hand.helper, &hand.member.allowed);
        hand.mail.sit_down().await;
        helper.begins();
        let model = helper.model().unwrap_or(&self.task.model).clone();
        let budget = model.budget;
        let mut history = vec![self.crew.brief(&hand.member, most_bytes(budget.most))];
        history.extend_from_slice(&hand.history);
        let tools = self.tools.for_helper(allowed.clone(), budget);
        let task = Task {
            history,
            model,
            tools: Some(tools.of_a_team(helper.seen(), hand.mail.clone())),
            painter: None,
            album: self.task.album.clone(),
            is_aside: false,
        };
        work(self.provider, &task, self.pace, helper).await
    }
}
