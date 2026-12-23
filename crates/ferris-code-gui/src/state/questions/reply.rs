use common::AskId;

const SETTLE: f64 = 0.6;

#[derive(Debug, Default)]
pub struct ReplyState {
    ask: Option<AskId>,
    since: f64,
    pub selected: usize,
    pub text: String,
}

impl ReplyState {
    pub fn attend(&mut self, ask: AskId, now: f64) {
        if self.ask != Some(ask) {
            *self = Self {
                ask: Some(ask),
                since: now,
                ..Self::default()
            };
        }
    }

    pub fn has_settled(&self, now: f64) -> bool {
        now - self.since >= SETTLE
    }

    pub fn step(&mut self, forward: bool, count: usize) {
        let count = count.max(1);
        let step = if forward { 1 } else { count - 1 };
        self.selected = (self.selected + step) % count;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_question_starts_over_and_ignores_keys_for_a_moment() {
        let mut reply = ReplyState::default();
        reply.attend(AskId(1), 10.0);
        assert!(!reply.has_settled(10.3) && reply.has_settled(10.7));
        reply.step(false, 3);
        assert_eq!(reply.selected, 2);
        reply.step(true, 3);
        assert_eq!(reply.selected, 0);
        reply.text.push_str("half an answer");
        reply.selected = 1;
        reply.attend(AskId(1), 12.0);
        assert_eq!((reply.selected, reply.text.as_str()), (1, "half an answer"));
        reply.attend(AskId(2), 12.0);
        assert_eq!((reply.selected, reply.text.as_str()), (0, ""));
        assert!(!reply.has_settled(12.1));
    }
}
