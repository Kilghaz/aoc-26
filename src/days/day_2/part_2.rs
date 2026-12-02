use crate::days::day_2::rearrange::rearrange_program;
use crate::days::day_2::robot::run_robot;

pub fn run(_input: &str) -> String {
    run_robot(rearrange_program(_input).as_str()).to_string()
}
