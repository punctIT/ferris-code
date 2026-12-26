use base64::Engine;
use base64::prelude::BASE64_URL_SAFE_NO_PAD;
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::provider::plan::account::Who;
use crate::provider::plan::rsa::{PublicKey, is_genuine};
use crate::sign_in::now;

const SIGNED_WITH: &str = "RS256";
const CLOCKS_DIFFER: u64 = 5;

pub struct Expected<'a> {
    pub issuer: &'a str,
    pub client: &'a str,
    pub nonce: &'a str,
}

#[derive(Deserialize)]
struct Head {
    alg: String,
    kid: String,
}

#[derive(Deserialize)]
struct Claims {
    iss: String,
    aud: Value,
    exp: u64,
    nonce: String,
    sub: String,
    email: Option<String>,
}

pub fn read(token: &str, keys: &Value, expected: &Expected<'_>) -> Option<Who> {
    let (signed, signature) = token.rsplit_once('.')?;
    let (head, claims) = signed.split_once('.')?;
    let head: Head = part(head)?;
    let key = keys["keys"].as_array()?.iter();
    let mut key = key.filter(|key| key["kid"] == head.kid.as_str() && key["kty"] == "RSA");
    let key = key.next()?;
    let key = PublicKey {
        modulus: bytes(key["n"].as_str()?)?,
        exponent: bytes(key["e"].as_str()?)?,
    };
    let genuine = is_genuine(signed.as_bytes(), &bytes(signature)?, &key);
    if head.alg != SIGNED_WITH || !genuine {
        return None;
    }
    let claims: Claims = part(claims)?;
    let for_us = match &claims.aud {
        Value::Array(all) => all.len() == 1 && all[0] == expected.client,
        one => one == expected.client,
    };
    let good = for_us
        && claims.iss == expected.issuer
        && claims.nonce == expected.nonce
        && claims.exp + CLOCKS_DIFFER > now()
        && !claims.sub.is_empty();
    good.then_some(Who {
        sub: claims.sub,
        email: claims.email.filter(|email| !email.is_empty()),
    })
}

fn bytes(written: &str) -> Option<Vec<u8>> {
    BASE64_URL_SAFE_NO_PAD.decode(written).ok()
}

fn part<T: DeserializeOwned>(written: &str) -> Option<T> {
    serde_json::from_slice(&bytes(written)?).ok()
}
