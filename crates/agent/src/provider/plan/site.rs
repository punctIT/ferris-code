use reqwest::{Client, Url};
use serde_json::Value;

use crate::provider::plan::account::Pass;
use crate::sign_in::one_time_secrets;
use crate::sign_in::token_answers::{Granted, Trouble, form, hear};

const FIRST_TIME: &str = "dynamic_agent_client";
const APP: &str = "ferris-code";
const RESOURCE: &str = "https://api.openai.com/v1";
const SCOPE: &str = "openid profile email offline_access resource.invoke chatgpt.tokens.use.direct";
const NOT_CLEAR: &str = "it gave an unexpected answer";

#[derive(Debug, Clone)]
pub struct PlanSite {
    pub accounts: String,
    pub models: String,
}

pub struct Visitor<'a> {
    pub client: Option<&'a str>,
    pub email: Option<&'a str>,
    pub host: &'a str,
    pub back_to: &'a str,
    pub state: &'a str,
    pub nonce: &'a str,
    pub proof: &'a str,
}

impl Default for PlanSite {
    fn default() -> Self {
        Self {
            accounts: "https://auth.openai.com".into(),
            models: RESOURCE.into(),
        }
    }
}

impl PlanSite {
    fn at(&self, path: &str) -> String {
        format!("{}/{path}", self.accounts)
    }

    pub fn page(&self, visitor: &Visitor<'_>) -> Result<String, String> {
        let challenge = one_time_secrets::challenge(visitor.proof);
        let mut given = vec![
            ("response_type", "code"),
            ("client_id", visitor.client.unwrap_or(FIRST_TIME)),
            ("ext_agent_host_id", visitor.host),
            ("redirect_uri", visitor.back_to),
            ("scope", SCOPE),
            ("resource", RESOURCE),
            ("state", visitor.state),
            ("nonce", visitor.nonce),
            ("code_challenge_method", "S256"),
            ("code_challenge", &challenge),
        ];
        if visitor.client.is_none() {
            given.push(("agent_name_hint", APP));
        }
        if let Some(email) = visitor.email {
            given.push(("login_hint", email));
        }
        let page = Url::parse_with_params(&self.at("api/accounts/authorize"), given);
        page.map(String::from).map_err(|err| err.to_string())
    }

    async fn trade(&self, http: &Client, given: &[(&str, &str)]) -> Result<Granted, Trouble> {
        let mut all = given.to_vec();
        all.push(("resource", RESOURCE));
        let place = self.at("api/accounts/oauth/token");
        let said = hear(form(http, &place, &all)).await?;
        if !said.is_good() {
            return Err(said.trouble());
        }
        serde_json::from_slice(&said.body).map_err(|_| Trouble::refused(NOT_CLEAR))
    }

    pub async fn enter(
        &self,
        http: &Client,
        client: &str,
        code: &str,
        visitor: &Visitor<'_>,
    ) -> Result<Granted, Trouble> {
        let given = [
            ("grant_type", "authorization_code"),
            ("client_id", client),
            ("code", code),
            ("code_verifier", visitor.proof),
            ("redirect_uri", visitor.back_to),
        ];
        self.trade(http, &given).await
    }

    pub async fn renew(
        &self,
        http: &Client,
        client: &str,
        pass: &Pass,
    ) -> Result<Granted, Trouble> {
        let given = [
            ("grant_type", "refresh_token"),
            ("client_id", client),
            ("refresh_token", pass.refresh.as_deref().unwrap_or_default()),
        ];
        self.trade(http, &given).await
    }

    async fn read(&self, http: &Client, path: &str) -> Result<Value, Trouble> {
        let request = http.get(self.at(path)).header("accept", "application/json");
        let said = hear(request).await?;
        if !said.is_good() {
            return Err(said.trouble());
        }
        serde_json::from_slice(&said.body).map_err(|_| Trouble::refused(NOT_CLEAR))
    }

    pub async fn keys(&self, http: &Client) -> Result<Value, Trouble> {
        self.read(http, ".well-known/jwks.json").await
    }

    pub async fn revoke(&self, http: &Client, client: &str, pass: &Pass) {
        let about = self.read(http, ".well-known/openid-configuration").await;
        let about = about.unwrap_or_default();
        let place = about["revocation_endpoint"].as_str();
        let ours = place.filter(|place| place.starts_with(&self.at("")));
        if let (Some(place), Some(refresh)) = (ours, &pass.refresh) {
            let given = [
                ("token", refresh.as_str()),
                ("token_type_hint", "refresh_token"),
                ("client_id", client),
            ];
            let _ = hear(form(http, place, &given)).await;
        }
    }
}
