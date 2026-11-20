//! A character's own top speeds (src/systems/sheetPace.js) and the page's watch on them
//! (src/systems/sheetWatch.js): when the pace moved since it was last told, the page tells its home the sheet's
//! slice. The judge runs the same pace on the server's copy.

use dfo_motor::motor::{run_speed, CLASSIC_TO_UNITY_RATIO, JUMP_SPEED};
use dfo_motor::ride::DF_RIDE_BASE;
use dfo_sheet::character::{Character, Stat};
use dfo_sheet::skills::{id, jump_speed_multiplier, skill_value};
use dfo_sheet::stats::live_stat;

/// `steedSpeedScale(1000)`: the best horse's pace scale. 0.85 + 0.003 x 1000 is past the 1.15 cap under every
/// care tier, so the scale is the cap.
const STEED_SPEED_TOP_SCALE: f64 = 1.15;

/// A character's pace in metres a second: on foot, on the best horse, and the jump's take-off.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pace {
    /// The run on foot.
    pub foot: f64,
    /// The gallop on the best horse there is.
    pub ride: f64,
    /// The speed a jump leaves the ground at.
    pub jump: f64,
}

impl Pace {
    /// The watch's key for this pace: `foot|ride|jump`, each as JS prints the number.
    pub fn key(&self) -> String {
        use crate::js::number_to_string as s;
        format!("{}|{}|{}", s(self.foot), s(self.ride), s(self.jump))
    }
}

fn two(n: f64) -> f64 {
    crate::js::round(n * 100.0) / 100.0
}

/// `paceOfSheet(entity)`: a sheet with no Speed yet runs as Speed 50.
pub fn pace_of_sheet(e: &Character) -> Pace {
    let has_speed = e.stats.as_ref().is_some_and(|s| s.get(Stat::Speed).is_some());
    let speed = if has_speed { live_stat(e, Stat::Speed) } else { 50.0 };
    let running = skill_value(e, id::RUNNING);
    // runSpeed(speed, running, false, DF_RIDE_BASE): the ride base, undragged
    let ride = (speed + DF_RIDE_BASE) / CLASSIC_TO_UNITY_RATIO * (1.35 + running / 200.0);
    Pace {
        foot: two(run_speed(speed, running, false)),
        ride: two(ride * STEED_SPEED_TOP_SCALE),
        jump: two(JUMP_SPEED * jump_speed_multiplier(e)),
    }
}

/// How often the page reads its pace (`SHEET_WATCH_MS`).
pub const SHEET_WATCH_MS: f64 = 1_000.0;

/// `src/systems/sheetWatch.js`'s watch for one home session: the pace key last told, and whether a tell is in flight.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SheetWatch {
    told: Option<String>,
    busy: bool,
}

impl SheetWatch {
    /// One read (`sheetRead`'s first half): the key to tell the home, or None when nothing is told now (a tell in
    /// flight, or the pace as last told). On Some, the host sends the sheet's slice and calls [`Self::answered`].
    pub fn read(&mut self, pace: &Pace) -> Option<String> {
        if self.busy {
            return None;
        }
        let key = pace.key();
        if self.told.as_deref() == Some(key.as_str()) {
            return None;
        }
        self.busy = true;
        Some(key)
    }
    /// The home's answer to the tell of `key`: `ok`, or its refusal's `why`. A home that keeps no pace (`off`) is
    /// told no more this session; any other refusal is told again at the next read. Answers whether it was told.
    pub fn answered(&mut self, key: String, ok: bool, why: Option<&str>) -> bool {
        self.busy = false;
        if ok || why == Some("off") {
            self.told = Some(key);
        }
        ok
    }
}
