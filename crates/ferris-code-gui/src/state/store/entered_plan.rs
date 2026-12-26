use common::{PlanState, ProviderInfo};

fn state(info: &ProviderInfo) -> Option<&PlanState> {
    info.plan.as_ref().map(|plan| &plan.state)
}

pub(super) fn entered_plan(before: &[ProviderInfo], now: &[ProviderInfo]) -> Option<String> {
    let waited = |info: &&ProviderInfo| {
        let known = before.iter().find(|known| known.kind == info.kind);
        known.and_then(state) == Some(&PlanState::SigningIn)
    };
    let is_in = |info: &&ProviderInfo| state(info).is_some_and(PlanState::is_in);
    let mut entered = now.iter().filter(waited).filter(is_in);
    entered.next().map(|info| info.name.clone())
}

#[cfg(test)]
mod tests {
    use common::{PlanInfo, ProviderKind, ProviderStatus};

    use super::*;

    fn on(state: PlanState) -> Vec<ProviderInfo> {
        vec![ProviderInfo {
            kind: ProviderKind::ChatGpt,
            name: "Name".into(),
            label: "name".into(),
            needs_key: false,
            takes_key: false,
            key_placeholder: String::new(),
            key_page: None,
            usage_page: None,
            default_url: String::new(),
            enabled: true,
            key_hint: None,
            base_url: String::new(),
            own: None,
            plan: Some(PlanInfo {
                about: String::new(),
                state,
            }),
            status: ProviderStatus::NotConfigured,
        }]
    }

    #[test]
    fn a_plan_is_told_only_when_the_sign_in_just_ended_well() {
        let is_in = || on(PlanState::In { who: None });
        let (out, waiting) = (on(PlanState::Out), on(PlanState::SigningIn));
        assert_eq!(entered_plan(&waiting, &is_in()).as_deref(), Some("Name"));
        assert_eq!(entered_plan(&waiting, &out), None);
        assert_eq!(entered_plan(&out, &waiting), None);
        assert_eq!(entered_plan(&is_in(), &is_in()), None);
        assert_eq!(entered_plan(&[], &is_in()), None);
    }

    #[test]
    fn a_plan_is_ready_only_while_it_is_signed_in_and_on() {
        let ready = |state, enabled| {
            let mut info = on(state).remove(0);
            info.enabled = enabled;
            info.is_ready()
        };
        assert!(ready(PlanState::In { who: None }, true));
        assert!(!ready(PlanState::In { who: None }, false));
        assert!(!ready(PlanState::Out, true));
        assert!(!ready(PlanState::SigningIn, true));
    }
}
