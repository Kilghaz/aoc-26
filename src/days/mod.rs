// Days are registered by `cargo run --bin generate`; the markers below must stay in place.

// modules:start
pub mod day_1;
pub mod day_2;
// modules:end

pub type Part = fn(&str) -> String;

#[allow(clippy::match_single_binding)]
pub fn get(day: u32) -> Option<[Part; 2]> {
    match day {
        // days:start
        1 => Some([day_1::part_1::run, day_1::part_2::run]),
        2 => Some([day_2::part_1::run, day_2::part_2::run]),
        // days:end
        _ => None,
    }
}
