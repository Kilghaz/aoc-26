use std::env;
use std::process;
use std::time::Instant;

use aoc26::days;
use aoc26::input::{load_input, load_test_input};

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 3 {
        eprintln!("usage: aoc <day> <part> [test]");
        process::exit(1);
    }

    let day: u32 = args[1].parse().expect("day must be a number");
    let part: usize = match args[2].parse() {
        Ok(part @ 1..=2) => part,
        _ => {
            eprintln!("part must be 1 or 2");
            process::exit(1);
        }
    };
    let Some(parts) = days::get(day) else {
        eprintln!("day {day} is not set up yet, run `cargo run --bin generate`");
        process::exit(1);
    };

    let input = if args.get(3).is_some_and(|arg| arg == "test") {
        load_test_input(day)
    } else {
        load_input(day)
    };
    let solve = parts[part - 1];

    let start = Instant::now();
    let answer = solve(&input);
    let elapsed = start.elapsed();

    println!("{answer}");
    println!(
        "\nRuntime:\n{}μs\n{:.3}ms",
        elapsed.as_micros(),
        elapsed.as_secs_f64() * 1_000.0
    );
}
