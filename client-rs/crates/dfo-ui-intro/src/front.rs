//! The front door's small pieces: the crash words (`src/ui/crashText.js`), Caps Lock under the game
//! (`src/ui/capsFix.js`), the held title's mark (`src/ui/intro/titleHeld.js`), the brand mark
//! (`src/ui/brandMark.js`), the support asks' pixel marks (`src/ui/supportAsks.js`) and the Discord sign-in again card's
//! gate (`src/ui/discordAgainPrompt.js`).

use dfo_ui::native::{draw_rect, Metrics};
use dfo_ui::Quads;

/// `crashText(err, event)`: "name: message", the stack's frames under it, and where.
pub fn crash_text(name: &str, message: &str, stack: &str, at: Option<(&str, u32, u32)>) -> String {
    let head = match (name.is_empty(), message.is_empty()) {
        (false, false) => format!("{name}: {message}"),
        (true, false) => message.to_string(),
        (false, true) => name.to_string(),
        (true, true) => "unknown error".to_string(),
    };
    let frames = stack.strip_prefix(head.as_str()).map(str::trim).unwrap_or(stack);
    let where_ = at.map(|(f, l, c)| format!("\nat {f}:{l}:{c}")).unwrap_or_default();
    if frames.is_empty() {
        format!("{head}{where_}")
    } else {
        format!("{head}\n{frames}{where_}")
    }
}

/// `isBenignWindowError`: the ResizeObserver loop note, which is no error.
pub fn is_benign_window_error(has_error: bool, message: &str) -> bool {
    !has_error && message.starts_with("ResizeObserver loop") && {
        let rest = &message["ResizeObserver loop".len()..];
        rest.chars().next().is_none_or(|c| !c.is_alphanumeric() && c != '_')
    }
}

/// Who pressed Caps Lock last: the game for an action, a text field, or neither.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CapsBy {
    #[default]
    Neither,
    Game,
    Field,
}

/// `capsFixKey`'s answer: the letter a field takes in place of `ch` when the game's Caps Lock is on, else None.
pub fn caps_fix(by: CapsBy, ch: char, caps_on: bool, ctrl_alt_meta: bool) -> Option<char> {
    if by != CapsBy::Game || ctrl_alt_meta || !caps_on || ch.to_lowercase().eq(ch.to_uppercase()) {
        return None;
    }
    let flip: String = if ch.is_uppercase() { ch.to_lowercase().collect() } else { ch.to_uppercase().collect() };
    let mut it = flip.chars();
    match (it.next(), it.next()) {
        (Some(c), None) => Some(c),
        _ => None,
    }
}

/// `TITLE_HELD`: the held title's mark the menu reads (the JS keeps it on `<html data-intro-title>`; the app keeps
/// this flag).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TitleHeld(pub bool);

/// `brandMark`: the DFO Online logo's file (src/assets/branding/dfo-online.png), size, alt text and optical shift.
pub const BRAND_LOGO_FILE: &str = "src/assets/branding/dfo-online.png";
pub const BRAND_LOGO_SIZE: (u32, u32) = (1232, 1034);
pub const BRAND_LOGO_ALT: &str = "DFO Online";
pub const BRAND_LOGO_OPTICAL_SHIFT: f64 = 0.1;

/// One ask of `SUPPORT_ASKS`: its art a string a row, '#' brass, '+' dim, '.' clear.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SupportAsk {
    pub id: &'static str,
    pub name: &'static str,
    pub label: &'static str,
    pub url: &'static str,
    pub art: &'static [&'static str],
}

/// `MARK_PX`: one art pixel; `MARK_BODY_ROWS`: every mark's body.
pub const MARK_PX: f64 = 4.0;
pub const MARK_BODY_ROWS: usize = 5;

/// `SUPPORT_ASKS`, Patreon first.
pub const SUPPORT_ASKS: [SupportAsk; 2] = [
    SupportAsk {
        id: "patreon",
        name: "Patreon",
        label: "Support on Patreon",
        url: "https://www.patreon.com/c/dfenhanced",
        art: &["+..###.", "+.#####", "+.#####", "+.#####", "+..###."],
    },
    SupportAsk {
        id: "kofi",
        name: "Ko-fi",
        label: "Support on Ko-fi",
        url: "https://ko-fi.com/daggerfallonline",
        art: &[".+.+..", "+.+...", "......", "####..", "######", "####.#", "######", "####.."],
    },
];

/// The brass at rest, the dim, and the brass lit under the pointer (the classic label's gold).
pub const MARK_BRASS: [f64; 4] = [0xc0 as f64 / 255.0, 0x8a as f64 / 255.0, 0x3e as f64 / 255.0, 1.0];
pub const MARK_DIM: [f64; 4] = [0x7d as f64 / 255.0, 0x74 as f64 / 255.0, 0x60 as f64 / 255.0, 1.0];
pub const MARK_LIT: [f64; 4] = [243.0 / 255.0, 239.0 / 255.0, 44.0 / 255.0, 1.0];

/// A mark's whole drawing in pixels (`markCss`' box): (cols, rows) * `px`.
pub fn mark_size(ask: &SupportAsk, px: f64) -> (f64, f64) {
    let cols = ask.art.iter().map(|r| r.len()).max().unwrap_or(0);
    (cols as f64 * px, ask.art.len() as f64 * px)
}

/// The mark as squares at `(x, y)` (its drawing's top-left), `px` a square; `lit` under the pointer.
pub fn draw_mark(out: &mut Quads, m: Metrics, ask: &SupportAsk, x: f64, y: f64, px: f64, lit: bool) {
    for (ry, row) in ask.art.iter().enumerate() {
        for (rx, ch) in row.chars().enumerate() {
            let c = match ch {
                '#' if lit => MARK_LIT,
                '#' => MARK_BRASS,
                '+' => MARK_DIM,
                _ => continue,
            };
            draw_rect(out, m, x + rx as f64 * px, y + ry as f64 * px, px, px, c);
        }
    }
}

/// `DISCORD_AGAIN_QUIET_MS`: a card the player closed stays closed this long while the service keeps refusing.
pub const DISCORD_AGAIN_QUIET_MS: f64 = 120_000.0;

/// `discordAgainPrompt`'s gate: the account card offered again when the service says the Discord sign-in lapsed.
/// The card itself is dfo-ui-social's account card.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct DiscordAgain {
    pub shown: bool,
    quiet_until: f64,
}

impl DiscordAgain {
    /// `heard()`: the service refused; show the card unless it stands, the player closed it lately, or an account
    /// card is already up. Answers whether it is shown now.
    pub fn heard(&mut self, now: f64, account_card_up: bool) -> bool {
        if self.shown || now < self.quiet_until || account_card_up {
            return false;
        }
        self.shown = true;
        true
    }

    /// The card closed: by the player (quiet for a while), or by the flow signing in.
    pub fn close(&mut self, now: f64, by_player: bool) {
        if !self.shown {
            return;
        }
        self.shown = false;
        if by_player {
            self.quiet_until = now + DISCORD_AGAIN_QUIET_MS;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crash_words() {
        assert_eq!(
            crash_text("TypeError", "x is null", "TypeError: x is null\n  at f (a.js:1:2)", None),
            "TypeError: x is null\nat f (a.js:1:2)"
        );
        assert_eq!(crash_text("", "", "", Some(("m.js", 3, 4))), "unknown error\nat m.js:3:4");
        assert!(is_benign_window_error(false, "ResizeObserver loop completed with undelivered notifications."));
        assert!(!is_benign_window_error(true, "ResizeObserver loop limit exceeded"));
    }

    #[test]
    fn caps_flips_only_under_the_game() {
        assert_eq!(caps_fix(CapsBy::Game, 'A', true, false), Some('a'));
        assert_eq!(caps_fix(CapsBy::Field, 'A', true, false), None);
        assert_eq!(caps_fix(CapsBy::Game, '1', true, false), None);
    }

    #[test]
    fn marks_are_five_rows_of_body() {
        assert_eq!(mark_size(&SUPPORT_ASKS[0], MARK_PX), (28.0, 20.0));
        assert_eq!(mark_size(&SUPPORT_ASKS[1], MARK_PX), (24.0, 32.0));
    }

    #[test]
    fn a_closed_card_stays_quiet() {
        let mut d = DiscordAgain::default();
        assert!(d.heard(0.0, false));
        d.close(10.0, true);
        assert!(!d.heard(1000.0, false));
        assert!(d.heard(10.0 + DISCORD_AGAIN_QUIET_MS, false));
    }
}
