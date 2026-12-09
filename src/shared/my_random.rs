use std::{fs::File, io::Read};

/// Gets a random rumber by reading 2 random bytes from </dev/urandom>
/// and then use the `u16::from_ne_bytes(bytes)` to sploonge them together like:
/// ```rust
/// assert_eq!(u16::from_ne_bytes([0b0101_0101u8, 0b0101_0101u8]), 0b0101_0101_0101_0101u16)
/// ```
/// This is slow though...
pub fn simple_random(max: u16) -> std::io::Result<u16> {
    let mut bytes = [0_u8; 2];
    File::open("/dev/urandom")?.read_exact(&mut bytes)?;
    let sum = u16::from_ne_bytes(bytes);
    Ok(sum % (max))
}

/// Produce number in range $ [0..1) $
/// ```rust
/// use edaa8x_labs::shared::my_random::random_float;
/// let rnd = random_float();
/// assert!(0.0 <= rnd && rnd < 1.0)
/// ```
pub fn random_float() -> f32 {
    f32::from(simple_random(u16::MAX).unwrap()) / f32::from(u16::MAX)
}
