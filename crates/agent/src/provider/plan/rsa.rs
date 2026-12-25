const LEAST_BYTES: usize = 2048 / 8;

pub struct PublicKey {
    pub modulus: Vec<u8>,
    pub exponent: Vec<u8>,
}

pub fn is_genuine(signed: &[u8], signature: &[u8], key: &PublicKey) -> bool {
    let zeros = key.modulus.iter().take_while(|byte| **byte == 0).count();
    let modulus = &key.modulus[zeros..];
    let sound = modulus.len() >= LEAST_BYTES && !key.exponent.is_empty();
    sound && check(signed, signature, modulus, &key.exponent).unwrap_or(false)
}

#[cfg(windows)]
fn check(
    signed: &[u8],
    signature: &[u8],
    modulus: &[u8],
    exponent: &[u8],
) -> windows::core::Result<bool> {
    use windows::Security::Cryptography::Core::{
        AsymmetricAlgorithmNames, AsymmetricKeyAlgorithmProvider, CryptographicEngine,
        CryptographicPublicKeyBlobType,
    };
    use windows::Security::Cryptography::CryptographicBuffer;

    let way = AsymmetricAlgorithmNames::RsaSignPkcs1Sha256()?;
    let way = AsymmetricKeyAlgorithmProvider::OpenAlgorithm(&way)?;
    let key = CryptographicBuffer::CreateFromByteArray(&packed(modulus, exponent))?;
    let kind = CryptographicPublicKeyBlobType::BCryptPublicKey;
    let key = way.ImportPublicKeyWithBlobType(&key, kind)?;
    let signed = CryptographicBuffer::CreateFromByteArray(signed)?;
    let signature = CryptographicBuffer::CreateFromByteArray(signature)?;
    CryptographicEngine::VerifySignature(&key, &signed, &signature)
}

#[cfg(windows)]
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

#[cfg(not(windows))]
fn check(_: &[u8], _: &[u8], _: &[u8], _: &[u8]) -> Option<bool> {
    None
}
