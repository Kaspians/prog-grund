/// Pro tip - run cargo like: `cargo run --release` (almost 10x speed-up)
pub fn run() {
    let mut n = 0;
    let loops = 1_000_000;
    for _k in 0..loops {
        let x: f32 = rand::random();
        let y: f32 = rand::random();
        let z = x.powi(2) + y.powi(2);
        if z < 1.0 {
            n += 1;
        }
    }
    let ratio = n as f32 / loops as f32;
    println!("ratio={}", ratio * 4.0);
}
