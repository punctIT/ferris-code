use common::{Limit, LimitOf, Spent};

const ALMOST_GONE: f32 = 0.15;

pub(in crate::views) fn short(count: u64) -> String {
    let (value, unit) = match count {
        0..1_000 => return count.to_string(),
        1_000..999_500 => (count as f64 / 1e3, "k"),
        _ => (count as f64 / 1e6, "M"),
    };
    if value < 99.95 {
        let text = format!("{value:.1}");
        format!("{}{unit}", text.trim_end_matches(".0"))
    } else {
        format!("{value:.0}{unit}")
    }
}

pub(in crate::views) fn is_low(limit: Limit) -> bool {
    limit.share() < ALMOST_GONE
}

pub(in crate::views) fn what_of(of: LimitOf) -> &'static str {
    match of {
        LimitOf::RequestsPerDay => "Requests left today",
        LimitOf::RequestsPerMinute => "Requests left this minute",
        LimitOf::TokensPerMinute => "Tokens left this minute",
    }
}

pub(in crate::views) fn amount(limit: Limit) -> String {
    format!("{} of {}", short(limit.left), short(limit.most))
}

pub(in crate::views) fn brief(limit: Limit) -> String {
    let percent = (limit.share() * 100.0).round() as u32;
    let percent = match (percent, limit.left) {
        (0, 1..) => 1,
        (100, left) if left < limit.most => 99,
        (percent, _) => percent,
    };
    match limit.of {
        LimitOf::RequestsPerDay => format!("{percent}% left today"),
        LimitOf::RequestsPerMinute | LimitOf::TokensPerMinute => format!("{percent}% left now"),
    }
}

pub(super) fn requests(spent: Spent) -> String {
    match spent.requests {
        1 => "1 request".to_owned(),
        count => format!("{} requests", short(count.into())),
    }
}

pub(super) fn split(spent: Spent) -> String {
    let mut text = format!(
        "{} sent, {} answered",
        short(spent.sent),
        short(spent.answered)
    );
    if spent.reused > 0 {
        text += &format!(
            ". {} of what was sent was remembered by the provider, which costs less.",
            short(spent.reused)
        );
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn big_numbers_are_written_short() {
        let cases = [
            (0, "0"),
            (999, "999"),
            (1_000, "1k"),
            (12_440, "12.4k"),
            (200_000, "200k"),
            (999_499, "999k"),
            (999_999, "1M"),
            (2_340_000, "2.3M"),
        ];
        for (count, expected) in cases {
            assert_eq!(short(count), expected);
        }
    }

    #[test]
    fn what_was_reused_is_said_only_when_there_is_some() {
        let mut spent = Spent {
            requests: 1,
            sent: 1500,
            reused: 0,
            answered: 20,
        };
        assert_eq!(split(spent), "1.5k sent, 20 answered");
        spent.reused = 1000;
        assert!(split(spent).contains("1k of what was sent"));
        assert_eq!(requests(spent), "1 request");
    }

    #[test]
    fn what_is_left_is_told_in_a_few_words() {
        let limit = |of, most, left| Limit {
            of,
            most,
            left,
            full_in: 0,
        };
        let told = |most, left| brief(limit(LimitOf::RequestsPerDay, most, left));
        assert_eq!(told(100, 84), "84% left today");
        assert_eq!(told(1000, 1), "1% left today");
        assert_eq!(told(1000, 999), "99% left today");
        assert_eq!(told(1000, 0), "0% left today");
        let tokens = limit(LimitOf::TokensPerMinute, 8000, 8000);
        assert_eq!(brief(tokens), "100% left now");
        assert_eq!(amount(tokens), "8k of 8k");
        assert!(!is_low(tokens) && is_low(limit(LimitOf::RequestsPerDay, 100, 14)));
    }
}
