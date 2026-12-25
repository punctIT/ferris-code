use std::collections::BTreeMap;
use std::net::TcpListener;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{SystemTime, UNIX_EPOCH};

use base64::Engine;
use base64::prelude::{BASE64_STANDARD, BASE64_URL_SAFE_NO_PAD};
use reqwest::Url;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use windows::Security::Cryptography::Core::{
    AsymmetricAlgorithmNames, AsymmetricKeyAlgorithmProvider, CryptographicEngine,
    CryptographicKey, CryptographicPublicKeyBlobType,
};
use windows::Security::Cryptography::CryptographicBuffer;
use windows::Storage::Streams::IBuffer;

use crate::fake::site::{go_back, json_reply, pairs};
use crate::fake::{Asked, FakeModel, Reply};
use crate::provider::PlanSite;

pub const EMAIL: &str = "ana@example.com";
const HEAD: usize = 24;
const EXPONENT: usize = 3;

#[derive(Clone)]
pub struct FakePlan {
    origin: String,
    inside: Arc<Mutex<Inside>>,
}

struct Inside {
    key: CryptographicKey,
    given: BTreeMap<String, String>,
    passes: usize,
    lasts: u64,
    scope: Option<String>,
    refusal: Option<String>,
    claims: Value,
    asked: Vec<Asked>,
}

fn bytes(buffer: &IBuffer) -> Vec<u8> {
    let written = CryptographicBuffer::EncodeToBase64String(buffer).expect("text");
    let written = BASE64_STANDARD.decode(written.to_string());
    written.expect("base 64")
}

fn new_key() -> CryptographicKey {
    let way = AsymmetricAlgorithmNames::RsaSignPkcs1Sha256().expect("a way to sign");
    let way = AsymmetricKeyAlgorithmProvider::OpenAlgorithm(&way).expect("a way to sign");
    way.CreateKeyPair(2048).expect("a key")
}

impl FakePlan {
    pub fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").expect("a free port");
        let port = listener.local_addr().expect("an address").port();
        let site = Self {
            origin: format!("http://127.0.0.1:{port}"),
            inside: Arc::new(Mutex::new(Inside {
                key: new_key(),
                given: BTreeMap::new(),
                passes: 0,
                lasts: 3600,
                scope: None,
                refusal: None,
                claims: json!({}),
                asked: Vec::new(),
            })),
        };
        let here = site.clone();
        thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                if let Ok(asked) = super::read(&stream) {
                    let _ = super::answer(&stream, &here.reply(asked));
                }
            }
        });
        site
    }

    fn inside(&self) -> MutexGuard<'_, Inside> {
        self.inside.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn with(&self, model: &FakeModel) -> PlanSite {
        PlanSite {
            accounts: self.origin.clone(),
            models: model.url(),
        }
    }

    pub fn asked(&self, path: &str) -> Vec<BTreeMap<String, String>> {
        let asked = self.inside().asked.clone();
        let asked = asked.into_iter().filter(|a| a.path == path);
        asked.map(|asked| pairs(&asked.body)).collect()
    }

    pub fn traded(&self) -> Vec<BTreeMap<String, String>> {
        self.asked("/api/accounts/oauth/token")
    }

    pub fn give_short_passes(&self) {
        self.inside().lasts = 1;
    }

    pub fn give_only(&self, scope: &str) {
        self.inside().scope = Some(scope.into());
    }

    pub fn refuse_with(&self, code: &str) {
        self.inside().refusal = Some(code.into());
    }

    pub fn claim(&self, claims: Value) {
        self.inside().claims = claims;
    }

    pub fn let_in(&self, page: &str) -> String {
        self.let_in_as(page, None)
    }

    pub fn let_in_as(&self, page: &str, client: Option<&str>) -> String {
        let page = Url::parse(page).expect("a page");
        let given = pairs(page.query().unwrap_or_default());
        self.inside().given.clone_from(&given);
        let answer = [
            ("code", "c0de"),
            ("state", &given["state"]),
            ("client_id", client.unwrap_or("oaiapp_1")),
        ];
        go_back(&given["redirect_uri"], &answer)
    }

    fn reply(&self, asked: Asked) -> Reply {
        let origin = &self.origin;
        let mut inside = self.inside();
        inside.asked.push(asked.clone());
        match asked.path.as_str() {
            "/api/accounts/oauth/token" => inside.trade(origin, &pairs(&asked.body)),
            "/.well-known/jwks.json" => json_reply(200, &inside.keys()),
            "/.well-known/openid-configuration" => json_reply(
                200,
                &json!({ "issuer": origin, "revocation_endpoint": format!("{origin}/revoke") }),
            ),
            "/revoke" => Reply::status(200, ""),
            _ => Reply::status(404, ""),
        }
    }
}

impl Inside {
    fn keys(&self) -> Value {
        let kind = CryptographicPublicKeyBlobType::BCryptPublicKey;
        let key = self.key.ExportPublicKeyWithBlobType(kind);
        let key = bytes(&key.expect("a public key"));
        let (exponent, modulus) = key[HEAD..].split_at(EXPONENT);
        let written = |part| BASE64_URL_SAFE_NO_PAD.encode(part);
        json!({ "keys": [
            { "kid": "old", "kty": "RSA", "n": "AQAB", "e": "AQAB" },
            { "kid": "k1", "kty": "RSA", "n": written(modulus), "e": written(exponent) },
        ] })
    }

    fn id_token(&self, origin: &str) -> String {
        let since = SystemTime::now().duration_since(UNIX_EPOCH);
        let mut claims = json!({
            "iss": origin,
            "aud": "oaiapp_1",
            "exp": since.expect("a clock").as_secs() + 600,
            "nonce": self.given.get("nonce"),
            "sub": "user-1",
            "email": EMAIL,
        });
        for (name, value) in self.claims.as_object().into_iter().flatten() {
            claims[name] = value.clone();
        }
        let head = json!({ "alg": "RS256", "kid": "k1" });
        let written = |part: &[u8]| BASE64_URL_SAFE_NO_PAD.encode(part);
        let [head, claims] = [head, claims].map(|part| written(part.to_string().as_bytes()));
        let signed = format!("{head}.{claims}");
        let buffer = CryptographicBuffer::CreateFromByteArray(signed.as_bytes());
        let signature = CryptographicEngine::Sign(&self.key, &buffer.expect("bytes"));
        format!("{signed}.{}", written(&bytes(&signature.expect("signed"))))
    }

    fn trade(&mut self, origin: &str, given: &BTreeMap<String, String>) -> Reply {
        if let Some(code) = &self.refusal {
            return json_reply(400, &json!({ "error": code }));
        }
        let has = |name: &str, value: &str| given.get(name).is_some_and(|known| known == value);
        let proof = given.get("code_verifier").map(Sha256::digest);
        let proof = proof.map(|proof| BASE64_URL_SAFE_NO_PAD.encode(proof));
        let known = match given.get("grant_type").map(String::as_str) {
            Some("authorization_code") => {
                let same = |name: &str| given.get(name) == self.given.get(name);
                has("code", "c0de")
                    && same("redirect_uri")
                    && same("resource")
                    && proof.as_ref() == self.given.get("code_challenge")
            }
            Some("refresh_token") => has("refresh_token", &format!("again-{}", self.passes)),
            _ => false,
        };
        if !known || !has("client_id", "oaiapp_1") {
            return json_reply(400, &json!({ "error": "invalid_grant" }));
        }
        self.passes += 1;
        let scope = self.scope.as_ref().or(self.given.get("scope"));
        json_reply(
            200,
            &json!({
                "access_token": format!("plan-{}", self.passes),
                "refresh_token": format!("again-{}", self.passes),
                "id_token": self.id_token(origin),
                "token_type": "Bearer",
                "expires_in": self.lasts,
                "scope": scope,
            }),
        )
    }
}
