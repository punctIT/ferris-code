pub const THINKING: &str = "Thinking…";

const EACH: f64 = 4.0;
const STEP: usize = 5;
const FUNNY: [&str; 16] = [
    "Making coffee…",
    "Walking sideways…",
    "Looking for a pen…",
    "Connecting the dots…",
    "Digging in the sand…",
    "Having an idea…",
    "Putting glasses on…",
    "Reading it twice…",
    "Nodding wisely…",
    "Stretching the claws…",
    "Counting to ten…",
    "Asking the seagulls…",
    "Blaming the printer…",
    "Drawing arrows on a napkin…",
    "Polishing the shell…",
    "Almost sure about it…",
];

pub fn busy_words(secs: f64, answer: u64) -> &'static str {
    let turn = (secs.max(0.0) / EACH) as usize;
    if turn.is_multiple_of(3) {
        return THINKING;
    }
    let shown = turn - turn / 3 - 1;
    let first = (answer % FUNNY.len() as u64) as usize;
    FUNNY[(first + shown * STEP) % FUNNY.len()]
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    fn said(answer: u64) -> Vec<&'static str> {
        let turns = (0..24).map(|turn| f64::from(turn) * EACH + 0.1);
        turns.map(|secs| busy_words(secs, answer)).collect()
    }

    #[test]
    fn it_starts_with_thinking_and_comes_back_to_it() {
        let said = said(3);
        assert_eq!((said[0], said[3], said[6]), (THINKING, THINKING, THINKING));
        assert!(said.windows(2).all(|pair| pair[0] != pair[1]));
        assert_eq!(busy_words(-1.0, 3), THINKING);
    }

    #[test]
    fn everything_is_said_before_something_comes_again() {
        let funny = said(7).into_iter().filter(|text| *text != THINKING);
        assert_eq!(funny.collect::<HashSet<_>>().len(), FUNNY.len());
        assert_ne!(said(7)[1], said(8)[1]);
    }
}
