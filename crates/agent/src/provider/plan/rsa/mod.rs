#[cfg(target_os = "linux")]
mod linux;
#[cfg(not(any(target_os = "windows", target_os = "linux")))]
mod missing;
#[cfg(target_os = "windows")]
mod windows;

#[cfg(target_os = "linux")]
use linux::check;
#[cfg(not(any(target_os = "windows", target_os = "linux")))]
use missing::check;
#[cfg(target_os = "windows")]
use windows::check;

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
