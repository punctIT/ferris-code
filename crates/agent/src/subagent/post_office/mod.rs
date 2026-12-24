mod mailbox;
pub(super) mod task_claims;
#[cfg(test)]
mod tests;

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use common::{Correspondent, Letter};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};
use tokio::sync::{Notify, OwnedSemaphorePermit, Semaphore, watch};

use crate::machine;
use crate::subagent::shared_tasks::Board;

pub(super) use crate::subagent::post_office::task_claims::Hands;
pub(crate) use crate::subagent::post_office::task_claims::Next;
use crate::subagent::post_office::task_claims::OnList;
pub(crate) use mailbox::Mailbox;

const MAIN: usize = 0;
const MAIN_NAMES: [&str; 4] = ["main", "main agent", "the main agent", "lead"];
const EVERYONE: &str = "all";
const USER: &str = "user";
const SHORTEST_NAME: usize = 2;
const GAVE_UP: &str = "The agent couldn't go on.";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Is {
    Out,
    #[default]
    Back,
    Stopped,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Leaves {
    Done,
    Stopped,
    Refused,
}

#[derive(Debug, Default)]
struct Place {
    name: String,
    is: Is,
    works: bool,
    has_come: bool,
    letters: Vec<Letter>,
    met: Vec<usize>,
    written: usize,
    called: usize,
    owes: Vec<usize>,
    owes_the_user: bool,
    on_list: OnList,
    was_told: bool,
    expects_a_team: bool,
    seat: Option<OwnedSemaphorePermit>,
}

#[derive(Debug)]
pub(crate) struct Post {
    places: Mutex<Vec<Place>>,
    board: Mutex<Board>,
    news: watch::Sender<()>,
    seats: Arc<Semaphore>,
    most_at_once: usize,
    unclaimed: Mutex<Vec<Unclaimed>>,
    calls: Mutex<Option<UnboundedSender<usize>>>,
    bell: Notify,
}

impl Default for Post {
    fn default() -> Self {
        let most_at_once = machine::agents_at_once();
        Self {
            places: Mutex::default(),
            board: Mutex::default(),
            news: watch::Sender::default(),
            seats: Arc::new(Semaphore::new(most_at_once)),
            most_at_once,
            unclaimed: Mutex::default(),
            calls: Mutex::default(),
            bell: Notify::default(),
        }
    }
}

#[derive(Debug)]
struct Unclaimed {
    from: usize,
    name: String,
    text: String,
    waits: bool,
}

fn same(a: &str, b: &str) -> bool {
    a.to_lowercase() == b.to_lowercase()
}

fn is_like(a: &str, b: &str) -> bool {
    let plain = |name: &str| -> String {
        let letters = name.chars().filter(|c| c.is_alphanumeric());
        letters.flat_map(char::to_lowercase).collect()
    };
    let (a, b) = (plain(a), plain(b));
    a.len().min(b.len()) >= SHORTEST_NAME && (a.contains(&b) || b.contains(&a))
}

fn is_main(name: &str) -> bool {
    MAIN_NAMES.iter().any(|known| same(known, name))
}

impl Place {
    fn correspondent(&self) -> Correspondent {
        if self.name == MAIN_NAMES[0] {
            return Correspondent::Main;
        }
        Correspondent::Agent(self.name.clone())
    }

    fn take(&mut self, letter: Letter) {
        self.letters.push(letter);
    }
}

impl Unclaimed {
    fn reaches(self, who: usize, places: &mut [Place]) {
        let text = match who {
            MAIN => format!("For \"{}\", who isn't there: {}", self.name, self.text),
            _ => self.text,
        };
        let letter = Letter {
            from: places[self.from].correspondent(),
            to: places[who].correspondent(),
            text,
        };
        let place = &mut places[who];
        place.take(letter);
        if self.waits && who != MAIN && !place.owes.contains(&self.from) {
            place.owes.push(self.from);
        }
    }
}

impl Post {
    fn places(&self) -> MutexGuard<'_, Vec<Place>> {
        self.places.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn open(&self) -> UnboundedReceiver<usize> {
        let (call, calls) = unbounded_channel();
        *self.calls.lock().unwrap_or_else(PoisonError::into_inner) = Some(call);
        calls
    }

    pub fn name_for(&self, title: &str) -> String {
        let places = self.places();
        let is_free = |name: &str| {
            let taken = places.iter().any(|place| same(&place.name, name));
            !taken && !is_main(name) && !same(EVERYONE, name) && !same(USER, name)
        };
        let mut names = (2..).map(|number| format!("{title} {number}"));
        let first = Some(title.to_owned()).filter(|name| is_free(name));
        first
            .or_else(|| names.find(|name| is_free(name)))
            .unwrap_or_default()
    }

    pub fn join(self: &Arc<Self>, name: &str, works: bool, on_list: bool) -> Mailbox {
        let mut places = self.places();
        places.push(Place {
            name: name.to_owned(),
            is: Is::Out,
            works,
            has_come: true,
            on_list: if on_list { OnList::Yes } else { OnList::No },
            was_told: on_list,
            ..Place::default()
        });
        let me = places.len() - 1;
        for letter in self.unclaimed(|letter| is_like(&letter.name, name)) {
            letter.reaches(me, &mut places);
        }
        Mailbox {
            post: self.clone(),
            me,
        }
    }

    fn unclaimed(&self, wanted: impl Fn(&Unclaimed) -> bool) -> Vec<Unclaimed> {
        let mut unclaimed = (self.unclaimed.lock()).unwrap_or_else(PoisonError::into_inner);
        unclaimed.extract_if(.., |letter| wanted(letter)).collect()
    }

    pub(super) fn settle(&self) -> bool {
        let left = self.unclaimed(|_| true);
        let any = !left.is_empty();
        for letter in left {
            let mut places = self.places();
            let others = places.iter().enumerate().skip(MAIN + 1);
            let others = others.filter(|(who, place)| *who != letter.from && place.has_come);
            let others: Vec<usize> = others.map(|(who, _)| who).collect();
            let only = match others[..] {
                [who] if places[who].is != Is::Stopped => Some(who),
                _ => None,
            };
            let who = only.unwrap_or(MAIN);
            letter.reaches(who, &mut places);
            drop(places);
            if only.is_some() {
                self.call_back(who);
            }
            self.ring();
        }
        any
    }

    pub(super) fn comes_back(self: &Arc<Self>, who: usize, works: bool) -> Mailbox {
        let place = &mut self.places()[who];
        (place.works, place.has_come) = (works, true);
        Mailbox {
            post: self.clone(),
            me: who,
        }
    }

    pub(super) fn name_of(&self, who: usize) -> String {
        self.places()[who].name.clone()
    }

    pub(super) fn away(&self) -> usize {
        let places = self.places();
        places.iter().filter(|place| place.is == Is::Out).count()
    }

    pub(super) fn call(&self, name: &str) {
        let known = self.places().iter().position(|p| same(&p.name, name));
        if let Some(who) = known {
            self.call_back(who);
        }
    }

    fn call_back(&self, who: usize) -> bool {
        let place = &mut self.places()[who];
        if place.is == Is::Out {
            return true;
        }
        let calls = self.calls.lock().unwrap_or_else(PoisonError::into_inner);
        let is_heard = calls.as_ref().is_some_and(|calls| calls.send(who).is_ok());
        if is_heard {
            place.is = Is::Out;
        }
        is_heard
    }

    pub(super) fn leaves(&self, who: usize, how: Leaves) {
        let name = self.name_of(who);
        {
            let mut board = self.board();
            board.give_back(&name, GAVE_UP);
            if how != Leaves::Done {
                board.goes_without(&name);
            }
        }
        let goes_on = {
            let place = &mut self.places()[who];
            place.seat = None;
            place.is = match how {
                Leaves::Stopped => Is::Stopped,
                Leaves::Done | Leaves::Refused => Is::Back,
            };
            if how != Leaves::Done {
                place.letters.clear();
                place.owes.clear();
            }
            let is_next = place.on_list == OnList::Soon;
            if is_next {
                (place.on_list, place.was_told) = (OnList::Yes, true);
            }
            !place.letters.is_empty() || (is_next && how == Leaves::Done)
        };
        if goes_on {
            self.call_back(who);
        }
        self.ring();
    }
}
