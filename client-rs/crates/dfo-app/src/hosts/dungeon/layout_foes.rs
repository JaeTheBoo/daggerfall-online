//! The dungeon's foes as the game server streams them (src/scenes/dungeonContext.js `applyFoesFrame`, reached through
//! gsFoesHost.js `apply`): while the server runs the room's foes, each record of its `foes` frame stands as a puppet
//! here, and the server's word moves it, hurts it and lays it down. The page stands no layout of its own, so every
//! record is stood from its first word as the host's surplus foes are (`surplusRecord`); the pool, the target bar and
//! the swing read them through [`LayoutFoes::tells`] and [`LayoutFoes::mobiles`]. Nothing here rolls a blow or a death.

use std::collections::{BTreeMap, BTreeSet};

use dfo_intent::{Mobile, MobileAnim, MobileKind};
use dfo_wire::gs::GS_FOE_OWNER;
use serde_json::Value;

use crate::world::frame::FoeTells;

/// The mobiles' ids the layout's foes draw under (clear of the view's numbers): the record's number past this.
pub const LAYOUT_MOBILE_BASE: u64 = 0x1A70_0000_0000;
/// src/net/wire.js FOE_SEQ_MAX and FOE_TYPE_MAX: a record's number and species past these are no foe's.
const FOE_SEQ_MAX: f64 = 1e9;
const FOE_TYPE_MAX: f64 = 65535.0;
/// How long a strike shows after the record's attack count moved (ms): the Attack's one-shot is latched by the
/// sprites' clock, so it need only be seen once.
const STRIKE_SHOWN_MS: f64 = 400.0;

/// One record as last heard.
#[derive(Clone, Debug, Default, PartialEq)]
struct Rec {
    t: Option<u16>,
    female: bool,
    feet: Option<[f64; 3]>,
    yaw: f64,
    health: Option<f64>,
    dead: bool,
    moving: bool,
    /// The attack count (`a`) and when it last moved.
    attacks: Option<f64>,
    struck_at: f64,
}

/// The server's layout foes in the dungeon shown.
#[derive(Debug, Default)]
pub struct LayoutFoes {
    recs: BTreeMap<u64, Rec>,
    /// The newest frame's number (`n`); an older one is stale.
    seq: Option<f64>,
}

fn num(r: &Value, k: &str) -> Option<f64> {
    r.get(k).and_then(Value::as_f64).filter(|v| v.is_finite())
}

impl LayoutFoes {
    /// Every record let go (a new dungeon, or the server no longer runs the room's foes).
    pub fn clear(&mut self) {
        *self = LayoutFoes::default();
    }

    /// One `foes` frame (`{ n?, full?, lc?, f: [records] }`) at `now` (ms): each record onto its puppet, another
    /// species at a number stood anew, and on a full frame (`full` 1, or one that counts the layout, `lc`) every
    /// record it does not name taken down. A frame older than the last is stale.
    pub fn apply(&mut self, data: &Value, now: f64) {
        let Some(list) = data.get("f").and_then(Value::as_array) else { return };
        if let Some(n) = num(data, "n") {
            if self.seq.is_some_and(|s| n <= s) {
                return;
            }
            self.seq = Some(n);
        }
        let full = num(data, "full") == Some(1.0) || num(data, "lc").is_some_and(|c| c >= 0.0 && c.fract() == 0.0);
        let mut listed = BTreeSet::new();
        for r in list {
            let Some(i) = num(r, "i").filter(|i| *i >= 0.0 && *i <= FOE_SEQ_MAX && i.fract() == 0.0) else {
                continue;
            };
            let i = i as u64;
            listed.insert(i);
            let t = num(r, "t").filter(|t| *t >= 0.0 && *t <= FOE_TYPE_MAX && t.fract() == 0.0).map(|t| t as u16);
            if t.is_some_and(|t| self.recs.get(&i).is_some_and(|f| f.t.is_some_and(|was| was != t))) {
                self.recs.remove(&i); // another species at this number stands anew
            }
            let f = self.recs.entry(i).or_insert_with(|| Rec { struck_at: f64::NEG_INFINITY, ..Rec::default() });
            if t.is_some() {
                f.t = t;
            }
            if let Some(x) = num(r, "x") {
                f.female = x == 1.0;
            }
            let feet = r.get("f").and_then(Value::as_array).filter(|a| a.len() == 3);
            if let Some(p) = feet.and_then(|a| Some([a[0].as_f64()?, a[1].as_f64()?, a[2].as_f64()?])) {
                f.feet = Some(p);
            }
            if let Some(y) = num(r, "y") {
                f.yaw = y;
            }
            if let Some(h) = num(r, "h").filter(|h| *h >= 0.0) {
                f.health = Some(h);
            }
            if let Some(d) = num(r, "d") {
                f.dead = d == 1.0;
            }
            if let Some(m) = num(r, "m") {
                f.moving = m == 1.0;
            }
            if let Some(a) = num(r, "a") {
                // a joiner latches the count it arrives with and replays nothing
                if f.attacks.is_some_and(|was| was != a) {
                    f.struck_at = now;
                }
                f.attacks = Some(a);
            }
        }
        if full {
            self.recs.retain(|i, _| listed.contains(i));
        }
    }

    /// The foes stood: a record with its species and its feet.
    fn stood(&self) -> impl Iterator<Item = (u64, &Rec, u16, [f64; 3])> {
        self.recs.iter().filter_map(|(&i, f)| Some((i, f, f.t?, f.feet?)))
    }

    /// The pool's tells for the foes stood: each the server's (GS_FOE_OWNER) by its number; a dead one at no health.
    pub fn tells(&self) -> Vec<FoeTells> {
        (self.stood())
            .map(|(i, f, _, _)| FoeTells {
                owner: GS_FOE_OWNER.to_string(),
                id: LAYOUT_MOBILE_BASE + i,
                health: if f.dead { Some(0.0) } else { f.health },
                ..FoeTells::default()
            })
            .collect()
    }

    /// The foes stood as mobiles at `now` (ms): walking while the server moves them, striking as its attack count
    /// moves, else standing. `living` leaves out the dead (the billboards draw no corpse here).
    // shortcut: a dead layout foe draws no corpse billboard (its body is the room's container, `corpse:N`); stand
    // the corpse picture once the mobiles' pass draws one.
    pub fn mobiles(&self, now: f64, living: bool) -> Vec<Mobile> {
        (self.stood())
            .filter(|(_, f, _, _)| !(living && f.dead))
            .map(|(i, f, t, feet)| {
                let anim = if now - f.struck_at < STRIKE_SHOWN_MS {
                    MobileAnim::Attack { roll: 1 }
                } else if f.moving {
                    MobileAnim::Move
                } else {
                    MobileAnim::Idle
                };
                Mobile {
                    id: LAYOUT_MOBILE_BASE + i,
                    kind: MobileKind::Monster { mobile_type: t, female: f.female },
                    anim,
                    feet: feet.map(|v| v as f32),
                    yaw: f.yaw as f32,
                }
            })
            .collect()
    }

    /// The record number of a pool foe's id, when it is one of these.
    pub fn number_of(id: u64) -> Option<u64> {
        id.checked_sub(LAYOUT_MOBILE_BASE).filter(|n| *n as f64 <= FOE_SEQ_MAX)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_record_stands_moves_strikes_and_dies_as_the_server_says() {
        let mut l = LayoutFoes::default();
        l.apply(
            &json!({ "n": 1, "f": [{ "i": 2, "t": 5, "f": [1, 0, 2], "h": 30, "a": 0 }, { "i": 3, "h": 4 }] }),
            0.0,
        );
        let m = l.mobiles(0.0, true);
        assert_eq!(m.len(), 1, "a record with no species or feet stands nothing");
        assert_eq!((m[0].id, m[0].anim), (LAYOUT_MOBILE_BASE + 2, MobileAnim::Idle));
        assert_eq!(LayoutFoes::number_of(m[0].id), Some(2));
        l.apply(&json!({ "n": 2, "f": [{ "i": 2, "m": 1, "a": 1, "f": [2, 0, 2] }] }), 100.0);
        let m = l.mobiles(200.0, true);
        assert_eq!((m[0].anim, m[0].feet[0]), (MobileAnim::Attack { roll: 1 }, 2.0));
        assert_eq!(l.mobiles(1_000.0, true)[0].anim, MobileAnim::Move);
        l.apply(&json!({ "n": 1, "f": [{ "i": 2, "d": 1 }] }), 300.0);
        assert!(!l.tells()[0].health.is_some_and(|h| h <= 0.0), "a stale frame is not the world");
        l.apply(&json!({ "n": 3, "f": [{ "i": 2, "d": 1 }] }), 300.0);
        assert_eq!(l.tells()[0].health, Some(0.0));
        assert!(l.mobiles(300.0, true).is_empty() && l.mobiles(300.0, false).len() == 1);
        l.apply(&json!({ "n": 4, "full": 1, "f": [] }), 400.0);
        assert!(l.tells().is_empty(), "a full frame takes down what it does not name");
    }
}
