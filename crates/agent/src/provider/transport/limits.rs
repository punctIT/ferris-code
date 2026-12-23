use std::time::Duration;

use common::{Limit, LimitOf};
use reqwest::header::{HeaderMap, RETRY_AFTER};

const WAIT_MS: &str = "retry-after-ms";
const TOKENS_BACK_IN: &str = "x-ratelimit-reset-tokens";
const REQUESTS: &str = "x-ratelimit-limit-requests";
const MINUTE: u32 = 60;

struct Names {
    of: LimitOf,
    most: &'static str,
    left: &'static str,
    full_in: Option<&'static str>,
}

const KNOWN: [Names; 4] = [
    Names {
        of: LimitOf::RequestsPerDay,
        most: REQUESTS,
        left: "x-ratelimit-remaining-requests",
        full_in: Some("x-ratelimit-reset-requests"),
    },
    Names {
        of: LimitOf::TokensPerMinute,
        most: "x-ratelimit-limit-tokens",
        left: "x-ratelimit-remaining-tokens",
        full_in: Some(TOKENS_BACK_IN),
    },
    Names {
        of: LimitOf::RequestsPerMinute,
        most: "anthropic-ratelimit-requests-limit",
        left: "anthropic-ratelimit-requests-remaining",
        full_in: None,
    },
    Names {
        of: LimitOf::TokensPerMinute,
        most: "anthropic-ratelimit-input-tokens-limit",
        left: "anthropic-ratelimit-input-tokens-remaining",
        full_in: None,
    },
];

fn text<'a>(headers: &'a HeaderMap, name: &str) -> Option<&'a str> {
    headers.get(name)?.to_str().ok().map(str::trim)
}

fn number(headers: &HeaderMap, name: &str) -> Option<u64> {
    text(headers, name)?.parse().ok()
}

pub(in crate::provider) fn read(headers: &HeaderMap, requests: LimitOf) -> Vec<Limit> {
    let limits = KNOWN.iter().filter_map(|names| {
        let most = number(headers, names.most).filter(|most| *most > 0)?;
        let full_in = match names.full_in {
            Some(name) => text(headers, name).and_then(duration).map(whole_seconds),
            None => Some(MINUTE),
        };
        Some(Limit {
            of: if names.most == REQUESTS {
                requests
            } else {
                names.of
            },
            most,
            left: number(headers, names.left).unwrap_or(most).min(most),
            full_in: full_in.unwrap_or(MINUTE),
        })
    });
    limits.collect()
}

fn whole_seconds(time: Duration) -> u32 {
    u32::try_from(time.as_millis().div_ceil(1000)).unwrap_or(u32::MAX)
}

pub(super) fn wait(headers: &HeaderMap) -> Option<Duration> {
    let exact = text(headers, WAIT_MS).and_then(|ms| ms.parse::<f64>().ok());
    let rounded = || text(headers, RETRY_AFTER.as_str())?.parse().ok();
    exact
        .map(|ms| ms / 1000.0)
        .or_else(rounded)
        .and_then(|secs| Duration::try_from_secs_f64(secs).ok())
        .or_else(|| duration(text(headers, TOKENS_BACK_IN)?))
}

pub(in crate::provider) fn duration(text: &str) -> Option<Duration> {
    let mut total = 0.0;
    let mut rest = text;
    while !rest.is_empty() {
        let digits = rest.find(|c: char| !c.is_ascii_digit() && c != '.')?;
        let (number, after) = rest.split_at(digits);
        let unit = after
            .find(|c: char| c.is_ascii_digit())
            .unwrap_or(after.len());
        let (unit, next) = after.split_at(unit);
        total += number.parse::<f64>().ok()?
            * match unit {
                "ms" => 0.001,
                "s" => 1.0,
                "m" => 60.0,
                "h" => 3600.0,
                "d" => 86400.0,
                _ => return None,
            };
        rest = next;
    }
    Duration::try_from_secs_f64(total).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn headers(list: &[(&'static str, &str)]) -> HeaderMap {
        let mut map = HeaderMap::new();
        for (name, value) in list {
            map.insert(*name, value.parse().unwrap());
        }
        map
    }

    #[test]
    fn reads_every_way_of_writing_a_duration() {
        let ms = |text| duration(text).map(|d| d.as_millis());
        assert_eq!(ms("7.66s"), Some(7660));
        assert_eq!(ms("2m59.56s"), Some(179_560));
        assert_eq!(ms("1h2m3s"), Some(3_723_000));
        assert_eq!(ms("120ms"), Some(120));
        assert_eq!(ms("soon"), None);
        assert_eq!(ms("12"), None);
    }

    #[test]
    fn the_provider_says_how_long_to_wait() {
        let both = headers(&[("retry-after", "2"), (TOKENS_BACK_IN, "9s")]);
        assert_eq!(wait(&both), Some(Duration::from_secs(2)));
        let reset = headers(&[(TOKENS_BACK_IN, "9s")]);
        assert_eq!(wait(&reset), Some(Duration::from_secs(9)));
        let exact = headers(&[("retry-after", "2"), (WAIT_MS, "1500")]);
        assert_eq!(wait(&exact), Some(Duration::from_millis(1500)));
        let negative = headers(&[("retry-after", "-4")]);
        assert_eq!(wait(&negative), None);
    }

    #[test]
    fn every_provider_says_how_much_is_left() {
        let groq = headers(&[
            ("x-ratelimit-limit-requests", "100"),
            ("x-ratelimit-remaining-requests", "88"),
            ("x-ratelimit-reset-requests", "2m59.56s"),
            ("x-ratelimit-limit-tokens", "8000"),
            ("x-ratelimit-remaining-tokens", "6500"),
            (TOKENS_BACK_IN, "7.66s"),
        ]);
        let limit = |of, most, left, full_in| Limit {
            of,
            most,
            left,
            full_in,
        };
        let expected = [
            limit(LimitOf::RequestsPerDay, 100, 88, 180),
            limit(LimitOf::TokensPerMinute, 8000, 6500, 8),
        ];
        assert_eq!(read(&groq, LimitOf::RequestsPerDay), expected);
        let openai = read(&groq, LimitOf::RequestsPerMinute);
        assert_eq!(openai[0].of, LimitOf::RequestsPerMinute);
        let claude = headers(&[
            ("anthropic-ratelimit-requests-limit", "4000"),
            ("anthropic-ratelimit-requests-remaining", "3999"),
            ("anthropic-ratelimit-input-tokens-limit", "2000000"),
            ("anthropic-ratelimit-input-tokens-remaining", "1990000"),
        ]);
        let expected = [
            limit(LimitOf::RequestsPerMinute, 4000, 3999, 60),
            limit(LimitOf::TokensPerMinute, 2_000_000, 1_990_000, 60),
        ];
        assert_eq!(read(&claude, LimitOf::RequestsPerMinute), expected);
        assert_eq!(read(&headers(&[]), LimitOf::RequestsPerDay), []);
    }
}
