use std::collections::BTreeMap;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use chrono::{Days, Local, NaiveDate};
use common::{DayUsage, Limit, ModelLimits, Spent};
use serde::{Deserialize, Serialize};

use crate::storage::SavedFile;

const FILE: &str = "usage.toml";
const DAYS: u64 = 7;
const ONE_DAY: u64 = 24 * 60 * 60;

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Book {
    days: BTreeMap<String, BTreeMap<String, Spent>>,
    limits: BTreeMap<String, BTreeMap<String, Heard>>,
}

#[derive(Serialize, Deserialize)]
struct Heard {
    at: u64,
    limits: Vec<Limit>,
}

pub struct Usage {
    file: SavedFile<Book>,
    book: Book,
}

impl Usage {
    pub fn load(data: Option<&Path>) -> Self {
        let file = SavedFile::new(data, FILE);
        let book = file.read();
        Self { file, book }
    }

    pub fn add(&mut self, provider: &str, spent: Spent) {
        self.add_on(today(), provider, spent);
    }

    fn add_on(&mut self, today: NaiveDate, provider: &str, spent: Spent) {
        let oldest = name(today, DAYS - 1);
        self.book.days.retain(|day, _| *day >= oldest);
        let day = self.book.days.entry(name(today, 0)).or_default();
        *day.entry(provider.to_owned()).or_default() += spent;
        self.file.write(&self.book);
    }

    pub fn learn(&mut self, provider: &str, model: &str, limits: Vec<Limit>) {
        let at = now();
        let models = self.book.limits.entry(provider.to_owned()).or_default();
        models.retain(|_, heard| heard.at + ONE_DAY > at);
        models.insert(model.to_owned(), Heard { at, limits });
    }

    pub fn days(&self, provider: &str) -> Vec<DayUsage> {
        self.days_until(today(), provider)
    }

    fn days_until(&self, today: NaiveDate, provider: &str) -> Vec<DayUsage> {
        let days = (0..DAYS).rev().map(|ago| {
            let spent = self.book.days.get(&name(today, ago));
            let spent = spent.and_then(|day| day.get(provider)).copied();
            DayUsage {
                day: before(today, ago).format("%a").to_string(),
                spent: spent.unwrap_or_default(),
            }
        });
        days.collect()
    }

    pub fn limits(&self, provider: &str) -> Vec<ModelLimits> {
        let now = now();
        let models = self.book.limits.get(provider).into_iter().flatten();
        let fresh = models.filter(|(_, heard)| heard.at + ONE_DAY > now);
        fresh
            .map(|(model, heard)| {
                let since = now.saturating_sub(heard.at);
                let limits = heard.limits.iter().map(|limit| limit.after(since));
                ModelLimits {
                    model: model.clone(),
                    limits: limits.collect(),
                }
            })
            .collect()
    }
}

fn today() -> NaiveDate {
    Local::now().date_naive()
}

fn now() -> u64 {
    let since = SystemTime::now().duration_since(UNIX_EPOCH);
    since.map_or(0, |since| since.as_secs())
}

fn before(today: NaiveDate, days: u64) -> NaiveDate {
    today.checked_sub_days(Days::new(days)).unwrap_or(today)
}

fn name(today: NaiveDate, ago: u64) -> String {
    before(today, ago).format("%Y-%m-%d").to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use agent::fake::TestFolder;
    use common::LimitOf;

    fn spent(sent: u64) -> Spent {
        Spent {
            requests: 1,
            sent,
            reused: 0,
            answered: 5,
        }
    }

    #[test]
    fn a_week_of_usage_is_kept_for_each_provider() {
        let test = TestFolder::new("usage");
        let monday = NaiveDate::from_ymd_opt(2026, 3, 2).unwrap();
        let mut usage = Usage::load(Some(test.path()));
        usage.add_on(monday, "groq", spent(100));
        usage.add_on(monday, "groq", spent(20));
        usage.add_on(monday, "anthropic", spent(7));

        let usage = Usage::load(Some(test.path()));
        let week = usage.days_until(monday, "groq");
        assert_eq!(week.len(), 7);
        assert_eq!((week[6].day.as_str(), week[6].spent.sent), ("Mon", 120));
        assert_eq!((week[0].day.as_str(), week[0].spent.requests), ("Tue", 0));
        let next = usage.days_until(monday + Days::new(6), "groq");
        assert_eq!((next[0].day.as_str(), next[0].spent.sent), ("Mon", 120));
    }

    #[test]
    fn days_that_are_too_old_are_forgotten() {
        let monday = NaiveDate::from_ymd_opt(2026, 3, 2).unwrap();
        let mut usage = Usage::load(None);
        usage.add_on(monday, "groq", spent(100));
        usage.add_on(monday + Days::new(6), "groq", spent(1));
        assert_eq!(usage.book.days.len(), 2);
        usage.add_on(monday + Days::new(7), "groq", spent(1));
        assert_eq!(usage.book.days.len(), 2);
    }

    #[test]
    fn the_newest_limits_replace_the_old_ones() {
        let limit = |left| Limit {
            of: LimitOf::RequestsPerDay,
            most: 100,
            left,
            full_in: 86_400,
        };
        let mut usage = Usage::load(None);
        usage.learn("groq", "big", vec![limit(90)]);
        usage.learn("groq", "big", vec![limit(40)]);
        let known = usage.limits("groq");
        assert_eq!(known.len(), 1);
        assert_eq!(
            (known[0].model.as_str(), known[0].limits[0].left),
            ("big", 40)
        );
        assert_eq!(usage.limits("anthropic"), []);
    }
}
