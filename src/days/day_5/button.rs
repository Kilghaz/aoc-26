pub trait Button {
    fn press(&self, display: u64) -> u64;
}

struct MulButton {
    value: u64,
}

impl MulButton {
    pub fn new(value: u64) -> Self {
        Self { value }
    }
}

impl Button for MulButton {
    fn press(&self, display: u64) -> u64 {
        display * self.value
    }
}

struct AppendButton {
    value: u64,
}

impl AppendButton {
    pub fn new(value: u64) -> Self {
        Self { value }
    }
}

impl Button for AppendButton {
    fn press(&self, display: u64) -> u64 {
        if display == 0 {
            return self.value;
        }
        format!("{}{}", display, self.value).parse().unwrap()
    }
}

struct DivideButton {
    value: u64,
}

impl DivideButton {
    pub fn new(value: u64) -> Self {
        Self { value }
    }
}

impl Button for DivideButton {
    fn press(&self, display: u64) -> u64 {
        display / self.value
    }
}

struct ReplaceButton {
    value: u64,
    replace: u64,
}

impl ReplaceButton {
    pub fn new(value: u64, replace: u64) -> Self {
        Self { value, replace }
    }
}

impl Button for ReplaceButton {
    fn press(&self, display: u64) -> u64 {
        display
            .to_string()
            .replace(&self.value.to_string(), &self.replace.to_string())
            .parse()
            .unwrap()
    }
}

struct OctButton {}

impl OctButton {
    pub fn new() -> Self {
        Self {}
    }
}

impl Button for OctButton {
    fn press(&self, display: u64) -> u64 {
        format!("{:o}", display).parse().unwrap()
    }
}

struct BackspaceButton {}

impl BackspaceButton {
    pub fn new() -> Self {
        Self {}
    }
}

impl Button for BackspaceButton {
    fn press(&self, display: u64) -> u64 {
        if display < 10 { return 0; }
        let mut display: String = format!("{}", display);
        display.pop();
        display.parse().unwrap()
    }
}

pub fn parse_button(button: &str) -> Box<dyn Button> {
    let inner = button.trim_start_matches('[').trim_end_matches(']');

    match inner {
        "oct" => Box::new(OctButton::new()),
        "bksp" => Box::new(BackspaceButton::new()),
        _ if let Some(n) = inner.strip_prefix('*') => Box::new(MulButton::new(n.parse().unwrap())),
        _ if let Some(n) = inner.strip_prefix('/') => Box::new(DivideButton::new(n.parse().unwrap())),
        _ if let Some((a, b)) = inner.split_once("->") => {
            Box::new(ReplaceButton::new(a.parse().unwrap(), b.parse().unwrap()))
        }
        _ => Box::new(AppendButton::new(inner.parse().unwrap())),
    }
}
