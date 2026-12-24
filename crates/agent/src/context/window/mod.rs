mod forgetting;

#[cfg(test)]
mod tests;

use std::ops::RangeInclusive;

use crate::context::budget::token_count;
use crate::context::summary::Kept;
use crate::context::window::forgetting::{
    AS_BEFORE, AS_LATER, CUT, NO_PICTURES, NO_ROOM, OLD_REPORT, REMOVED, forget_old_looks,
    forget_old_pages, forget_written, say_once,
};
use crate::context::{Budget, summary};
use crate::provider::{ChatMessage, ToolSpec};

const WORTH_IT: u32 = 4;
const MOST_TRIES: usize = 6;
const SHARE_OF_THE_END: u32 = 3;
const SHORT: usize = 600;
const LEAST_KEPT: usize = 400;
const ENOUGH_TO_LEARN: u32 = 500;
const LIKELY: RangeInclusive<u32> = 60..=250;

pub struct Window {
    talk: Vec<ChatMessage>,
    sent: Vec<ChatMessage>,
    budget: Budget,
    tools: u32,
    percent: u32,
}

pub struct Parting {
    pub old: Vec<ChatMessage>,
    pub words: Kept,
    kept: Vec<ChatMessage>,
}

impl Window {
    pub fn new(talk: Vec<ChatMessage>, budget: Budget, tools: &[ToolSpec]) -> Self {
        let mut window = Self {
            sent: Vec::new(),
            talk: since_summary(talk),
            budget,
            tools: tools.iter().map(token_count::of_tool).sum(),
            percent: 100,
        };
        window.sent = window.fit();
        window
    }

    pub fn set_tools(&mut self, tools: &[ToolSpec]) {
        self.tools = tools.iter().map(token_count::of_tool).sum();
        self.make_room();
    }

    pub fn messages(&self) -> &[ChatMessage] {
        &self.sent
    }

    pub fn has_pictures(&self) -> bool {
        self.sent
            .iter()
            .any(|message| !message.pictures().is_empty())
    }

    pub fn push(&mut self, message: ChatMessage) {
        self.talk.push(message.clone());
        self.sent.push(message);
        if self.budget.is_tight() {
            forget_old_pages(&mut self.sent);
        }
        say_once(&mut self.sent, AS_BEFORE);
        self.make_room();
    }

    pub fn tokens(&self) -> u32 {
        self.size(&self.sent).saturating_mul(self.percent) / 100
    }

    pub fn learn(&mut self, counted: u32) {
        let guess = self.size(&self.sent);
        let percent = counted.saturating_mul(100) / guess.max(1);
        let is_likely = guess >= ENOUGH_TO_LEARN && LIKELY.contains(&percent);
        if is_likely && !self.has_pictures() {
            self.percent = percent;
        }
    }

    fn room(&self) -> u32 {
        self.budget.room().saturating_mul(100) / self.percent
    }

    fn tokens_in(&self, message: &ChatMessage) -> u32 {
        token_count::of_message(message, self.budget.a_picture)
    }

    pub fn parting(&self) -> Option<Parting> {
        if self.sent.len() == self.talk.len() {
            return None;
        }
        let question = question(&self.talk)?;
        let end = self.where_the_end_begins(question);
        let old = self.talk[system(&self.talk)..end].to_vec();
        let asked = &self.talk[question];
        let asked = (question < end).then_some(asked);
        let goes = |message: &&ChatMessage| {
            !matches!(message, ChatMessage::Summary { .. }) && Some(*message) != asked
        };
        let weight: u32 = old.iter().filter(goes).map(|m| self.tokens_in(m)).sum();
        if weight < self.room() / WORTH_IT {
            return None;
        }
        let end = self.talk[end..].iter().map(plain);
        Some(Parting {
            words: Kept::from(&old, asked),
            kept: asked.cloned().into_iter().chain(end).collect(),
            old,
        })
    }

    fn where_the_end_begins(&self, question: usize) -> usize {
        let last = last_step(&self.talk).filter(|step| *step > question);
        let mut end = last.unwrap_or(question);
        let first = head(&self.talk) + 1;
        let mut left = self.room().saturating_sub(self.tools) / SHARE_OF_THE_END;
        let mut place = self.talk.len();
        while place > first {
            place -= 1;
            let message = &self.talk[place];
            let Some(rest) = left.checked_sub(self.tokens_in(message)) else {
                break;
            };
            left = rest;
            if place < end && begins_something(message) {
                end = place;
            }
        }
        end
    }

    pub fn all(&self) -> Parting {
        let old = self.talk[system(&self.talk)..].to_vec();
        Parting {
            words: Kept::from(&old, None),
            kept: Vec::new(),
            old,
        }
    }

    pub fn replace(&mut self, parting: Parting, summary: ChatMessage) -> Vec<ChatMessage> {
        let mut fresh = vec![summary];
        fresh.extend(parting.kept);
        self.talk.truncate(system(&self.talk));
        self.talk.extend(fresh.iter().cloned());
        self.sent = self.fit();
        fresh
    }

    fn make_room(&mut self) {
        if self.size(&self.sent) > self.room() {
            self.sent = self.fit();
        }
    }

    pub fn shrink(&mut self) -> bool {
        let before = self.size(&self.sent);
        (0..MOST_TRIES).any(|_| {
            self.budget = self.budget.smaller();
            self.sent = self.fit();
            self.size(&self.sent) < before
        })
    }

    fn size(&self, messages: &[ChatMessage]) -> u32 {
        self.tools + messages.iter().map(|m| self.tokens_in(m)).sum::<u32>()
    }

    fn fit(&self) -> Vec<ChatMessage> {
        let mut list = self.talk.clone();
        let most = self.room();
        if self.budget.is_tight() || self.size(&list) > most {
            forget_old_pages(&mut list);
        }
        let mut brief = list.clone();
        say_once(&mut brief, AS_BEFORE);
        if self.size(&brief) <= most {
            return brief;
        }
        say_once(&mut list, AS_LATER);
        forget_old_looks(&mut list);
        let mut size = self.size(&list);
        let room = most / 3 * 2;
        let start = head(&list);
        let asks = |list: &[ChatMessage], from: usize| {
            let later = list.iter().enumerate().skip(from);
            let mut asks = later.filter(|(_, m)| matches!(m, ChatMessage::User { .. }));
            asks.next().map(|(i, _)| i)
        };
        let last_ask = |list: &[ChatMessage]| question(list).unwrap_or(start).max(start);
        let turn = last_ask(&list);
        self.forget_results(&mut list[start..turn], &mut size, room);
        while size > room
            && let Some(next) = asks(&list, start + 1).filter(|_| last_ask(&list) > start)
        {
            let gone = list.drain(start..next);
            size -= gone.map(|m| self.tokens_in(&m)).sum::<u32>();
        }
        let turn = last_ask(&list);
        let newest = last_step(&list).unwrap_or(list.len());
        if newest > turn {
            self.forget_results(&mut list[turn..newest], &mut size, room);
        }
        while size > room
            && let Some(first) = step_after(&list, turn)
            && let Some(second) = step_after(&list, first)
        {
            let gone = list.drain(first..second);
            size -= gone.map(|m| self.tokens_in(&m)).sum::<u32>();
        }
        self.squeeze(&mut list[start..], &mut size, most);
        list
    }

    fn squeeze(&self, list: &mut [ChatMessage], size: &mut u32, most: u32) {
        for message in list.iter_mut() {
            if *size <= most {
                return;
            }
            let before = self.tokens_in(message);
            if let ChatMessage::Tool {
                content, pictures, ..
            } = message
                && !pictures.is_empty()
            {
                pictures.clear();
                *content = format!("{content}\n{NO_ROOM}").trim_start().to_owned();
            }
            *size = *size - before + self.tokens_in(message);
        }
        while *size > most {
            let results = list
                .iter_mut()
                .filter(|m| matches!(m, ChatMessage::Tool { .. } | ChatMessage::Report { .. }));
            let Some(longest) = results.max_by_key(|m| m.content().len()) else {
                return;
            };
            let before = self.tokens_in(longest);
            let (ChatMessage::Tool { content, .. } | ChatMessage::Report { content }) = longest
            else {
                return;
            };
            if content.len() <= LEAST_KEPT {
                return;
            }
            *content = summary::clip(content, content.len() / 4 * 3);
            *size = *size - before + self.tokens_in(longest);
        }
    }

    fn forget_results(&self, list: &mut [ChatMessage], size: &mut u32, room: u32) {
        for message in list.iter_mut() {
            if *size <= room {
                return;
            }
            let before = self.tokens_in(message);
            forget_written(message);
            if let ChatMessage::Tool { content, .. } | ChatMessage::Report { content } = message
                && content.len() > SHORT * 2
            {
                *content = format!("{}\n{CUT}", summary::clip(content, SHORT));
            }
            *size = *size - before + self.tokens_in(message);
        }
        for message in list {
            if *size <= room {
                return;
            }
            let before = self.tokens_in(message);
            match message {
                ChatMessage::Tool {
                    content, pictures, ..
                } if content.len() > REMOVED.len() || !pictures.is_empty() => {
                    pictures.clear();
                    *content = REMOVED.into();
                }
                ChatMessage::Report { content } if content.len() > OLD_REPORT.len() => {
                    *content = OLD_REPORT.into();
                }
                ChatMessage::User { content, pictures } if !pictures.is_empty() => {
                    pictures.clear();
                    *content = format!("{content}\n{NO_PICTURES}").trim_start().to_owned();
                }
                _ => continue,
            }
            *size = *size - before + self.tokens_in(message);
        }
    }
}

fn since_summary(mut talk: Vec<ChatMessage>) -> Vec<ChatMessage> {
    let last = talk
        .iter()
        .rposition(|m| matches!(m, ChatMessage::Summary { .. }));
    if let Some(last) = last {
        talk.drain(system(&talk)..last);
    }
    talk
}

fn system(list: &[ChatMessage]) -> usize {
    usize::from(matches!(list.first(), Some(ChatMessage::System { .. })))
}

fn head(list: &[ChatMessage]) -> usize {
    let start = system(list);
    start + usize::from(matches!(list.get(start), Some(ChatMessage::Summary { .. })))
}

fn question(list: &[ChatMessage]) -> Option<usize> {
    list.iter()
        .rposition(|m| matches!(m, ChatMessage::User { .. }))
}

fn begins_something(message: &ChatMessage) -> bool {
    matches!(
        message,
        ChatMessage::User { .. } | ChatMessage::Assistant { .. }
    )
}

fn plain(message: &ChatMessage) -> ChatMessage {
    let mut message = message.clone();
    if let ChatMessage::Assistant { original, .. } = &mut message {
        *original = None;
    }
    message
}

fn step_after(list: &[ChatMessage], from: usize) -> Option<usize> {
    let later = list.iter().enumerate().skip(from + 1);
    let mut steps = later.filter(|(_, m)| matches!(m, ChatMessage::Assistant { .. }));
    steps.next().map(|(i, _)| i)
}

fn last_step(list: &[ChatMessage]) -> Option<usize> {
    list.iter().rposition(|m| !m.calls().is_empty())
}
