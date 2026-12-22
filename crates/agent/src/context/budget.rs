const UNKNOWN: u32 = 16_000;
const LARGEST: u32 = 200_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Budget {
    pub most: u32,
}

impl Budget {
    pub fn new(context_window: Option<u32>, tokens_per_minute: Option<u32>) -> Self {
        let most = match (context_window, tokens_per_minute) {
            (Some(window), Some(limit)) => window.min(limit),
            (Some(most), None) | (None, Some(most)) => most,
            (None, None) => UNKNOWN,
        };
        Self {
            most: most.min(LARGEST),
        }
    }

    pub fn used(self, tokens: u32) -> f32 {
        (tokens as f32 / self.most.max(1) as f32).min(1.0)
    }

    pub fn catalog_bytes(self) -> usize {
        (self.most as usize / 4).clamp(600, 8000)
    }

    pub fn served_bytes(self) -> usize {
        (self.most as usize / 2).clamp(1500, 80_000)
    }

    pub(super) fn halved(self) -> Self {
        Self {
            most: self.most / 2,
        }
    }

    pub(super) fn room(self) -> u32 {
        self.most / 4 * 3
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
}
