//! The Litany seen and heard (src/scenes/delve/delveLitany.js): each plate's look off the ledger (the order shown a plate a second,
//! the worked ones lit, a wrong step flashed) and the sounds of a delve's site, Daggerfall's own clips. The law judges
//! a step; this only shows it.

use super::{dp, DelveLook};
use dfo_events::delve::law::LITANY_SHOW_STEP_MS;

/// `PLATE_LOOK`: dark (waiting), shown (its turn in the order played), lit (worked), wrong (stepped on wrongly).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlateLook {
    Dark = 0,
    Shown = 1,
    Lit = 2,
    Wrong = 3,
}

/// `PLATE_WRONG_MS`: how long the wrong plate's look lasts (ms).
pub const PLATE_WRONG_MS: f64 = 700.0;

/// The last wrong plate and when (ms, on the caller's clock).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wrong {
    pub j: i64,
    pub at: f64,
}

fn show_step(led: &DelveLook) -> Option<usize> {
    let step = ((led.ec - led.sh) / LITANY_SHOW_STEP_MS).floor();
    (step >= 0.0 && (step as usize) < led.order.len()).then_some(step as usize)
}

/// `plateLooks`: each of `k` plates' look off the ledger (None: not started) at the clock `t` (the ledger's `ec` when
/// None); `wrong` the last wrong plate, flashed for PLATE_WRONG_MS.
pub fn plate_looks(led: Option<&DelveLook>, k: usize, wrong: Option<Wrong>, t: Option<f64>) -> Vec<PlateLook> {
    let mut out = vec![PlateLook::Dark; k];
    let Some(led) = led else { return out };
    if led.p == dp("won") {
        return vec![PlateLook::Lit; k];
    }
    let mut set = |j: usize, l: PlateLook| {
        if let Some(o) = out.get_mut(j) {
            *o = l;
        }
    };
    if led.p == dp("show") {
        if let Some(step) = show_step(led) {
            set(led.order[step], PlateLook::Shown);
        }
    } else if led.p == dp("work") {
        for n in 0..led.next.min(led.order.len()) {
            set(led.order[n], PlateLook::Lit);
        }
    }
    let t = t.unwrap_or(led.ec);
    if let Some(w) = wrong {
        if t >= w.at && t - w.at < PLATE_WRONG_MS && w.j >= 0 && (w.j as usize) < k {
            set(w.j as usize, PlateLook::Wrong);
        }
    }
    out
}

/// `shownPlate`: the plate the order shows now (None: none), for its chime once a step.
pub fn shown_plate(led: Option<&DelveLook>) -> Option<usize> {
    let led = led.filter(|l| l.p == dp("show"))?;
    show_step(led).map(|s| led.order[s])
}

/// A sound cue: Daggerfall's clip record, its volume and pitch.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cue {
    pub rec: u32,
    pub vol: f64,
    pub pitch: f64,
}

/// `DELVE_SOUNDS.chime(n)`: a plate's chime rising with its numeral (1 the first of the order): the enchanter's chime.
pub fn chime(n: i64) -> Cue {
    Cue { rec: 364, vol: 0.7, pitch: 0.9 + 0.12 * (n - 1).max(0) as f64 }
}

/// `DELVE_SOUNDS`' other cues by name: wrong (the drum), wake (the Examination's toll), won (the fanfare), rise and
/// shatter (the Court's crystals'), ignite (a brazier catching), thud (a weight set down).
pub fn delve_sound(name: &str) -> Option<Cue> {
    let c = |rec, vol, pitch| Some(Cue { rec, vol, pitch });
    match name {
        "wrong" => c(374, 1.0, 0.8),
        "wake" => c(107, 0.9, 0.75),
        "won" => c(32, 0.9, 1.0),
        "rise" => c(68, 0.8, 1.2),
        "shatter" => c(342, 0.9, 1.3),
        "ignite" => c(16, 0.9, 1.0),
        "thud" => c(15, 0.8, 1.4),
        _ => None,
    }
}

/// src/scenes/delve/delveBodies.js STAND_LOOK: a piece's stand-in wears the Court's crystals' mobile at full size.
pub const STAND_LOOK_MOBILE: u32 = 31;
pub const STAND_LOOK_SCALE: f64 = 1.0;
