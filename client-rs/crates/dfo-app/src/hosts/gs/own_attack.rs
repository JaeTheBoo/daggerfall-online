//! A page-owned foe's attack driver: src/characters/enemy/enemyAttack.js `EnemyAttack` (`update`) over the shared
//! weapon machine, with the laws of dfo-actors `enemy::attack` and the brain's blow fields (`ai.io`) of dfo-rulesd's
//! tactics brain. Its `hit` is the moment the blow lands: the host resolves it (hostCombat.js / dungeonContext.js
//! `resolveFoeMelee`), and for a foe the game server holds that is an ask (gsLedHost.js `swing`, `maul`).
//!
//! CLIENT-DECIDES: a page-hosted foe rolls when to swing (enemyAttack.js:67 attackRollPasses, :57 resetMeleeTimer).

use dfo_actors::ai::tells::AIMED_SHARE;
use dfo_actors::enemy::attack::{
    attack_roll_passes, reset_melee_timer, ATTACK_YAW_DEG, BLOW_SWING_LATE, BOW_SHOT_CHANCE,
};
use dfo_combat::swing::{MachineEvent, WeaponMachine, WeaponState, CLASSIC_UPDATE_INTERVAL};
use dfo_mobiles::anims::STRIKES;
use dfo_rulesd::ai::enemy_motor::{
    within_yaw, EnemyAi, CLASSIC_MELEE_DISTANCE_VS_AI, MAX_RANGED_DISTANCE, MELEE_DISTANCE, MIN_RANGED_DISTANCE,
};
use dfo_rulesd::ai::tactics_brain::Hold;
use dfo_sheet::dfrandom::DfRandom;

/// `EnemyAttack`: one foe's attack clock and machine.
pub struct FoeAttack {
    pub machine: WeaponMachine,
    pub live_speed: f64,
    pub player_level: f64,
    pub reflexes: f64,
    /// The foe has a bow attack (mobile flags, not the weapon), set by the scene.
    pub ranged_attack: bool,
    pub melee_timer: f64,
    classic_timer: f64,
    pub fired_ranged: bool,
    pub swing_seq: u32,
    held: bool,
    held_strike: WeaponState,
}

impl Default for FoeAttack {
    fn default() -> Self {
        FoeAttack {
            machine: WeaponMachine::new(false, false),
            live_speed: 50.0,
            player_level: 10.0,
            reflexes: 2.0,
            ranged_attack: false,
            melee_timer: 0.0,
            classic_timer: 0.0,
            fired_ranged: false,
            swing_seq: 0,
            held: false,
            held_strike: WeaponState::Idle,
        }
    }
}

impl FoeAttack {
    fn strike(rolls: &mut dyn FnMut() -> f64) -> WeaponState {
        let i = (rolls() * STRIKES.len() as f64).floor() as usize;
        WeaponState::from_name(STRIKES[i.min(STRIKES.len() - 1)]).unwrap_or(WeaponState::StrikeDown)
    }

    fn cut(&mut self, one_shot: bool) {
        if one_shot {
            self.machine.state = WeaponState::Idle;
            self.machine.acc = 0.0;
        }
    }

    fn timer(&mut self, rolls: &mut dyn FnMut() -> f64) {
        self.melee_timer = reset_melee_timer(self.player_level, self.reflexes, rolls());
    }

    /// `update(dt, ai, playerFeet, paused)`: the classic decisions, then the machine's step; its events. `now` is the
    /// tactics clock (`tacticsNow()`), `dfr` the shared DFRandom stream, `rolls` the driver's own die.
    #[allow(clippy::too_many_arguments)]
    pub fn update(
        &mut self,
        dt: f64,
        ai: &mut EnemyAi,
        player: [f64; 3],
        paused: bool,
        now: f64,
        dfr: &mut DfRandom,
        rolls: &mut dyn FnMut() -> f64,
    ) -> Vec<MachineEvent> {
        if paused {
            return self.machine.step(dt, self.live_speed, None);
        }
        self.melee_timer = (self.melee_timer - dt).max(0.0);
        let dist = ai.dist;
        self.classic_timer += dt;
        while self.classic_timer >= CLASSIC_UPDATE_INTERVAL {
            self.classic_timer -= CLASSIC_UPDATE_INTERVAL;
            let melee_pass = attack_roll_passes(self.live_speed, dfr.rand()) && self.melee_timer == 0.0;
            let one_shot = self.machine.state != WeaponState::Idle;
            let (dx, dz) = (player[0] - ai.feet[0], player[2] - ai.feet[2]);
            if ai.io.blow_shot.as_ref().is_some_and(|s| !s.fired) {
                if let Some(s) = ai.io.blow_shot.as_mut() {
                    s.fired = true;
                }
                self.cut(one_shot);
                let st = Self::strike(rolls);
                if self.machine.attack(st) {
                    self.fired_ranged = true;
                    self.swing_seq += 1;
                    self.held = false;
                    ai.io.shot += 1.0;
                }
                continue;
            }
            if ai.io.blow_wind {
                ai.io.blow_wind = false;
                self.cut(one_shot);
                let st = Self::strike(rolls);
                if self.machine.attack(st) {
                    self.fired_ranged = false;
                    self.swing_seq += 1;
                    self.held = true;
                    self.held_strike = st;
                }
                self.timer(rolls);
                continue;
            }
            if self.held && ai.io.blow_hold == Hold::Cancel {
                self.held = false;
                self.machine.state = WeaponState::Idle;
                self.machine.acc = 0.0;
            }
            if ai.io.blow_swing {
                ai.io.blow_swing = false;
                if ai.io.blow_at.is_some_and(|at| now - at > BLOW_SWING_LATE) {
                    ai.io.blow_verdict = None;
                    ai.io.blow_mult = None;
                    self.held = false;
                } else if self.held {
                    self.held = false;
                    self.machine.state = WeaponState::Idle;
                    self.machine.acc = 0.0;
                    self.machine.attack(self.held_strike);
                    ai.io.swung += 1.0;
                    self.timer(rolls);
                    continue;
                } else {
                    self.cut(one_shot);
                    let st = Self::strike(rolls);
                    if self.machine.attack(st) {
                        self.fired_ranged = false;
                        self.swing_seq += 1;
                        ai.io.swung += 1.0;
                    }
                    self.timer(rolls);
                    continue;
                }
            }
            if self.ranged_attack
                && ai.can_act
                && ai.in_sight
                && ai.detected
                && ai.give_up_timer > 0.0
                && dist > MIN_RANGED_DISTANCE
                && dist < MAX_RANGED_DISTANCE
            {
                if !one_shot
                    && within_yaw(ai.yaw, dx, dz, ATTACK_YAW_DEG)
                    && ai.io.shoot != Some(false)
                    && rolls() < BOW_SHOT_CHANCE
                {
                    if ai.io.aim_ready && rolls() < AIMED_SHARE {
                        ai.io.want_aimed = true;
                        continue;
                    }
                    let st = Self::strike(rolls);
                    if self.machine.attack(st) {
                        self.fired_ranged = true;
                        self.swing_seq += 1;
                        self.held = false;
                        ai.io.shot += 1.0;
                        ai.io.blow_shot = None;
                    }
                }
                continue;
            }
            if !melee_pass {
                continue;
            }
            let Some(known) = ai.last_known_target_pos else { continue };
            if !ai.in_sight || !within_yaw(ai.yaw, known[0] - ai.feet[0], known[2] - ai.feet[2], ATTACK_YAW_DEG) {
                continue;
            }
            let vs_ai = ai.armed_targeting && ai.target.as_ref().is_some_and(|t| !t.is_player);
            if dist > if vs_ai { CLASSIC_MELEE_DISTANCE_VS_AI } else { MELEE_DISTANCE } {
                continue;
            }
            if ai.io.strike == Some(false) {
                continue;
            }
            if !one_shot || self.fired_ranged {
                self.cut(one_shot);
                let st = Self::strike(rolls);
                if self.machine.attack(st) {
                    self.fired_ranged = false;
                    self.swing_seq += 1;
                    self.held = false;
                    ai.io.swung += 1.0;
                }
            }
            self.timer(rolls);
        }
        self.machine.step(dt, self.live_speed, None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_rulesd::ai::enemy_motor::EnemyOpts;

    #[test]
    fn a_foe_in_reach_and_sight_swings_and_its_blow_lands() {
        let mut ai = EnemyAi::new([1.0, 0.0, 0.0], 0.0, EnemyOpts::default());
        ai.dist = 1.0;
        ai.in_sight = true;
        ai.last_known_target_pos = Some([1.0, 0.0, 2.0]);
        let (mut a, mut dfr) = (FoeAttack::default(), DfRandom::default());
        let mut r = 0.3;
        let mut rolls = || {
            r = (r * 7.3_f64).fract();
            r
        };
        let hit = (0..600).any(|_| {
            a.update(1.0 / 60.0, &mut ai, [1.0, 0.0, 2.0], false, 0.0, &mut dfr, &mut rolls)
                .contains(&MachineEvent::Hit)
        });
        assert!(hit && a.swing_seq > 0 && ai.io.swung > 0.0);
    }
}
