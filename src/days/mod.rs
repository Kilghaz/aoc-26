// Days are registered by `cargo run --bin generate`; the markers below must stay in place.

// modules:start
pub mod day_1;
pub mod day_2;
pub mod day_3;
pub mod day_4;
pub mod day_5;
pub mod day_6;
pub mod day_7;
pub mod day_8;
// modules:end

pub type Part = fn(&str) -> String;

#[allow(clippy::match_single_binding)]
pub fn get(day: u32) -> Option<[Part; 2]> {
    match day {
        // days:start
        1 => Some([day_1::part_1::run, day_1::part_2::run]),
        2 => Some([day_2::part_1::run, day_2::part_2::run]),
        3 => Some([day_3::part_1::run, day_3::part_2::run]),
        4 => Some([day_4::part_1::run, day_4::part_2::run]),
        5 => Some([day_5::part_1::run, day_5::part_2::run]),
        6 => Some([day_6::part_1::run, day_6::part_2::run]),
        7 => Some([day_7::part_1::run, day_7::part_2::run]),
        8 => Some([day_8::part_1::run, day_8::part_2::run]),
        // days:end
        _ => None,
    }
}
