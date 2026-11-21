//! Small windows the JS builds out of other windows:
//! - the level 30 question (`src/ui/levelUp/pvp30Ask.js`): online, before the level that opens the PvP zones, a Yes/No
//!   box warns and asks; Yes opens the level-up (the sheet's key, [`crate::hud_bits::level_up_presses`]);
//! - the chapter's roll (`src/ui/chapterRoll.js`): the roll as a one-page book (its title centred in font 5, each
//!   line after a blank), for the book reader;
//! - the status readout (`src/ui/statusBox.js`): the status lines, the health lines and the survival lines, a blank
//!   between, as one text box. The lines are the rules' (src/systems/healthStatus.js, src/systems/survival/status.js).

use dfo_assets::text_rsc::{rsc, Token, TOKEN_TEXT};

/// `PVP_FLAG.level` (src/systems/wild/pvpFlag.js): the level the PvP zones open at.
pub const PVP_LEVEL: i64 = 30;
/// `ETHER_WORD` (src/world/ethericSea.js).
pub const ETHER_WORD: &str = "Eltheric";

/// `pvp30Asks(e)`: online, ready to level, not by Oghma's book, one level short, and not yet asked.
pub fn pvp30_asks(online: bool, ready: bool, oghma: bool, level: i64, said: bool) -> bool {
    online && ready && !oghma && level == PVP_LEVEL - 1 && !said
}

/// `pvp30Rows()`: the warning, a blank, the question.
pub fn pvp30_rows() -> Vec<String> {
    vec![
        format!(
            "At level {PVP_LEVEL}, other players can attack and kill you in the PvP zones (Cyrodiil, the open {ETHER_WORD} Ocean), even with your PvP flag off."
        ),
        String::new(),
        format!("Continue to level {PVP_LEVEL}?"),
    ]
}

pub const PVP30_NO: &str = "Not yet";
pub fn pvp30_owed(n: i64) -> String {
    format!("Level {n} \u{b7} 1 level owed")
}
pub fn pvp30_go() -> String {
    format!("Go to {PVP_LEVEL}")
}

pub const CHAPTER_ROLL_AUTHOR: &str = "the chapter's clerk";
const TITLE_FONT: i32 = 5;

fn tok(formatting: u8) -> Token {
    Token { formatting: formatting as i32, text: String::new(), x: 0, y: 0 }
}

fn text(t: &str) -> Token {
    Token { formatting: TOKEN_TEXT, text: t.into(), x: 0, y: 0 }
}

/// `chapterRollTokens(roll)`: the page's tokens.
pub fn chapter_roll_tokens(title: &str, lines: &[String]) -> Vec<Token> {
    let mut out = vec![
        tok(rsc::JUSTIFY_CENTER),
        Token { formatting: rsc::FONT_PREFIX as i32, text: String::new(), x: TITLE_FONT, y: 0 },
        text(title),
        tok(rsc::NEW_LINE),
        tok(rsc::NEW_LINE),
        tok(rsc::JUSTIFY_LEFT),
    ];
    for l in lines {
        out.extend([text(l), tok(rsc::NEW_LINE), tok(rsc::NEW_LINE)]);
    }
    out
}

/// `statusReadoutRows`: the info lines, a blank, the health lines, and (with survival on) a blank and its lines.
pub fn status_readout_rows(info: &[String], health: &[String], survival: Option<&[String]>) -> Vec<String> {
    let mut rows: Vec<String> = info.to_vec();
    rows.push(String::new());
    rows.extend_from_slice(health);
    if let Some(s) = survival {
        rows.push(String::new());
        rows.extend_from_slice(s);
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn asks_and_rolls() {
        assert!(pvp30_asks(true, true, false, 29, false));
        assert!(!pvp30_asks(true, true, true, 29, false));
        assert!(pvp30_rows()[0].contains("open Eltheric Ocean"));
        let t = chapter_roll_tokens("Roll", &["Mira, master".into()]);
        assert_eq!(t.len(), 9);
        assert_eq!(t[1].x, 5);
        assert_eq!(t[6].text, "Mira, master");
        assert_eq!(status_readout_rows(&["a".into()], &["b".into()], None), vec!["a", "", "b"]);
    }
}
