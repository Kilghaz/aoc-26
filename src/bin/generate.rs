//! Sets up the scaffolding for every day that has unlocked so far (or the days given as arguments):
//! creates `src/days/day_N`, registers it in `src/days/mod.rs`, downloads the input and
//! adds RustRover/CLion run configurations to `.run/`.

use std::env;
use std::fs;
use std::path::Path;

use aoc26::aoc::Client;
use aoc26::input::{input_path, test_input_path};
use chrono::{Datelike, Duration, Utc};

/// Advent of Code has 12 puzzles since 2025.
const LAST_DAY: u32 = 12;
const DAYS_MOD: &str = "src/days/mod.rs";
const RUN_CONFIG_DIR: &str = ".run";

const PART_TEMPLATE: &str = "pub fn run(_input: &str) -> String {\n    todo!()\n}\n";
const DAY_TEMPLATE: &str = "pub mod part_1;\npub mod part_2;\n";

/// Puzzles unlock at midnight EST (UTC-5).
fn unlocked_days() -> (i32, Vec<u32>) {
    let now = Utc::now() - Duration::hours(5);
    let last = if now.month() == 12 {
        now.day().min(LAST_DAY)
    } else {
        0
    };
    (now.year(), (1..=last).collect())
}

fn create_day_module(day: u32) {
    let dir = format!("src/days/day_{day}");
    if Path::new(&dir).exists() {
        return;
    }
    fs::create_dir_all(&dir).unwrap();
    fs::write(format!("{dir}/mod.rs"), DAY_TEMPLATE).unwrap();
    fs::write(format!("{dir}/part_1.rs"), PART_TEMPLATE).unwrap();
    fs::write(format!("{dir}/part_2.rs"), PART_TEMPLATE).unwrap();
    println!("created {dir}");
}

/// Replaces the lines between `// <name>:start` and `// <name>:end` with the given lines.
fn replace_section(src: &str, name: &str, lines: &[String]) -> String {
    let start_marker = format!("// {name}:start");
    let end_marker = format!("// {name}:end");
    let start = src.find(&start_marker).expect("missing start marker") + start_marker.len();
    let end = src.find(&end_marker).expect("missing end marker");
    let indent = src[..end].rsplit('\n').next().unwrap();
    let body: String = lines
        .iter()
        .map(|line| format!("\n{indent}{line}"))
        .collect();
    format!("{}{body}\n{indent}{}", &src[..start], &src[end..])
}

/// Registers all existing `src/days/day_N` modules in `src/days/mod.rs`.
fn register_days() {
    let mut days: Vec<u32> = fs::read_dir("src/days")
        .unwrap()
        .filter_map(|entry| {
            entry
                .ok()?
                .file_name()
                .to_str()?
                .strip_prefix("day_")?
                .parse()
                .ok()
        })
        .collect();
    days.sort();

    let modules: Vec<String> = days
        .iter()
        .map(|day| format!("pub mod day_{day};"))
        .collect();
    let arms: Vec<String> = days
        .iter()
        .map(|day| format!("{day} => Some([day_{day}::part_1::run, day_{day}::part_2::run]),"))
        .collect();

    let src = fs::read_to_string(DAYS_MOD).unwrap();
    let updated = replace_section(&replace_section(&src, "modules", &modules), "days", &arms);
    if updated != src {
        fs::write(DAYS_MOD, updated).unwrap();
        println!("registered days {days:?} in {DAYS_MOD}");
    }
}

fn download_input(client: &mut Option<Client>, year: i32, day: u32) {
    let path = input_path(day);
    if !Path::new(&path).exists() {
        let client = client.get_or_insert_with(Client::new);
        match client.load_input(year, day) {
            Ok(input) => {
                fs::write(&path, input).unwrap();
                println!("downloaded {path}");
            }
            Err(err) => eprintln!("could not download input for day {day}: {err}"),
        }
    }

    let test_path = test_input_path(day);
    if !Path::new(&test_path).exists() {
        fs::write(&test_path, "").unwrap();
        println!("created {test_path} (paste the example from the puzzle here)");
    }
}

fn run_configuration(day: u32, part: u32, test: bool) -> (String, String) {
    let suffix = if test { " (test)" } else { "" };
    let name = format!("Day {day}, part {part}{suffix}");
    let args = if test {
        format!("{day} {part} test")
    } else {
        format!("{day} {part}")
    };
    let xml = format!(
        r#"<component name="ProjectRunConfigurationManager">
  <configuration default="false" name="{name}" type="CargoCommandRunConfiguration" factoryName="Cargo Command" folderName="Day {day}">
    <option name="command" value="run --bin aoc -- {args}" />
    <option name="workingDirectory" value="file://$PROJECT_DIR$" />
    <envs />
    <option name="emulateTerminal" value="true" />
    <option name="backtrace" value="SHORT" />
    <method v="2">
      <option name="CARGO.BUILD_TASK_PROVIDER" enabled="true" />
    </method>
  </configuration>
</component>
"#
    );
    (name, xml)
}

fn create_run_configurations(day: u32) {
    fs::create_dir_all(RUN_CONFIG_DIR).unwrap();
    for part in 1..=2 {
        for test in [false, true] {
            let (name, xml) = run_configuration(day, part, test);
            let path = format!("{RUN_CONFIG_DIR}/{name}.run.xml");
            if !Path::new(&path).exists() {
                fs::write(&path, xml).unwrap();
            }
        }
    }
}

fn main() {
    let (year, unlocked) = unlocked_days();
    let requested: Vec<u32> = env::args()
        .skip(1)
        .map(|arg| arg.parse().expect("day must be a number"))
        .collect();
    let days = if requested.is_empty() {
        unlocked
    } else {
        requested
    };

    if days.is_empty() {
        println!(
            "no puzzle has unlocked yet, pass a day to set it up anyway: cargo run --bin generate -- 1"
        );
        return;
    }

    fs::create_dir_all("inputs").unwrap();
    let mut client = None;
    for &day in &days {
        create_day_module(day);
        download_input(&mut client, year, day);
        create_run_configurations(day);
    }
    register_days();
}
