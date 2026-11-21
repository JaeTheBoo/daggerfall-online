//! The HUD's two advance tiles (`src/ui/hud/hudAdvance.js`): skills ready to rise at the next rest, and Firmament
//! stars not yet placed. Each tile shows while it has a count; its tip says what to do, and a click on the stars'
//! tile opens the Firmament page of the pause menu ([`AdvanceOut::OpenPage`]).
//!
//! The counts are the rules' (src/ui/levelUp/levelNotice.js `skillsImprovable`, src/net/firmament/firmamentLaw.js `pointsLeft`); the host hands them
//! in. [`BookAsker`] paces the Firmament book's reads as the JS does: once when unread, again when the level rises,
//! never more than every 15 s.

pub const ASK_EVERY_MS: f64 = 15_000.0;
pub const FIRM_PAGE: &str = "firmament";
/// The tiles stand this far from the hotbar's ends.
pub const ADV_GAP: f64 = 10.0;

pub const SKILL_TITLE: &str = "Skills ready";
pub const STARS_TITLE: &str = "Firmament stars";
pub const STARS_GO: &str = "Click to open your Firmament.";
pub const STARS_NO_DOOR: &str = "Open it from the Growth tab of the pause menu.";

/// `ADV_WORDS.skillLine(n)`.
pub fn skill_line(n: u32) -> String {
    if n == 1 {
        "One skill has earned a rise. Rest to raise it.".into()
    } else {
        format!("{n} skills have earned a rise. Rest to raise them.")
    }
}

/// `ADV_WORDS.starsLine(stars, craft)`.
pub fn stars_line(stars: u32, craft: u32) -> String {
    let mut parts = Vec::new();
    if stars > 0 {
        parts.push(format!("{stars} {}", if stars == 1 { "star" } else { "stars" }));
    }
    if craft > 0 {
        parts.push(format!("{craft} craft {}", if craft == 1 { "point" } else { "points" }));
    }
    format!("You have {} not yet placed in your Firmament.", parts.join(" and "))
}

/// A tile's tip: its title, the meta word, its line and its foot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdvanceTip {
    pub key: &'static str,
    pub title: &'static str,
    pub meta: &'static str,
    pub line: String,
    pub foot: Option<&'static str>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AdvanceCounts {
    pub skills: u32,
    /// Stars and craft points left to place; both zero hides the tile.
    pub stars: u32,
    pub craft: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdvanceOut {
    OpenPage(&'static str),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tile {
    Skill,
    Firm,
}

impl AdvanceCounts {
    /// Which tiles stand.
    pub fn shown(&self) -> (bool, bool) {
        (self.skills > 0, self.stars + self.craft > 0)
    }

    /// A tile's tip under the pointer (none while the HUD is being arranged). `door`: the pause menu can open a page.
    pub fn tip(&self, tile: Tile, arranging: bool, door: bool) -> Option<AdvanceTip> {
        if arranging {
            return None;
        }
        match tile {
            Tile::Skill if self.skills > 0 => Some(AdvanceTip {
                key: "adv:skill",
                title: SKILL_TITLE,
                meta: "Skills",
                line: skill_line(self.skills),
                foot: None,
            }),
            Tile::Firm if self.stars + self.craft > 0 => Some(AdvanceTip {
                key: "adv:firm",
                title: STARS_TITLE,
                meta: "Firmament",
                line: stars_line(self.stars, self.craft),
                foot: Some(if door { STARS_GO } else { STARS_NO_DOOR }),
            }),
            _ => None,
        }
    }

    /// A click on a tile: the stars' opens the Firmament when the pause menu has a door; the editor's drag is no press.
    pub fn click(&self, tile: Tile, arranging: bool, door: bool) -> Option<AdvanceOut> {
        (tile == Tile::Firm && !arranging && door).then_some(AdvanceOut::OpenPage(FIRM_PAGE))
    }
}

/// `advanceReach(row, bar, scale)`: how far the tiles stand out from the hotbar's row, CSS pixels.
pub fn advance_reach(row: [f64; 2], bar: Option<[f64; 2]>, scale: f64) -> (f64, f64) {
    let k = if scale > 0.0 { scale } else { 1.0 };
    let Some(b) = bar.filter(|b| b[1] - b[0] > 0.0) else { return (ADV_GAP, ADV_GAP) };
    (ADV_GAP.max(((row[0] - b[0]) / k).ceil() + ADV_GAP), ADV_GAP.max(((b[1] - row[1]) / k).ceil() + ADV_GAP))
}

/// `askBookWhenDue`'s pacing.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BookAsker {
    asked_at: f64,
    asked_level: Option<i64>,
}

impl Default for BookAsker {
    fn default() -> Self {
        BookAsker { asked_at: f64::NEG_INFINITY, asked_level: None }
    }
}

impl BookAsker {
    /// Whether to read the book now. `unread`: the book has no answer yet; `sending`: a write is in flight.
    pub fn due(&mut self, unread: bool, sending: bool, level: Option<i64>, now: f64) -> bool {
        if sending || now - self.asked_at < ASK_EVERY_MS {
            return false;
        }
        let unread = unread && self.asked_level.is_none();
        let rose = matches!((level, self.asked_level), (Some(l), Some(a)) if l > a);
        if !unread && !rose {
            if self.asked_level.is_none() && level.is_some() {
                self.asked_level = level;
            }
            return false;
        }
        self.asked_at = now;
        self.asked_level = level.or(self.asked_level).or(Some(0));
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_tips_and_the_click() {
        assert_eq!(stars_line(1, 2), "You have 1 star and 2 craft points not yet placed in your Firmament.");
        assert_eq!(skill_line(1), "One skill has earned a rise. Rest to raise it.");
        let c = AdvanceCounts { skills: 0, stars: 3, craft: 0 };
        assert_eq!(c.shown(), (false, true));
        assert!(c.tip(Tile::Skill, false, true).is_none());
        assert_eq!(c.tip(Tile::Firm, false, false).unwrap().foot, Some(STARS_NO_DOOR));
        assert_eq!(c.click(Tile::Firm, false, true), Some(AdvanceOut::OpenPage("firmament")));
        assert_eq!(c.click(Tile::Firm, true, true), None);
        assert_eq!(advance_reach([100.0, 500.0], Some([60.0, 560.0]), 1.0), (50.0, 70.0));
        assert_eq!(advance_reach([100.0, 500.0], None, 1.0), (10.0, 10.0));
    }

    #[test]
    fn the_book_is_read_when_unread_and_when_the_level_rises() {
        let mut a = BookAsker::default();
        assert!(a.due(true, false, Some(10), 0.0));
        assert!(!a.due(true, false, Some(10), 20_000.0), "read once");
        assert!(a.due(false, false, Some(11), 25_000.0), "the level rose");
        assert!(!a.due(false, false, Some(12), 26_000.0), "paced");
    }
}
