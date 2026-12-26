use common::{OwnProvider, ProviderDraft, ProviderInfo, ProviderKind, Speaks};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OwnForm {
    pub instead_of: Option<ProviderKind>,
    pub name: String,
    pub address: String,
    pub speaks: Speaks,
    pub models: String,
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
            ..Self::default()
        }
    }

    pub fn is_ready(&self) -> bool {
        let written = |text: &str| !text.trim().is_empty();
        written(&self.name) && written(&self.address) && !self.waiting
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
            },
        }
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
