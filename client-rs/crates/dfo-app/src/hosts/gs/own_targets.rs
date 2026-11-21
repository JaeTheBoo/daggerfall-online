//! A page-owned foe's classic target machine: src/characters/enemy/enemyTargets.js `runTargetMachine` over dfo-actors'
//! `get_targets` (the pure chain) and dfo-rulesd's motor (`can_see_target`, the foe's `EnemyAi`). The host steps it
//! as the motor's `senses.targeting` each frame.
//!
//! CLIENT-DECIDES: a page-hosted foe picks its target (enemyTargets.js:198 getTargets, as dfo-actors marks it).

use dfo_actors::enemy::targets::{get_targets, Candidate, Chooser, TargetOpts, Who};
use dfo_motor::collider::Collider;
use dfo_motor::motor::CAPSULE_HEIGHT;
use dfo_rulesd::ai::enemy_motor::{
    can_see_target, EnemyAi, Target, SENSES_INTERVAL_UNITS, SYSTEM_TIMER_UPDATES_DIVISOR,
};

/// What one pass answers: where the foe's target stands (None for none), and the foe its target should take in
/// turn (`targetSenses.ai.target = self`, :403-407), by its id, for the host to write.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TargetPass {
    pub at: Option<[f64; 3]>,
    pub recruit: Option<u64>,
}

/// One candidate as the machine reads it: the motor's target row and the chain's candidate, of the same body.
pub struct Cand {
    pub target: Target,
    pub chain: Candidate,
    /// That body's own target is empty (`targetSenses.ai.target === null`).
    pub targetless: bool,
}

/// `runTargetMachine(self, candidates, playerFeet, classicDt, opts)`. `me` is the chooser's chain row; its AI fields
/// are read off `ai`.
// shortcut: the arena's bout gate is not read (an own foe stands in no bout), and peers' sight is not tested for the
// spawn area (WORLD3's peer arm); read both when the pool stands bout fighters or a room shares its foes.
#[allow(clippy::too_many_arguments)]
pub fn run_target_machine(
    ai: &mut EnemyAi,
    me: &Chooser,
    cands: &[Cand],
    player_feet: Option<[f64; 3]>,
    classic_dt: f64,
    collider: &Collider,
    o: &TargetOpts,
) -> TargetPass {
    let mut out = TargetPass::default();
    ai.classic_target_update_timer += classic_dt / SYSTEM_TIMER_UPDATES_DIVISOR;
    if ai.target.as_ref().is_some_and(|t| t.dead) {
        ai.target = None;
    }
    if o.no_target_mode || !ai.is_hostile {
        if ai.target.as_ref().is_some_and(|t| t.is_player) {
            ai.target = None;
        }
        if ai.secondary_target.as_ref().is_some_and(|t| t.is_player) {
            ai.secondary_target = None;
        }
    }
    if ai.target.is_none() {
        ai.last_known_target_pos = None;
        ai.predicted_target_pos = None;
        ai.dist = 0.0;
        if let Some(s) = ai.secondary_target.clone().filter(|t| !t.dead) {
            ai.target = Some(s);
            // DFU's classic path begins the pursuit at the origin (EnemySenses.cs:347-349, secondaryTargetPos unset)
            if ai.saw_secondary_target {
                ai.last_known_target_pos = Some([0.0; 3]);
            }
            ai.aware_of_target_for_last_prediction = false;
        }
    }
    let no_cover = |_: [f64; 3], _: [f64; 3], _: f64| f64::INFINITY;
    let mut player_in_sight = false;
    if let (false, Some(p)) = (ai.would_be_spawned, player_feet) {
        let h = o.player_height;
        player_in_sight =
            can_see_target(collider, &no_cover, ai.feet, ai.yaw, ai.height, p, h, None, None, ai.sight_radius);
    }
    if ai.classic_target_update_timer > SENSES_INTERVAL_UNITS {
        ai.classic_target_update_timer = 0.0;
        if ai.would_be_spawned || player_in_sight {
            let chain: Vec<Candidate> = cands.iter().map(|c| c.chain.clone()).collect();
            let (feet, yaw, height, sight) = (ai.feet, ai.yaw, ai.height, ai.sight_radius);
            let mut see = |i: usize, tf: [f64; 3], th: f64, d: f64| {
                let _ = i;
                can_see_target(collider, &no_cover, feet, yaw, height, tf, th, None, Some(d), sight)
            };
            // the chooser's own AI is the motor's (`self.ai`)
            let mut me = me.clone();
            me.ai.is_hostile = ai.is_hostile;
            me.ai.feet = Some(feet);
            me.ai.height = Some(height);
            me.ai.would_be_spawned = ai.would_be_spawned;
            let got = get_targets(&me, &chain, player_feet, o, &mut see);
            ai.target = got.target.map(|i| match cands.get(i) {
                Some(c) => c.target.clone(),
                None => Target { is_player: true, ..Target::default() },
            });
            ai.saw_secondary_target = got.saw_secondary;
            ai.target_senses = ai.target.as_ref().filter(|t| !t.is_player).map(|t| t.id);
        }
        if ai.target.is_some() {
            if let Some(id) = ai.target_senses {
                out.recruit = cands.iter().find(|c| c.target.id == id && c.targetless).map(|c| c.target.id);
            }
        }
    }
    out.at = match ai.target.as_ref() {
        None => None,
        Some(t) if t.is_player => t.feet.or(player_feet),
        Some(t) => t.foe.map(|b| b.feet),
    };
    out
}

/// The local player as a chain candidate (`PLAYER_TARGET`).
pub fn player_cand(feet: Option<[f64; 3]>) -> Cand {
    Cand {
        target: Target { is_player: true, feet, height: Some(CAPSULE_HEIGHT), ..Target::default() },
        chain: Candidate::new(Who::LocalPlayer),
        targetless: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_rulesd::ai::enemy_motor::EnemyOpts;

    struct Flat;
    impl dfo_motor::terrain::HeightSource for Flat {
        fn height_at(&self, _x: f64, _z: f64) -> f64 {
            0.0
        }
    }

    #[test]
    fn a_hostile_foe_that_sees_the_player_takes_it_at_the_senses_interval() {
        let col = Collider::with_ground(Box::new(Flat));
        let mut ai = EnemyAi::new([0.0, 0.0, -3.0], 0.0, EnemyOpts::default());
        let me = Chooser::default();
        let p = Some([0.0, 0.0, 0.0]);
        let cands = [player_cand(p)];
        let o = TargetOpts::default();
        // the first pass only counts the timer up
        let first = run_target_machine(&mut ai, &me, &cands, p, 0.0, &col, &o);
        assert_eq!(first.at, None);
        let mut at = None;
        for _ in 0..200 {
            at = run_target_machine(&mut ai, &me, &cands, p, 0.0625, &col, &o).at.or(at);
        }
        assert_eq!(at, p, "the player is taken");
        assert!(ai.target.as_ref().is_some_and(|t| t.is_player));
    }
}
