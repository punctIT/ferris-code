const ONE_CHANGE: f64 = 1.0;
const MOST_STEPS: usize = 50;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Kind {
    Words(usize),
    Looks(Vec<(usize, Vec<String>)>),
    Shape,
}

#[derive(Default)]
pub struct History {
    before: Vec<String>,
    after: Vec<String>,
    last: Option<(Kind, f64)>,
}

impl History {
    pub fn keep(&mut self, text: &str, kind: Kind, now: f64) {
        let goes_on = self.last.as_ref().is_some_and(|(last, at)| {
            kind != Kind::Shape && *last == kind && now - at < ONE_CHANGE
        });
        if !goes_on {
            self.before.push(text.to_owned());
            if self.before.len() > MOST_STEPS {
                self.before.remove(0);
            }
        }
        self.after.clear();
        self.last = Some((kind, now));
    }

    pub fn step_back(&mut self, text: &str) -> Option<String> {
        let before = self.before.pop()?;
        self.after.push(text.to_owned());
        self.last = None;
        Some(before)
    }

    pub fn step_forward(&mut self, text: &str) -> Option<String> {
        let after = self.after.pop()?;
        self.before.push(text.to_owned());
        self.last = None;
        Some(after)
    }

    pub fn can_go(&self) -> (bool, bool) {
        (!self.before.is_empty(), !self.after.is_empty())
    }

    pub fn forget(&mut self) {
        *self = Self::default();
    }
}
