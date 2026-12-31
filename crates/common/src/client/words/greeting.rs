use std::time::{SystemTime, UNIX_EPOCH};

const TEXTS: [&str; 12] = [
    "What are we building?",
    "What's next?",
    "Where do we start?",
    "What needs fixing?",
    "Got an idea?",
    "Ready when you are",
    "What shall we ship today?",
    "Which bug goes first?",
    "Let's make something",
    "What's on your mind?",
    "What are we making today?",
    "Time to build something",
];

pub struct Greeting(usize);

impl Default for Greeting {
    fn default() -> Self {
        Self(chance(TEXTS.len()))
    }
}

impl Greeting {
    pub fn text(&self) -> &'static str {
        TEXTS[self.0]
    }

    pub fn change(&mut self) {
        let further = 1 + chance(TEXTS.len() - 1);
        self.0 = (self.0 + further) % TEXTS.len();
    }
}

fn chance(of: usize) -> usize {
    let now = SystemTime::now().duration_since(UNIX_EPOCH);
    let micros = now.map_or(0, |passed| passed.subsec_micros());
    micros as usize % of
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_is_never_the_same_twice_in_a_row() {
        let mut greeting = Greeting::default();
        for _ in 0..200 {
            let before = greeting.text();
            greeting.change();
            assert_ne!(greeting.text(), before);
        }
    }
}
