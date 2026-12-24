use std::ops::AddAssign;

use serde::{Deserialize, Serialize};

use crate::ProviderKind;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Spent {
    pub requests: u32,
    pub sent: u64,
    pub reused: u64,
    pub answered: u64,
}

impl Spent {
    pub fn tokens(self) -> u64 {
        self.sent.saturating_add(self.answered)
    }

    pub fn is_nothing(self) -> bool {
        self == Self::default()
    }
}

impl AddAssign for Spent {
    fn add_assign(&mut self, more: Self) {
        self.requests = self.requests.saturating_add(more.requests);
        self.sent = self.sent.saturating_add(more.sent);
        self.reused = self.reused.saturating_add(more.reused);
        self.answered = self.answered.saturating_add(more.answered);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpentOn {
    pub provider: ProviderKind,
    pub spent: Spent,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LimitOf {
    RequestsPerDay,
    RequestsPerMinute,
    TokensPerMinute,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Limit {
    pub of: LimitOf,
    pub most: u64,
    pub left: u64,
    pub full_in: u32,
}

impl Limit {
    pub fn share(self) -> f32 {
        let share = self.left as f32 / self.most.max(1) as f32;
        share.clamp(0.0, 1.0)
    }

    pub fn after(self, seconds: u64) -> Self {
        let left = self.left.min(self.most);
        let wait = u64::from(self.full_in);
        let full_in = wait.saturating_sub(seconds);
        let back = match wait {
            0 => self.most,
            wait => (self.most - left).saturating_mul(seconds.min(wait)) / wait,
        };
        Self {
            left: left.saturating_add(back).min(self.most),
            full_in: u32::try_from(full_in).unwrap_or(0),
            ..self
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelLimits {
    pub model: String,
    pub limits: Vec<Limit>,
}

impl ModelLimits {
    pub fn main(&self) -> Option<Limit> {
        let limits = self.limits.iter().copied();
        let mut a_day = limits.clone().filter(|l| l.of == LimitOf::RequestsPerDay);
        let least = limits.min_by(|a, b| a.share().total_cmp(&b.share()));
        a_day.next().or(least)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DayUsage {
    pub day: String,
    pub spent: Spent,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProviderUsage {
    pub provider: ProviderKind,
    pub days: Vec<DayUsage>,
    pub limits: Vec<ModelLimits>,
}

impl ProviderUsage {
    pub fn limits_of(&self, model: &str) -> Option<&ModelLimits> {
        self.limits.iter().find(|limits| limits.model == model)
    }

    pub fn today(&self) -> Spent {
        self.days.last().map(|day| day.spent).unwrap_or_default()
    }

    pub fn week(&self) -> Spent {
        let mut all = Spent::default();
        for day in &self.days {
            all += day.spent;
        }
        all
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_day_matters_more_than_the_minute() {
        let limit = |of, most, left| Limit {
            of,
            most,
            left,
            full_in: 0,
        };
        let day = limit(LimitOf::RequestsPerDay, 100, 84);
        let requests = limit(LimitOf::RequestsPerMinute, 10, 9);
        let tokens = limit(LimitOf::TokensPerMinute, 8000, 2000);
        let main = |limits: &[Limit]| {
            let limits = limits.to_vec();
            let model = String::from("any");
            ModelLimits { model, limits }.main()
        };
        assert_eq!(main(&[requests, tokens, day]), Some(day));
        assert_eq!(main(&[requests, tokens]), Some(tokens));
        assert_eq!(main(&[]), None);
        assert_eq!(tokens.share(), 0.25);
        assert_eq!(limit(LimitOf::RequestsPerDay, 0, 5).share(), 1.0);
    }

    #[test]
    fn a_limit_fills_up_again_with_time() {
        let limit = Limit {
            of: LimitOf::RequestsPerDay,
            most: 100,
            left: 60,
            full_in: 400,
        };
        assert_eq!(limit.after(0), limit);
        let later = limit.after(100);
        assert_eq!((later.left, later.full_in), (70, 300));
        assert_eq!(limit.after(400).left, 100);
        assert_eq!(limit.after(9000).left, 100);
        let unknown = Limit {
            full_in: 0,
            ..limit
        };
        assert_eq!(unknown.after(0).left, 100);
    }
}
