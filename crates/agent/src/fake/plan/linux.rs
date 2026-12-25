use openssl::hash::MessageDigest;
use openssl::pkey::{PKey, Private};
use openssl::rsa::Rsa;
use openssl::sign;

const BITS: u32 = 2048;

pub struct Signer(PKey<Private>);

impl Signer {
    pub fn new() -> Self {
        let key = Rsa::generate(BITS).expect("a key");
        Self(PKey::from_rsa(key).expect("a key"))
    }

    pub fn public_key(&self) -> (Vec<u8>, Vec<u8>) {
        let key = self.0.rsa().expect("an RSA key");
        (key.n().to_vec(), key.e().to_vec())
    }

    pub fn sign(&self, text: &[u8]) -> Vec<u8> {
        let signer = sign::Signer::new(MessageDigest::sha256(), &self.0);
        let mut signer = signer.expect("a way to sign");
        signer.sign_oneshot_to_vec(text).expect("signed")
    }
}
