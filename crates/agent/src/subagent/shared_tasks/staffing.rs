use crate::provider::Call;
use crate::subagent::post_office::Hands;
use crate::subagent::shared_tasks::wording::at_first;
use crate::subagent::{Dispatch, Team};
use crate::tools::{ShareTasks, SpawnAgent};
use crate::turn::{Done, Host};

const USUAL: usize = 8;
const USUAL_IF_TIGHT: usize = 3;
const MOST_NAMED: usize = 12;
const KINDS: [&str; 2] = ["general", "explore"];

const PLAN_FIRST: &str = "Plan mode is on, so nobody works yet. Put these tasks in your plan and show it with propose_plan: they can start after the user says yes.";
const NOTHING_LEFT: &str = "Nothing is left on the shared list. Give the tasks.";
const STAY_THERE: &str = "The tasks stay on the list: use share_tasks with no tasks to try again.";
const BY_ITSELF: &str = "What came out of all of them comes to you by itself when they are done. Don't do these tasks yourself. If nothing else is left for you, end your answer in one short sentence and don't guess what will come out.";

impl<H: Host> Team<'_, H> {
    pub async fn share(&mut self, call: &Call, stays: bool) -> Done {
        let Some(dispatch) = self.dispatch else {
            return Done::unclear("There are no agents to send.");
        };
        if dispatch.only_plans() {
            return Done::badly(PLAN_FIRST);
        }
        let mut asked = match ShareTasks::read(call) {
            Ok(asked) => asked,
            Err(why) => return Done::unclear(why),
        };
        let post = dispatch.mail().post();
        let hands = match post.share(std::mem::take(&mut asked.tasks)) {
            Ok(hands) if hands.open == 0 => return Done::unclear(NOTHING_LEFT),
            Ok(hands) => hands,
            Err(why) => return Done::unclear(why),
        };
        dispatch.tell_changes();
        let (all, open) = (hands.all, hands.open);
        let already = hands.at_work;
        let named = hands.named.clone();
        let (started, why) = self.staff(dispatch, &asked, hands).await;
        for name in named.iter().filter(|name| !started.contains(name)) {
            post.goes_without(name);
        }
        dispatch.tell_changes();
        if started.is_empty() && already == 0 {
            let why = why.unwrap_or_default();
            return Done::badly(format!("No agent could start: {why}\n{STAY_THERE}"));
        }
        if stays {
            self.wait().await;
            if let Some(news) = self.news() {
                return Done::well(news);
            }
        }
        let named: Vec<String> = started.iter().take(MOST_NAMED).cloned().collect();
        let more = started.len().saturating_sub(MOST_NAMED);
        let names = match (named.is_empty(), more) {
            (true, _) => String::new(),
            (false, 0) => format!(" Started now: {}.", named.join(", ")),
            (false, more) => format!(" Started now: {} and {more} more.", named.join(", ")),
        };
        let less = why.map(|why| format!(" No more could start: {why}"));
        Done::well(format!(
            "The shared list has {all} tasks, and {open} aren't done yet.{names}{} {BY_ITSELF}",
            less.unwrap_or_default()
        ))
    }

    async fn staff(
        &self,
        dispatch: &Dispatch<'_, H>,
        asked: &ShareTasks,
        hands: Hands,
    ) -> (Vec<String>, Option<String>) {
        let post = dispatch.mail().post();
        let mut started = Vec::new();
        for name in &hands.named {
            if !post.goes_on_the_list(name) {
                let own = Some(name.as_str()).filter(|name| dispatch.has_kind(name));
                match self.hire(dispatch, asked, own, name).await {
                    Ok(()) => {}
                    Err(why) => return (started, Some(why)),
                }
            }
            started.push(name.clone());
        }
        let usual = match self.budget.is_tight() {
            true => USUAL_IF_TIGHT,
            false => USUAL,
        };
        let wanted = asked.agents.unwrap_or(usual);
        let wanted = wanted.min(hands.open).min(post.most_at_once());
        let mut rested = post.rested_workers().into_iter();
        for _ in (hands.at_work + started.len())..wanted {
            if let Some(name) = rested.next().filter(|name| post.goes_on_the_list(name)) {
                started.push(name);
                continue;
            }
            let mut names = (1..).map(|number| format!("Agent {number}"));
            let free = names.find(|name| post.name_for(name) == *name);
            let name = free.unwrap_or_default();
            match self.hire(dispatch, asked, None, &name).await {
                Ok(()) => started.push(name),
                Err(why) => return (started, Some(why)),
            }
        }
        (started, None)
    }

    async fn hire(
        &self,
        dispatch: &Dispatch<'_, H>,
        asked: &ShareTasks,
        own: Option<&str>,
        name: &str,
    ) -> Result<(), String> {
        let mut usual = KINDS.into_iter().filter(|kind| dispatch.has_kind(kind));
        let kind = own.or(asked.kind.as_deref()).or_else(|| usual.next());
        let errand = SpawnAgent {
            kind: kind.unwrap_or(KINDS[0]).to_owned(),
            title: name.to_owned(),
            task: at_first(asked.about.as_deref()),
            model: asked.model.clone(),
        };
        let hand = dispatch.hire(errand, true).await;
        self.start(hand.map_err(|done| done.content)?);
        Ok(())
    }
}
