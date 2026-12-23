use serde::{Deserialize, Serialize};

use crate::{Choice, Thinking};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Effort {
    Minimal,
    Low,
    Medium,
    High,
    XHigh,
    Max,
}

impl Effort {
    const ALL: [Self; 6] = [
        Self::Minimal,
        Self::Low,
        Self::Medium,
        Self::High,
        Self::XHigh,
        Self::Max,
    ];

    pub fn between(least: Self, most: Self) -> Vec<Self> {
        let within = |effort: &Self| (least..=most).contains(effort);
        Self::ALL.into_iter().filter(within).collect()
    }

    pub fn known(names: &[String]) -> Vec<Self> {
        let named = |effort: &Self| names.iter().any(|name| Self::named(name) == Some(*effort));
        Self::ALL.into_iter().filter(named).collect()
    }

    pub fn named(name: &str) -> Option<Self> {
        let name = name.trim();
        let mut all = Self::ALL.into_iter();
        all.find(|effort| effort.name().eq_ignore_ascii_case(name))
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Minimal => "minimal",
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
            Self::XHigh => "xhigh",
            Self::Max => "max",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Minimal => "Minimal",
            Self::Low => "Low",
            Self::Medium => "Medium",
            Self::High => "High",
            Self::XHigh => "Extra high",
            Self::Max => "Max",
        }
    }

    fn closest(self, offered: &[Self]) -> Option<Self> {
        let below = offered.iter().filter(|effort| **effort <= self).max();
        below.or_else(|| offered.iter().min()).copied()
    }
}

impl Choice {
    pub fn effort_of(&self, thinking: Thinking, offered: &[Effort]) -> Option<Effort> {
        match (thinking, self.thinking) {
            (Thinking::Never, _) | (Thinking::Optional, false) => None,
            (Thinking::Always, false) => offered.iter().min().copied(),
            (_, true) => self.effort?.closest(offered),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn choice(thinking: bool, effort: Option<Effort>) -> Choice {
        Choice {
            thinking,
            effort,
            ..Choice::default()
        }
    }

    #[test]
    fn a_level_the_model_lacks_becomes_the_closest_one_below() {
        let offered = [Effort::Low, Effort::High];
        let with = |effort| choice(true, effort).effort_of(Thinking::Always, &offered);
        assert_eq!(with(Some(Effort::Max)), Some(Effort::High));
        assert_eq!(with(Some(Effort::Medium)), Some(Effort::Low));
        assert_eq!(with(Some(Effort::Minimal)), Some(Effort::Low));
        assert_eq!(with(None), None);
        let none = choice(true, Some(Effort::High)).effort_of(Thinking::Optional, &[]);
        assert_eq!(none, None);
    }

    #[test]
    fn without_thinking_a_model_that_always_thinks_does_its_least() {
        let offered = Effort::between(Effort::Low, Effort::Max);
        let quick = choice(false, Some(Effort::High));
        let least = quick.effort_of(Thinking::Always, &offered);
        assert_eq!(least, Some(Effort::Low));
        assert_eq!(quick.effort_of(Thinking::Optional, &offered), None);
        assert_eq!(quick.effort_of(Thinking::Never, &offered), None);
    }

    #[test]
    fn levels_are_read_in_order_and_unknown_ones_are_left_out() {
        let names = ["max", "none", "XHIGH", "low", "ultra"].map(str::to_owned);
        let known = Effort::known(&names);
        assert_eq!(known, [Effort::Low, Effort::XHigh, Effort::Max]);
        for effort in Effort::ALL {
            let written = serde_json::to_value(effort).unwrap();
            assert_eq!(written, effort.name());
            assert_eq!(Effort::named(effort.name()), Some(effort));
        }
    }

    #[test]
    fn what_was_saved_before_there_were_levels_still_reads() {
        let old = r#"{"model":"groq/a","mode":"Plan","thinking":false}"#;
        let old: Choice = serde_json::from_str(old).unwrap();
        assert_eq!((old.thinking, old.effort), (false, None));
        let less: Thinking = serde_json::from_str("\"reducible\"").unwrap();
        assert_eq!(less, Thinking::Always);
    }
}
