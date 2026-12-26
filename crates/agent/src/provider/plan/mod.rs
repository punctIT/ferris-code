mod account;
mod id_token;
mod rsa;
mod sign_in;
mod site;
#[cfg(test)]
mod tests;

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use reqwest::Client;
use tokio::sync::Mutex as Turn;

use crate::provider::plan::account::{Account, Pass};
pub use crate::provider::plan::site::PlanSite;
use crate::provider::{Endpoint, Failure, Key};
use crate::sign_in::PassKeeper;
use crate::sign_in::token_answers::Trouble;

const NAME: &str = "chatgpt";
const ENDED: [&str; 6] = [
    "invalid_grant",
    "invalid_refresh_token",
    "token_expired",
    "refresh_token_expired",
    "refresh_token_invalidated",
    "refresh_token_reused",
];
const NOT_KNOWN: &str = "invalid_client";

#[derive(Clone, Default)]
pub struct Plan(Arc<Inside>);

#[derive(Default)]
struct Inside {
    site: PlanSite,
    keeper: Option<Arc<dyn PassKeeper>>,
    account: Mutex<Account>,
    turn: Turn<()>,
}

impl Plan {
    pub fn new(site: PlanSite, keeper: Arc<dyn PassKeeper>) -> Self {
        let known = keeper.read(NAME);
        let account = known.and_then(|known| Account::read(&known));
        Self(Arc::new(Inside {
            site,
            account: Mutex::new(account.unwrap_or_default()),
            keeper: Some(keeper),
            turn: Turn::default(),
        }))
    }

    pub fn is_in(&self) -> bool {
        self.account().pass.is_some()
    }

    pub fn who(&self) -> Option<String> {
        let account = self.account();
        account.pass.as_ref()?;
        account.who.as_ref()?.email.clone()
    }

    fn account(&self) -> MutexGuard<'_, Account> {
        let account = self.0.account.lock();
        account.unwrap_or_else(PoisonError::into_inner)
    }

    fn change<T>(&self, change: impl FnOnce(&mut Account) -> T) -> T {
        let mut account = self.account();
        let done = change(&mut account);
        if let Some(keeper) = &self.0.keeper {
            keeper.keep(NAME, &account.written());
        }
        done
    }

    fn pass(&self) -> Result<Pass, Failure> {
        self.account().pass.clone().ok_or(Failure::SignInNeeded)
    }

    pub(super) async fn endpoint(
        &self,
        http: &Client,
        like: &Endpoint,
    ) -> Result<Endpoint, Failure> {
        Ok(Endpoint {
            api: like.api,
            base_url: self.0.site.models.clone(),
            key: Some(self.fresh_token(http).await?),
            own_network: false,
        })
    }

    pub(super) async fn renewed(
        &self,
        http: &Client,
        rejected: Endpoint,
    ) -> Result<Endpoint, Failure> {
        let old = rejected.key.as_ref().ok_or(Failure::SignInNeeded)?;
        Ok(Endpoint {
            key: Some(self.renew(http, old).await?),
            ..rejected
        })
    }

    pub(super) fn explained(&self, failure: Failure) -> Failure {
        match failure {
            Failure::KeyRejected | Failure::SignInNeeded => {
                self.change(|account| account.pass = None);
                Failure::SignInNeeded
            }
            failure => failure,
        }
    }

    async fn fresh_token(&self, http: &Client) -> Result<Key, Failure> {
        let pass = self.pass()?;
        if !pass.ends_soon() {
            return Ok(pass.token());
        }
        match self.renew(http, &pass.token()).await {
            Err(Failure::Unreachable) if !pass.is_over() => Ok(pass.token()),
            renewed => renewed,
        }
    }

    async fn renew(&self, http: &Client, rejected: &Key) -> Result<Key, Failure> {
        let (plan, http, rejected) = (self.clone(), http.clone(), rejected.clone());
        let renewal = tokio::spawn(async move { plan.renew_whole(&http, &rejected).await });
        renewal.await.unwrap_or(Err(Failure::Unreachable))
    }

    async fn renew_whole(&self, http: &Client, rejected: &Key) -> Result<Key, Failure> {
        let _turn = self.0.turn.lock().await;
        let pass = self.pass()?;
        if pass.token() != *rejected {
            return Ok(pass.token());
        }
        let client = self.account().client.clone().unwrap_or_default();
        let granted = self.0.site.renew(http, &client, &pass).await;
        let is_same = |account: &Account| account.pass.as_ref() == Some(&pass);
        match granted {
            Ok(granted) => self.change(|account| {
                if !is_same(account) {
                    return Err(Failure::SignInNeeded);
                }
                let fresh = Pass::new(granted, Some(&pass));
                let token = fresh.token();
                account.pass = Some(fresh);
                Ok(token)
            }),
            Err(Trouble::Unreachable) => Err(Failure::Unreachable),
            Err(Trouble::Refused { code, why }) => {
                let forgotten = code == NOT_KNOWN;
                if !forgotten && !ENDED.contains(&code.as_str()) {
                    return Err(Failure::Refused(why));
                }
                self.change(|account| {
                    if is_same(account) {
                        account.pass = None;
                        account.client.take_if(|_| forgotten);
                    }
                });
                Err(Failure::SignInNeeded)
            }
        }
    }

    pub fn sign_out(&self, http: &Client) -> impl Future<Output = ()> + Send + use<> {
        let (client, pass) = self.change(|account| {
            let old = std::mem::take(account);
            account.host = old.host;
            (old.client, old.pass)
        });
        let (site, http) = (self.0.site.clone(), http.clone());
        async move {
            if let (Some(client), Some(pass)) = (client, pass) {
                site.revoke(&http, &client, &pass).await;
            }
        }
    }
}
