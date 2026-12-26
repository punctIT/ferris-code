const START: u128 = 0x6c62_272e_07bb_0142_62b8_2175_6295_c58d;
const STEP: u128 = 0x0000_0000_0100_0000_0000_0000_0000_013b;

pub fn fingerprint(text: &str) -> [u32; 4] {
    let bytes = "ferris-code\0".bytes().chain(text.bytes());
    let hash = bytes.fold(START, |hash, byte| {
        (hash ^ u128::from(byte)).wrapping_mul(STEP)
    });
    [96, 64, 32, 0].map(|shift| (hash >> shift) as u32)
}
