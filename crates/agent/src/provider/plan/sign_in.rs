use reqwest::Client;
use tokio::time::timeout;

use crate::provider::plan::account::Pass;
use crate::provider::plan::id_token::{Expected, read};
use crate::provider::plan::site::Visitor;
use crate::provider::plan::{NOT_KNOWN, Plan};
use crate::sign_in::callback_page::Doorway;
use crate::sign_in::token_answers::Trouble;
use crate::sign_in::{LONGEST_VISIT, NO_DOORWAY, TOO_LATE, one_time_secrets};

const BACK: &str = "/auth/callback";
const NEEDED: &str = "chatgpt.tokens.use.direct";
const NOT_FINISHED: &str = "ChatGPT didn't finish connecting ferris-code. Try again.";
const OTHER_APP: &str = "The answer was meant for another app, so it wasn't used. Try again.";
const NOT_ALLOWED: &str =
    "You didn't allow ferris-code to use your ChatGPT plan, so it can't answer with it.";
const NOT_GENUINE: &str = "The answer couldn't be checked, so it wasn't used. Try again.";

impl Plan {
    pub async fn sign_in(
        &self,
        http: &Client,
        show: &(dyn Fn(String) + Send + Sync),
    ) -> Result<(), String> {
        let doorway = Doorway::open(BACK).await.map_err(|_| NO_DOORWAY)?;
        let (host, known, email) = self.change(|account| {
            let email = account.who.as_ref().and_then(|who| who.email.clone());
            (account.host(), account.client.take(), email)
        });
        let secrets = [(); 3].map(|()| one_time_secrets::new());
        let [state, nonce, proof] = &secrets;
        let visitor = Visitor {
            client: known.as_deref(),
            email: email.as_deref().filter(|_| known.is_some()),
            host: &host,
            back_to: doorway.address(),
            state,
            nonce,
            proof,
        };
        let site = &self.0.site;
        show(site.page(&visitor)?);
        let visit = timeout(LONGEST_VISIT, doorway.wait(state)).await;
        let visit = visit.map_err(|_| TOO_LATE)?;
        let code = visit.code?;
        let client = match (known.as_deref(), visit.client) {
            (Some(known), Some(told)) if told != known => return Err(OTHER_APP.into()),
            (Some(known), _) => known.to_owned(),
            (None, Some(told)) => told,
            (None, None) => return Err(NOT_FINISHED.into()),
        };
        let granted = site.enter(http, &client, &code, &visitor).await;
        let granted = granted.map_err(|trouble| match trouble {
            Trouble::Refused { code, .. } if code == NOT_KNOWN => NOT_FINISHED.into(),
            trouble => String::from(trouble),
        })?;
        let allowed = |scope: &String| scope.split_whitespace().any(|one| one == NEEDED);
        if !granted.scope.as_ref().is_none_or(allowed) {
            return Err(NOT_ALLOWED.into());
        }
        let keys = site.keys(http).await?;
        let expected = Expected {
            issuer: &site.accounts,
            client: &client,
            nonce,
        };
        let token = granted.id_token.as_deref().unwrap_or_default();
        let who = read(token, &keys, &expected).ok_or(NOT_GENUINE)?;
        self.change(|account| {
            account.client = Some(client);
            account.who = Some(who);
            account.pass = Some(Pass::new(granted, None));
        });
        Ok(())
    }
}
