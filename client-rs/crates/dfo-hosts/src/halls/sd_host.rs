//! src/scenes/superDungeon/sdHost.js, its display side: the collapse's and the fade's readouts over the screen (which one
//! is owed now, and its words). The Hollow's record, its site, its standing in the location index, the found word and
//! the chat's lines are the hub's and the rule thread's; the omen's light, the map's ring and the rumour are dfo-events
//! `super_dungeon::omen`'s.

use dfo_events::gate::law::countdown_text;
use dfo_scene::sd::dungeon::SD_COLLAPSE_MS;

/// A line the scan has not placed yet is said with the region's name after this long (ms).
pub const SD_LINE_WAIT_MS: f64 = 30_000.0;
/// A cast-out asked is asked again when I still stand in the Hollow or its Hour this long on (ms).
pub const SD_CAST_OUT_AGAIN_MS: f64 = 2000.0;
/// The collapse's readouts: at the fall (or the first frame inside during it), then as each of these is left (ms).
pub const SD_COLLAPSE_WARN_MS: [f64; 3] = [60_000.0, 30_000.0, 10_000.0];
/// The fade's readouts as an unbeaten Hollow nears its end (ms).
pub const SD_FADE_WARN_MS: [f64; 4] = [300_000.0, 60_000.0, 30_000.0, 10_000.0];

/// The collapse's readout owed now: the least mark at or above `left` (the whole collapse's first), when it is under
/// the last one said (`said`, infinity for none).
pub fn sd_collapse_due(left: f64, said: f64) -> Option<f64> {
    if !(left > 0.0) {
        return None;
    }
    let due = SD_COLLAPSE_WARN_MS.iter().filter(|m| left <= **m).fold(SD_COLLAPSE_MS, |_, m| *m);
    (due < said).then_some(due)
}
/// Its words: in the Hour the way home named at the first; in the Hollow, the Hollow's.
pub fn sd_collapse_line(left: f64, hour: bool, first: bool) -> String {
    let t = countdown_text(left);
    match (hour, first) {
        (true, true) => format!("The Hour collapses in {t}. The way home opens where the Remnant fell."),
        (true, false) => format!("The Hour collapses in {t}."),
        (false, true) => format!("The Hour is broken. The Abyss Dungeon collapses in {t}."),
        (false, false) => format!("The Abyss Dungeon collapses in {t}."),
    }
}
/// The fade's readout owed now, or None.
pub fn sd_fade_due(left: f64, said: f64) -> Option<f64> {
    if !(left > 0.0) || left > SD_FADE_WARN_MS[0] {
        return None;
    }
    let due = SD_FADE_WARN_MS.iter().filter(|m| left <= **m).fold(SD_FADE_WARN_MS[0], |_, m| *m);
    (due < said).then_some(due)
}
/// Its words.
pub fn sd_fade_readout(left: f64, hour: bool) -> String {
    format!("{} in {}.", if hour { "The Hour closes" } else { "The Abyss Dungeon fades" }, countdown_text(left))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Pinned from a Node run of src/scenes/superDungeon/sdHost.js's readouts.
    #[test]
    fn readouts_match_the_js() {
        let inf = f64::INFINITY;
        assert_eq!(sd_collapse_due(170_000.0, inf), Some(SD_COLLAPSE_MS));
        assert_eq!(sd_collapse_due(59_000.0, SD_COLLAPSE_MS), Some(60_000.0));
        assert_eq!(sd_collapse_due(59_000.0, 60_000.0), None);
        assert_eq!(sd_collapse_due(9_000.0, 60_000.0), Some(10_000.0));
        assert_eq!(sd_collapse_due(0.0, inf), None);
        assert_eq!(sd_fade_due(400_000.0, inf), None);
        assert_eq!(sd_fade_due(250_000.0, inf), Some(300_000.0));
        assert_eq!(sd_fade_due(25_000.0, 60_000.0), Some(30_000.0));
        assert_eq!(
            sd_collapse_line(59_000.0, true, true),
            "The Hour collapses in 0:59. The way home opens where the Remnant fell."
        );
        assert_eq!(sd_collapse_line(125_000.0, false, false), "The Abyss Dungeon collapses in 2:05.");
        assert_eq!(sd_fade_readout(10_000.0, true), "The Hour closes in 0:10.");
    }
}
