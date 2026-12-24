use base64::Engine;
use base64::prelude::BASE64_STANDARD;
use reqwest::Client;
use reqwest::header::AUTHORIZATION;
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::mcp::login::access_pass::token_answers::{Granted, Trouble, form, hear};
use crate::mcp::login::discovery::endpoints::Places;

const NOT_ALONE: &str =
    "This server doesn't let an app that it doesn't know sign in. Add a key instead.";
const NONE: &str = "none";
const POST: &str = "client_secret_post";
const BASIC: &str = "client_secret_basic";

#[derive(Clone, Serialize, Deserialize)]
pub struct App {
    #[serde(rename = "client_id")]
    id: String,
    #[serde(rename = "client_secret", skip_serializing_if = "Option::is_none")]
    secret: Option<String>,
    #[serde(rename = "token_endpoint_auth_method")]
    way: Option<String>,
}

impl App {
    pub async fn register(http: &Client, places: &Places, back: &str) -> Result<Self, String> {
        let Some(register) = &places.register else {
            return Err(NOT_ALONE.into());
        };
        let known = |way: &&str| places.ways.iter().any(|known| known == way);
        let way = [NONE, POST, BASIC].into_iter().find(known);
        let about = json!({
            "client_name": "ferris-code",
            "application_type": "native",
            "redirect_uris": [back],
            "grant_types": ["authorization_code", "refresh_token"],
            "response_types": ["code"],
            "token_endpoint_auth_method": way.unwrap_or(NONE),
        });
        let said = hear(http.post(register).json(&about)).await?;
        if !said.is_good() {
            return Err(said.trouble().into());
        }
        serde_json::from_slice(&said.body).map_err(|_| NOT_ALONE.into())
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub async fn trade(
        &self,
        http: &Client,
        address: &str,
        given: &[(&str, &str)],
    ) -> Result<Granted, Trouble> {
        let said = hear(self.request(http, address, given)).await?;
        if !said.is_good() {
            return Err(said.trouble());
        }
        serde_json::from_slice(&said.body).map_err(|_| said.trouble())
    }

    pub fn request(
        &self,
        http: &Client,
        address: &str,
        given: &[(&str, &str)],
    ) -> reqwest::RequestBuilder {
        let mut given = given.to_vec();
        match (&self.secret, self.way.as_deref()) {
            (Some(secret), Some(BASIC) | None) => {
                let both = [&self.id, secret].map(|part| escaped(part));
                let both = BASE64_STANDARD.encode(both.join(":"));
                form(http, address, &given).header(AUTHORIZATION, format!("Basic {both}"))
            }
            (Some(secret), Some(POST)) => {
                given.extend([("client_id", self.id.as_str()), ("client_secret", secret)]);
                form(http, address, &given)
            }
            _ => {
                given.push(("client_id", &self.id));
                form(http, address, &given)
            }
        }
    }
}

fn escaped(part: &str) -> String {
    let mut escaped = String::with_capacity(part.len());
    for byte in part.bytes() {
        if byte.is_ascii_alphanumeric() || b"-._~".contains(&byte) {
            escaped.push(byte.into());
        } else {
            escaped += &format!("%{byte:02X}");
        }
    }
    escaped
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_secret_goes_where_the_site_wants_it() {
        let app = |secret: Option<&str>, way: Option<&str>| App {
            id: "a b".into(),
            secret: secret.map(Into::into),
            way: way.map(Into::into),
        };
        let sent = |app: App| {
            let request = app.request(&Client::new(), "https://a.b/token", &[("x", "1&2")]);
            let request = request.build().unwrap();
            let body = request.body().unwrap().as_bytes().unwrap().to_vec();
            let basic = request.headers().get(AUTHORIZATION).cloned();
            let basic = basic.map(|basic| basic.to_str().unwrap().to_owned());
            (String::from_utf8(body).unwrap(), basic)
        };
        let public = "x=1%262&client_id=a+b".to_owned();
        assert_eq!(sent(app(None, Some(NONE))), (public.clone(), None));
        assert_eq!(sent(app(None, None)), (public.clone(), None));
        let with_secret = format!("{public}&client_secret=s%3A");
        assert_eq!(sent(app(Some("s:"), Some(POST))), (with_secret, None));
        let basic = format!("Basic {}", BASE64_STANDARD.encode("a%20b:s%3A"));
        let expected = ("x=1%262".to_owned(), Some(basic));
        assert_eq!(sent(app(Some("s:"), Some(BASIC))), expected);
        assert_eq!(sent(app(Some("s:"), None)), expected);
    }
}
