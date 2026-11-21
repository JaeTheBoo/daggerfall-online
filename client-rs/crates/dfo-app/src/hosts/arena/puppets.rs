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

    /// The puppets' wound-up blows, for the ground's telegraph pass.
    pub fn blows(&self) -> impl Iterator<Item = &SceneBlow> {
        self.pups.values().filter_map(|p| p.blow.as_ref())
    }
}
