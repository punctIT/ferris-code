use eframe::egui::Ui;

const RESTS_AFTER: f64 = 60.0;
const SLOWS_FOR: f64 = 4.0;
const LONGEST_STEP: f64 = 0.2;

#[derive(Debug, Clone, Copy, Default)]
pub struct Tide {
    pub time: f64,
    pub moves: bool,
    seen: f64,
}

impl Tide {
    pub fn of(ui: &Ui, now: f64, last_input: f64) -> Self {
        let id = eframe::egui::Id::unique("tide");
        ui.data_mut(|data| {
            let tide: &mut Self = data.get_temp_mut_or_default(id);
            tide.flow(now, now - last_input);
            *tide
        })
    }

    fn flow(&mut self, now: f64, quiet_for: f64) {
        let pace = 1.0 - ((quiet_for - RESTS_AFTER) / SLOWS_FOR).clamp(0.0, 1.0);
        self.time += (now - self.seen).clamp(0.0, LONGEST_STEP) * pace;
        self.seen = now;
        self.moves = pace > 0.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_rests_while_nobody_is_there_and_goes_on_from_the_same_place() {
        let mut tide = Tide::default();
        for tick in 0..=700 {
            let now = f64::from(tick) / 10.0;
            tide.flow(now, now);
        }
        assert!(!tide.moves);
        assert!((61.0..63.5).contains(&tide.time), "{}", tide.time);
        let rested = tide.time;
        tide.flow(500.0, 0.0);
        assert!(tide.moves);
        assert!(tide.time - rested < LONGEST_STEP * 1.01);
    }
}
