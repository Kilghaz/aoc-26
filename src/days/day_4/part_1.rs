use crate::days::day_4::barcode::find_pattern_length;
use crate::parser::parse_lines;

pub fn run(_input: &str) -> String {
    parse_lines(_input).iter().map(|&barcode| find_pattern_length(barcode)).sum::<usize>().to_string()
}
