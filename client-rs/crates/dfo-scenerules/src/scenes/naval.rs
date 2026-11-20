//! The rules of `src/scenes/naval/*.js` the client shows: a bearing in a sailor's words, the line a mark draws above
//! the water, a peer's id salt, which far ships are only watched and which hulls the host keeps, and the captain's due
//! on a hull's hurt. The sea's laws are dfo-sea's.

use crate::js::jsmath;

/// src/scenes/naval/navalHost.js `bearingWords`: a bearing (degrees, starboard positive) as a sailor says it.
pub fn bearing_words(b: f64) -> String {
    let a = b.abs();
    let side = if b > 0.0 { "starboard" } else { "port" };
    if a < 22.5 {
        "dead ahead".into()
    } else if a < 67.5 {
        format!("off the {side} bow")
    } else if a < 112.5 {
        format!("on the {side} beam")
    } else if a < 157.5 {
        format!("off the {side} quarter")
    } else {
        "dead astern".into()
    }
}

/// src/scenes/naval/navalHost.js `lineOver`: the part of segment a-b at or above height `floor`, or None.
pub fn line_over(a: [f64; 3], b: [f64; 3], floor: f64) -> Option<[[f64; 3]; 2]> {
    let (ua, ub) = (a[1] >= floor, b[1] >= floor);
    if ua && ub {
        return Some([a, b]);
    }
    if !ua && !ub {
        return None;
    }
    let k = (floor - a[1]) / (b[1] - a[1]);
    let cut = [a[0] + (b[0] - a[0]) * k, floor, a[2] + (b[2] - a[2]) * k];
    Some(if ua { [a, cut] } else { [cut, b] })
}

/// src/scenes/naval/navalHost.js `idSalt`: a peer id's FNV-1a salt over its UTF-16 units; 0 for none or the local player.
pub fn id_salt(id: Option<&str>) -> u32 {
    let Some(id) = id.filter(|s| !s.is_empty() && *s != "local") else { return 0 };
    let mut h: u32 = 0x811c_9dc5;
    for c in id.encode_utf16() {
        h = (h ^ u32::from(c)).wrapping_mul(0x0100_0193);
    }
    h
}

/// `FAR_WATCH_M` (src/scenes/naval/navalHost.js): past this a ship that is not fighting is only watched.
pub const FAR_WATCH_M: f64 = 5500.0;

/// A ship as the host's keep-or-watch tests read it.
#[derive(Clone, Debug, PartialEq)]
pub struct SeaShip {
    pub state: String,
    pub mode: String,
    pub lashed: bool,
    pub pos: [f64; 3],
}

/// src/scenes/naval/navalHost.js `watchesFar`: a ship afloat, not engaging, boarding or lashed, farther than `FAR_WATCH_M` from the
/// eye and not fought, is only watched.
pub fn watches_far(s: &SeaShip, eye: Option<[f64; 3]>, fought: bool) -> bool {
    let Some(eye) = eye else { return false };
    s.state == "afloat"
        && s.mode != "engage"
        && s.mode != "board"
        && !s.lashed
        && jsmath::hypot2(s.pos[0] - eye[0], s.pos[2] - eye[2]) > FAR_WATCH_M
        && !fought
}

/// src/scenes/naval/navalHost.js `hullKept`: a hull the host keeps - one with a deck standing, the one boarded, an unsettled prize, one
/// afloat that engages or boards, or one fought.
pub fn hull_kept(s: &SeaShip, deck: bool, boarded: bool, prize_open: bool, fought: bool) -> bool {
    deck || boarded || prize_open || (s.state == "afloat" && (s.mode == "engage" || s.mode == "board")) || fought
}

/// src/scenes/naval/navalSeaSet.js `dueOnHull`: the captain's due `k` laid on a hurt's hull and sail (finite ones), as (hull, sail).
pub fn due_on_hull(hull: f64, sail: f64, k: f64) -> (f64, f64) {
    if k == 1.0 {
        return (hull, sail);
    }
    (if hull.is_finite() { hull * k } else { hull }, if sail.is_finite() { sail * k } else { sail })
}
