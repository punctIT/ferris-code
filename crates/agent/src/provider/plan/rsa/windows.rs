use windows::Security::Cryptography::Core::{
    AsymmetricAlgorithmNames, AsymmetricKeyAlgorithmProvider, CryptographicEngine,
    CryptographicPublicKeyBlobType,
};
use windows::Security::Cryptography::CryptographicBuffer;
use windows::core::Result;

pub fn check(signed: &[u8], signature: &[u8], modulus: &[u8], exponent: &[u8]) -> Result<bool> {
    let way = AsymmetricAlgorithmNames::RsaSignPkcs1Sha256()?;
    let way = AsymmetricKeyAlgorithmProvider::OpenAlgorithm(&way)?;
    let key = CryptographicBuffer::CreateFromByteArray(&packed(modulus, exponent))?;
    let kind = CryptographicPublicKeyBlobType::BCryptPublicKey;
    let key = way.ImportPublicKeyWithBlobType(&key, kind)?;
    let signed = CryptographicBuffer::CreateFromByteArray(signed)?;
    let signature = CryptographicBuffer::CreateFromByteArray(signature)?;
    CryptographicEngine::VerifySignature(&key, &signed, &signature)
}

fn packed(modulus: &[u8], exponent: &[u8]) -> Vec<u8> {
    const NO_PRIMES: usize = 0;
    let sizes = [
        modulus.len() * 8,
        exponent.len(),
        modulus.len(),
        NO_PRIMES,
        NO_PRIMES,
    ];
    let mut key = b"RSA1".to_vec();
    for size in sizes {
        key.extend((size as u32).to_le_bytes());
    }
    key.extend(exponent);
    key.extend(modulus);
    key
}
