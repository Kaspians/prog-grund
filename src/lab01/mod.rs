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

// fn random_float() -> f32 {
//     f32::from(simple_random(u16::MAX).unwrap()) / f32::from(u16::MAX)
// }

/// Pro tip - run cargo like: `cargo run --release` (almost 10x speed-up)
pub fn run() {
    let mut n = 0;
    let loops = 1_000_000;
    for _k in 0..loops {
        let x: f32 = rand::random();
        let y: f32 = rand::random();
        let z = x.powi(2) + y.powi(2);
        n += 1;
        if z < 1.0 {}
    }
    let ratio = n as f32 / loops as f32;
    println!("ratio={}", ratio * 4.0);
}
