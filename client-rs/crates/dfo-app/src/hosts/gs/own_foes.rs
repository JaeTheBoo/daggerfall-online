//! The page's own foes: the pool whose brains this page runs (src/scenes/hostCombat.js's foe loop over a pool the page
//! stands, each foe an `EnemyAI` of src/characters/enemy/enemyMotor.js with src/ai/tactics.js's brain). A foe of this
//! pool is the page's to ask the game server to hold (gsLedHost.js `stand`, `f._gsOwn`); once held, its blows are the
//! server's to roll (gsMaulHost.js, gsLedHost.js `swing`).
//!
//! The motor and the brain are dfo-rulesd's (`ai::enemy_motor`, `ai::tactics_brain`), held to the JS by their
//! conformance runs; this pool only owns and steps them.
//!
//! CLIENT-DECIDES: the page-hosted foe's whole pursuit and its brain (enemyMotor.js:1622 `update`, tactics.js:497
//! `tacticsStep`), as dfo-rulesd marks them.

use dfo_motor::collider::Collider;
use dfo_rulesd::ai::enemy_motor::{Cx, EnemyAi, EnemyOpts, MotorHost};
use dfo_rulesd::ai::tactics_brain::TacticsBrain;

/// One foe this page runs.
pub struct OwnFoe {
    /// The pool's number for it (`pool.numberOf(f)`).
    pub n: u64,
    pub mobile_type: u16,
    pub ai: EnemyAi,
    /// The server's word on it: asked (`_gsAsk`), held (`_gsOwn` with `_gs`).
    pub asked: bool,
    pub held: Option<u64>,
}

/// The die and the live Speed one foe's motor reads (`EnemyAI` opts `rolls`, `liveSpeed`).
struct Host<'a> {
    roll: &'a mut dyn FnMut() -> f64,
    speed: f64,
}

impl MotorHost for Host<'_> {
    fn roll(&mut self) -> f64 {
        (self.roll)()
    }
    fn live_speed(&mut self) -> f64 {
        self.speed
    }
}

/// The page's own pool.
pub struct OwnFoes {
    pub foes: Vec<OwnFoe>,
    brain: TacticsBrain,
    next: u64,
    seed: u32,
}

impl Default for OwnFoes {
    fn default() -> Self {
        let mut s = 0x6d2b_79f5u32;
        let rng = Box::new(move || {
            s ^= s << 13;
            s ^= s >> 17;
            s ^= s << 5;
            f64::from(s) / (f64::from(u32::MAX) + 1.0)
        });
        OwnFoes { foes: Vec::new(), brain: TacticsBrain::new(true, rng), next: 0, seed: 0x9e37_79b9 }
    }
}

impl OwnFoes {
    /// A foe stands in the pool (`pool.add`): its number, the next free one.
    pub fn stand(&mut self, mobile_type: u16, feet: [f64; 3], yaw: f64, opts: EnemyOpts) -> u64 {
        self.next += 1;
        let mut ai = EnemyAi::new(feet, yaw, EnemyOpts { mobile_id: i64::from(mobile_type), ..opts });
        ai.id = self.next;
        self.foes.push(OwnFoe { n: self.next, mobile_type, ai, asked: false, held: None });
        self.next
    }

    /// The foe as the led host reads it (`ledEligible`, the `stand` ask's fields): a plain foe of this page's, of a
    /// kind the server holds (gsLedHost.js `ledKind`: no companion, no marks, no champion).
    // shortcut: every own foe stands plain (no sheet marks, grant, terms or revenant), male and hostile; carry the
    // entity's sheet once the spawn hands one.
    pub fn led_foe(&self, n: u64) -> Option<dfo_net::gs_hosts::led::LedFoe> {
        let f = self.foes.iter().find(|f| f.n == n)?;
        Some(dfo_net::gs_hosts::led::LedFoe {
            number: n as i64,
            mobile: f64::from(f.mobile_type),
            feet: f.ai.feet,
            yaw: Some(f.ai.yaw),
            kind: true,
            peaceful: !f.ai.is_hostile,
            health: 1.0,
            body_unset: true,
            ..Default::default()
        })
    }

    /// One frame of every foe (hostCombat.js's loop: `f.ai.update(dt, playerFeet, senses)`). A foe the server holds
    /// is stepped too: the JS page keeps running its brain, and only its blows' rolls are the server's.
    // shortcut: no senses context (stealth, concealment, the classic target machine) and the default live Speed; the
    // host's reads come in as the pool learns them.
    pub fn step(&mut self, collider: &Collider, dt: f64, player: [f64; 3]) {
        let seed = &mut self.seed;
        let mut roll = || {
            *seed ^= *seed << 13;
            *seed ^= *seed >> 17;
            *seed ^= *seed << 5;
            f64::from(*seed) / (f64::from(u32::MAX) + 1.0)
        };
        for f in self.foes.iter_mut() {
            let mut host = Host { roll: &mut roll, speed: 50.0 };
            let mut cx = Cx { collider, host: &mut host };
            f.ai.update(&mut cx, &mut self.brain, dt, player, None, false, false);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Flat;
    impl dfo_motor::terrain::HeightSource for Flat {
        fn height_at(&self, _x: f64, _z: f64) -> f64 {
            0.0
        }
    }

    #[test]
    fn an_own_foe_steps_on_the_level() {
        let col = Collider::with_ground(Box::new(Flat));
        let mut pool = OwnFoes::default();
        let n = pool.stand(7, [6.0, 0.0, 0.0], 0.0, EnemyOpts::default());
        assert_eq!(n, 1);
        for _ in 0..120 {
            pool.step(&col, 1.0 / 60.0, [0.0, 0.0, 0.0]);
        }
        let f = &pool.foes[0].ai;
        assert!(f.feet[0] < 6.0, "a hostile foe closes on the player: {:?}", f.feet);
    }
}
