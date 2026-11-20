//! The shared helpers every window family reads a press's arguments with. A press's arguments are its request's
//! fields as the window crate prints them (`dfo-app` `panels::req`): a tuple field as its value, a named field as
//! `name=value`, strings unquoted, an `Option` as `Some(x)` or `None`, a nested enum as its Debug text.

use serde_json::Value;

/// One press's arguments.
#[derive(Clone, Copy, Debug)]
pub struct Args<'a> {
    all: &'a [String],
}

impl<'a> Args<'a> {
    pub fn new(all: &'a [String]) -> Self {
        Self { all }
    }

    pub fn len(&self) -> usize {
        self.all.len()
    }

    pub fn is_empty(&self) -> bool {
        self.all.is_empty()
    }

    /// The `i`th tuple field.
    pub fn at(&self, i: usize) -> Option<&'a str> {
        self.all.get(i).map(String::as_str)
    }

    /// The named field `name` (`name=value`).
    pub fn named(&self, name: &str) -> Option<&'a str> {
        self.all.iter().find_map(|a| a.strip_prefix(name).and_then(|r| r.strip_prefix('=')))
    }

    /// The named field, else the `i`th tuple field.
    pub fn field(&self, name: &str, i: usize) -> Option<&'a str> {
        self.named(name).or_else(|| self.at(i))
    }

    pub fn usize(&self, name: &str, i: usize) -> Option<usize> {
        self.field(name, i).and_then(|s| s.parse().ok())
    }

    pub fn u32(&self, name: &str, i: usize) -> Option<u32> {
        self.field(name, i).and_then(|s| s.parse().ok())
    }

    pub fn i64(&self, name: &str, i: usize) -> Option<i64> {
        self.field(name, i).and_then(|s| s.parse().ok())
    }

    /// A finite number (a Debug-printed f64 or an integer).
    pub fn f64(&self, name: &str, i: usize) -> Option<f64> {
        self.field(name, i).and_then(|s| s.parse::<f64>().ok()).filter(|v| v.is_finite())
    }

    pub fn bool(&self, name: &str, i: usize) -> Option<bool> {
        self.field(name, i).and_then(|s| s.parse().ok())
    }

    /// A field printed as an `Option`: `Some(x)` is `Some("x")` (a string's quotes taken off), `None` is `None`.
    pub fn opt(&self, name: &str, i: usize) -> Option<Option<&'a str>> {
        let s = self.field(name, i)?;
        if s == "None" {
            return Some(None);
        }
        let inner = s.strip_prefix("Some(")?.strip_suffix(')')?;
        Some(Some(inner.strip_prefix('"').and_then(|v| v.strip_suffix('"')).unwrap_or(inner)))
    }
}

/// A nested request printed as one argument (`Post(Claim("p-1"))`'s `Claim("p-1")`): its verb and its own fields, read
/// as `panels::req` reads the outer one (named fields as `name=value`, strings unquoted).
pub fn nested(arg: &str) -> (&str, Vec<String>) {
    let (verb, rest) = arg.split_at(arg.find([' ', '(', '{']).unwrap_or(arg.len()));
    let rest = rest.trim();
    let inner = rest
        .strip_prefix('(')
        .and_then(|r| r.strip_suffix(')'))
        .or_else(|| rest.strip_prefix('{').and_then(|r| r.strip_suffix('}')))
        .unwrap_or(rest)
        .trim();
    let (mut out, mut cur, mut depth, mut quoted, mut esc) = (Vec::new(), String::new(), 0i32, false, false);
    for c in inner.chars() {
        match c {
            _ if esc => esc = false,
            '\\' if quoted => esc = true,
            '"' => quoted = !quoted,
            '(' | '[' | '{' if !quoted => depth += 1,
            ')' | ']' | '}' if !quoted => depth -= 1,
            ',' if !quoted && depth == 0 => {
                out.push(std::mem::take(&mut cur).trim().to_string());
                continue;
            }
            _ => {}
        }
        cur.push(c);
    }
    if !cur.trim().is_empty() {
        out.push(cur.trim().to_string());
    }
    let unquote = |a: &str| {
        let (name, v) = match a.split_once(": ") {
            Some((n, v)) if n.chars().all(|c| c.is_alphanumeric() || c == '_') => (Some(n), v),
            _ => (None, a),
        };
        let v =
            v.strip_prefix('"').and_then(|v| v.strip_suffix('"')).map_or(v.to_string(), |v| v.replace("\\\"", "\""));
        name.map_or(v.clone(), |n| format!("{n}={v}"))
    };
    (verb, out.iter().map(|a| unquote(a)).collect())
}

/// A JSON string.
pub fn s(v: &str) -> Value {
    Value::String(v.to_string())
}

/// A JSON number from an integer the press chose (a row, a count).
pub fn n(v: impl Into<f64>) -> Value {
    serde_json::Number::from_f64(v.into()).map_or(Value::Null, Value::Number)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fields_read_as_the_window_printed_them() {
        let raw: Vec<String> = ["w-1", "Some(3)", "row=2", "units=5", "name=Some(\"Ada\")", "None"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let a = Args::new(&raw);
        assert_eq!(a.at(0), Some("w-1"));
        assert_eq!(a.opt("", 1), Some(Some("3")));
        assert_eq!(a.usize("row", 9), Some(2));
        assert_eq!(a.u32("units", 9), Some(5));
        assert_eq!(a.opt("name", 9), Some(Some("Ada")));
        assert_eq!(a.opt("", 5), Some(None));
        assert_eq!(a.u32("missing", 9), None);
        assert_eq!(a.f64("", 0), None, "a word is no number");
    }

    #[test]
    fn a_nested_request_reads_as_its_own_press() {
        assert_eq!(nested("Claim(\"p-1, \\\"x\\\"\")"), ("Claim", vec!["p-1, \"x\"".to_string()]));
        assert_eq!(nested("SignOut { everywhere: true }"), ("SignOut", vec!["everywhere=true".to_string()]));
        assert_eq!(nested("ClaimAll"), ("ClaimAll", vec![]));
    }
}
