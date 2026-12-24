use reqwest::{Client, Url};
use serde::Deserialize;
use serde::de::DeserializeOwned;

use crate::mcp::login::access_pass::token_answers::{Trouble, hear};
use crate::mcp::login::discovery::challenge::Challenge;
use crate::mcp::login::sign_in::app_registration::App;
use crate::mcp::login::sign_in::one_time_secrets;
use crate::mcp::login::{NOBODY_ASKS, REFRESHES};
use crate::provider::is_safe;

const ABOUT_THE_SERVER: &str = "/.well-known/oauth-protected-resource";
const ABOUT_THE_SITE: &str = "/.well-known/oauth-authorization-server";
const ABOUT_ITS_PEOPLE: &str = "/.well-known/openid-configuration";
const SAFE_WAY: &str = "S256";
const OTHER_SERVER: &str = "It says that it is another server, so you can't sign in safely.";
const NOT_SAFE: &str = "Its sign-in isn't safe enough, so ferris-code doesn't use it.";

#[derive(Debug, Clone, Default)]
pub struct Places {
    pub resource: String,
    pub token: String,
    pub register: Option<String>,
    pub revoke: Option<String>,
    pub ways: Vec<String>,
    page: String,
    issuer: String,
    says_who: bool,
    refreshes: bool,
    scopes: Vec<String>,
}

#[derive(Deserialize)]
struct AboutServer {
    resource: String,
    #[serde(default)]
    authorization_servers: Vec<String>,
    #[serde(default)]
    scopes_supported: Vec<String>,
}

#[derive(Deserialize)]
struct AboutSite {
    issuer: String,
    authorization_endpoint: String,
    token_endpoint: String,
    registration_endpoint: Option<String>,
    revocation_endpoint: Option<String>,
    #[serde(default)]
    scopes_supported: Vec<String>,
    #[serde(default)]
    code_challenge_methods_supported: Vec<String>,
    #[serde(default)]
    token_endpoint_auth_methods_supported: Vec<String>,
    #[serde(default)]
    authorization_response_iss_parameter_supported: bool,
}

struct Reader<'a> {
    http: &'a Client,
    at_home: bool,
}

impl Reader<'_> {
    fn allows(&self, address: &str) -> bool {
        address.starts_with("https://") || (self.at_home && is_safe(address, true, false))
    }

    async fn first<T: DeserializeOwned>(&self, of: Vec<String>) -> Result<Option<T>, Trouble> {
        for address in of.iter().filter(|address| self.allows(address)) {
            let request = self.http.get(address).header("accept", "application/json");
            let said = hear(request).await?;
            if said.is_good()
                && let Ok(found) = serde_json::from_slice(&said.body)
            {
                return Ok(Some(found));
            }
        }
        Ok(None)
    }
}

fn origin(url: &Url) -> String {
    url.origin().ascii_serialization()
}

fn covers(resource: &str, server: &Url) -> bool {
    let Ok(resource) = Url::parse(resource) else {
        return false;
    };
    let path = resource.path().trim_end_matches('/');
    let rest = server.path().strip_prefix(path);
    let inside = rest.is_some_and(|rest| rest.is_empty() || rest.starts_with('/'));
    resource.origin() == server.origin() && inside
}

fn about_the_server(server: &Url, challenge: &Challenge) -> Vec<String> {
    if let Some(told) = &challenge.metadata {
        return vec![told.clone()];
    }
    let origin = origin(server);
    let path = server.path().trim_end_matches('/');
    let mut all = vec![format!("{origin}{ABOUT_THE_SERVER}{path}")];
    if !path.is_empty() {
        all.push(format!("{origin}{ABOUT_THE_SERVER}"));
    }
    all
}

fn about_the_site(issuer: &str) -> Vec<String> {
    let Ok(url) = Url::parse(issuer) else {
        return Vec::new();
    };
    let origin = origin(&url);
    let path = url.path().trim_end_matches('/');
    let mut all = vec![
        format!("{origin}{ABOUT_THE_SITE}{path}"),
        format!("{origin}{ABOUT_ITS_PEOPLE}{path}"),
    ];
    if !path.is_empty() {
        all.push(format!("{origin}{path}{ABOUT_ITS_PEOPLE}"));
    }
    all
}

fn same(one: &str, other: &str) -> bool {
    one.trim_end_matches('/') == other.trim_end_matches('/')
}

impl Places {
    pub async fn find(http: &Client, server: &Url, challenge: &Challenge) -> Result<Self, String> {
        let reader = Reader {
            http,
            at_home: server.scheme() == "http" && is_safe(server.as_str(), true, false),
        };
        if !reader.allows(server.as_str()) {
            return Err(NOT_SAFE.into());
        }
        let about: Option<AboutServer> = reader.first(about_the_server(server, challenge)).await?;
        if about
            .as_ref()
            .is_some_and(|about| !covers(&about.resource, server))
        {
            return Err(OTHER_SERVER.into());
        }
        let (resource, sites, scopes) = match about {
            Some(about) => (
                about.resource,
                about.authorization_servers,
                about.scopes_supported,
            ),
            None => (named_as(server), Vec::new(), Vec::new()),
        };
        let issuer = sites.into_iter().next().unwrap_or_else(|| origin(server));
        let site: Option<AboutSite> = reader.first(about_the_site(&issuer)).await?;
        let site = site.filter(|site| same(&site.issuer, &issuer));
        let site = site.ok_or(NOBODY_ASKS)?;
        let all_safe = [&site.authorization_endpoint, &site.token_endpoint]
            .into_iter()
            .chain(&site.registration_endpoint)
            .chain(&site.revocation_endpoint)
            .all(|address| reader.allows(address));
        let mut proofs = site.code_challenge_methods_supported.iter();
        if !all_safe || !proofs.any(|way| way == SAFE_WAY) {
            return Err(NOT_SAFE.into());
        }
        Ok(Self {
            resource,
            scopes,
            page: site.authorization_endpoint,
            token: site.token_endpoint,
            register: site.registration_endpoint,
            revoke: site.revocation_endpoint,
            ways: site.token_endpoint_auth_methods_supported,
            issuer: site.issuer,
            says_who: site.authorization_response_iss_parameter_supported,
            refreshes: site.scopes_supported.iter().any(|scope| scope == REFRESHES),
        })
    }

    pub fn scope(&self, challenge: &Challenge, before: Option<&str>) -> Option<String> {
        let before = before.filter(|_| challenge.too_little);
        let asked: Vec<&str> = match &challenge.scope {
            Some(scope) => scope.split_whitespace().collect(),
            None => self.scopes.iter().map(String::as_str).collect(),
        };
        let mut all: Vec<&str> = Vec::new();
        let more = self.refreshes.then_some(REFRESHES);
        let before = before.into_iter().flat_map(str::split_whitespace);
        for scope in before.chain(asked).chain(more) {
            if !all.contains(&scope) {
                all.push(scope);
            }
        }
        (!all.is_empty()).then(|| all.join(" "))
    }

    pub fn page(
        &self,
        app: &App,
        back: &str,
        state: &str,
        proof: &str,
        scope: Option<&str>,
    ) -> Result<String, String> {
        let challenge = one_time_secrets::challenge(proof);
        let mut given = vec![
            ("response_type", "code"),
            ("client_id", app.id()),
            ("redirect_uri", back),
            ("code_challenge", &challenge),
            ("code_challenge_method", SAFE_WAY),
            ("state", state),
            ("resource", &self.resource),
        ];
        given.extend(scope.map(|scope| ("scope", scope)));
        if self.refreshes {
            given.push(("prompt", "consent"));
        }
        let page = Url::parse_with_params(&self.page, given);
        page.map(Into::into).map_err(|_| NOBODY_ASKS.into())
    }

    pub fn sent(&self, issuer: Option<&str>) -> bool {
        issuer.map_or(!self.says_who, |issuer| issuer == self.issuer)
    }
}

fn named_as(server: &Url) -> String {
    let mut server = server.clone();
    server.set_query(None);
    server.set_fragment(None);
    let name = server.to_string();
    name.strip_suffix('/').map_or(name.clone(), str::to_owned)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn url(text: &str) -> Url {
        Url::parse(text).unwrap()
    }

    #[test]
    fn it_looks_where_the_standard_says() {
        let server = url("https://a.b/team/mcp?x=1");
        let told = Challenge {
            metadata: Some("https://a.b/told".into()),
            ..Challenge::default()
        };
        assert_eq!(about_the_server(&server, &told), ["https://a.b/told"]);
        assert_eq!(
            about_the_server(&server, &Challenge::default()),
            [
                "https://a.b/.well-known/oauth-protected-resource/team/mcp",
                "https://a.b/.well-known/oauth-protected-resource",
            ]
        );
        assert_eq!(
            about_the_site("https://c.d/tenant/"),
            [
                "https://c.d/.well-known/oauth-authorization-server/tenant",
                "https://c.d/.well-known/openid-configuration/tenant",
                "https://c.d/tenant/.well-known/openid-configuration",
            ]
        );
        assert_eq!(about_the_site("https://c.d").len(), 2);
        assert_eq!(named_as(&server), "https://a.b/team/mcp");
        assert_eq!(named_as(&url("https://a.b/")), "https://a.b");
    }

    #[test]
    fn a_server_only_speaks_for_itself() {
        let server = url("https://a.b/team/mcp");
        for good in ["https://a.b", "https://a.b/team/", "https://a.b/team/mcp"] {
            assert!(covers(good, &server), "{good}");
        }
        for wrong in [
            "https://a.c",
            "http://a.b",
            "https://a.b/tea",
            "https://a.b/other",
            "x",
        ] {
            assert!(!covers(wrong, &server), "{wrong}");
        }
    }

    #[test]
    fn it_asks_only_for_what_is_needed() {
        let mut places = Places {
            scopes: vec!["read".into(), "write".into()],
            ..Places::default()
        };
        let plain = Challenge::default();
        assert_eq!(places.scope(&plain, Some("old")).unwrap(), "read write");
        places.refreshes = true;
        let more = Challenge {
            scope: Some("write admin".into()),
            too_little: true,
            ..Challenge::default()
        };
        let asked = places.scope(&more, Some("read write")).unwrap();
        assert_eq!(asked, "read write admin offline_access");
        assert_eq!(Places::default().scope(&plain, None), None);
    }

    #[test]
    fn the_answer_has_to_come_from_the_same_site() {
        let mut places = Places {
            issuer: "https://c.d".into(),
            ..Places::default()
        };
        assert!(places.sent(None) && places.sent(Some("https://c.d")));
        assert!(!places.sent(Some("https://evil.example")));
        places.says_who = true;
        assert!(!places.sent(None));
    }
}
