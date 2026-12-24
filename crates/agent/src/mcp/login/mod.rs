mod access_pass;
mod discovery;
mod sign_in;
#[cfg(test)]
mod tests;

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use reqwest::{Client, Url};
use tokio::sync::Mutex as Turn;
use tokio::time::timeout;

use crate::mcp::login::access_pass::Pass;
use crate::mcp::login::access_pass::token_answers::Trouble;
pub use crate::mcp::login::discovery::challenge::Challenge;
use crate::mcp::login::discovery::endpoints::Places;
use crate::mcp::login::sign_in::app_registration::App;
use crate::mcp::login::sign_in::callback_page::Doorway;
use crate::mcp::login::sign_in::one_time_secrets;
use crate::provider::Key;

const LONGEST_VISIT: Duration = Duration::from_secs(5 * 60);
const TOO_LATE: &str = "You didn't finish signing in. Try again.";
const NO_DOORWAY: &str = "The answer of the browser can't be received on this computer.";
const NOBODY_ASKS: &str = "It doesn't say where to sign in. Try to add a key instead.";
const OTHER_ISSUER: &str = "The answer came from somewhere else, so it wasn't used. Try again.";
const REFRESHES: &str = "offline_access";

pub trait PassKeeper: Send + Sync {
    fn read(&self, server: &str) -> Option<String>;
    fn keep(&self, server: &str, pass: &str);
    fn forget(&self, server: &str);
}

#[derive(Clone, Default)]
pub struct Logins(Arc<Known>);

#[derive(Default)]
struct Known {
    keeper: Option<Arc<dyn PassKeeper>>,
    logins: Mutex<BTreeMap<String, Arc<Login>>>,
}

pub struct Login {
    server: Url,
    name: String,
    keeper: Option<Arc<dyn PassKeeper>>,
    pass: Mutex<Option<Pass>>,
    heard: Mutex<Challenge>,
    turn: Turn<()>,
}

fn lock<T>(what: &Mutex<T>) -> MutexGuard<'_, T> {
    what.lock().unwrap_or_else(PoisonError::into_inner)
}

fn named(server: &Url) -> String {
    let origin = server.origin().ascii_serialization();
    format!("{origin}{}", server.path().trim_end_matches('/'))
}

impl Logins {
    pub fn new(keeper: Arc<dyn PassKeeper>) -> Self {
        Self(Arc::new(Known {
            keeper: Some(keeper),
            logins: Mutex::default(),
        }))
    }

    pub fn at(&self, server: &Url) -> Arc<Login> {
        let name = named(server);
        let mut logins = lock(&self.0.logins);
        let login = logins.entry(name).or_insert_with_key(|name| {
            let keeper = self.0.keeper.clone();
            let known = keeper.as_ref().and_then(|keeper| keeper.read(name));
            Arc::new(Login {
                server: server.clone(),
                name: name.clone(),
                keeper,
                pass: Mutex::new(known.and_then(|known| Pass::read(&known))),
                heard: Mutex::default(),
                turn: Turn::default(),
            })
        });
        login.clone()
    }

    pub fn forget(&self, server: &str) {
        if let Ok(server) = Url::parse(server) {
            self.at(&server).forget();
        }
    }
}

impl Login {
    fn pass(&self) -> Option<Pass> {
        lock(&self.pass).clone()
    }

    pub fn is_in(&self) -> bool {
        lock(&self.pass).is_some()
    }

    pub fn token(&self) -> Option<Key> {
        lock(&self.pass).as_ref().map(Pass::token)
    }

    fn keep(&self, pass: Pass) {
        if let Some(keeper) = &self.keeper {
            keeper.keep(&self.name, &pass.written());
        }
        *lock(&self.pass) = Some(pass);
    }

    fn forget(&self) {
        if let Some(keeper) = &self.keeper {
            keeper.forget(&self.name);
        }
        *lock(&self.pass) = None;
    }

    pub async fn fresh_token(&self, http: &Client) -> Option<Key> {
        let old = self.pass().filter(Pass::ends_soon);
        if let Some(old) = old {
            self.renew(http, &old.token()).await;
        }
        self.token()
    }

    pub async fn renew(&self, http: &Client, rejected: &Key) -> bool {
        let _turn = self.turn.lock().await;
        let Some(pass) = self.pass() else {
            return false;
        };
        if pass.token() != *rejected {
            return true;
        }
        match pass.renewed(http).await {
            Ok(fresh) => {
                self.keep(fresh);
                true
            }
            Err(Trouble::Refused(_)) => {
                self.forget();
                false
            }
            Err(Trouble::Unreachable) => false,
        }
    }

    pub async fn is_asked_for(&self, http: &Client, challenge: Challenge) -> bool {
        let known = self.is_in() || challenge.too_little;
        let asked = known || Places::find(http, &self.server, &challenge).await.is_ok();
        *lock(&self.heard) = challenge;
        asked
    }

    pub async fn sign_in(
        &self,
        http: &Client,
        show: &(dyn Fn(String) + Send + Sync),
    ) -> Result<(), String> {
        let challenge = lock(&self.heard).clone();
        let places = Places::find(http, &self.server, &challenge).await?;
        let doorway = Doorway::open().await.map_err(|_| NO_DOORWAY)?;
        let app = App::register(http, &places, doorway.address()).await?;
        let (state, proof) = (one_time_secrets::new(), one_time_secrets::new());
        let before = self.pass().and_then(|pass| pass.scope);
        let scope = places.scope(&challenge, before.as_deref());
        let page = places.page(&app, doorway.address(), &state, &proof, scope.as_deref())?;
        show(page);
        let visit = timeout(LONGEST_VISIT, doorway.wait(&state)).await;
        let visit = visit.map_err(|_| TOO_LATE)?;
        let was_refused = visit.code.is_err() && visit.issuer.is_none();
        if !was_refused && !places.sent(visit.issuer.as_deref()) {
            return Err(OTHER_ISSUER.into());
        }
        let code = visit.code?;
        let given = [
            ("grant_type", "authorization_code"),
            ("code", &code),
            ("redirect_uri", doorway.address()),
            ("code_verifier", &proof),
            ("resource", &places.resource),
        ];
        let granted = app.trade(http, &places.token, &given).await?;
        self.keep(Pass::new(places, app, granted, scope));
        Ok(())
    }

    pub async fn sign_out(&self, http: &Client) {
        let pass = self.pass();
        self.forget();
        if let Some(pass) = pass {
            pass.give_back(http).await;
        }
    }
}
