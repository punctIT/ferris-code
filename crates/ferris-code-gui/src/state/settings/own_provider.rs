use std::ops::RangeInclusive;

use common::{OwnProvider, ProviderDraft, ProviderInfo, ProviderKind, Speaks};

const LIKELY: RangeInclusive<u32> = 1000..=10_000_000;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OwnForm {
    pub instead_of: Option<ProviderKind>,
    pub name: String,
    pub address: String,
    pub speaks: Speaks,
    pub models: String,
    pub window: String,
    pub focus: bool,
    pub waiting: bool,
    pub problem: Option<String>,
}

impl OwnForm {
    pub fn empty() -> Self {
        Self {
            focus: true,
            ..Self::default()
        }
    }

    pub fn of(info: &ProviderInfo) -> Self {
        let own = info.own.clone().unwrap_or_default();
        Self {
            instead_of: Some(info.kind),
            name: info.name.clone(),
            address: info.base_url.clone(),
            speaks: own.speaks,
            models: own.models.join(", "),
            window: own.window.map(in_words).unwrap_or_default(),
            ..Self::default()
        }
    }

    pub fn is_ready(&self) -> bool {
        let written = |text: &str| !text.trim().is_empty();
        let is_whole = written(&self.name) && written(&self.address);
        is_whole && self.has_a_likely_window() && !self.waiting
    }

    pub fn has_a_likely_window(&self) -> bool {
        self.window.trim().is_empty() || tokens(&self.window).is_some()
    }

    pub fn draft(&self, key: &str) -> ProviderDraft {
        let models = self.models.split([',', ';', '\n']).map(str::trim);
        let models = models.filter(|model| !model.is_empty());
        let key = key.trim();
        ProviderDraft {
            instead_of: self.instead_of,
            name: self.name.trim().to_owned(),
            base_url: self.address.trim().to_owned(),
            api_key: (!key.is_empty()).then(|| key.to_owned()),
            own: OwnProvider {
                speaks: self.speaks,
                models: models.map(str::to_owned).collect(),
                window: tokens(&self.window),
            },
        }
    }
}

fn tokens(written: &str) -> Option<u32> {
    let written = written.trim().to_lowercase();
    let times = |unit: char| Some((written.strip_suffix(unit)?.trim(), unit));
    let count = match times('k').or_else(|| times('m')) {
        Some((number, unit)) => {
            let thousands = if unit == 'k' { 1.0 } else { 1000.0 };
            let count = number.replace(',', ".").parse::<f64>().ok()? * thousands * 1000.0;
            count.round() as u32
        }
        None => written.replace([',', '.', ' ', '_'], "").parse().ok()?,
    };
    LIKELY.contains(&count).then_some(count)
}

fn in_words(tokens: u32) -> String {
    match tokens % 1000 {
        0 => format!("{}k", tokens / 1000),
        _ => tokens.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use common::ProviderStatus;

    #[test]
    fn a_name_and_an_address_are_enough() {
        let mut form = OwnForm::empty();
        assert!(!form.is_ready());
        form.name = " My server ".into();
        assert!(!form.is_ready());
        form.address = "ai.example.com".into();
        assert!(form.is_ready());
        let draft = form.draft("  ");
        assert_eq!((draft.name.as_str(), draft.api_key), ("My server", None));
        assert!(draft.own.models.is_empty());
        form.models = "big, small;; a/other\n".into();
        let draft = form.draft(" sk-1 ");
        assert_eq!(draft.api_key.as_deref(), Some("sk-1"));
        assert_eq!(draft.own.models, ["big", "small", "a/other"]);
        assert!(!format!("{draft:?}").contains("sk-1"));
        form.waiting = true;
        assert!(!form.is_ready());
    }

    #[test]
    fn the_context_can_be_written_in_many_ways() {
        for (written, count) in [
            ("128k", 128_000),
            (" 128 K ", 128_000),
            ("131,072", 131_072),
            ("1.5M", 1_500_000),
            ("32000", 32_000),
        ] {
            assert_eq!(tokens(written), Some(count), "{written}");
        }
        for wrong in ["", "a lot", "12", "-5k", "900m"] {
            assert_eq!(tokens(wrong), None, "{wrong}");
        }
        assert_eq!([128_000, 131_072].map(in_words), ["128k", "131072"]);
        let mut form = OwnForm::empty();
        (form.name, form.address) = ("A".into(), "a.com".into());
        assert!(form.is_ready());
        form.window = "a lot".into();
        assert!(!form.is_ready());
    }

    #[test]
    fn a_change_starts_from_what_is_saved() {
        let info = ProviderInfo {
            kind: ProviderKind::Own(7),
            name: "My server".into(),
            label: "my server".into(),
            needs_key: false,
            takes_key: true,
            key_placeholder: String::new(),
            key_page: None,
            usage_page: None,
            plan: None,
            default_url: String::new(),
            enabled: true,
            key_hint: Some("sk-…".into()),
            base_url: "https://ai.example.com".into(),
            own: Some(OwnProvider {
                speaks: Speaks::Claude,
                models: vec!["a".into(), "b".into()],
                window: Some(131_072),
            }),
            status: ProviderStatus::Checking,
        };
        let form = OwnForm::of(&info);
        let draft = form.draft("");
        assert_eq!(draft.instead_of, Some(info.kind));
        assert_eq!(draft.base_url, info.base_url);
        assert_eq!(Some(draft.own), info.own);
        assert_eq!(draft.api_key, None);
    }
}
