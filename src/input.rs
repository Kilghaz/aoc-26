use std::fs;

pub fn input_path(day: u32) -> String {
    format!("inputs/input-{day}.txt")
}

pub fn test_input_path(day: u32) -> String {
    format!("inputs/input-{day}-test.txt")
}

fn read(path: &str) -> String {
    match fs::read_to_string(path) {
        Ok(content) => content.trim().to_string(),
        Err(err) => panic!("could not read {path}: {err}"),
    }
}

pub fn load_input(day: u32) -> String {
    read(&input_path(day))
}

pub fn load_test_input(day: u32) -> String {
    read(&test_input_path(day))
}
