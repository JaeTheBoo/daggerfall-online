//! Lines a few scene hosts say on the HUD or the loading screen, whose deciding halves are the server's and the rule
//! crates': the sign-in line's words (src/scenes/realmHomeHost.js homeLineText), a guild hall piece pressed (src/scenes/guildHallPress.js),
//! a gathering wait's line (src/scenes/foragingWait.js waitLine) and a sentence passed while the player was away
//! (src/scenes/courtHeld.js heldSentenceTold's words).

/// src/scenes/realmHomeHost.js homeLineText: the loading screen's line while the boot waits in the sign-in line, with its place
/// when the line told it.
pub fn home_line_text(position: Option<i64>) -> String {
    match position {
        Some(n) if n > 0 => format!("Many players are signing in. You are number {n} in line."),
        _ => "Many players are signing in. You are in line.".into(),
    }
}

/// src/scenes/guildHallPress.js GUILD_BANKER_SHUT: what a visitor is told at another guild's banker.
pub const GUILD_BANKER_SHUT: &str = "The banker serves this guild's members alone.";

/// What a hall piece's press does (src/scenes/guildHallPress.js hallPiecePress).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HallPress {
    /// Not a hall piece: the press is someone else's.
    None,
    /// The hall's board: open its notes.
    OpenBoard,
    /// The Guild Banker, for a member: open the guild's vault.
    OpenVault,
    /// The Guild Banker, for anyone else: say GUILD_BANKER_SHUT.
    Shut,
}

/// src/scenes/guildHallPress.js hallPiecePress: `board` whether the piece is the hall's board, `banker` whether it is the Guild
/// Banker, `member` whether the player is the guild's.
pub fn hall_piece_press(board: bool, banker: bool, member: bool) -> HallPress {
    match (board, banker, member) {
        (true, _, _) => HallPress::OpenBoard,
        (false, false, _) => HallPress::None,
        (false, true, true) => HallPress::OpenVault,
        (false, true, false) => HallPress::Shut,
    }
}

/// src/scenes/foragingWait.js waitLine: the page's line during a gathering wait, the quest's own label or "Time passes".
pub fn wait_line(label: &str) -> String {
    format!("{}...", if label.is_empty() { "Time passes" } else { label })
}

/// A whole number with thousands commas, as the English `{n, number}` writes it.
pub fn grouped(n: i64) -> String {
    let digits = n.unsigned_abs().to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    if n < 0 {
        format!("-{out}")
    } else {
        out
    }
}

/// src/scenes/courtHeld.js heldSentenceTold's words: the sentence a court passed while the player was away, `outcome` the
/// server's (banished, or a fine of `fine` gold and `days` days).
pub fn held_sentence_text(outcome: &str, fine: i64, days: i64) -> String {
    if outcome == "banished" {
        "You left before your plea. The court found you guilty and banished you from the region.".into()
    } else {
        format!(
            "You left before your plea. The court found you guilty: a fine of {} gold and {} days.",
            grouped(fine),
            grouped(days)
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words() {
        assert_eq!(home_line_text(Some(3)), "Many players are signing in. You are number 3 in line.");
        assert_eq!(home_line_text(Some(0)), "Many players are signing in. You are in line.");
        assert_eq!(hall_piece_press(false, true, false), HallPress::Shut);
        assert_eq!(wait_line(""), "Time passes...");
        assert_eq!(grouped(1234567), "1,234,567");
        assert_eq!(grouped(999), "999");
    }
}
