use crate::days::day_2::robot::run_robot;

pub fn run(_input: &str) -> String {
    return run_robot(_input).to_string();
}

#[cfg(test)]
mod tests {
    use crate::days::day_2::robot::run_robot;

    #[test]
    fn example_obbvb() {
        assert_eq!(run_robot("obbvb"), 16);
    }

    #[test]
    fn example_roygbv() {
        assert_eq!(run_robot("roygbv"), 11);
    }

    #[test]
    fn example_vbgyor() {
        assert_eq!(run_robot("vbgyor"), 30);
    }

    #[test]
    fn example_vvvvvv() {
        assert_eq!(run_robot("vvvvvv"), 35);
    }
}
