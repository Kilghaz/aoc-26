use num_traits::abs;
use crate::days::day_2::pattern::PATTERN;

pub fn run_robot(program: &str) -> i64 {
    let chars: Vec<char> = format!("r{program}").chars().collect();

    return chars.windows(2).map(|window| {
        return distance_between(window[0], window[1]);
    }).sum();
}

pub fn distance_between(a: char, b: char) -> i64 {
    let index_a = PATTERN.find(a).unwrap() as i64;
    let index_b = PATTERN.find(b).unwrap() as i64;

    let distance = index_b - index_a;

    if distance > 0 {
        return distance;
    };

    return (PATTERN.len() as i64) - abs(distance);
}

#[cfg(test)]
mod tests {
    use crate::days::day_2::robot::run_robot;

    #[test]
    fn run_obbvb() {
        assert_eq!(run_robot("obbvb"), 16);
    }

    #[test]
    fn run_roygbv() {
        assert_eq!(run_robot("roygbv"), 11);
    }

    #[test]
    fn run_vbgyor() {
        assert_eq!(run_robot("vbgyor"), 30);
    }

    #[test]
    fn run_vvvvvv() {
        assert_eq!(run_robot("vvvvvv"), 35);
    }
}
