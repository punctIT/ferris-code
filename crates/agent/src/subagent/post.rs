use std::mem;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use common::{Correspondent, Letter};
use tokio::sync::Notify;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};

const MAIN: usize = 0;
const MAIN_NAMES: [&str; 4] = ["main", "main agent", "the main agent", "lead"];
const EVERYONE: &str = "all";
const LONGEST_LETTER: usize = 4000;
const MOST_LETTERS: usize = 15;
const MOST_CALLS: usize = 6;
const MOST_NAMES: usize = 12;

const TO_MAIN: &str = "Sent. The main agent reads this.";
const AT_WORK: &str = "Sent. It is at work and reads this before its next step.";
const EVERYONE_AT_WORK: &str = "Sent. Everyone at work reads this before their next step.";
const GOES_ON: &str =
    "Sent. It was done, and goes on with this now. Its report comes to you by itself.";
const GOES_ON_BESIDE: &str = "Sent. It was done, and goes on with this now. If you need its answer, end with your report: you go on when it writes to you.";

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
    writes: bool,
    letters: Vec<Letter>,
    met: Vec<usize>,
    written: usize,
    called: usize,
}

#[derive(Debug, Default)]
pub(crate) struct Post {
    places: Mutex<Vec<Place>>,
    calls: Mutex<Option<UnboundedSender<usize>>>,
    bell: Notify,
}

#[derive(Debug, Clone)]
pub(crate) struct Mailbox {
    post: Arc<Post>,
    me: usize,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Sent {
    pub letter: Letter,
    pub what_happens: &'static str,
}

fn same(a: &str, b: &str) -> bool {
    a.to_lowercase() == b.to_lowercase()
}

fn is_main(name: &str) -> bool {
    MAIN_NAMES.iter().any(|known| same(known, name))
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
            !taken && !is_main(name) && !same(EVERYONE, name)
        };
        let mut names = (2..).map(|number| format!("{title} {number}"));
        let first = Some(title.to_owned()).filter(|name| is_free(name));
        first
            .or_else(|| names.find(|name| is_free(name)))
            .unwrap_or_default()
    }

    pub fn join(self: &Arc<Self>, name: &str, works: bool) -> Mailbox {
        let mut places = self.places();
        places.push(Place {
            name: name.to_owned(),
            is: Is::Out,
            works,
            has_come: true,
            ..Place::default()
        });
        Mailbox {
            post: self.clone(),
            me: places.len() - 1,
        }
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
        let has_letters = {
            let place = &mut self.places()[who];
            place.is = match how {
                Leaves::Stopped => Is::Stopped,
                Leaves::Done | Leaves::Refused => Is::Back,
            };
            if how != Leaves::Done {
                place.letters.clear();
            }
            !place.letters.is_empty()
        };
        if has_letters {
            self.call_back(who);
        }
    }
}

impl Mailbox {
    pub fn of_main(former: &[String]) -> Self {
        let main = Place {
            name: MAIN_NAMES[0].into(),
            ..Place::default()
        };
        let former = former.iter().map(|name| Place {
            name: name.clone(),
            ..Place::default()
        });
        let places = [main].into_iter().chain(former).collect();
        Self {
            post: Arc::new(Post {
                places: Mutex::new(places),
                ..Post::default()
            }),
            me: MAIN,
        }
    }

    pub(crate) fn post(&self) -> &Arc<Post> {
        &self.post
    }

    pub(super) fn whose(&self) -> usize {
        self.me
    }

    pub fn is_main(&self) -> bool {
        self.me == MAIN
    }

    pub fn may_write(&self) -> bool {
        let mut places = self.post.places();
        if self.is_main() {
            return places.len() > 1;
        }
        if !places[self.me].writes {
            let anyone = self.team(&places).next().is_some();
            places[self.me].writes = anyone;
        }
        places[self.me].writes
    }

    fn team<'a>(&'a self, places: &'a [Place]) -> impl Iterator<Item = usize> + 'a {
        let i_work = places[self.me].works;
        let others = places.iter().enumerate().skip(MAIN + 1);
        let others = others.filter(move |(who, place)| {
            let is_near = place.is == Is::Out || place.works;
            *who != self.me && place.has_come && is_near && (place.works || i_work)
        });
        others.map(|(who, _)| who)
    }

    pub fn meets(&self) -> Option<String> {
        if self.is_main() {
            return None;
        }
        let mut places = self.post.places();
        let mut new: Vec<usize> = self.team(&places).collect();
        new.retain(|who| !places[self.me].met.contains(who));
        if new.is_empty() {
            return None;
        }
        let newest = new.iter().rev().take(MOST_NAMES).rev();
        let names: Vec<String> = newest
            .map(|who| match &places[*who] {
                place if place.is == Is::Out => format!("\"{}\"", place.name),
                place => format!("\"{}\" (done)", place.name),
            })
            .collect();
        places[self.me].met.extend(new);
        Some(format!(
            "[Beside you in the team: {}. tell_agent writes to them.]",
            names.join(", ")
        ))
    }

    pub fn open(&self) -> Vec<Letter> {
        mem::take(&mut self.post.places()[self.me].letters)
    }

    pub fn has_letters(&self) -> bool {
        !self.post.places()[self.me].letters.is_empty()
    }

    pub async fn called(&self) {
        while !self.has_letters() {
            self.post.bell.notified().await;
        }
    }

    pub fn write(&self, to: &str, text: &str) -> Result<Sent, String> {
        let text = text.trim();
        if text.is_empty() {
            return Err("The message is empty.".into());
        }
        if text.len() > LONGEST_LETTER {
            return Err("The message is too long. Write only what changes their work.".into());
        }
        let mut places = self.post.places();
        if !self.is_main() && places[self.me].written >= MOST_LETTERS {
            return Err("You wrote enough messages. Say the rest in your report.".into());
        }
        let from = places[self.me].correspondent();
        let letter = |to| Letter {
            from,
            to,
            text: text.to_owned(),
        };
        let to = to.trim().trim_matches(['"', '\'', '@']).trim();
        if same(to, EVERYONE) {
            let mut at_work: Vec<usize> = self.team(&places).collect();
            at_work.retain(|who| places[*who].is == Is::Out);
            if at_work.is_empty() {
                return Err("Nobody else is at work now.".into());
            }
            let letter = letter(Correspondent::Everyone);
            for who in at_work {
                places[who].take(letter.clone());
            }
            places[self.me].written += 1;
            return Ok(Sent {
                letter,
                what_happens: EVERYONE_AT_WORK,
            });
        }
        let who = self.find(&places, to)?;
        let place = &mut places[who];
        let letter = letter(place.correspondent());
        let was = place.is;
        if who != MAIN && was != Is::Out && !self.is_main() {
            if was == Is::Stopped {
                return Err("The user stopped this agent. Say it in your report.".into());
            }
            if place.called >= MOST_CALLS {
                return Err("It went on many times already. Say the rest in your report.".into());
            }
            place.called += 1;
        }
        place.take(letter.clone());
        places[self.me].written += 1;
        drop(places);
        let what_happens = if who == MAIN {
            self.post.bell.notify_one();
            TO_MAIN
        } else if was == Is::Out {
            AT_WORK
        } else if !self.post.call_back(who) {
            self.post.places()[who].letters.clear();
            return Err("It is done and can't go on now.".into());
        } else if self.is_main() {
            GOES_ON
        } else {
            GOES_ON_BESIDE
        };
        Ok(Sent {
            letter,
            what_happens,
        })
    }

    fn find(&self, places: &[Place], to: &str) -> Result<usize, String> {
        if is_main(to) && !self.is_main() {
            return Ok(MAIN);
        }
        let known = places.iter().enumerate().skip(MAIN + 1);
        let known: Vec<(usize, &str)> = known
            .filter(|(who, place)| *who != self.me && (place.has_come || self.is_main()))
            .map(|(who, place)| (who, &*place.name))
            .collect();
        if let Some((who, _)) = known.iter().find(|(_, name)| same(name, to)) {
            return Ok(*who);
        }
        let to_find = to.to_lowercase();
        let mut like = known.iter().filter(|(_, name)| {
            let name = name.to_lowercase();
            !to_find.is_empty() && name.contains(&to_find)
        });
        if let (Some((who, _)), None) = (like.next(), like.next()) {
            return Ok(*who);
        }
        let main = (!self.is_main()).then_some(MAIN_NAMES[0]);
        let names = known.iter().rev().take(MOST_NAMES).rev();
        let names: Vec<&str> = main
            .into_iter()
            .chain(names.map(|(_, name)| *name))
            .collect();
        Err(match names[..] {
            [] => "There is no agent to write to yet.".into(),
            _ => format!(
                "There is no agent \"{to}\". You can write to: {}.",
                names.join(", ")
            ),
        })
    }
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
        self.writes = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn team(works: &[(&str, bool)]) -> (Mailbox, Vec<Mailbox>, UnboundedReceiver<usize>) {
        let main = Mailbox::of_main(&["Old work".into()]);
        let calls = main.post().open();
        let joined = works.iter();
        let joined = joined.map(|(name, works)| {
            let name = main.post().name_for(name);
            main.post().join(&name, *works)
        });
        let joined = joined.collect();
        (main, joined, calls)
    }

    fn texts(mail: &Mailbox) -> Vec<(String, String)> {
        let letters = mail.open().into_iter();
        letters
            .map(|letter| (letter.from.name().to_owned(), letter.text))
            .collect()
    }

    #[test]
    fn a_message_waits_until_it_is_read() {
        let (main, team, _calls) = team(&[("Write it", true), ("Test it", true)]);
        let [writer, tester] = &team[..] else {
            panic!("two agents");
        };
        let sent = tester.write(" \"write IT\" ", " Line 3 is wrong ").unwrap();
        assert_eq!(
            (sent.letter.to.name(), sent.what_happens),
            ("Write it", AT_WORK)
        );
        assert!(writer.has_letters() && !tester.has_letters());
        let from = "Test it".to_owned();
        assert_eq!(texts(writer), [(from.clone(), "Line 3 is wrong".into())]);
        assert!(!writer.has_letters());

        assert_eq!(tester.write("main", "Hi").unwrap().what_happens, TO_MAIN);
        assert_eq!(texts(&main), [(from, "Hi".into())]);
        assert_eq!(
            main.write("all", "Stop at noon").unwrap().letter.to,
            Correspondent::Everyone
        );
        assert_eq!(
            texts(writer),
            [("main agent".into(), "Stop at noon".into())]
        );
        assert_eq!(texts(tester).len(), 1);
    }

    #[test]
    fn someone_who_is_done_is_called_back_once() {
        let (main, team, mut calls) = team(&[("Write it", true), ("Test it", true)]);
        let post = main.post();
        post.leaves(team[0].whose(), Leaves::Done);
        assert_eq!(post.away(), 1);
        let sent = team[1].write("Write it", "Fix line 3").unwrap();
        assert_eq!(sent.what_happens, GOES_ON_BESIDE);
        assert_eq!(post.away(), 2);
        let again = team[1].write("Write it", "And line 4").unwrap();
        assert_eq!(again.what_happens, AT_WORK);
        assert_eq!(calls.try_recv(), Ok(team[0].whose()));
        assert!(calls.try_recv().is_err());
        assert_eq!(texts(&team[0]).len(), 2);

        team[1].write("Write it", "One more").unwrap();
        post.leaves(team[0].whose(), Leaves::Done);
        assert_eq!(calls.try_recv(), Ok(team[0].whose()));
        assert_eq!(post.away(), 2);

        let old = main.write("old work", "Go on").unwrap();
        assert_eq!(
            (old.letter.to.name(), old.what_happens),
            ("Old work", GOES_ON)
        );
        assert_eq!(calls.try_recv(), Ok(1));
    }

    #[test]
    fn only_the_main_agent_calls_back_who_the_user_stopped() {
        let (main, team, mut calls) = team(&[("Write it", true), ("Test it", true)]);
        team[1].write("Write it", "Fix line 3").unwrap();
        main.post().leaves(team[0].whose(), Leaves::Stopped);
        assert!(calls.try_recv().is_err() && !team[0].has_letters());
        let refused = team[1].write("Write it", "Fix line 3").unwrap_err();
        assert!(refused.contains("The user stopped"));
        assert!(main.write("Write it", "Fix line 3").is_ok());
        assert!(calls.try_recv().is_ok());
    }

    #[test]
    fn a_talk_without_end_is_cut_short() {
        let (main, team, _calls) = team(&[("Write it", true), ("Test it", true)]);
        main.post().leaves(team[0].whose(), Leaves::Done);
        for _ in 0..MOST_CALLS {
            team[1].write("Write it", "Again").unwrap();
            team[0].open();
            main.post().leaves(team[0].whose(), Leaves::Done);
            team[1].open();
        }
        let refused = team[1].write("Write it", "Again").unwrap_err();
        assert!(refused.contains("many times"));
        for _ in MOST_CALLS..MOST_LETTERS {
            team[1].write("main", "Hi").unwrap();
        }
        assert!(team[1].write("main", "Hi").unwrap_err().contains("enough"));
        assert!(main.write("Test it", &"long".repeat(2000)).is_err());
        assert!(main.write("Test it", " ").is_err());
    }

    #[test]
    fn names_are_never_the_same() {
        let (main, _team, _calls) = team(&[("Test it", true), ("test it", true), ("Main", false)]);
        let refused = main.write("somebody", "Hi").unwrap_err();
        assert!(refused.ends_with("write to: Old work, Test it, test it 2, Main 2."));
        assert_eq!(
            main.write("it 2", "Hi").unwrap().letter.to.name(),
            "test it 2"
        );
        assert!(main.write("it", "Hi").is_err());
        let alone = Mailbox::of_main(&[]);
        assert!(!alone.may_write());
        assert!(alone.write("all", "Hi").is_err() && alone.write("x", "Hi").is_err());
    }

    #[test]
    fn those_who_only_look_know_only_the_ones_who_work() {
        let (main, lookers, _calls) = team(&[("Look here", false), ("Look there", false)]);
        assert!(lookers.iter().all(|mail| !mail.may_write()));
        assert_eq!(lookers[0].meets(), None);
        let writer = main.post().join("Write it", true);
        let note = "[Beside you in the team: \"Write it\". tell_agent writes to them.]";
        assert_eq!(lookers[0].meets().as_deref(), Some(note));
        assert_eq!(lookers[0].meets(), None);
        assert!(lookers[0].may_write() && writer.may_write());
        main.post().leaves(lookers[1].whose(), Leaves::Done);
        let met = writer.meets().unwrap();
        assert!(met.contains("\"Look here\"") && !met.contains("Look there"));
        main.post().leaves(writer.whose(), Leaves::Done);
        let tester = main.post().join("Test it", true);
        assert!(tester.meets().unwrap().contains("\"Write it\" (done)"));
        assert!(lookers[0].may_write());
    }
}
