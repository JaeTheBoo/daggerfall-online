//! The Warden's marked blows on this screen (`src/scenes/gate/gateArsenal.js` createGateArsenal): `judge`, the blow
//! weighed on me once an attack as it lands (the Chains, the Brand, the Torment, the Gaze), and `order`, the one thing
//! to do while it winds up. The shapes and the verdicts are dfo-events::gate::strike's; the texts and rims are
//! dfo-hosts::gate::arsenal's (repeated here as the order's words). Left out: `arsenalSeams` (the host's wiring).
//!
//! The struck player's own machine judges these blows (co-op's law): the client decides the damage it takes.

use dfo_events::gate::brain::{attack, attack_by_id, windup_of, AtkWord, Profile};
use dfo_events::gate::strike::{
    blow_of, brand_on, chain_holds, chain_pull, gaze_holds, is_marked_blow, marked_at, marked_me, marked_of,
    marked_verdict, torment_share, Blow,
};
use dfo_motor::jsmath;

/// `ARSENAL_TEXT`.
pub const TEXT_CHAINED: &str = "Chained! Run from him!";
pub const TEXT_BRANDED: &str = "Dagon's Brand is on you. Keep clear of the others!";
pub const TEXT_NEAR_BRAND: &str = "Dagon's Brand! Keep clear!";
pub const TEXT_TORMENT_ME: &str = "Shared Torment on you. Gather the others!";
pub const TEXT_TORMENT_ANON: &str = "Shared Torment! Stand in the gold!";
pub const TEXT_GAZE: &str = "Look away!";
/// `ARSENAL_TEXT.tormentOther(name)`.
pub fn text_torment_other(name: &str) -> String {
    format!("Shared Torment! Stand with {name}!")
}
/// The rims: the Gaze's, the Torment's, the Chains' past the break.
pub const GAZE_COLOR: [f64; 3] = [1.0, 0.97, 0.9];
pub const TORMENT_RIM: [f64; 3] = [1.0, 0.82, 0.3];
pub const CHAIN_FREE_RIM: [f64; 3] = [0.72, 0.95, 1.0];
/// A blow's last moment (ms).
const NOW_MS: f64 = 180.0;

/// What the arsenal reads from the court: my peer id, another's place and name by peer id, every other fighter's
/// place, and whether I only watch.
pub trait ArsenalDeps {
    fn me(&self) -> Option<String>;
    fn place_of(&self, id: &str) -> Option<[f64; 2]>;
    fn name_of(&self, _id: &str) -> Option<String> {
        None
    }
    fn others(&self) -> Vec<[f64; 2]>;
    fn watching(&self) -> bool {
        false
    }
}

/// The court's state as the arsenal reads it: his attack, the phase, whether he fell, and `wrath_set`: whether the
/// state carries a Wrath at all (`s.wrath != null`; any value, `false` and `0` included, stops the order).
#[derive(Clone, Debug, PartialEq)]
pub struct ArsenalState {
    pub atk: Option<AtkWord>,
    pub phase: f64,
    pub fell: bool,
    pub wrath_set: bool,
}

/// What a judge does to me: the court's strike (`land`, its blow) and the Chains' reel (`pull`, a push in metres a
/// second).
#[derive(Clone, Debug, PartialEq)]
pub enum ArsenalHit {
    Land(Blow),
    Pull([f64; 2]),
}

/// The order under the crosshair while a marked blow winds up.
#[derive(Clone, Debug, PartialEq)]
pub struct ArsenalOrder {
    pub name: &'static str,
    /// The wind-up's share, 0 to 1.
    pub t: f64,
    /// Its last moment.
    pub now: bool,
    pub color: Option<[f64; 3]>,
    pub order: String,
    /// The way out (or to turn), the court's frame.
    pub dir: Option<[f64; 2]>,
    /// The Chains alone: whether I stand past the break.
    pub free: Option<bool>,
}

/// One attack as it was marked: its number and its moment (NaN never equal, as the JS's ===).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Mark {
    i: f64,
    at: f64,
}
const NO_MARK: Mark = Mark { i: -1.0, at: f64::NAN };
fn same(m: Mark, atk: &AtkWord) -> bool {
    m.i == atk.i && m.at == atk.at
}

/// `createGateArsenal`'s state: the attack judged, the attack stung, when the Gaze last blinded me.
#[derive(Clone, Debug, PartialEq)]
pub struct GateArsenal {
    judged: Mark,
    stung: Mark,
    blind_at: f64,
    /// The motor's push decay the Chains' reel is figured against.
    pub pull_decay: f64,
}

impl GateArsenal {
    pub fn new(pull_decay: f64) -> Self {
        GateArsenal { judged: NO_MARK, stung: NO_MARK, blind_at: f64::NEG_INFINITY, pull_decay }
    }

    /// When the Gaze last blinded me.
    pub fn blind_at(&self) -> f64 {
        self.blind_at
    }

    /// `reset()`: a new fight, or out of the court.
    pub fn reset(&mut self) {
        self.judged = NO_MARK;
        self.stung = NO_MARK;
        self.blind_at = f64::NEG_INFINITY;
    }

    /// `at(atk, k, mine)`: where the k-th marked of `atk` stands on my screen.
    pub fn at(&self, d: &dyn ArsenalDeps, atk: &AtkWord, k: usize, mine: Option<[f64; 2]>) -> Option<[f64; 2]> {
        marked_at(atk, k, d.me().as_deref(), mine, &|id| d.place_of(id))
    }

    /// `judge(s, now, P, mine, yaw, standing)`: at the landing, the blow weighed on me once an attack.
    #[allow(clippy::too_many_arguments)]
    pub fn judge(
        &mut self,
        d: &dyn ArsenalDeps,
        s: Option<&ArsenalState>,
        now: f64,
        p: &Profile,
        mine: Option<[f64; 2]>,
        yaw: f64,
        standing: bool,
    ) -> Vec<ArsenalHit> {
        let mut out = Vec::new();
        let Some(atk) = s.and_then(|s| s.atk.as_ref()) else { return out };
        let Some(a) = attack_by_id(atk.a) else { return out };
        if !is_marked_blow(Some(a)) || same(self.judged, atk) {
            return out;
        }
        let v = marked_verdict(atk, now);
        if v == "wait" {
            return out;
        }
        self.judged = Mark { i: atk.i, at: atk.at };
        let Some([px, pz]) = mine else { return out };
        if v != "judge" || !standing || d.watching() {
            return out;
        }
        let me = d.me();
        let place_of = |id: &str| d.place_of(id);
        let Some(so) = blow_of(atk, p) else { return out };
        match a.key {
            "chains" => {
                if !marked_me(atk, me.as_deref()) || !chain_holds(atk, px, pz) {
                    return out;
                }
                out.push(ArsenalHit::Land(so));
                if let Some(v2) = chain_pull(atk, px, pz, self.pull_decay) {
                    out.push(ArsenalHit::Pull(v2));
                }
            }
            "brand" => {
                let b = brand_on(atk, me.as_deref(), px, pz, &place_of, p);
                let br = attack("brand");
                if b.self_ {
                    out.push(ArsenalHit::Land(Blow {
                        pct: br.self_pct.unwrap_or(f64::NAN) * p.dmg_x,
                        base: br.self_base.unwrap_or(f64::NAN) * p.dmg_x,
                        ..so.clone()
                    }));
                }
                if b.burst {
                    out.push(ArsenalHit::Land(so));
                }
            }
            "torment" => {
                let others: Vec<Option<[f64; 2]>> = d.others().into_iter().map(Some).collect();
                let k = torment_share(atk, me.as_deref(), px, pz, &place_of, &others, p);
                if k > 0.0 {
                    let l = p.line(a);
                    out.push(ArsenalHit::Land(Blow { pct: l.pct / k, base: l.base / k, ..so }));
                }
            }
            "gaze" if gaze_holds(atk.x, atk.z, px, pz, yaw) => {
                out.push(ArsenalHit::Land(so));
                self.blind_at = now;
            }
            _ => {}
        }
        out
    }

    /// `order(s, now, P, mine, yaw)`: while a marked blow winds up, the order for me, or None; and whether this call
    /// stung (a blow that names me, once an attack).
    pub fn order(
        &mut self,
        d: &dyn ArsenalDeps,
        s: Option<&ArsenalState>,
        now: f64,
        p: &Profile,
        mine: Option<[f64; 2]>,
        yaw: f64,
    ) -> (Option<ArsenalOrder>, bool) {
        let Some(st) = s else { return (None, false) };
        let Some(atk) = st.atk.as_ref() else { return (None, false) };
        let Some(a) = attack_by_id(atk.a) else { return (None, false) };
        let Some([px, pz]) = mine else { return (None, false) };
        if !is_marked_blow(Some(a)) || !atk.at.is_finite() || st.fell || st.wrath_set || d.watching() {
            return (None, false);
        }
        let w = windup_of(a, st.phase);
        if !(now >= atk.at - w && now < atk.at) {
            return (None, false);
        }
        let share = if w > 0.0 { ((now - (atk.at - w)) / w).clamp(0.0, 1.0) } else { 1.0 };
        let last = atk.at - now <= NOW_MS;
        let id = d.me();
        let mine_marked = marked_me(atk, id.as_deref());
        let mut stung = false;
        if mine_marked && !same(self.stung, atk) {
            self.stung = Mark { i: atk.i, at: atk.at };
            stung = true;
        }
        let name = p.line(a).name;
        let from = |x: f64, z: f64| [px - x, pz - z];
        let order =
            |color, text: String, dir| ArsenalOrder { name, t: share, now: last, color, order: text, dir, free: None };
        let o = match a.key {
            "chains" => {
                if !mine_marked {
                    return (None, stung);
                }
                let held = chain_holds(atk, px, pz);
                Some(ArsenalOrder {
                    free: Some(!held),
                    ..order((!held).then_some(CHAIN_FREE_RIM), TEXT_CHAINED.into(), Some(from(atk.x, atk.z)))
                })
            }
            "brand" => {
                let r = p.line(attack("brand")).r.unwrap_or(f64::NAN);
                if mine_marked {
                    let (mut near, mut nd) = (None, f64::INFINITY);
                    for o in d.others() {
                        let dd = jsmath::hypot2(o[0] - px, o[1] - pz);
                        if dd < nd {
                            nd = dd;
                            near = Some(o);
                        }
                    }
                    let dir = near.filter(|_| nd <= r + 2.0).map(|n| from(n[0], n[1]));
                    Some(order(None, TEXT_BRANDED.into(), dir))
                } else {
                    let n = marked_of(atk).len().max(atk.tg.len());
                    let hit = (0..n)
                        .filter_map(|k| self.at(d, atk, k, None))
                        .find(|q| jsmath::hypot2(px - q[0], pz - q[1]) <= r);
                    hit.map(|q| order(None, TEXT_NEAR_BRAND.into(), Some(from(q[0], q[1]))))
                }
            }
            "torment" => {
                if mine_marked {
                    Some(order(Some(TORMENT_RIM), TEXT_TORMENT_ME.into(), None))
                } else if let Some(c) = self.at(d, atk, 0, None) {
                    let who = marked_of(atk).first().filter(|s| !s.is_empty()).and_then(|id| d.name_of(id));
                    let r = p.line(attack("torment")).r.unwrap_or(f64::NAN);
                    let inside = jsmath::hypot2(px - c[0], pz - c[1]) <= r;
                    let text = match who.filter(|w| !w.is_empty()) {
                        Some(w) => text_torment_other(&w),
                        None => TEXT_TORMENT_ANON.into(),
                    };
                    Some(order(Some(TORMENT_RIM), text, (!inside).then(|| [c[0] - px, c[1] - pz])))
                } else {
                    None
                }
            }
            "gaze" => {
                let looking = gaze_holds(atk.x, atk.z, px, pz, yaw);
                Some(order(Some(GAZE_COLOR), TEXT_GAZE.into(), looking.then(|| from(atk.x, atk.z))))
            }
            _ => None,
        };
        (o, stung)
    }
}
