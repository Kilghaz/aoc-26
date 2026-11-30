use std::env;
use std::fs;
use std::io::{self, Write};

const SESSION_STORAGE: &str = "session";
const BASE_URL: &str = "https://adventofcode.com";
const USER_AGENT: &str = "github.com/Kilghaz/aoc-26";

/// Reads the session cookie from the `session` file or `AOC_SESSION`, and asks for it otherwise.
fn acquire_session() -> String {
    if let Ok(session) = fs::read_to_string(SESSION_STORAGE) {
        return session.trim().to_string();
    }

    if let Ok(session) = env::var("AOC_SESSION") {
        return session.trim().to_string();
    }

    println!(
        "No session found. Log in at {BASE_URL}, open the dev tools and copy the value of the `session` cookie."
    );
    print!("session: ");
    io::stdout().flush().unwrap();
    let mut session = String::new();
    io::stdin().read_line(&mut session).unwrap();
    let session = session.trim().to_string();
    fs::write(SESSION_STORAGE, &session).unwrap();
    session
}

pub struct Client {
    session: String,
}

impl Client {
    pub fn new() -> Self {
        Self {
            session: acquire_session(),
        }
    }

    pub fn load_input(&self, year: i32, day: u32) -> Result<String, ureq::Error> {
        ureq::get(format!("{BASE_URL}/{year}/day/{day}/input"))
            .header("Cookie", format!("session={}", self.session))
            .header("User-Agent", USER_AGENT)
            .call()?
            .body_mut()
            .read_to_string()
    }
}

impl Default for Client {
    fn default() -> Self {
        Self::new()
    }
}
