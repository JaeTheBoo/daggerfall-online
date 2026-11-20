//! The Hour's score law, ported from `src/systems/superDungeon/sdScore.js`: the songs' names, their voices' programs,
//! channels, levels and presses, the chimes, where I stand in the Hour and which song plays there.
//!
//! The songs' notes (`sdScoreSongs`) are music written in code, the audio track's to sound; they are not here.

use super::brain::SD_ARENA;
use super::fight::SdFightState;

/// The songs' names.
pub const HOUR_SONGS: [(&str, &str); 9] = [
    ("hollow", "HOURHOLW.HMI"),
    ("hall", "HOURHALL.HMI"),
    ("steps", "HOURSTEP.HMI"),
    ("war1", "HOURWAR1.HMI"),
    ("war2", "HOURWAR2.HMI"),
    ("war3", "HOURWAR3.HMI"),
    ("last", "HOURLAST.HMI"),
    ("fell", "HOURFELL.HMI"),
    ("gone", "HOURGONE.HMI"),
];
/// A song's file by its key.
pub fn hour_song(key: &str) -> &'static str {
    HOUR_SONGS.iter().find(|s| s.0 == key).map_or("", |s| s.1)
}
/// The law's answer when the Hour wants nothing sounding.
pub const SD_SCORE_SILENCE: &str = "silence";
/// The last stretch before the Hour's End at which HOURLAST plays, and the fall's song's whole length.
pub const SD_SCORE_ENDS_WARN_MS: f64 = 60.0 * 1000.0;
pub const SD_SCORE_STING_MS: f64 = 16500.0;
/// src/systems/gate/gateScore.js `SCORE_STING_LEAD_MS`: a sting's first note after its word.
pub const SCORE_STING_LEAD_MS: f64 = 1560.0;
/// GM programs by voice.
pub const HOUR_PROGRAMS: [(&str, u8); 13] = [
    ("clock", 6),
    ("bass", 32),
    ("strings", 48),
    ("brass", 61),
    ("choir", 52),
    ("organ", 19),
    ("timpani", 47),
    ("chime", 10),
    ("bells", 14),
    ("horn", 60),
    ("pizz", 45),
    ("harp", 46),
    ("hit", 55),
];
/// Channels: one voice each, the kit on GM's channel 9.
pub const HOUR_CHANNELS: [(&str, u8); 14] = [
    ("clock", 0),
    ("bass", 1),
    ("strings", 2),
    ("brass", 3),
    ("choir", 4),
    ("organ", 5),
    ("timpani", 6),
    ("chime", 7),
    ("bells", 8),
    ("kit", 9),
    ("horn", 10),
    ("pizz", 11),
    ("harp", 12),
    ("hit", 13),
];
/// Each song over the player's own level.
pub const HOUR_LEVEL: [(&str, f64); 9] = [
    ("hollow", 1.25),
    ("hall", 1.3),
    ("steps", 1.4),
    ("war1", 1.42),
    ("war2", 1.55),
    ("war3", 1.62),
    ("last", 1.66),
    ("fell", 1.7),
    ("gone", 1.3),
];
/// A song's press (src/systems/song/songPlayer.js `song.press`): the shared compressor and each song's makeup.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HourPress {
    pub threshold: f64,
    pub knee: f64,
    pub ratio: f64,
    pub attack: f64,
    pub release: f64,
    pub ceiling: f64,
    pub out: f64,
}
const fn press(out: f64) -> HourPress {
    HourPress { threshold: -18.0, knee: 12.0, ratio: 4.0, attack: 0.003, release: 0.25, ceiling: -1.0, out }
}
pub const HOUR_PRESS: [(&str, HourPress); 9] = [
    ("hollow", press(4.2)),
    ("hall", press(4.4)),
    ("steps", press(4.8)),
    ("war1", press(5.2)),
    ("war2", press(5.2)),
    ("war3", press(5.6)),
    ("last", press(5.8)),
    ("fell", press(5.6)),
    ("gone", press(4.4)),
];
/// The Hour's chime, broken: its fourth change ends on F sharp.
pub const HOUR_CHIME: [[&str; 4]; 4] =
    [["Eb5", "D5", "C5", "G4"], ["C5", "Eb5", "D5", "G4"], ["Eb5", "C5", "D5", "G4"], ["G4", "D5", "Eb5", "F#5"]];
/// ... and mended, as the Remnant falls.
pub const HOUR_CHIME_MENDED: [[&str; 4]; 4] =
    [["E5", "D5", "C5", "G4"], ["C5", "E5", "D5", "G4"], ["E5", "C5", "D5", "G4"], ["G4", "D5", "E5", "C5"]];

/// How far past the edge it began at a place's song holds, metres.
pub const SD_SCORE_HOLD_M: f64 = 4.0;
/// src/ui/superDungeon/sdRemnantBar.js `SD_BAR_NEAR_M`: the bar's reach past the arena's rim.
pub const SD_BAR_NEAR_M: f64 = 20.0;
/// src/world/superDungeon/sdHall.js `SD_FIRST_STEP`: the first step's z and radius.
pub const SD_FIRST_STEP: (f64, f64) = (72.0, 3.0);
/// Where I stand in the Hour, by the realm's frame: `arena`, `steps` or `hall` (`was` where I stood last).
pub fn sd_score_place(x: f64, z: f64, was: Option<&str>) -> Option<&'static str> {
    if !x.is_finite() || !z.is_finite() {
        return None;
    }
    let hold_arena = if was == Some("arena") { SD_SCORE_HOLD_M } else { 0.0 };
    if dfo_motor::jsmath::hypot2(x - SD_ARENA.x, z - SD_ARENA.z) <= SD_ARENA.r + SD_BAR_NEAR_M + hold_arena {
        return Some("arena");
    }
    let hold_steps = if matches!(was, Some("steps" | "arena")) { SD_SCORE_HOLD_M } else { 0.0 };
    Some(if z >= SD_FIRST_STEP.0 - SD_FIRST_STEP.1 - hold_steps { "steps" } else { "hall" })
}
/// What plays where I stand (`place`: `hollow`, or sd_score_place's), for the fight the page holds: a song's file,
/// SD_SCORE_SILENCE, or None (the director stands).
pub fn hour_score_for(
    place: Option<&str>,
    s: Option<&SdFightState>,
    now: f64,
    collapsing: bool,
) -> Option<&'static str> {
    let place = place?;
    let fight = s.filter(|s| s.fi > 0.0);
    if let Some(fell) = fight.and_then(|f| f.fell.as_ref()) {
        return Some(if now - fell.at < SD_SCORE_STING_MS { hour_song("fell") } else { hour_song("gone") });
    }
    if collapsing {
        return Some(hour_song("gone"));
    }
    if place == "hollow" {
        return Some(hour_song("hollow"));
    }
    let live = fight.filter(|f| f.lost == 0.0 || f.lost.is_nan());
    let ending = live.is_some_and(|f| f.ended > 0.0 || (f.ends.is_finite() && now >= f.ends));
    let last_minute = live.is_some_and(|f| f.ends.is_finite() && f.ends - now <= SD_SCORE_ENDS_WARN_MS);
    if ending {
        return Some(SD_SCORE_SILENCE);
    }
    if last_minute {
        return Some(hour_song("last"));
    }
    if place == "hall" {
        return Some(hour_song("hall"));
    }
    let Some(fight) = fight.filter(|_| place == "arena") else { return Some(hour_song("steps")) };
    if fight.lost != 0.0 && !fight.lost.is_nan() {
        return Some(SD_SCORE_SILENCE);
    }
    Some(if fight.ph >= 3.0 {
        hour_song("war3")
    } else if fight.ph == 2.0 {
        hour_song("war2")
    } else {
        hour_song("war1")
    })
}
/// The score as one page hears it: the fall's song, once begun here, plays whole, then the collapse's.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HourScore {
    sting_at: Option<f64>,
    fall_key: Option<(f64, f64)>,
}
impl HourScore {
    /// What plays now.
    pub fn want(
        &mut self,
        place: Option<&str>,
        s: Option<&SdFightState>,
        now: f64,
        collapsing: bool,
    ) -> Option<&'static str> {
        let law = hour_score_for(place, s, now, collapsing);
        let fell = match (law, s) {
            (Some(_), Some(s)) if s.fi > 0.0 => s.fell.as_ref().map(|f| (s.fi, f.at)),
            _ => None,
        };
        let Some(fell) = fell else {
            self.sting_at = None;
            self.fall_key = None;
            return law;
        };
        if self.fall_key != Some(fell) {
            self.fall_key = Some(fell);
            self.sting_at =
                Some(if law == Some(hour_song("fell")) { now + SCORE_STING_LEAD_MS } else { f64::NEG_INFINITY });
        }
        let at = self.sting_at.unwrap_or(f64::NEG_INFINITY);
        Some(if now - at < SD_SCORE_STING_MS { hour_song("fell") } else { hour_song("gone") })
    }
}
