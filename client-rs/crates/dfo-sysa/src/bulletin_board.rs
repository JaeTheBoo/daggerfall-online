//! `src/systems/bulletinBoard.js`: a town's bulletin board as text tokens (DaggerfallBulletinBoardWindow): the town's
//! name centred, then a blank line and the board's message.

use serde_json::{json, Value};

/// `src/formats/textRsc.js` TOKEN_TEXT, and the RSC codes the board uses.
pub const TOKEN_TEXT: i64 = -1;
pub const RSC_NEW_LINE: i64 = 0x00;
pub const RSC_JUSTIFY_CENTER: i64 = 0xfd;

fn token(formatting: i64, text: &str) -> Value {
    json!({ "formatting": formatting, "text": text, "x": 0, "y": 0 })
}

/// `bulletinBoardTokens(locationName, message)`.
pub fn bulletin_board_tokens(location_name: Option<&str>, message: Option<&[Value]>) -> Vec<Value> {
    let mut t = vec![
        token(RSC_JUSTIFY_CENTER, ""),
        token(TOKEN_TEXT, location_name.unwrap_or("")),
        token(RSC_JUSTIFY_CENTER, ""),
    ];
    if let Some(m) = message {
        t.extend([token(RSC_NEW_LINE, ""), token(TOKEN_TEXT, ""), token(RSC_NEW_LINE, "")]);
        t.extend(m.iter().cloned());
    }
    t
}

/// `bulletinBoardRows(locationName, message, rowsOf)`: the laid-out rows with a leading blank row dropped.
pub fn bulletin_board_rows(
    location_name: Option<&str>,
    message: Option<&[Value]>,
    rows_of: impl Fn(&[Value]) -> Vec<Value>,
) -> Vec<Value> {
    let mut rows = rows_of(&bulletin_board_tokens(location_name, message));
    if rows.first().is_some_and(|r| r.get("text").and_then(Value::as_str) == Some("")) {
        rows.remove(0);
    }
    rows
}
