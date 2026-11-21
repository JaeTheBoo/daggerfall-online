//! The game's own little books' pages as reader tokens (`src/ui/chapterRoll.js` `chapterRollTokens`) and a cutscene
//! text's tokens back to lines (`src/ui/daedraSummonedWindow.js` `tokensToLines`). A token is the JS's
//! `{ formatting, text?, x? }`: `formatting` the RSC code (src/formats/textRsc.js), TOKEN_TEXT for a reader's text and "text" for a cutscene's.

use serde_json::{json, Value};

/// `RSC.NewLine`, `RSC.FontPrefix`, `RSC.JustifyLeft`, `RSC.JustifyCenter` (src/formats/textRsc.js).
pub const RSC_NEW_LINE: u8 = 0x00;
pub const RSC_FONT_PREFIX: u8 = 0xf9;
pub const RSC_JUSTIFY_LEFT: u8 = 0xfc;
pub const RSC_JUSTIFY_CENTER: u8 = 0xfd;
const TITLE_FONT: u8 = 5;

/// The chapter clerk's byline (`CHAPTER_ROLL_AUTHOR`).
pub const CHAPTER_ROLL_AUTHOR: &str = "the chapter's clerk";

/// `TOKEN_TEXT` (src/formats/textRsc.js): a reader token's text formatting.
pub const TOKEN_TEXT: i32 = -1;

fn text(s: &str) -> Value {
    json!({ "formatting": TOKEN_TEXT, "text": s })
}

fn nl() -> Value {
    json!({ "formatting": RSC_NEW_LINE })
}

/// `chapterRollTokens(roll)`: the title centred in the title font, then each line left with a blank line after.
pub fn chapter_roll_tokens(title: &str, lines: &[String]) -> Vec<Value> {
    let mut out = vec![
        json!({ "formatting": RSC_JUSTIFY_CENTER }),
        json!({ "formatting": RSC_FONT_PREFIX, "x": TITLE_FONT }),
        text(title),
        nl(),
        nl(),
        json!({ "formatting": RSC_JUSTIFY_LEFT }),
    ];
    for l in lines {
        out.extend([text(l), nl(), nl()]);
    }
    out
}

/// `tokensToLines(tokens)`: text tokens joined into lines, every other token ending one.
pub fn tokens_to_lines(tokens: &[Value]) -> Vec<String> {
    let mut lines = Vec::new();
    let mut line = String::new();
    let mut saw = false;
    for t in tokens {
        if t.get("formatting").and_then(Value::as_str) == Some("text") {
            line += &crate::js::template_string(t.get("text"));
            saw = true;
            continue;
        }
        lines.push(std::mem::take(&mut line));
        saw = false;
    }
    if saw {
        lines.push(line);
    }
    lines
}
