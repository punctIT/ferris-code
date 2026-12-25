use crate::provider::Failure;

const NOT_THIS_ACCOUNT: &str = "This ChatGPT account can't use its plan in other apps. The Go, Plus, Pro and Business plans can.";

pub(super) const NOT_SUPPORTED: &str = "subscription_sharing_unsupported_capability";

pub(super) fn failure(code: &str) -> Option<Failure> {
    let failure = match code {
        "subscription_sharing_usage_limit_exceeded" => Failure::PlanUsedUp,
        "subscription_sharing_user_not_eligible" => Failure::Refused(NOT_THIS_ACCOUNT.into()),
        "subscription_sharing_usage_unavailable" | "subscription_sharing_user_unavailable" => {
            Failure::Busy
        }
        "subscription_sharing_invalid_user"
        | "chatpass_v2_scope_not_authorized"
        | "chatpass_v2_invalid_authorization_context" => Failure::SignInNeeded,
        _ => return None,
    };
    Some(failure)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plan_has_problems_of_its_own() {
        let of = |status, code: &str| Failure::of(status, None, "Oops", code);
        let used_up = "subscription_sharing_usage_limit_exceeded";
        assert_eq!(of(429, used_up), Failure::PlanUsedUp);
        assert_eq!(Failure::midway("Oops", used_up), Failure::PlanUsedUp);
        let account = of(403, "subscription_sharing_user_not_eligible");
        assert_eq!(account, Failure::Refused(NOT_THIS_ACCOUNT.into()));
        let resting = of(503, "subscription_sharing_usage_unavailable");
        assert_eq!(resting, Failure::Busy);
        let scope = of(403, "chatpass_v2_scope_not_authorized");
        assert_eq!(scope, Failure::SignInNeeded);
        assert_eq!(of(400, NOT_SUPPORTED), Failure::Refused("Oops".into()));
    }
}
