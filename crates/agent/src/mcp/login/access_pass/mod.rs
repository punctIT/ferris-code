pub(super) mod token_answers;

use std::time::{SystemTime, UNIX_EPOCH};

use reqwest::Client;
use serde::{Deserialize, Serialize};

use crate::mcp::login::access_pass::token_answers::{Granted, Trouble, hear};
use crate::mcp::login::discovery::endpoints::Places;
use crate::mcp::login::sign_in::app_registration::App;
use crate::provider::Key;

const SOON: u64 = 60;
const OVER: &str = "the sign-in is over";

#[derive(Clone, Serialize, Deserialize)]
pub struct Pass {
    access: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    refresh: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    until: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scope: Option<String>,
    resource: String,
    token_at: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    revoke_at: Option<String>,
    app: App,
}

fn now() -> u64 {
    let since = SystemTime::now().duration_since(UNIX_EPOCH);
    since.map_or(0, |since| since.as_secs())
}

impl Pass {
    pub fn new(places: Places, app: App, granted: Granted, asked: Option<String>) -> Self {
        Self {
            until: granted.seconds().map(|seconds| now() + seconds),
            access: granted.access_token,
            refresh: granted.refresh_token,
            scope: granted.scope.or(asked),
            resource: places.resource,
            token_at: places.token,
            revoke_at: places.revoke,
            app,
        }
    }

    pub fn read(written: &str) -> Option<Self> {
        serde_json::from_str(written).ok()
    }

    pub fn written(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }

    pub fn token(&self) -> Key {
        Key::new(&self.access)
    }

    pub fn ends_soon(&self) -> bool {
        self.refresh.is_some() && self.until.is_some_and(|until| until <= now() + SOON)
    }

    pub async fn renewed(&self, http: &Client) -> Result<Self, Trouble> {
        let Some(refresh) = &self.refresh else {
            return Err(Trouble::Refused(OVER.into()));
        };
        let given = [
            ("grant_type", "refresh_token"),
            ("refresh_token", refresh),
            ("resource", &self.resource),
        ];
        let granted = self.app.trade(http, &self.token_at, &given).await?;
        Ok(Self {
            until: granted.seconds().map(|seconds| now() + seconds),
            access: granted.access_token,
            refresh: granted.refresh_token.or_else(|| self.refresh.clone()),
            scope: granted.scope.or_else(|| self.scope.clone()),
            ..self.clone()
        })
    }

    pub async fn give_back(&self, http: &Client) {
        let Some(revoke) = &self.revoke_at else {
            return;
        };
        let token = self.refresh.as_ref().unwrap_or(&self.access);
        let _ = hear(self.app.request(http, revoke, &[("token", token)])).await;
    }
}
