//! The held-foe swing: the doors of src/scenes/gsLedHost.js that send a blow on a foe the game server holds for it to
//! roll (`struck`, `swing`, `maul`) and src/scenes/gsBlowHost.js `sendServedShot`. The page rolls nothing: it keeps the
//! swing for its verdict ([`super::blow::Blows`], [`super::maul::Mauls`]) and the frame goes up on the next step.
//!
//! The reach is src/scenes/dungeonContext.js's melee hit frame (`canSee` and `servedSwings`) through
//! src/combat/playerWeapon.js resolveHit's selection (`dfo_combat::reach::swing_targets`).

use std::collections::HashMap;

use dfo_combat::reach::{swing_targets, FoeView};
use serde_json::{json, Value};

use super::blow::{wire_key, Blows, SwingHand};
use super::maul::{Mauls, Struck};
use crate::hosts::combat::foes::FoePool;

/// A foe's capsule height (dungeonContext.js canSee: the foe's centre is mid-capsule).
pub const FOE_CAPSULE_HEIGHT: f64 = 1.8;
/// The half-angle of the view cone a foe must stand in, as a cosine.
// shortcut: inViewFn is the camera's frustum; a 45-degree cone off the camera's forward stands in until the camera
// hands its frustum to the hosts.
pub const IN_VIEW_COS: f64 = std::f64::consts::FRAC_1_SQRT_2;

/// The server's numbers of the foes it holds, by the pool's key (gsLedHost.js `f._gs`, `held`).
#[derive(Default)]
pub struct HeldSwings {
    held: HashMap<u64, u64>,
    /// Frames waiting for the socket, sent on the next step.
    pub queued: Vec<Value>,
}

impl HeldSwings {
    /// The led host's `Hold` (with the server's number) or `LetGo` word.
    pub fn hold(&mut self, key: u64, i: Option<u64>) {
        match i {
            Some(i) => _ = self.held.insert(key, i),
            None => _ = self.held.remove(&key),
        }
    }

    /// The server's number of a held foe.
    pub fn of(&self, key: u64) -> Option<u64> {
        self.held.get(&key).copied()
    }

    /// The room was left or the socket closed: nothing is held.
    pub fn forget(&mut self) {
        self.held.clear();
        self.queued.clear();
    }

    /// gsLedHost.js `struck`: my swing reached held foe `key` and rolled nothing; kept for its verdict, its `hit` goes
    /// up. Answers whether it went.
    // shortcut: a queued frame counts as taken by the socket (`send` answers true); the session's refusal is not
    // read back, so a refused frame still numbers its swing, which then lapses at SERVED_SWING_KEPT_MS.
    pub fn struck(&mut self, blows: &mut Blows, key: u64, now: f64, hand: SwingHand) -> bool {
        let Some(i) = self.of(key) else { return false };
        blows.keep(wire_key(i, true), now, hand);
        let q = &mut self.queued;
        blows.send(json!({ "t": "hit", "i": i, "xs": 1, "kind": "melee", "dmg": 0 }), &mut |f| {
            q.push(f.clone());
            true
        })
    }

    /// gsFoesHost.js `routeHit` for a layout foe the server runs (hosts3-gaps6): my swing on its number `i`, kept
    /// for its verdict and asked of the server (`hit`, `l<i>`).
    pub fn struck_layout(&mut self, blows: &mut Blows, i: u64, now: f64, hand: SwingHand) -> bool {
        blows.keep(wire_key(i, false), now, hand);
        let q = &mut self.queued;
        blows.send(json!({ "t": "hit", "i": i, "kind": "melee" }), &mut |f| {
            q.push(f.clone());
            true
        })
    }

    /// gsLedHost.js `swing`: a held foe's blow at my player came due; the server is asked to roll it.
    // shortcut: no foe brain or shaft in dfo-app calls this yet; the pool's foe AI (hostCombat.js) does once it
    // lands.
    #[allow(dead_code)]
    pub fn swing(&mut self, key: u64) -> bool {
        let Some(i) = self.of(key) else { return false };
        self.queued.push(json!({ "t": "swing", "i": i }));
        true
    }

    /// gsLedHost.js `maul`: my held foe `key`'s blow at another held foe `at` (or at the server's own foe) came due,
    /// or its shaft met it; the server's to roll (gsMaulHost.js `ask`).
    // shortcut: no foe brain or shaft in dfo-app calls this yet; the pool's foe AI (hostCombat.js) does once it
    // lands.
    #[allow(dead_code)]
    pub fn maul(&mut self, mauls: &mut Mauls, key: u64, at: Target, shaft: bool, now: f64) -> bool {
        let Some(i) = self.of(key) else { return false };
        let struck = match at {
            Target::Held(k) => match self.of(k) {
                Some(n) => Struck::Held(n),
                None => return false,
            },
            Target::Server { i, xs } => Struck::Server { i, xs },
        };
        self.queued.push(mauls.ask(i, struck, shaft, now));
        true
    }

    /// gsBlowHost.js `sendServedShot`: shot `n` went up with its frame; its shaft's verdict may come.
    pub fn shot(&mut self, blows: &mut Blows, frame: Value, n: u32) {
        blows.shot(n);
        self.queued.push(frame);
    }

    /// dungeonContext.js's melee hit frame: the held foes the press reaches from `eye` looking `fwd` (each of the pool
    /// standing and held), by resolveHit's selection. CLIENT-DECIDES: the reach is the page's; the blow's roll is the
    /// server's.
    // shortcut: no ray is cast (losClear true) and friendly protection is off; cast against the dungeon's collider
    // once the hosts read it.
    pub fn reached(&self, pool: &FoePool, eye: [f64; 3], fwd: [f64; 3]) -> Vec<u64> {
        // hosts3-gaps6: and the layout foes the server streams (its own, GS_FOE_OWNER's)
        let served =
            |k: &u64| self.held.contains_key(k) || pool.get(*k).is_some_and(|f| f.owner == dfo_wire::gs::GS_FOE_OWNER);
        let keys: Vec<u64> = pool.keys().into_iter().filter(served).collect();
        let views: Vec<FoeView> = keys
            .iter()
            .filter_map(|k| pool.get(*k))
            .map(|f| {
                let c = [f.feet[0], f.feet[1] + FOE_CAPSULE_HEIGHT / 2.0, f.feet[2]];
                let d = [c[0] - eye[0], c[1] - eye[1], c[2] - eye[2]];
                let dist = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
                let l = if dist > 0.0 { dist } else { 1.0 };
                let fl = (fwd[0] * fwd[0] + fwd[1] * fwd[1] + fwd[2] * fwd[2]).sqrt().max(1e-9);
                let cos = (d[0] * fwd[0] + d[1] * fwd[1] + d[2] * fwd[2]) / (l * fl);
                FoeView {
                    dead: f.dead,
                    has_entity: true,
                    puppet: true,
                    served: true,
                    dist,
                    in_view: dist == 0.0 || cos >= IN_VIEW_COS,
                    los_clear: true,
                    ..FoeView::default()
                }
            })
            .collect();
        swing_targets(&views, None, false).into_iter().filter(|s| s.served).map(|s| keys[s.index]).collect()
    }
}

/// src/systems/spellcast.js `PLAYER_ARROW_DOWN`, `PLAYER_ARROW_SIDE`: a player's shaft leaves the bow hand, this far
/// below the eye along the camera's up and to its side (DaggerfallMissile.cs GetAimPosition).
pub const PLAYER_ARROW_DOWN: f64 = 0.11;
pub const PLAYER_ARROW_SIDE: f64 = 0.15;

/// spellcast.js `playerArrowOrigin(eye, lookDir, flipHorizontal)`.
pub fn player_arrow_origin(eye: [f64; 3], dir: [f64; 3], flip: bool) -> [f64; 3] {
    let fl = (dir[0] * dir[0] + dir[1] * dir[1] + dir[2] * dir[2]).sqrt();
    let fl = if fl == 0.0 { 1.0 } else { fl };
    let f = [dir[0] / fl, dir[1] / fl, dir[2] / fl];
    let (mut rx, mut rz) = (f[2], -f[0]);
    let rl = rx.hypot(rz);
    if rl < 1e-6 {
        (rx, rz) = (1.0, 0.0);
    } else {
        (rx, rz) = (rx / rl, rz / rl);
    }
    let (ux, uy, uz) = (f[1] * rz, f[2] * rx - f[0] * rz, -f[1] * rx);
    let side = if flip { -PLAYER_ARROW_SIDE } else { PLAYER_ARROW_SIDE };
    [
        eye[0] - ux * PLAYER_ARROW_DOWN + rx * side,
        eye[1] - uy * PLAYER_ARROW_DOWN,
        eye[2] - uz * PLAYER_ARROW_DOWN + rz * side,
    ]
}

/// src/scenes/gsShots.js `gsShotOf(shaft, drawMs, count)`: a plain shaft's `shot` frame (no technique, not summoned,
/// the bow in the main hand).
pub fn shot_of(pos: [f64; 3], dir: [f64; 3], draw_ms: f64, count: u32, bow: Option<&Value>) -> Value {
    use dfo_wire::gs::{GS_SHOT_DRAW_MS_MAX, GS_SHOT_ID_MAX};
    let l = (dir[0] * dir[0] + dir[1] * dir[1] + dir[2] * dir[2]).sqrt();
    let l = if l == 0.0 { 1.0 } else { l };
    let mm = |v: f64| (v * 1000.0).round() / 1000.0;
    let tt = |v: f64| (v / l * 10000.0).round() / 10000.0;
    let field = |k: &str| bow.and_then(|b| b.get(k)).cloned().filter(|v| !v.is_null()).unwrap_or(json!(0));
    json!({
        "t": "shot",
        "n": ((f64::from(count) - 1.0) % GS_SHOT_ID_MAX) as u64 + 1,
        "o": [mm(pos[0]), mm(pos[1]), mm(pos[2])],
        "d": [tt(dir[0]), tt(dir[1]), tt(dir[2])],
        "dr": draw_ms.round().clamp(0.0, GS_SHOT_DRAW_MS_MAX) as u64,
        "w": [field("templateIndex"), field("material")],
    })
}

/// Whom a held foe's blow strikes.
#[allow(dead_code)] // shortcut: built by the held-foe brain once it lands (see `maul`)
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Target {
    /// Another held foe, by the pool's key.
    Held(u64),
    /// The server's own foe (`fo`).
    Server { i: u64, xs: bool },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_struck_held_foe_is_kept_and_its_hit_goes_up_numbered() {
        let (mut h, mut b) = (HeldSwings::default(), Blows::default());
        assert!(!h.struck(&mut b, 4, 0.0, SwingHand::default()), "not held");
        h.hold(4, Some(9));
        assert!(h.struck(&mut b, 4, 0.0, SwingHand::default()));
        assert_eq!(h.queued, vec![json!({ "t": "hit", "i": 9, "xs": 1, "kind": "melee", "dmg": 0, "bh": 1, "q": 1 })]);
        let v = b.verdict(&json!({ "t": "blow", "i": 9, "xs": 1, "d": 4, "q": 1 }), 1.0);
        assert!(matches!(v, Some(super::super::blow::Verdict::Played(_))));
        h.hold(4, None);
        assert!(!h.swing(4));
    }

    #[test]
    fn a_maul_asks_by_the_servers_numbers() {
        let (mut h, mut m) = (HeldSwings::default(), Mauls::default());
        h.hold(1, Some(5));
        h.hold(2, Some(6));
        assert!(h.maul(&mut m, 1, Target::Held(2), true, 0.0));
        assert!(!h.maul(&mut m, 1, Target::Held(3), false, 0.0), "the struck foe is not held");
        assert!(h.maul(&mut m, 1, Target::Server { i: 7, xs: false }, false, 0.0));
        assert!(h.swing(2));
        assert_eq!(
            h.queued,
            vec![
                json!({ "t": "swing", "i": 5, "at": 6, "sh": 1 }),
                json!({ "t": "swing", "i": 5, "fo": 7 }),
                json!({ "t": "swing", "i": 6 })
            ]
        );
    }

    #[test]
    fn the_press_reaches_a_held_foe_ahead_alone() {
        use crate::world::frame::FoeTells;
        use dfo_intent::{Mobile, MobileAnim, MobileKind};
        let kind = MobileKind::Monster { mobile_type: 7, female: false };
        let m = |id, x: f32| Mobile { id, kind, anim: MobileAnim::Idle, feet: [x, 0.0, 0.0], yaw: 0.0 };
        let mut pool = FoePool::default();
        let tells: Vec<FoeTells> =
            (1..=3).map(|id| FoeTells { owner: "a".into(), id, health: Some(5.0), ..Default::default() }).collect();
        pool.step(&tells, &[m(1, 1.5), m(2, -1.5), m(3, 1.0)]);
        let k = |id| pool.puppet_of("a", id as f64).unwrap();
        let mut h = HeldSwings::default();
        h.hold(k(1), Some(1));
        h.hold(k(2), Some(2));
        // 3 stands ahead but is not held: the page's own swing lands it
        assert_eq!(h.reached(&pool, [0.0, 0.9, 0.0], [1.0, 0.0, 0.0]), vec![k(1)]);
    }
}
