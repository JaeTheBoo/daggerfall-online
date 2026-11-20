//! A player-facing line as the JS's `t(key, en, args)` makes it: its text key, its English, and its `{name}` values.
//! The game's text layer looks the key up; `english()` is the line where no translation stands.

use super::js::num_str;

/// One line to say: `t(key, en, vars)` (src/systems/textManager.js `t`).
#[derive(Debug, Clone, PartialEq)]
pub struct Text {
    /// The text table's key.
    pub key: &'static str,
    /// The English pattern, `{name}` where a value goes.
    pub en: &'static str,
    /// The values, by name, already as strings (`String(value)`).
    pub vars: Vec<(&'static str, String)>,
}

impl Text {
    /// A line with no values.
    pub fn new(key: &'static str, en: &'static str) -> Self {
        Text { key, en, vars: Vec::new() }
    }

    /// A line with one number (`String(n)`).
    pub fn num(key: &'static str, en: &'static str, name: &'static str, n: f64) -> Self {
        Text { key, en, vars: vec![(name, num_str(n))] }
    }

    /// The value `name` added.
    pub fn with(mut self, name: &'static str, value: impl Into<String>) -> Self {
        self.vars.push((name, value.into()));
        self
    }

    /// The English line: each `{name}` its value, a name with none left as written (src/systems/textManager.js formatMessage).
    pub fn english(&self) -> String {
        let mut out = String::new();
        let mut rest = self.en;
        while let Some(open) = rest.find('{') {
            out.push_str(&rest[..open]);
            let after = &rest[open + 1..];
            match after.find('}') {
                Some(close) => {
                    let name = &after[..close];
                    match self.vars.iter().find(|(k, _)| *k == name) {
                        Some((_, v)) => out.push_str(v),
                        None => {
                            out.push('{');
                            out.push_str(name);
                            out.push('}');
                        }
                    }
                    rest = &after[close + 1..];
                }
                None => {
                    out.push_str(&rest[open..]);
                    rest = "";
                }
            }
        }
        out.push_str(rest);
        out
    }
}
