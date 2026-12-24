use std::mem;
use std::sync::{Arc, Mutex, PoisonError};

use common::{Correspondent, Letter, TeamTask};

use crate::subagent::post_office::{
    EVERYONE, Is, MAIN, MAIN_NAMES, Place, Post, USER, Unclaimed, is_like, is_main, same,
};
use crate::subagent::shared_tasks::Board;

pub(super) const LONGEST_LETTER: usize = 4000;
pub(super) const MOST_LETTERS: usize = 15;
pub(super) const CUT: &str = " […]";
pub(super) const MOST_CALLS: usize = 6;
const MOST_NAMES: usize = 12;

pub(super) const TO_USER: &str = "Sent. The user sees this. Go on.";
pub(super) const TO_MAIN: &str = "Sent. The main agent reads this.";
pub(super) const NOT_THERE: &str = "Sent. Nobody has this name yet: an agent that starts with it reads this first, and its answer comes to you by itself. If you have nothing else to do, end with what you have: you go on when it writes.";
pub(super) const AT_WORK: &str = "Sent. It is at work and reads this before its next step.";
pub(super) const ANSWERS: &str = "Sent. It is at work and reads this before its next step. Its answer comes to you by itself: go on with something else, or end with what you have and you go on when it answers.";
pub(super) const EVERYONE_AT_WORK: &str =
    "Sent. Everyone at work reads this before their next step.";
pub(super) const GOES_ON: &str =
    "Sent. It was done, and goes on with this now. Its report comes to you by itself.";
pub(super) const GOES_ON_BESIDE: &str = "Sent. It was done, and goes on with this now. If you need its answer, end with what you have: you go on when it writes to you.";

#[derive(Debug, Clone)]
pub(crate) struct Mailbox {
    pub(super) post: Arc<Post>,
    pub(super) me: usize,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Sent {
    pub letter: Letter,
    pub what_happens: &'static str,
}

impl Mailbox {
    pub fn of_main(former: &[String], tasks: Vec<TeamTask>) -> Self {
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
                board: Mutex::new(Board::left_from(tasks)),
                ..Post::default()
            }),
            me: MAIN,
        }
    }

    pub(crate) fn post(&self) -> &Arc<Post> {
        &self.post
    }

    pub(in crate::subagent) fn whose(&self) -> usize {
        self.me
    }

    pub fn is_main(&self) -> bool {
        self.me == MAIN
    }

    pub fn may_write(&self) -> bool {
        !self.is_main() || self.expects_a_team()
    }

    fn team<'a>(&'a self, places: &'a [Place]) -> impl Iterator<Item = usize> + 'a {
        let others = places.iter().enumerate().skip(MAIN + 1);
        let others = others.filter(move |(who, place)| {
            let is_near = place.is == Is::Out || place.works;
            *who != self.me && place.has_come && is_near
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
            "[Beside you in the team: {}. Write to them with tell_agent, never through a file. What they write comes to you by itself.]",
            names.join(", ")
        ))
    }

    pub fn open(&self) -> Vec<Letter> {
        mem::take(&mut self.post.places()[self.me].letters)
    }

    pub fn owes(&self) -> bool {
        !self.post.places()[self.me].owes.is_empty()
    }

    pub fn has_letters(&self) -> bool {
        !self.post.places()[self.me].letters.is_empty()
    }

    pub async fn called(&self) {
        while !self.has_letters() {
            self.post.bell.notified().await;
        }
    }

    pub fn answer(&self, said: &str) -> Vec<Letter> {
        let said = shortened(said.trim());
        let names: Vec<String> = {
            let mut places = self.post.places();
            let owed = mem::take(&mut places[self.me].owes);
            let me = &mut places[self.me];
            let user = mem::take(&mut me.owes_the_user);
            me.written = me.written.min(MOST_LETTERS.saturating_sub(owed.len() + 1));
            let names = owed.iter().map(|who| places[*who].name.clone());
            names.chain(user.then(|| USER.to_owned())).collect()
        };
        let sent = names.iter().map(|name| self.write(name, &said, false));
        sent.filter_map(|sent| Some(sent.ok()?.letter)).collect()
    }

    pub fn heard_the_user(&self) {
        self.post.places()[self.me].owes_the_user = !self.is_main();
    }

    pub fn write(&self, to: &str, text: &str, waits: bool) -> Result<Sent, String> {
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
        if same(to, USER) && !self.is_main() {
            let me = &mut places[self.me];
            (me.written, me.owes_the_user) = (me.written + 1, false);
            return Ok(Sent {
                letter: letter(Correspondent::User),
                what_happens: TO_USER,
            });
        }
        if same(to, EVERYONE) {
            let mut at_work: Vec<usize> = self.team(&places).collect();
            at_work.retain(|who| places[*who].is == Is::Out);
            if at_work.is_empty() {
                return Err("Nobody else is at work now.".into());
            }
            let letter = letter(Correspondent::Everyone);
            for who in at_work {
                places[who].take(letter.clone());
                if waits && !self.is_main() && !places[who].owes.contains(&self.me) {
                    places[who].owes.push(self.me);
                }
            }
            places[self.me].written += 1;
            drop(places);
            self.post.ring();
            return Ok(Sent {
                letter,
                what_happens: EVERYONE_AT_WORK,
            });
        }
        let who = match self.find(&places, to) {
            Err(_) if !self.is_main() && !to.is_empty() => {
                places[self.me].written += 1;
                return Ok(self.leave_for(to, letter(Correspondent::Agent(to.to_owned())), waits));
            }
            found => found?,
        };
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
        let is_asked = waits && !self.is_main() && !place.owes.contains(&self.me);
        if is_asked {
            place.owes.push(self.me);
        }
        let me = &mut places[self.me];
        me.owes.retain(|asked| *asked != who);
        me.written += 1;
        drop(places);
        self.post.ring();
        let what_happens = if who == MAIN {
            self.post.bell.notify_one();
            TO_MAIN
        } else if was == Is::Out {
            if is_asked { ANSWERS } else { AT_WORK }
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

    fn leave_for(&self, name: &str, letter: Letter, waits: bool) -> Sent {
        let unclaimed = self.post.unclaimed.lock();
        unclaimed
            .unwrap_or_else(PoisonError::into_inner)
            .push(Unclaimed {
                from: self.me,
                name: name.to_owned(),
                text: letter.text.clone(),
                waits,
            });
        Sent {
            letter,
            what_happens: NOT_THERE,
        }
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
        let mut like = known.iter().filter(|(_, name)| is_like(name, to));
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

fn shortened(said: &str) -> String {
    if said.len() <= LONGEST_LETTER {
        return said.to_owned();
    }
    let end = said.floor_char_boundary(LONGEST_LETTER - CUT.len());
    format!("{}{CUT}", &said[..end])
}
