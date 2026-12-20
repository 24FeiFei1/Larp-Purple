//! Isolate the ownership transfer used by Cache → PackfileStore::put.
//! rustc -O tools/pack-copy.rs -o target/pack-copy.exe
use std::hint::black_box;
use std::sync::Arc;
use std::time::Instant;

fn measure(payload: &[u8], clone_vec: bool, repetitions: usize) -> u128 {
    let start = Instant::now();
    for _ in 0..repetitions {
        let data: Arc<[u8]> = if clone_vec {
            black_box(payload.to_vec()).into()
        } else {
            black_box(payload).into()
        };
        assert_eq!(data.len(), payload.len());
        black_box(data);
    }
    start.elapsed().as_micros()
}

fn main() {
    for size in [4096, 65536, 1048576] {
        let payload = vec![0x35u8; size];
        let n = (128 << 20) / size;
        let mut samples = [[0; 7]; 2];
        for round in 0..8 {
            for i in [round % 2, 1 - round % 2] {
                let time = measure(&payload, i == 0, n);
                if round > 0 {
                    samples[i][round - 1] = time;
                }
            }
        }
        for s in &mut samples {
            s.sort_unstable();
        }
        println!(
            "{size} bytes x {n}, median us: Vec clone {} slice {}",
            samples[0][3], samples[1][3]
        );
    }
}
