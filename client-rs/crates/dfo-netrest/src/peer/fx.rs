//! `src/net/peer/peerFx.js`: a blow, a hurt and a kill told on my pose (the sender), and a peer's played back on my
//! screen (the receiver) - each no faster than a blow can land, only near the peer's own feet, never replayed, and a
//! splash the foe's owner already drew not drawn twice. The mount look's beat (src/systems/horse/mountFx.js) and the
//! place's sound scope are the host's and are not ported; the receiver answers what to play.

use std::collections::HashMap;

use serde_json::{Map, Value};

use super::util::{finite, get, int_of, jnum, num};
use crate::js::jsmath::{hypot3, max, min};
use crate::js::round;

/// src/net/peer/peerFx.js `HIT_CLIP_FIRST`: soundClips Hit1.
pub const HIT_CLIP_FIRST: f64 = 108.0;
/// src/net/peer/peerFx.js `HIT_CLIP_LAST`: Hit5.
pub const HIT_CLIP_LAST: f64 = 112.0;
const U16: f64 = 65535.0;
const DEDUPE_M: f64 = 1.2;
const DEDUPE_S: f64 = 0.6;
const FX_DELAY_S: f64 = 0.18;
/// src/net/peer/peerFx.js `FX_MIN_GAP_S`: the least time between two plays of one peer's blows, or of its hurts.
pub const FX_MIN_GAP_S: f64 = 0.25;
/// src/net/peer/peerFx.js `PEER_POSE_EASE_M`: how far a peer's drawn feet may trail the pose that told its blow or kill.
pub const PEER_POSE_EASE_M: f64 = 8.0;
/// src/net/peer/peerFx.js `KILL_FX_SAY_M`: my kill is told within my own screen's kill draw (src/render/killFx.js KFX_FAR_M).
pub const KILL_FX_SAY_M: f64 = 45.0;
/// src/net/peer/peerFx.js `KILL_FX_PEER_M`: a peer's kill is believed within that and the ease.
pub const KILL_FX_PEER_M: f64 = KILL_FX_SAY_M + PEER_POSE_EASE_M;
/// src/net/peer/peerFx.js `BLOW_PEER_M`: a peer's blow is believed within its farthest shaft plus the ease (src/systems/spellcast.js arrow
/// flight over a missile's life at the fastest pierce technique - pinned by the fixture).
pub const BLOW_PEER_M: f64 = 440.0;
/// src/net/peer/peerFx.js `KILL_FX_RIDE_S`: a kill rides the poses this long (src/net/online.js GAP_MAX_MS / 1000).
pub const KILL_FX_RIDE_S: f64 = 1.0;

/// src/net/peer/peerFx.js `within`: is `a` within `m` metres of `b` - no `b`, never.
fn within(a: [f64; 3], b: Option<[f64; 3]>, m: f64) -> bool {
    b.is_some_and(|b| hypot3(a[0] - b[0], a[1] - b[1], a[2] - b[2]) <= m)
}

/// `Math.max(lo, Math.min(hi, x))`, NaN kept as the JS keeps it.
fn clamp(x: f64, lo: f64, hi: f64) -> f64 {
    max(lo, min(hi, x))
}

/// `!(a < b)`: true for a NaN, as the JS's gap tests read it.
fn not_lt(a: f64, b: f64) -> bool {
    a.partial_cmp(&b) != Some(std::cmp::Ordering::Less)
}

/// `(n + 1) % 65536 || 1`: a count that runs past 0.
fn bump(n: f64) -> f64 {
    let k = (n + 1.0) % (U16 + 1.0);
    if k == 0.0 || k.is_nan() {
        1.0
    } else {
        k
    }
}

/// src/net/peer/peerFx.js `isHurtClip`: is this one-shot the "a blow landed on me" ring.
pub fn is_hurt_clip(clip: f64, volume: f64, player_hit_volume: f64) -> bool {
    (HIT_CLIP_FIRST..=HIT_CLIP_LAST).contains(&clip) && volume == player_hit_volume
}

/// The sender: my blows, hurts and kill as my pose tells them (src/net/peer/peerFx.js's module record `mine`).
#[derive(Clone, Debug, PartialEq)]
pub struct MyFx {
    hk: f64,
    hp: Option<[f64; 3]>,
    hb: f64,
    hq: f64,
    hu: f64,
    uq: f64,
    xk: f64,
    xs: Option<[f64; 3]>,
    xp: Option<[f64; 3]>,
    xh: f64,
    xt: f64,
}

impl Default for MyFx {
    fn default() -> Self {
        Self {
            hk: 0.0,
            hp: None,
            hb: 0.0,
            hq: 0.0,
            hu: 0.0,
            uq: 0.0,
            xk: 0.0,
            xs: None,
            xp: None,
            xh: 18.0,
            xt: f64::NEG_INFINITY,
        }
    }
}

fn v3(p: [f64; 3]) -> Value {
    Value::Array(p.iter().map(|x| jnum(*x)).collect())
}

impl MyFx {
    /// Nothing told yet (src/net/peer/peerFx.js `_resetPeerFxForTests`).
    pub fn new() -> Self {
        Self::default()
    }

    /// src/net/peer/peerFx.js `noteMyBlow`: a blow of mine landed; `wire` is its place mapped to the wire's frame (None when the
    /// mapping gave nothing). `hit` is `(damage, maxHealth)` when the host knows them.
    pub fn note_my_blow(&mut self, wire: Option<&[f64]>, blood_index: f64, hit: Option<(f64, f64)>) {
        let Some(w) = wire.filter(|w| w.iter().all(|x| x.is_finite())) else { return };
        if w.len() < 3 {
            return; // the JS would read undefined into the place; a mapping answers three numbers
        }
        self.hk = bump(self.hk);
        self.hp = Some([w[0], w[1], w[2]]);
        self.hb = clamp(f64::from(crate::js::to_int32(blood_index)), 0.0, 63.0);
        let share = match hit {
            Some((damage, max_health)) if max_health > 0.0 => damage / max_health,
            _ => 0.25,
        };
        self.hq = clamp(round(share * 100.0), 0.0, 100.0);
    }

    /// src/net/peer/peerFx.js `noteMyHurt`: I was struck, `share` the blow's part of my health when known.
    pub fn note_my_hurt(&mut self, share: Option<f64>) {
        self.hu = bump(self.hu);
        self.uq = match share.filter(|s| s.is_finite()) {
            Some(s) => clamp(round(s * 100.0), 0.0, 100.0),
            None => 20.0,
        };
    }

    /// src/net/peer/peerFx.js `noteMyKill`: my kill where a body fell (`at`, `h` its height in metres), told while it fell within
    /// KILL_FX_SAY_M of my feet `from`; `now` in seconds. Answers whether it is told.
    pub fn note_my_kill(&mut self, at: &[f64], h: f64, from: Option<[f64; 3]>, now: f64) -> bool {
        if at.len() < 3 || !at.iter().all(|x| x.is_finite()) || !within([at[0], at[1], at[2]], from, KILL_FX_SAY_M) {
            return false;
        }
        self.xk = bump(self.xk);
        self.xs = Some([at[0], at[1], at[2]]);
        self.xp = None;
        self.xh = clamp(round((if h.is_finite() { h } else { 1.8 }) * 10.0), 1.0, 120.0);
        self.xt = now;
        true
    }

    /// src/net/peer/peerFx.js `poseFx`: the pose's fields, absent while their counts are 0. `to_wire` maps the kill's scene place
    /// to the wire's frame the first time a pose carries it; `now` in seconds.
    pub fn pose_fx(&mut self, to_wire: Option<&dyn Fn([f64; 3]) -> Option<Vec<f64>>>, now: f64) -> Value {
        let mut out = Map::new();
        if let (true, Some(hp)) = (self.hk != 0.0, self.hp) {
            out.insert("hk".into(), jnum(self.hk));
            out.insert("hp".into(), v3(hp));
            out.insert("hb".into(), jnum(self.hb));
            out.insert("hq".into(), jnum(self.hq));
        }
        if self.hu != 0.0 {
            out.insert("hu".into(), jnum(self.hu));
            out.insert("uq".into(), jnum(self.uq));
        }
        let rides = now - self.xt <= KILL_FX_RIDE_S;
        if self.xk == 0.0 || !rides {
            return Value::Object(out);
        }
        if let (None, Some(xs), Some(tw)) = (self.xp, self.xs, to_wire) {
            if let Some(w) = tw(xs).filter(|w| w.len() >= 3 && w.iter().all(|x| x.is_finite())) {
                self.xp = Some([w[0], w[1], w[2]]);
            }
        }
        if let Some(xp) = self.xp {
            out.insert("xk".into(), jnum(self.xk));
            out.insert("xp".into(), v3(xp));
            out.insert("xh".into(), jnum(self.xh));
        }
        Value::Object(out)
    }
}

/// The host's map from a wire place (and the pose's `fy`) to the scene's.
pub type ToScene = dyn Fn([f64; 3], Option<&Value>) -> Option<[f64; 3]>;

/// What the receiver plays when it is due (src/net/peer/peerFx.js `createPeerFxPlayer`'s queue).
#[derive(Clone, Debug, PartialEq)]
pub enum PeerFxPlay {
    /// A peer's blow: blood and a ring at `at`.
    Blow {
        /// Where, in the scene.
        at: [f64; 3],
        /// The blood's kind.
        blood_index: i32,
        /// The blow's part of the foe's health, 0..1.
        share: f64,
    },
    /// A peer struck: the same feedback on their own body.
    Hurt {
        /// Where, in the scene.
        at: [f64; 3],
        /// The blow's part of their health, 0..1.
        share: f64,
    },
    /// A peer's kill effect `kill` where the body fell, `h` its height (the host draws it if the viewer's choice
    /// shows it there).
    Kill {
        /// Where, in the scene.
        at: [f64; 3],
        /// The effect's id, from the peer's kit.
        kill: String,
        /// The body's height (m).
        h: f64,
    },
}

#[derive(Clone, Debug)]
struct Seen {
    hk: i32,
    hu: i32,
    xk: i32,
    tick: u64,
    bt: f64,
    ut: f64,
    kt: f64,
}

/// src/net/peer/peerFx.js `createPeerFxPlayer`: the receiver, one per screen.
#[derive(Clone, Debug, Default)]
pub struct PeerFxPlayer {
    seen: HashMap<String, Seen>,
    queue: Vec<(f64, PeerFxPlay)>,
    recent: Vec<(f64, [f64; 3])>,
    tick: u64,
    /// The ids whose hurt asked a flinch at once, in order (`play.flinch`), drained by the host.
    pub flinches: Vec<String>,
}

/// A pose's three-number place, or None.
fn place3(v: Option<&Value>) -> Option<[f64; 3]> {
    let a = v?.as_array()?;
    if a.len() != 3 {
        return None;
    }
    let p: Vec<f64> = a.iter().filter_map(|x| finite(Some(x))).collect();
    (p.len() == 3).then(|| [p[0], p[1], p[2]])
}

impl PeerFxPlayer {
    /// A receiver that has seen no one.
    pub fn new() -> Self {
        Self::default()
    }

    /// src/net/peer/peerFx.js `update`: one peer I can see this frame. `kill_look` is the kill effect the peer's kit wears (None:
    /// none), `to_scene` maps a wire place (and the pose's `fy`) to the scene; `now` in seconds. A peer seen for the
    /// first time (or again after a frame away) is only remembered.
    #[allow(clippy::too_many_arguments)] // the JS update's own arguments, with the host's doors passed in
    pub fn update(
        &mut self,
        id: &str,
        pose: Option<&Value>,
        feet: Option<[f64; 3]>,
        height: f64,
        kill_look: Option<&str>,
        to_scene: &ToScene,
        now: f64,
    ) {
        if pose.is_none_or(Value::is_null) || id.is_empty() {
            return;
        }
        let (hk, hu, xk) = (int_of(pose, "hk"), int_of(pose, "hu"), int_of(pose, "xk"));
        let tick = self.tick;
        let fresh = self.seen.get(id).is_none_or(|s| s.tick + 1 < tick);
        if fresh {
            let s = Seen { hk, hu, xk, tick, bt: f64::NEG_INFINITY, ut: f64::NEG_INFINITY, kt: f64::NEG_INFINITY };
            self.seen.insert(id.to_string(), s);
            return;
        }
        let Some(s) = self.seen.get_mut(id) else { return };
        s.tick = tick;
        let t = now;
        if xk != 0 && xk != s.xk {
            s.xk = xk;
            let xp = place3(get(pose, "xp"));
            let at = match (kill_look, xp) {
                (Some(_), Some(xp)) => to_scene(xp, None),
                _ => None,
            };
            if let (Some(at), Some(look)) = (at, kill_look) {
                if within(at, feet, KILL_FX_PEER_M) && not_lt(t - s.kt, FX_MIN_GAP_S) {
                    s.kt = t;
                    let h = max(1.0, f64::from(int_of(pose, "xh"))) / 10.0;
                    self.queue.push((t + FX_DELAY_S, PeerFxPlay::Kill { at, kill: look.into(), h }));
                }
            }
        }
        if hk != 0 && hk != s.hk {
            s.hk = hk;
            let at = place3(get(pose, "hp")).and_then(|hp| to_scene(hp, get(pose, "fy")));
            if let Some(at) = at {
                if within(at, feet, BLOW_PEER_M) && not_lt(t - s.bt, FX_MIN_GAP_S) {
                    s.bt = t;
                    let share = clamp(f64::from(int_of(pose, "hq")), 0.0, 100.0) / 100.0;
                    self.queue.push((t + FX_DELAY_S, PeerFxPlay::Blow { at, blood_index: int_of(pose, "hb"), share }));
                }
            }
        }
        if hu != 0 && hu != s.hu && not_lt(t - s.ut, FX_MIN_GAP_S) {
            s.hu = hu;
            s.ut = t;
            self.flinches.push(id.to_string());
            if let Some(f) = feet {
                let at = [f[0], f[1] + if height > 0.0 { height / 2.0 } else { 0.9 }, f[2]];
                let uq = match get(pose, "uq") {
                    None | Some(Value::Null) => 20,
                    v => crate::js::to_int32(num(v)),
                };
                let share = clamp(f64::from(uq), 0.0, 100.0) / 100.0;
                self.queue.push((t + FX_DELAY_S, PeerFxPlay::Hurt { at, share }));
            }
        }
    }

    /// src/net/peer/peerFx.js `forget`.
    pub fn forget(&mut self, id: &str) {
        self.seen.remove(id);
    }

    /// src/net/peer/peerFx.js `splashed`: a splash drawn here, for the dedupe; `now` in seconds.
    pub fn splashed(&mut self, pos: [f64; 3], now: f64) {
        self.recent.push((now, pos));
        if self.recent.len() > 32 {
            self.recent.remove(0);
        }
    }

    /// src/net/peer/peerFx.js `frame`: what is due now, in the order the JS plays it (newest queued first). A blow or hurt a
    /// recent splash already drew there is dropped; a kill never is.
    pub fn frame(&mut self, now: f64) -> Vec<PeerFxPlay> {
        self.tick += 1;
        let tick = self.tick;
        if self.seen.len() > 64 {
            self.seen.retain(|_, s| s.tick + 1 >= tick);
        }
        if self.queue.is_empty() {
            return vec![];
        }
        let t = now;
        while self.recent.first().is_some_and(|r| t - r.0 > DEDUPE_S + FX_DELAY_S) {
            self.recent.remove(0);
        }
        let mut out = Vec::new();
        let mut i = self.queue.len();
        while i > 0 {
            i -= 1;
            if self.queue[i].0 > t {
                continue;
            }
            let (_, q) = self.queue.remove(i);
            let at = match &q {
                PeerFxPlay::Kill { .. } => {
                    out.push(q);
                    continue;
                }
                PeerFxPlay::Blow { at, .. } | PeerFxPlay::Hurt { at, .. } => *at,
            };
            let dup = self.recent.iter().any(|(rt, p)| {
                t - rt <= DEDUPE_S + FX_DELAY_S && hypot3(p[0] - at[0], p[1] - at[1], p[2] - at[2]) <= DEDUPE_M
            });
            if !dup {
                out.push(q);
            }
        }
        out
    }
}
