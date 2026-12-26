pub(super) const SHOWN: usize = 3;
pub(super) const GAP: f32 = 12.0;

#[derive(Debug, Clone, Copy)]
pub(super) struct Place {
    pub(super) count: usize,
    pub(super) card: f32,
}

impl Place {
    pub(super) fn new(count: usize, room: f32) -> Self {
        let gaps = GAP * (SHOWN as f32 - 1.0);
        let card = ((room - gaps) / SHOWN as f32).max(1.0);
        Self { count, card }
    }

    pub(super) fn fits(&self) -> bool {
        self.count <= SHOWN
    }

    pub(super) fn end(&self) -> f32 {
        self.count.saturating_sub(SHOWN) as f32 * self.step()
    }

    pub(super) fn before(&self, offset: f32) -> f32 {
        let first = self.first(offset).saturating_sub(SHOWN);
        first as f32 * self.step()
    }

    pub(super) fn after(&self, offset: f32) -> f32 {
        let first = self.first(offset) + SHOWN;
        (first as f32 * self.step()).min(self.end())
    }

    pub(super) fn with(&self, index: usize, offset: f32) -> f32 {
        let most = index as f32 * self.step();
        let least = (index + 1).saturating_sub(SHOWN) as f32 * self.step();
        offset.max(least).min(most)
    }

    fn step(&self) -> f32 {
        self.card + GAP
    }

    fn first(&self, offset: f32) -> usize {
        (offset / self.step() - 0.01).ceil().max(0.0) as usize
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn six() -> Place {
        Place::new(6, 324.0)
    }

    #[test]
    fn three_cards_fill_the_room() {
        let place = six();
        assert_eq!(place.card, 100.0);
        assert_eq!(place.end(), 336.0);
        assert!(!place.fits());
        assert!(Place::new(3, 324.0).fits());
        assert_eq!(Place::new(2, 324.0).end(), 0.0);
    }

    #[test]
    fn the_arrows_turn_by_three_and_stop_at_the_ends() {
        let place = Place::new(7, 324.0);
        assert_eq!(place.after(0.0), 336.0);
        assert_eq!(place.after(336.0), 448.0);
        assert_eq!(place.after(448.0), 448.0);
        assert_eq!(place.before(448.0), 112.0);
        assert_eq!(place.before(112.0), 0.0);
        assert_eq!(place.before(0.0), 0.0);
    }

    #[test]
    fn a_card_cut_in_half_is_the_first_one_after_an_arrow() {
        let place = Place::new(9, 324.0);
        assert_eq!(place.after(50.0), 448.0);
        assert_eq!(place.before(400.0), 112.0);
    }

    #[test]
    fn the_chosen_card_is_brought_whole_into_view() {
        let place = six();
        assert_eq!(place.with(1, 0.0), 0.0);
        assert_eq!(place.with(4, 0.0), 224.0);
        assert_eq!(place.with(0, 224.0), 0.0);
        assert_eq!(place.with(3, 50.0), 112.0);
        assert_eq!(place.with(3, 224.0), 224.0);
    }
}
