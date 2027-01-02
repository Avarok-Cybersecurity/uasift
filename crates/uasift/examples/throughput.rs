//! Parses every line of a file several times and prints the median time per line:
//! `cargo run --release --example throughput -- user-agents.txt`

use std::hint::black_box;
use std::time::Instant;

fn main() {
    let path = std::env::args()
        .nth(1)
        .expect("usage: throughput <file with one user agent per line>");
    let text = std::fs::read_to_string(&path).expect("the file is readable UTF-8");
    let lines: Vec<&str> = text.split('\n').collect();
    let mut passes: Vec<f64> = (0..11)
        .map(|_| {
            let start = Instant::now();
            for line in &lines {
                black_box(uasift::parse(black_box(line)));
            }
            start.elapsed().as_secs_f64() * 1e6 / lines.len() as f64
        })
        .collect();
    passes.sort_by(f64::total_cmp);
    println!(
        "{} lines, {:.3} us per line, median of {} passes",
        lines.len(),
        passes[passes.len() / 2],
        passes.len()
    );
}
