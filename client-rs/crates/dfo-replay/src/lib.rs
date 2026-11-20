//! dfo-replay: test-only helpers for the recorded game traffic.
//!
//! `conformance/replay.fixture.mjs` stands this repo's own servers up locally (the account service's Worker over
//! SQLite, the relay's Room, the game server on 127.0.0.1) and drives the real JS client against them: sign-in, the
//! relay's welcome, the game server's seat, a short walk, chat both ways, a pickup and a shop look. Every frame both
//! ways lands in `conformance/fixtures/replay/session.jsonl`, one record a line, in the order it happened.
//! `tests/replay.rs` feeds the same steps to dfo-net and holds every frame, state and checkpoint to the JS's.

#![forbid(unsafe_code)]

use serde_json::{json, Value};
use std::path::{Path, PathBuf};

/// The recordings' folder: `conformance/fixtures/replay`.
pub fn fixtures_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/replay")
}

/// Why a recording could not be read.
#[derive(Debug)]
pub enum LoadError {
    /// The file could not be read.
    Io(PathBuf, std::io::Error),
    /// Line `1`-based is not JSON.
    Json(PathBuf, usize, serde_json::Error),
}

impl std::fmt::Display for LoadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LoadError::Io(p, e) => write!(f, "{}: {e} (run node conformance/run-all.mjs replay)", p.display()),
            LoadError::Json(p, n, e) => write!(f, "{} line {n}: {e}", p.display()),
        }
    }
}

impl std::error::Error for LoadError {}

/// A JSON-lines recording, one record a line; blank lines are skipped.
pub fn load(path: &Path) -> Result<Vec<Value>, LoadError> {
    let text = std::fs::read_to_string(path).map_err(|e| LoadError::Io(path.to_path_buf(), e))?;
    text.lines()
        .enumerate()
        .filter(|(_, l)| !l.trim().is_empty())
        .map(|(i, l)| serde_json::from_str(l).map_err(|e| LoadError::Json(path.to_path_buf(), i + 1, e)))
        .collect()
}

/// JSON numbers compared by value, as the JS has one number type: `1` and `1.0` are one number.
pub fn num(v: &Value) -> Value {
    match v {
        Value::Number(n) => json!(n.as_f64()),
        Value::Array(a) => Value::Array(a.iter().map(num).collect()),
        Value::Object(m) => Value::Object(m.iter().map(|(k, x)| (k.clone(), num(x))).collect()),
        x => x.clone(),
    }
}

/// A string field, or "".
pub fn str_of<'a>(v: &'a Value, k: &str) -> &'a str {
    v[k].as_str().unwrap_or_default()
}

/// The secret a request's `authorization: Bearer <secret>` header carries.
pub fn bearer_of(headers: &Value) -> Option<String> {
    headers.as_array()?.iter().find_map(|h| {
        let (k, v) = (h[0].as_str()?, h[1].as_str()?);
        (k.eq_ignore_ascii_case("authorization")).then(|| v.strip_prefix("Bearer ").map(str::to_string))?
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_compare_by_value_and_bearers_are_read() {
        assert_eq!(num(&json!({"a": [1, 2.5]})), num(&json!({"a": [1.0, 2.5]})));
        assert_eq!(bearer_of(&json!([["accept", "x"], ["authorization", "Bearer s-1"]])), Some("s-1".into()));
        assert_eq!(bearer_of(&json!([["accept", "x"]])), None);
        assert_eq!(bearer_of(&json!("junk")), None);
    }

    #[test]
    fn a_line_that_is_not_json_is_named() {
        let p = std::env::temp_dir().join(format!("dfo-replay-{}.jsonl", std::process::id()));
        std::fs::write(&p, "{\"a\":1}\n\n{nope\n").unwrap();
        match load(&p) {
            Err(LoadError::Json(_, 3, _)) => {}
            r => panic!("line 3 is named: {r:?}"),
        }
        let _ = std::fs::remove_file(&p);
        assert!(matches!(load(&p), Err(LoadError::Io(..))));
    }
}
