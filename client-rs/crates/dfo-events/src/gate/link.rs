//! The court link's pure parts: a refusal's words, the watcher's line, the Captive as the state says him, where the
//! boss walks, and the walkway a bound's word lays. Ports those of `src/net/gate/gateLink.js`; the frame fold
//! (`foldGate`) and the link machine (`createGateLink`) are not ported here.

use super::brain::{attack, host_at, nearest_court, night_plan, walks, walkway, Captive, Move};
use super::mods::Word;

/// How many of his host gone the fold keeps for the court to play out.
pub const HOST_GONE_KEPT: usize = 16;

/// `captiveOfState`: the Captive as the state says him (`[at, n, f, w, s]`), or `None`.
pub fn captive_of_state(c: Option<&[f64]>) -> Option<Captive> {
    match c {
        Some(&[at, n, f, w, s]) => Some(Captive { at, n, f, w, s }),
        _ => None,
    }
}

/// `bossAt`: where the boss stands at `now` - his walk carried on from the last word.
pub fn boss_at(x: f64, z: f64, mv: Option<&Move>, now: f64) -> [f64; 2] {
    host_at(x, z, mv, now)
}

/// `crossLaid`: the crossings a bound's word lays, `None` for a word that lays none. `pt` the state's portents, `xa`
/// its crossings (NaN a hole); `a`, `at`, `x`, `z`, `tg0` the word's.
pub fn cross_laid(
    pt: Option<Option<&[Word]>>,
    xa: &[f64],
    a: f64,
    at: f64,
    x: f64,
    z: f64,
    tg0: Option<[f64; 2]>,
) -> Option<Vec<f64>> {
    let cross = attack("cross");
    if a != f64::from(cross.id) {
        return None;
    }
    let tg0 = tg0?;
    let to = nearest_court(tg0[0], tg0[1]);
    let from = nearest_court(x, z);
    let when = at - cross.windup;
    let w = walks();
    let plan = night_plan(pt);
    let fin = |k: usize| xa.get(k).is_some_and(|v| v.is_finite());
    if let Some(&own) = plan.walks.iter().find(|&&i| i >= walkway::RIFT && w[i].a == from && w[i].b == to) {
        if fin(own) {
            return None;
        }
        let mut out = xa.to_vec();
        if out.len() <= own {
            out.resize(own + 1, f64::NAN);
        }
        out[own] = when;
        return Some(out);
    }
    let k = to as i64 - 1;
    if k < 0 || k as usize > walkway::THIRD || fin(k as usize) {
        return None;
    }
    let mut out = xa.to_vec();
    if out.len() <= k as usize {
        out.resize(k as usize + 1, f64::NAN);
    }
    for v in out.iter_mut().take(k as usize + 1) {
        if !v.is_finite() {
            *v = when;
        }
    }
    Some(out)
}

/// `courtWatchText`: the words a full court keeps its watcher in.
pub fn court_watch_text() -> &'static str {
    "The Burning Court is full. You watch from its edge until a place opens."
}
/// `GATE_NO_TEXT`: the gate refusals' words as the player reads them.
pub const GATE_NO_TEXT: [(&str, &str); 4] = [
    ("the gate is closed", "The gate is closed."),
    ("the gate is sealed", "The gate has sealed."),
    ("the gate is closing", "The Warden has fallen. The gate is closing."),
    ("the court is full", "The Burning Court is full."),
];
/// `GATE_OUTDATED_TEXT`.
pub const GATE_OUTDATED_TEXT: &str = "Your game is older than this gate. Save, then reload or update the app to enter.";
/// `gateRefusalText`: the words a refusal of my `in` is said in.
pub fn gate_refusal_text(word: &str) -> String {
    if word == "the gate is closed" {
        return GATE_OUTDATED_TEXT.to_string();
    }
    GATE_NO_TEXT.iter().find(|(k, _)| *k == word).map_or_else(|| word.to_string(), |(_, v)| (*v).to_string())
}
