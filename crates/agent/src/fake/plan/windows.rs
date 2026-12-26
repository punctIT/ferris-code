use base64::Engine;
use base64::prelude::BASE64_STANDARD;
use windows::Security::Cryptography::Core::{
    AsymmetricAlgorithmNames, AsymmetricKeyAlgorithmProvider, CryptographicEngine,
    CryptographicKey, CryptographicPublicKeyBlobType,
};
use windows::Security::Cryptography::CryptographicBuffer;
use windows::Storage::Streams::IBuffer;

const HEAD: usize = 24;
const EXPONENT: usize = 3;
const BITS: u32 = 2048;

pub struct Signer(CryptographicKey);

fn bytes(buffer: &IBuffer) -> Vec<u8> {
    let written = CryptographicBuffer::EncodeToBase64String(buffer).expect("text");
    let written = BASE64_STANDARD.decode(written.to_string());
    written.expect("base 64")
}

impl Signer {
    pub fn new() -> Self {
        let way = AsymmetricAlgorithmNames::RsaSignPkcs1Sha256().expect("a way to sign");
        let way = AsymmetricKeyAlgorithmProvider::OpenAlgorithm(&way).expect("a way to sign");
        Self(way.CreateKeyPair(BITS).expect("a key"))
    }

    pub fn public_key(&self) -> (Vec<u8>, Vec<u8>) {
        let kind = CryptographicPublicKeyBlobType::BCryptPublicKey;
        let key = self.0.ExportPublicKeyWithBlobType(kind);
        let key = bytes(&key.expect("a public key"));
        let (exponent, modulus) = key[HEAD..].split_at(EXPONENT);
        (modulus.to_vec(), exponent.to_vec())
    }

    pub fn sign(&self, text: &[u8]) -> Vec<u8> {
        let text = CryptographicBuffer::CreateFromByteArray(text);
        let signature = CryptographicEngine::Sign(&self.0, &text.expect("bytes"));
        bytes(&signature.expect("signed"))
    }
}
