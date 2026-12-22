use crate::context::Budget;
use crate::provider::{ChatMessage, ToolSpec};

const AROUND_A_MESSAGE: u32 = 6;
const WORTH_IT: u32 = 4;
const REMOVED: &str =
    "[This was removed to save space. Use the tool again if you still need what it said.]";

pub struct Window {
    talk: Vec<ChatMessage>,
    sent: Vec<ChatMessage>,
    budget: Budget,
    tools: u32,
}

pub struct Parting {
    pub old: Vec<ChatMessage>,
    kept: Vec<ChatMessage>,
}

impl Window {
    pub fn new(talk: Vec<ChatMessage>, budget: Budget, tools: &[ToolSpec]) -> Self {
        let mut window = Self {
            sent: Vec::new(),
            talk: since_summary(talk),
            budget,
            tools: tools.iter().map(tokens_of_tool).sum(),
        };
        window.sent = window.fit();
        window
    }

    pub fn set_tools(&mut self, tools: &[ToolSpec]) {
        self.tools = tools.iter().map(tokens_of_tool).sum();
        self.make_room();
    }

    pub fn messages(&self) -> &[ChatMessage] {
        &self.sent
    }

    pub fn push(&mut self, message: ChatMessage) {
        self.talk.push(message.clone());
        self.sent.push(message);
        self.make_room();
    }

    pub fn tokens(&self) -> u32 {
        self.size(&self.sent)
    }

    pub fn parting(&self) -> Option<Parting> {
        if self.sent.len() == self.talk.len() {
            return None;
        }
        let question = question(&self.talk)?;
        let step = last_step(&self.talk).filter(|step| *step > question);
        let end = step.unwrap_or(question);
        let start = system(&self.talk);
        let old = self.talk[start..end].to_vec();
        let mut kept = vec![self.talk[question].clone()];
        kept.extend(
            self.talk[step.unwrap_or(self.talk.len())..]
                .iter()
                .map(plain),
        );
        let mut weight: u32 = old.iter().map(tokens).sum();
        if step.is_some() {
            weight -= tokens(&self.talk[question]);
        }
        (weight >= self.budget.room() / WORTH_IT).then_some(Parting { old, kept })
    }

    pub fn all(&self) -> Parting {
        Parting {
            old: self.talk[system(&self.talk)..].to_vec(),
            kept: Vec::new(),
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
        if self.size(&self.sent) > self.budget.room() {
            self.sent = self.fit();
        }
    }

    pub fn shrink(&mut self) -> bool {
        let before = self.size(&self.sent);
        self.budget = self.budget.halved();
        self.sent = self.fit();
        self.size(&self.sent) < before
    }

    fn size(&self, messages: &[ChatMessage]) -> u32 {
        self.tools + messages.iter().map(tokens).sum::<u32>()
    }

    fn fit(&self) -> Vec<ChatMessage> {
        let mut list = self.talk.clone();
        let mut size = self.size(&list);
        if size <= self.budget.room() {
            return list;
        }
        let room = self.budget.room() / 3 * 2;
        let start = head(&list);
        let asks = |list: &[ChatMessage], from: usize| {
            let later = list.iter().enumerate().skip(from);
            let mut asks = later.filter(|(_, m)| matches!(m, ChatMessage::User { .. }));
            asks.next().map(|(i, _)| i)
        };
        let last_ask = |list: &[ChatMessage]| question(list).unwrap_or(start).max(start);
        let turn = last_ask(&list);
        forget_results(&mut list[start..turn], &mut size, room);
        while size > room
            && let Some(next) = asks(&list, start + 1).filter(|_| last_ask(&list) > start)
        {
            size -= list.drain(start..next).map(|m| tokens(&m)).sum::<u32>();
        }
        let turn = last_ask(&list);
        let newest = last_step(&list).unwrap_or(list.len());
        if newest > turn {
            forget_results(&mut list[turn..newest], &mut size, room);
        }
        while size > room
            && let Some(first) = step_after(&list, turn)
            && let Some(second) = step_after(&list, first)
        {
            size -= list.drain(first..second).map(|m| tokens(&m)).sum::<u32>();
        }
        list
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

fn forget_results(list: &mut [ChatMessage], size: &mut u32, room: u32) {
    for message in list {
        if *size <= room {
            return;
        }
        if let ChatMessage::Tool { content, .. } = message
            && content.len() > REMOVED.len()
        {
            *size -= tokens_in(content.len()) - tokens_in(REMOVED.len());
            *content = REMOVED.into();
        }
    }
}

fn tokens_in(bytes: usize) -> u32 {
    let bytes = u32::try_from(bytes).unwrap_or(u32::MAX);
    (bytes / 7).saturating_mul(2)
}

fn tokens_of_tool(tool: &ToolSpec) -> u32 {
    let size = tool.name.len() + tool.description.len();
    tokens_in(size + tool.parameters.to_string().len())
}

fn tokens(message: &ChatMessage) -> u32 {
    let calls = message.calls().iter();
    let calls: u32 = calls
        .map(|call| tokens_in(call.name.len() + call.arguments.len()) + AROUND_A_MESSAGE)
        .sum();
    tokens_in(message.content().len()) + calls + AROUND_A_MESSAGE
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::provider::Call;

    fn fit(most: u32, talk: &[ChatMessage]) -> Vec<ChatMessage> {
        let window = Window::new(talk.to_vec(), Budget { most }, &[]);
        window.messages().to_vec()
    }

    fn system() -> ChatMessage {
        ChatMessage::system("Be brief.")
    }

    fn step(id: &str, size: usize) -> [ChatMessage; 2] {
        [
            ChatMessage::Assistant {
                content: String::new(),
                calls: vec![Call {
                    id: id.into(),
                    name: "read_file".into(),
                    arguments: "{}".into(),
                }],
                original: None,
            },
            ChatMessage::Tool {
                call: id.into(),
                content: "x".repeat(size),
                failed: false,
            },
        ]
    }

    fn calls_have_results(list: &[ChatMessage]) -> bool {
        let made = list.iter().flat_map(ChatMessage::calls).map(|c| &c.id);
        let answered = list.iter().filter_map(|m| match m {
            ChatMessage::Tool { call, .. } => Some(call),
            _ => None,
        });
        made.eq(answered)
    }

    #[test]
    fn a_short_talk_is_sent_whole() {
        let talk = [
            system(),
            ChatMessage::user("a"),
            ChatMessage::assistant("b"),
            ChatMessage::user("c"),
        ];
        assert_eq!(fit(8000, &talk), talk);
    }

    #[test]
    fn the_oldest_questions_go_first_with_their_answers() {
        let long = "x".repeat(700);
        let talk = [
            system(),
            ChatMessage::user(&long),
            ChatMessage::assistant(&long),
            ChatMessage::user("second"),
            ChatMessage::assistant(&long),
            ChatMessage::user("third"),
        ];
        let sent = fit(600, &talk);
        assert_eq!(sent, [&talk[..1], &talk[3..]].concat());
        let sent = fit(400, &talk);
        assert_eq!(sent, [system(), ChatMessage::user("third")]);
    }

    #[test]
    fn the_newest_question_is_always_sent() {
        let huge = ChatMessage::user("x".repeat(100_000));
        let talk = [
            system(),
            ChatMessage::user("a"),
            ChatMessage::assistant("b"),
            huge.clone(),
        ];
        assert_eq!(fit(100, &talk), [system(), huge]);
    }

    #[test]
    fn old_results_go_before_what_was_asked() {
        let mut talk = vec![system(), ChatMessage::user("Look around")];
        for id in ["a", "b", "c"] {
            talk.extend(step(id, 7000));
        }
        let sent = fit(6000, &talk);
        assert_eq!(sent.len(), talk.len());
        assert_eq!(sent[3].content(), REMOVED);
        assert_eq!(sent[5].content(), REMOVED);
        assert_eq!(sent[7], talk[7]);
        assert!(calls_have_results(&sent));
    }

    #[test]
    fn a_very_long_turn_loses_whole_steps() {
        let mut talk = vec![system(), ChatMessage::user("Look around")];
        for i in 0..60 {
            talk.extend(step(&i.to_string(), 90));
        }
        let mut window = Window::new(talk.clone(), Budget { most: 1200 }, &[]);
        let sent = window.messages().to_vec();
        assert!(sent.len() < talk.len() && calls_have_results(&sent));
        assert_eq!(sent[..2], talk[..2]);
        assert_eq!(sent.last(), talk.last());

        for message in step("next", 90) {
            window.push(message);
        }
        assert_eq!(window.messages()[..sent.len()], sent);
        assert!(window.shrink());
        assert!(calls_have_results(window.messages()));
    }

    fn summary() -> ChatMessage {
        ChatMessage::Summary {
            content: "- They like tabs".into(),
        }
    }

    #[test]
    fn a_talk_starts_at_its_last_summary() {
        let talk = [
            system(),
            ChatMessage::user("a"),
            summary(),
            ChatMessage::assistant("b"),
            summary(),
            ChatMessage::user("c"),
        ];
        assert_eq!(fit(8000, &talk), [&talk[..1], &talk[4..]].concat());
        let long = ChatMessage::assistant("x".repeat(3000));
        let more = [&talk[..], &[long], &[ChatMessage::user("d")]].concat();
        let sent = fit(900, &more);
        assert_eq!(sent, [system(), summary(), ChatMessage::user("d")]);
    }

    #[test]
    fn older_turns_are_parted_from_the_newest_question() {
        let long = "x".repeat(3000);
        let mut talk = vec![system()];
        for _ in 0..3 {
            talk.extend([ChatMessage::user("why"), ChatMessage::assistant(&long)]);
        }
        talk.push(ChatMessage::user("last"));
        let mut window = Window::new(talk.clone(), Budget { most: 3000 }, &[]);
        let parting = window.parting().unwrap();
        assert_eq!(parting.old, talk[1..7]);
        let fresh = window.replace(parting, summary());
        assert_eq!(fresh, [summary(), ChatMessage::user("last")]);
        assert_eq!(window.messages(), [vec![system()], fresh].concat());
        assert!(window.parting().is_none());
    }

    #[test]
    fn a_long_turn_keeps_its_question_and_its_last_step() {
        let mut talk = vec![system(), ChatMessage::user("Look around")];
        for i in 0..60 {
            talk.extend(step(&i.to_string(), 90));
        }
        let mut window = Window::new(talk.clone(), Budget { most: 1200 }, &[]);
        let parting = window.parting().unwrap();
        assert_eq!(parting.old, talk[1..talk.len() - 2]);
        let fresh = window.replace(parting, summary());
        let kept = [&[summary(), talk[1].clone()], &talk[talk.len() - 2..]].concat();
        assert_eq!(fresh, kept);
        assert!(calls_have_results(window.messages()));
    }

    #[test]
    fn nothing_is_parted_while_it_fits_or_when_it_would_not_help() {
        let short = [ChatMessage::user("a"), ChatMessage::assistant("b")];
        assert!(
            Window::new(short.to_vec(), Budget { most: 8000 }, &[])
                .parting()
                .is_none()
        );
        let huge = [
            ChatMessage::user("a"),
            ChatMessage::assistant("b"),
            ChatMessage::user("x".repeat(100_000)),
        ];
        assert!(
            Window::new(huge.to_vec(), Budget { most: 8000 }, &[])
                .parting()
                .is_none()
        );
    }
}
