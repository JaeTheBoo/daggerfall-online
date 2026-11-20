//! The combat lock as the HUD shows it (src/ui/pvpHud.js): the ring's share, the lock's whole seconds, the last hits'
//! lines, and the lines a refused door says. The SVG ring, the banner and the panel are drawn by the UI crates.

use serde_json::Value;

use super::flag::{Skull, PVP_FLAG};
use super::js::{ceil, js_string, min, to_fixed2};
use super::text::Text;

/// `PVP_FLAG_SPOT` (src/ui/pvpHud.js): the flag button `lift` px over the right edge's middle, and its size.
pub const PVP_FLAG_SPOT_LIFT: f64 = 64.0;
/// `PVP_FLAG_SPOT.size` (src/ui/pvpHud.js).
pub const PVP_FLAG_SPOT_SIZE: f64 = 36.0;
/// `PVP_RING` (src/ui/pvpHud.js): the ring's box, radius and stroke, px.
pub const PVP_RING_SIZE: f64 = 52.0;
/// `PVP_RING.r` (src/ui/pvpHud.js).
pub const PVP_RING_R: f64 = 24.0;
/// `PVP_RING.stroke` (src/ui/pvpHud.js).
pub const PVP_RING_STROKE: f64 = 3.0;
/// `PVP_RING.hits` (src/ui/pvpHud.js): the lines the last hits panel keeps.
pub const PVP_RING_HITS: usize = 3;
/// `PVP_SAY_S` (src/ui/pvpHud.js): how long a combat timer's line stands mid-screen, s.
pub const PVP_SAY_S: f64 = 3.0;

/// Whole seconds left of a lock of `left_ms` (src/ui/pvpHud.js `pvpLockSecs`).
pub fn pvp_lock_secs(left_ms: f64) -> f64 {
    if left_ms > 0.0 {
        ceil(left_ms / 1000.0)
    } else {
        0.0
    }
}

/// The ring for my skull (src/ui/pvpHud.js `pvpRing`'s answer).
#[derive(Debug, Clone, PartialEq)]
pub struct PvpRing {
    /// Shown at all.
    pub show: bool,
    /// The share of the lock left, 0..1.
    pub frac: f64,
    /// The circle's stroke-dasharray.
    pub dash: String,
}

/// The ring for my skull `kind` and the lock left (src/ui/pvpHud.js `pvpRing`; `lock_ms` defaults to the flag's lock).
pub fn pvp_ring(kind: Option<Skull>, left_ms: f64, lock_ms: f64) -> PvpRing {
    let c = 2.0 * std::f64::consts::PI * PVP_RING_R;
    let frac = match kind {
        None => 0.0,
        Some(_) if left_ms > 0.0 => min(1.0, left_ms / lock_ms),
        Some(Skull::Red) => 1.0,
        Some(_) => 0.0,
    };
    PvpRing { show: frac > 0.0, frac, dash: format!("{} {}", to_fixed2(frac * c), to_fixed2(c)) }
}

/// The ring with the flag's own lock (`pvpRing(kind, left)`).
pub fn pvp_ring_default(kind: Option<Skull>, left_ms: f64) -> PvpRing {
    pvp_ring(kind, left_ms, PVP_FLAG.lock_ms)
}

/// One blow's line (src/ui/pvpHud.js `pvpHitLine`): `by` on `to`, dealt `d` (None: the word had none); `me` my id and
/// `name_of` the name my name layer shows.
pub fn pvp_hit_line(by: &str, to: &str, d: &Value, me: Option<&str>, name_of: impl Fn(&str) -> Option<String>) -> Text {
    let mine = Some(by) == me;
    let name = name_of(if mine { to } else { by }).filter(|n| !n.is_empty());
    let with_d = |t: Text| if d.is_null() { t } else { t.with("d", js_string(d)) };
    match (mine, name) {
        (true, Some(n)) => with_d(Text::new("pvp.hud.youHit", "You hit {name}: {d}").with("name", n)),
        (true, None) => with_d(Text::new("pvp.hud.youHitAnon", "You hit a player: {d}")),
        (false, Some(n)) => with_d(Text::new("pvp.hud.hitYou", "{name} hit you: {d}").with("name", n)),
        (false, None) => with_d(Text::new("pvp.hud.hitYouAnon", "A player hit you: {d}")),
    }
}

/// The last hits after `line`: newest first, `PVP_RING_HITS` at most (src/ui/pvpHud.js `pvpHitsAdd`).
pub fn pvp_hits_add(list: &[String], line: String) -> Vec<String> {
    std::iter::once(line).chain(list.iter().cloned()).take(PVP_RING_HITS).collect()
}

/// "In combat" (src/ui/pvpHud.js `pvpCombatLabel`).
pub fn pvp_combat_label() -> Text {
    Text::new("pvp.hud.combat", "In combat")
}
/// "{s} s" (src/ui/pvpHud.js `pvpSecsText`).
pub fn pvp_secs_text(s: f64) -> Text {
    Text::num("pvp.hud.secs", "{s} s", "s", s)
}
/// "Last hits" (src/ui/pvpHud.js `pvpHitsTitle`).
pub fn pvp_hits_title() -> Text {
    Text::new("pvp.hud.hits", "Last hits")
}
/// A Portal Stone refused in the lock (src/ui/pvpHud.js `pvpPortalLockText`).
pub fn pvp_portal_lock_text(s: f64) -> Text {
    Text::num("pvp.lock.portal", "You are in combat. Wait {s} s to use a Portal Stone.", "s", s)
}
/// Rest refused in the lock (src/ui/pvpHud.js `pvpRestLockText`).
pub fn pvp_rest_lock_text(s: f64) -> Text {
    Text::num("pvp.lock.rest", "You cannot rest in combat. {s} s left.", "s", s)
}
/// The lock's end (src/ui/pvpHud.js `pvpLockOverText`).
pub fn pvp_lock_over_text() -> Text {
    Text::new("pvp.lock.over", "You are out of combat.")
}
/// My kill, named where my name layer names it (src/ui/pvpHud.js `pvpSlewText`).
pub fn pvp_slew_text(name: Option<&str>) -> Text {
    match name.filter(|n| !n.is_empty()) {
        Some(n) => Text::new("pvp.kill.slew", "You slew {name}.").with("name", n),
        None => Text::new("pvp.kill.slewAnon", "You slew another player."),
    }
}
