// Days are registered by `cargo run --bin generate`; the markers below must stay in place.

// modules:start
// modules:end

pub type Part = fn(&str) -> String;

#[allow(clippy::match_single_binding)]
pub fn get(day: u32) -> Option<[Part; 2]> {
    match day {
        // days:start
        // days:end
        _ => None,
    }
}
