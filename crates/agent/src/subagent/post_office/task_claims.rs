use std::collections::BTreeMap;
use std::sync::{MutexGuard, PoisonError};

use common::{Correspondent, Letter, TeamChange};
use tokio::sync::watch;

use crate::subagent::post_office::{EVERYONE, Is, MAIN, Mailbox, Post, USER, is_main, same};
use crate::subagent::shared_tasks::{Board, NewTask};

const YOUR_OWN: &str = "What you do yourself doesn't go on the list: leave that task out.";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(in crate::subagent) enum OnList {
    #[default]
    No,
    Soon,
    Yes,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Next {
    Task { letter: Letter, words: String },
    Later,
    Nothing,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub(in crate::subagent) struct Hands {
    pub named: Vec<String>,
    pub at_work: usize,
    pub open: usize,
    pub all: usize,
}

impl Post {
    pub(in crate::subagent) fn board(&self) -> MutexGuard<'_, Board> {
        self.board.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(in crate::subagent) fn ring(&self) {
        self.news.send_replace(());
    }

    pub fn tell_changes(&self, tell: impl Fn(TeamChange)) {
        let mut board = self.board();
        if let Some(change) = board.change() {
            tell(change);
        }
    }

    fn give_names(&self, tasks: &mut [NewTask]) -> Result<(), String> {
        let known: Vec<(String, Is)> = {
            let places = self.places();
            let places = places.iter().skip(MAIN + 1);
            places.map(|place| (place.name.clone(), place.is)).collect()
        };
        let mut given: BTreeMap<String, String> = BTreeMap::new();
        for task in tasks {
            let asked = task.only.take().unwrap_or_default();
            let asked = asked.trim().trim_matches(['"', '\'', '@']).trim();
            if asked.is_empty() || same(asked, EVERYONE) || same(asked, USER) {
                continue;
            }
            if is_main(asked) {
                return Err(YOUR_OWN.into());
            }
            let name = given.entry(asked.to_lowercase()).or_insert_with(|| {
                let mut known = known.iter().filter(|(_, is)| *is != Is::Stopped);
                let known = known.find(|(name, _)| same(name, asked));
                known.map_or_else(|| self.name_for(asked), |(name, _)| name.clone())
            });
            task.only = Some(name.clone());
        }
        Ok(())
    }

    pub(in crate::subagent) fn share(&self, mut tasks: Vec<NewTask>) -> Result<Hands, String> {
        self.give_names(&mut tasks)?;
        let mut board = self.board();
        board.add(tasks)?;
        let places = self.places();
        let at_work = places
            .iter()
            .filter(|place| place.is == Is::Out && place.on_list != OnList::No);
        let at_work: Vec<&str> = at_work.map(|place| place.name.as_str()).collect();
        let mut named: Vec<String> = board.names().into_iter().collect();
        named.retain(|name| !at_work.contains(&name.as_str()));
        let hands = Hands {
            named,
            at_work: at_work.len(),
            open: board.how_many_are_open(),
            all: board.how_many(),
        };
        drop((places, board));
        self.ring();
        Ok(hands)
    }

    pub(in crate::subagent) fn most_at_once(&self) -> usize {
        self.most_at_once
    }

    pub(in crate::subagent) fn rested_workers(&self) -> Vec<String> {
        let places = self.places();
        let rested = places
            .iter()
            .filter(|p| p.on_list != OnList::No && p.has_come && p.is == Is::Back);
        rested.map(|place| place.name.clone()).collect()
    }

    pub(in crate::subagent) fn goes_on_the_list(&self, name: &str) -> bool {
        let is_known = {
            let mut places = self.places();
            let known = places.iter_mut().find(|place| same(&place.name, name));
            let known = known.filter(|place| place.is != Is::Stopped);
            let known = known.map(|place| {
                let has_other_work = place.is == Is::Out && place.on_list == OnList::No;
                place.on_list = match has_other_work {
                    true => OnList::Soon,
                    false => OnList::Yes,
                };
            });
            known.is_some()
        };
        if is_known {
            self.call(name);
        }
        is_known
    }

    pub(in crate::subagent) fn news_of_the_list(
        &self,
        is_over: bool,
        most_bytes: usize,
    ) -> Option<String> {
        self.board().news(is_over, most_bytes)
    }

    pub(in crate::subagent) fn has_news_of_the_list(&self) -> bool {
        self.board().has_news()
    }

    pub(in crate::subagent) fn was_told(&self, who: usize) -> bool {
        let place = &self.places()[who];
        place.on_list == OnList::Yes && place.was_told
    }

    pub(in crate::subagent) fn couldnt(&self, who: usize, why: &str) {
        let name = self.name_of(who);
        self.board().give_back(&name, why);
        self.goes_without(&name);
    }

    pub(in crate::subagent) fn goes_without(&self, name: &str) {
        self.board().goes_without(name);
        self.ring();
    }

    pub(in crate::subagent) fn main_is_over(&self) {
        {
            let main = &mut self.places()[MAIN];
            main.is = Is::Stopped;
            main.owes.clear();
        }
        self.ring();
    }
}

impl Mailbox {
    pub fn is_on_the_list(&self) -> bool {
        self.post.places()[self.me].on_list == OnList::Yes
    }

    pub fn holds_a_task(&self) -> bool {
        let name = self.post.name_of(self.me);
        self.post.board().held_by(&name).is_some()
    }

    pub(in crate::subagent) fn may_get_a_task(&self) -> bool {
        let name = self.post.name_of(self.me);
        self.is_on_the_list() && self.post.board().has_more_for(&name)
    }

    pub fn waits_for_a_task(&self) -> bool {
        let name = self.post.name_of(self.me);
        self.post.board().is_later_for(&name)
    }

    pub fn next_task(&self, most_bytes: usize) -> Next {
        let name = self.post.name_of(self.me);
        let mut board = self.post.board();
        let Some(number) = board.take_next(&name) else {
            return match board.has_more_for(&name) {
                true => Next::Later,
                false => Next::Nothing,
            };
        };
        let words = board.for_worker(number, most_bytes);
        let text = board.held_by(&name).map(|task| task.text.clone());
        drop(board);
        self.post.places()[self.me].written = 0;
        let letter = Letter {
            from: Correspondent::Main,
            to: Correspondent::Agent(name),
            text: text.unwrap_or_default(),
        };
        Next::Task { letter, words }
    }

    pub fn hand_in(&self, said: &str, went_well: bool) {
        let name = self.post.name_of(self.me);
        let was_a_task = self.post.board().finish(&name, said, went_well);
        self.post.places()[self.me].was_told = was_a_task;
        self.post.ring();
    }

    pub fn is_owed(&self) -> bool {
        let places = self.post.places();
        let mut others = places.iter().enumerate();
        others.any(|(who, place)| {
            let answers = place.is == Is::Out || (who == MAIN && place.is != Is::Stopped);
            answers && place.owes.contains(&self.me)
        })
    }

    pub fn answers_nobody(&self) {
        let owed = {
            let me = &mut self.post.places()[self.me];
            !std::mem::take(&mut me.owes).is_empty()
        };
        if owed {
            self.post.ring();
        }
    }

    pub fn news(&self) -> watch::Receiver<()> {
        self.post.news.subscribe()
    }

    pub async fn sit_down(&self) {
        if self.post.places()[self.me].seat.is_some() {
            return;
        }
        let seat = self.post.seats.clone().acquire_owned().await;
        self.post.places()[self.me].seat = seat.ok();
    }

    pub fn stand_up(&self) {
        self.post.places()[self.me].seat = None;
    }

    pub fn expect_a_team(&self) {
        self.post.places()[self.me].expects_a_team = true;
    }

    pub fn expects_a_team(&self) -> bool {
        let places = self.post.places();
        places.len() > 1 || places[self.me].expects_a_team
    }
}
