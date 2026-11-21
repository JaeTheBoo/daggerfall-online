//! The relay's AI fighters stood on the floor (src/scenes/arena/arenaBouts.js spawnPuppet, relayFrame, the `atk` word):
//! each a mobile of its kind on the relay's walk, facing its way or its blow, swinging at a telegraphed blow's landing,
//! its blow's mark laid on the sand. The relay decides every blow; a puppet only shows it.

use std::collections::HashMap;

use dfo_actors::ai::foe_blows::make_blow;
use dfo_arena::duel::arena_law::ArenaOut;
use dfo_arena::duel::arena_link::{walk_at, walk_done};
use dfo_intent::{Mobile, MobileAnim, MobileKind};

use super::relay_bout::RelayBout;
use crate::world::telegraph::SceneBlow;

/// arenaBouts.js LEAVE_AFTER_MS: the fighters stand this long after the bout is done.
pub const LEAVE_AFTER_MS: f64 = 2500.0;
/// How long a swing's attack animation is held before the puppet stands again.
const SWING_MS: f64 = 600.0;
/// The puppets' mobile ids, past the world's own.
const PUPPET_ID: u64 = 0x00A2_E000_0000;

struct Pup {
    id: u64,
    mobile: u16,
    female: bool,
    feet: [f64; 3],
    yaw: f64,
    moving: bool,
    out: bool,
    swing_at: Option<f64>,
    swung_at: f64,
    swings: i32,
    blow: Option<SceneBlow>,
    elite: bool,
}

#[derive(Default)]
pub struct Puppets {
    pups: HashMap<String, Pup>,
    done_at: Option<f64>,
}

impl Puppets {
    /// One frame of the bout `b` at `now`, the floor's sand at `centre`; `atk` this frame's blows told; `female` a
    /// fighter's billing (index, mobile).
    pub fn frame(
        &mut self,
        b: Option<&RelayBout>,
        atk: &[ArenaOut],
        now: f64,
        centre: [f64; 3],
        female: &dyn Fn(i64, i64) -> bool,
    ) {
        let Some(m) = b.and_then(|b| b.mirror.as_ref().map(|m| (b, m))) else {
            self.pups.clear();
            self.done_at = None;
            return;
        };
        let (b, m) = m;
        let off = b.off();
        // spawnPuppet: each AI fighter at its walk's start, else the sand's centre, facing the centre
        for a in &m.ai {
            if self.pups.contains_key(&a.id) {
                continue;
            }
            let feet = match b.walks.get(&a.id) {
                Some(mv) => [mv.x, centre[1], mv.z],
                None => centre,
            };
            let yaw = (centre[0] - feet[0]).atan2(centre[2] - feet[2]);
            self.pups.insert(
                a.id.clone(),
                Pup {
                    id: PUPPET_ID + a.i.max(0) as u64,
                    mobile: a.mobile.clamp(0, i64::from(u16::MAX)) as u16,
                    female: female(a.i, a.mobile),
                    feet,
                    yaw,
                    moving: false,
                    out: false,
                    swing_at: None,
                    swung_at: f64::NEG_INFINITY,
                    swings: 0,
                    blow: None,
                    // spawnPuppet: a ladder champion stands as the elite the relay runs it as
                    elite: b.ask.next.as_ref().is_some_and(|n| n.champion) && m.b.kind == "pve",
                },
            );
        }
        for w in atk {
            let ArenaOut::Atk { i, at, x, z, s, yw, ox, oz, .. } = w else { continue };
            let Some(p) = self.pups.get_mut(i) else { continue };
            if s.is_none() {
                (p.swung_at, p.swings) = (now, p.swings + 1);
            }
            p.yaw = (x - p.feet[0]).atan2(z - p.feet[2]);
            let (Some(s), Some(yw), Some(ox), Some(oz)) = (s, yw, ox, oz) else { continue };
            // relayLandLocal: the relay's moment on this screen's clock, within the shape's wind-up from now
            let Some(shape) = dfo_actors::ai::tells::blow(s) else { continue };
            let wind = shape.windup * 1000.0;
            let land = if at.is_finite() { now.max((now + wind).min(at - off)) } else { now + wind };
            let start = land / 1000.0 - shape.windup;
            p.blow = make_blow(s, [*ox, p.feet[1], *oz], *yw, start, None, "poise", None).map(|mut blow| {
                blow.sand = true;
                SceneBlow { blow, held: None }
            });
            p.swing_at = Some(land);
        }
        for (id, p) in &mut self.pups {
            if p.swing_at.is_some_and(|at| now >= at) {
                p.swing_at = None;
                (p.swung_at, p.swings) = (now, p.swings + 1);
            }
            if p.blow.as_ref().is_some_and(|sb| now / 1000.0 > sb.blow.land + 0.5) {
                p.blow = None;
            }
            if let Some(mv) = b.walks.get(id) {
                let [x, z] = walk_at(mv, now, off);
                (p.feet[0], p.feet[2]) = (x, z);
                p.moving = !walk_done(mv, now, off);
                if p.moving {
                    p.yaw = (mv.tx - mv.x).atan2(mv.tz - mv.z);
                }
            }
            p.out = m.b.fighters.iter().any(|f| &f.id == id && f.out.is_some());
            if p.out {
                p.moving = false;
            }
        }
        // the bout done: the fighters stand LEAVE_AFTER_MS, then go
        if m.b.phase == "done" {
            let at = *self.done_at.get_or_insert(now);
            if now - at >= LEAVE_AFTER_MS {
                self.pups.clear();
            }
        }
    }

    /// The puppets as the window's mobiles.
    pub fn mobiles(&self, now: f64) -> Vec<Mobile> {
        self.pups
            .values()
            .map(|p| Mobile {
                id: p.id,
                kind: MobileKind::Monster { mobile_type: p.mobile, female: p.female },
                anim: if now - p.swung_at < SWING_MS && !p.out {
                    // a new roll each swing, so the same blow again starts its animation again
                    MobileAnim::Attack { roll: 1 + p.swings.rem_euclid(100) }
                } else if p.moving {
                    MobileAnim::Move
                } else {
                    MobileAnim::Idle
                },
                feet: p.feet.map(|v| v as f32),
                yaw: p.yaw as f32,
            })
            .collect()
    }

    /// A fighter's feet on the sand, about `centre` (throwAt's `C.fighters.get(id)?.ai?.feet`).
    pub fn feet_of(&self, id: &str, centre: [f64; 3]) -> Option<[f64; 2]> {
        self.pups.get(id).map(|p| [p.feet[0] - centre[0], p.feet[2] - centre[2]])
    }

    /// The champions' ids, grown by eliteSize and glowing as elites.
    pub fn elites(&self) -> impl Iterator<Item = u64> + '_ {
        self.pups.values().filter(|p| p.elite).map(|p| p.id)
    }

    /// The puppets' wound-up blows, for the ground's telegraph pass.
    pub fn blows(&self) -> impl Iterator<Item = &SceneBlow> {
        self.pups.values().filter_map(|p| p.blow.as_ref())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hosts::arena::relay_bout::RelayAsk;
    use dfo_arena::duel::arena_law::{ArenaSt, Walk};

    fn bout() -> RelayBout {
        let f = |id: &str, side, ai, mobile| {
            (
                id.to_string(),
                id.to_string(),
                side,
                100,
                100,
                String::new(),
                ai,
                mobile,
                50,
                String::new(),
                String::new(),
            )
        };
        let st = ArenaOut::St(ArenaSt {
            o: "b1".into(),
            kind: "pve".into(),
            ph: "fight".into(),
            pa: 0.0,
            fa: Some(0.0),
            lim: 180_000.0,
            f: vec![f("p0", 0, 0, 0), f("a0", 1, 1, 7)],
            me: "p0".into(),
            sp: 0,
            h: None,
            u: None,
            tier: None,
            bout: None,
            res: None,
        });
        let mut b = RelayBout::start(RelayAsk { o: "b1".into(), ..RelayAsk::default() });
        b.word(&st, 0.0, None, &|_, _| None).expect("the state");
        b
    }

    #[test]
    fn a_puppet_walks_the_relays_walk_and_swings_at_its_blows_landing() {
        let mut b = bout();
        let mv = Walk { i: "a0".into(), x: 0.0, z: 0.0, tx: 10.0, tz: 0.0, v: 2.0, at: 0.0 };
        b.word(&ArenaOut::Mv(mv), 0.0, None, &|_, _| None);
        let mut p = Puppets::default();
        let no = |_: i64, _: i64| false;
        p.frame(Some(&b), &[], 0.0, [0.0; 3], &no);
        p.frame(Some(&b), &[], 2500.0, [0.0; 3], &no);
        let m = p.mobiles(2500.0)[0];
        assert_eq!((m.feet[0], m.anim), (5.0, MobileAnim::Move), "2 m/s for 2.5 s");
        p.frame(Some(&b), &[], 6000.0, [0.0; 3], &no);
        assert_eq!(p.mobiles(6000.0)[0].anim, MobileAnim::Idle, "the walk done");
        // a telegraphed lunge told at 6000, landing at 6300 on the relay's clock: inside its 0.7 s wind-up
        let atk = ArenaOut::Atk {
            i: "a0".into(),
            at: 6300.0,
            x: 12.0,
            z: 0.0,
            tg: "p0".into(),
            s: Some("lunge".into()),
            yw: Some(1.0),
            ox: Some(10.0),
            oz: Some(0.0),
        };
        p.frame(Some(&b), &[atk], 6000.0, [0.0; 3], &no);
        let blow = &p.blows().next().expect("the mark laid").blow;
        assert!((blow.land - 6.3).abs() < 1e-9, "the mark lands at the relay's moment");
        assert_eq!(p.mobiles(6200.0)[0].anim, MobileAnim::Idle, "no swing before the landing");
        p.frame(Some(&b), &[], 6300.0, [0.0; 3], &no);
        assert!(matches!(p.mobiles(6300.0)[0].anim, MobileAnim::Attack { .. }), "the swing at the landing");
        assert_eq!(p.elites().count(), 0, "no champion's step asked");
    }
}
