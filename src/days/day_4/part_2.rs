use crate::days::day_4::barcode::find_pattern_length;

pub fn run(_input: &str) -> String {
    find_pattern_length(&_input.replace("\n", "")).to_string()
}
