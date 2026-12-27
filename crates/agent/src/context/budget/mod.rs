pub(super) mod token_count;

const UNKNOWN: u32 = 32_000;
const LARGEST: u32 = 200_000;
const TIGHT: u32 = 16_000;
const ENOUGH_WHEN_ALL_IS_PAID: u32 = 20_000;
const MOST_SERVED: usize = 16_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Budget {
    pub most: u32,
    pub a_picture: Option<u32>,
    a_minute: Option<u32>,
}

impl Budget {
    pub const fn of(most: u32) -> Self {
        Self {
            most,
            a_picture: None,
            a_minute: None,
        }
    }

    pub fn new(context_window: Option<u32>, tokens_per_minute: Option<u32>) -> Self {
        let known = context_window.into_iter().chain(tokens_per_minute).min();
        Self {
            a_minute: tokens_per_minute,
            ..Self::of(known.unwrap_or(UNKNOWN).min(LARGEST))
        }
    }

    pub fn in_a_window_of(self, tokens: u32) -> Self {
        Self {
            a_picture: self.a_picture,
            ..Self::new(Some(tokens), self.a_minute)
        }
    }

    pub fn with_a_picture_of(self, tokens: Option<u32>) -> Self {
        Self {
            a_picture: tokens,
            ..self
        }
    }

    pub fn is_tight(self) -> bool {
        self.most < TIGHT
    }

    pub fn used(self, tokens: u32) -> f32 {
        (tokens as f32 / self.most.max(1) as f32).min(1.0)
    }

    pub fn catalog_bytes(self) -> usize {
        let share = if self.is_tight() { 8 } else { 4 };
        (self.most as usize / share).clamp(600, 8000)
    }

    pub fn served_bytes(self) -> usize {
        let share = if self.is_tight() { 6 } else { 2 };
        (self.most as usize / share).clamp(600, MOST_SERVED)
    }

    pub(super) fn smaller(self) -> Self {
        Self {
            most: self.most / 4 * 3,
            ..self
        }
    }

    pub(super) fn room(self) -> u32 {
        self.most / 4 * 3
    }

    pub(super) fn room_when_all_is_paid(self) -> u32 {
        let enough = ENOUGH_WHEN_ALL_IS_PAID.max(self.most / 4);
        self.room().min(enough)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_smaller_limit_counts() {
        assert_eq!(Budget::new(Some(131_072), Some(8000)).most, 8000);
        assert_eq!(Budget::new(Some(4096), Some(250_000)).most, 4096);
        assert_eq!(Budget::new(None, None).most, UNKNOWN);
        assert_eq!(Budget::new(Some(1_000_000), None).most, LARGEST);
    }

    #[test]
    fn a_conversation_has_as_much_room_as_its_model_gives() {
        let room = |window| Budget::new(window, None).room();
        assert_eq!(room(Some(8000)), 6000);
        assert_eq!(room(Some(128_000)), 96_000);
        assert_eq!(room(Some(1_000_000)), LARGEST / 4 * 3);
        assert_eq!(room(None), 24_000);
        let paid = |window| Budget::new(window, None).room_when_all_is_paid();
        assert_eq!((paid(Some(8000)), paid(Some(32_000))), (6000, 20_000));
        assert_eq!(paid(Some(128_000)), 32_000);
    }

    #[test]
    fn tools_of_servers_never_fill_a_request() {
        assert_eq!(Budget::of(8000).served_bytes(), 1333);
        assert_eq!(Budget::of(24_000).served_bytes(), 12_000);
        assert_eq!(Budget::of(200_000).served_bytes(), MOST_SERVED);
    }

    #[test]
    fn a_window_that_changed_counts_from_now_on() {
        let budget = Budget::new(Some(4096), None).with_a_picture_of(Some(256));
        let now = budget.in_a_window_of(13_568);
        assert_eq!((now.most, now.a_picture), (13_568, Some(256)));
        let limited = Budget::new(Some(4096), Some(8000));
        assert_eq!(limited.in_a_window_of(13_568).most, 8000);
    }
}
