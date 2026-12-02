use num_traits::abs;

const PATTERN: &str = "roygbv";

pub fn run_robot(program: &str) -> i64 {
    let chars: Vec<char> = format!("r{program}").chars().collect();

    return chars.windows(2).map(|window| {
        return distance_between(window[0], window[1]);
    }).sum();
}

fn distance_between(a: char, b: char) -> i64 {
    let index_a = PATTERN.find(a).unwrap() as i64;
    let index_b = PATTERN.find(b).unwrap() as i64;

    let distance = index_b - index_a;

    if distance > 0 {
        return distance;
    };

    return (PATTERN.len() as i64) - abs(distance);
}
