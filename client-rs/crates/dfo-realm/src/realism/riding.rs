//! Roleplay & Realism's EnhancedRiding (`src/systems/roleplayRealism/rrRealism.js` RR_RIDING and its riding rules, `src/systems/roleplayRealism/rrRidingHost.js` the trample
//! and charge contacts). The terrain ring and the mount's look are dfo-motor's (ride.rs).
//!
//! CLIENT-DECIDES: the charge's blow (`rrChargeDamage`'s roll, src/systems/roleplayRealism/rrRidingHost.js:74) lands on a foe from this page, the
//! trample's crime is set here (`setCrime(CRIMES.Assault)`, src/systems/roleplayRealism/rrRidingHost.js:102) and the fatigue spent is this page's;
//! the game server would need the rider's speed and the walker's place to judge a trample and roll the charge.
//!
//! Full paths of the JS this module ports: `src/systems/roleplayRealism/rrRidingHost.js`.

use super::ModSwitches;
use dfo_motor::jsmath;
use serde_json::Value;

/// `RR_RIDING`'s values the client reads (the look's are ride.rs's).
pub const EXT_X: f64 = 0.06;
/// One of the table above, as the JS names it.
pub const EXT_W: f64 = 0.78;
/// One of the table above, as the JS names it.
pub const CHARGE_KNOCKBACK: f64 = 100.0;
/// One of the table above, as the JS names it.
pub const CHARGE_FATIGUE_MULTIPLIER: f64 = 15.0;
/// `RR_TRAMPLE_REACH`.
pub const RR_TRAMPLE_REACH: f64 = 0.9;
// shortcut: private copy of src/systems/statMods.js:FATIGUE_LOSS.Default and FATIGUE_DRAIN_SCALE, src/systems/riding.js:RIDING_VOLUME_SCALE,
// src/systems/soundClips.js:SOUND.Breton*Pain3 and src/systems/court.js:CRIMES.Assault, dedupe at merge.
const FATIGUE_LOSS_DEFAULT: f64 = 11.0;
const FATIGUE_DRAIN_SCALE: f64 = 0.75;
/// `RIDING_VOLUME_SCALE`.
pub const RIDING_VOLUME_SCALE: f64 = 0.6;
const BRETON_FEMALE_PAIN3: i64 = 45;
const BRETON_MALE_PAIN3: i64 = 392;
const CRIME_ASSAULT: i64 = 4;

/// `rrRidingOn()`.
pub fn rr_riding_on(rr: &ModSwitches) -> bool {
    rr.enabled() && rr.setting("EnhancedRiding.enhancedRiding") == Some(&Value::Bool(true))
}

/// `rrRidingSetting(key)`.
pub fn rr_riding_setting<'a>(rr: &'a ModSwitches, key: &str) -> Option<&'a Value> {
    rr.setting(&format!("EnhancedRiding.{key}"))
}

/// `rrCanRunRiding({ mode, riding, inTown, gallopingInTowns })`.
pub fn rr_can_run_riding(mode: &str, riding: bool, in_town: bool, galloping_in_towns: bool) -> bool {
    let in_town_no_gallop = in_town && !galloping_in_towns;
    !((mode == "Cart" || in_town_no_gallop) && riding)
}

/// `rrRidingInputLimits({ riding, mode })`: [negVertical, negHorizontal, posHorizontal].
pub fn rr_riding_input_limits(riding: bool, mode: &str) -> [f64; 3] {
    if !riding {
        return [1.0, 1.0, 1.0];
    }
    if mode == "Cart" {
        [0.2, 0.1, 0.1]
    } else {
        [0.5, 0.4, 0.4]
    }
}

/// `rrRidingNeckBand(yAdj)`: [u0, u1, v0, v1, widthTrim].
pub fn rr_riding_neck_band(y_adj: f64) -> [f64; 5] {
    [EXT_X, EXT_X + EXT_W, 0.8, 0.8 + y_adj / 100.0, 14.0]
}

/// `rrChargeDamage({ minBase, maxBase, agility, willpower, roll })`.
pub fn rr_charge_damage(min_base: f64, max_base: f64, agility: f64, willpower: f64, roll: f64) -> f64 {
    let mut d = min_base + (roll * (max_base + 1.0 - min_base)).floor();
    d += (agility / 10.0).trunc();
    d += (willpower / 10.0).trunc();
    d
}

/// `rrTrampleOutcome({ isGuard, female })`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TrampleOutcome {
    /// The JS record's `chargeGuard`.
    pub charge_guard: bool,
    /// The JS record's `spawnGuards`.
    pub spawn_guards: bool,
    /// The JS record's `blood`.
    pub blood: bool,
    /// The pain clip (SOUND index).
    pub clip: Option<i64>,
    /// CRIMES.Assault.
    pub crime: i64,
    /// The JS record's `remove`.
    pub remove: bool,
}

/// `rrTrampleOutcome`: a guard is charged, a civilian bleeds and cries; the crime is Assault either way.
pub fn rr_trample_outcome(is_guard: bool, female: bool) -> TrampleOutcome {
    if is_guard {
        TrampleOutcome {
            charge_guard: true,
            spawn_guards: false,
            blood: false,
            clip: None,
            crime: CRIME_ASSAULT,
            remove: true,
        }
    } else {
        let clip = if female { BRETON_FEMALE_PAIN3 } else { BRETON_MALE_PAIN3 };
        TrampleOutcome {
            charge_guard: false,
            spawn_guards: true,
            blood: true,
            clip: Some(clip),
            crime: CRIME_ASSAULT,
            remove: true,
        }
    }
}

/// A street walker near the rider.
#[derive(Clone, Debug, PartialEq)]
pub struct Walker {
    /// The JS record's `pos`.
    pub pos: Option<[f64; 3]>,
    /// The JS record's `trampled`.
    pub trampled: bool,
    /// The JS record's `guard`.
    pub guard: bool,
    /// The JS record's `female`.
    pub female: bool,
    /// The JS record's `facingYaw`.
    pub facing_yaw: Option<f64>,
}

/// A foe or a guard near the rider.
#[derive(Clone, Debug, PartialEq)]
pub struct Contact {
    /// The JS record's `feet`.
    pub feet: Option<[f64; 3]>,
    /// The JS record's `dead`.
    pub dead: bool,
    /// The JS record's `puppet`.
    pub puppet: bool,
    /// `pickpocketAttempted`: charged once.
    pub charged: bool,
    /// The JS record's `guard`.
    pub guard: bool,
}

/// The rider's reads for a charge.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rider {
    /// The JS record's `fatigue`.
    pub fatigue: f64,
    /// handToHandMinDamage / handToHandMaxDamage of the live Hand-to-Hand.
    pub h2h_min: f64,
    /// The JS record's `h2hMax`.
    pub h2h_max: f64,
    /// The JS record's `agility`.
    pub agility: f64,
    /// The JS record's `willpower`.
    pub willpower: f64,
}

/// What the contacts ask of the host, in order.
#[derive(Clone, Debug, PartialEq)]
pub enum RidingEvent {
    Blood {
        pos: [f64; 3],
        forward: [f64; 3],
    },
    Clip {
        clip: i64,
        volume: f64,
    },
    SpawnGuards,
    /// Stand a guard where the walker was, then charge it ([`RidingContacts::charge`]).
    SpawnCityGuard {
        walker: usize,
        pos: [f64; 3],
        yaw: f64,
        feet: [f64; 3],
    },
    Crime(i64),
    Retire(usize),
    /// A charge: the foe (index into the contacts), its knockback, the blow, the rider's fatigue after.
    Charge {
        foe: usize,
        direction: [f64; 3],
        damage: f64,
        guard: bool,
        fatigue: f64,
    },
}

/// `createRrRidingContacts`' state: where the feet were last frame.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RidingContacts {
    last_at: Option<[f64; 3]>,
}

fn forward(yaw: f64) -> [f64; 3] {
    [jsmath::sin(yaw), 0.0, jsmath::cos(yaw)]
}

impl RidingContacts {
    /// The frame's move direction: the feet's displacement on XZ, normalised; the look forward while standing.
    pub fn move_direction(&mut self, at: [f64; 3], yaw: f64) -> [f64; 3] {
        let prev = self.last_at.replace(at);
        let Some(p) = prev else { return forward(yaw) };
        let (dx, dz) = (at[0] - p[0], at[2] - p[2]);
        let len = jsmath::hypot2(dx, dz);
        if len > 1e-6 {
            [dx / len, 0.0, dz / len]
        } else {
            forward(yaw)
        }
    }

    /// `chargeFoe(f, direction)`: once a foe; the rider's fatigue spent and the blow rolled (`roll`).
    pub fn charge(
        rider: &mut Rider,
        foe: &mut Contact,
        index: usize,
        direction: [f64; 3],
        roll: f64,
    ) -> Option<RidingEvent> {
        if foe.charged {
            return None;
        }
        foe.charged = true;
        let cost = (FATIGUE_LOSS_DEFAULT * CHARGE_FATIGUE_MULTIPLIER * FATIGUE_DRAIN_SCALE).trunc();
        rider.fatigue = 0f64.max(rider.fatigue - cost);
        let damage = rr_charge_damage(rider.h2h_min, rider.h2h_max, rider.agility, rider.willpower, roll);
        Some(RidingEvent::Charge { foe: index, direction, damage, guard: foe.guard, fatigue: rider.fatigue })
    }

    /// `contacts()`: the frame's sweep - the walkers trampled (TrampleCivilians on), then each foe within reach charged.
    #[allow(clippy::too_many_arguments)]
    pub fn contacts(
        &mut self,
        feet: Option<[f64; 3]>,
        yaw: f64,
        trample: bool,
        walkers: &mut [Walker],
        foes: &mut [Contact],
        rider: &mut Rider,
        volume: f64,
        rolls: &mut dyn FnMut() -> f64,
    ) -> Vec<RidingEvent> {
        let mut out = Vec::new();
        let Some(at) = feet else { return out };
        let fwd = forward(yaw);
        let reach2 = RR_TRAMPLE_REACH * RR_TRAMPLE_REACH;
        if trample {
            for (i, w) in walkers.iter_mut().enumerate() {
                let Some(pos) = w.pos.filter(|_| !w.trampled) else { continue };
                let (dx, dz) = (pos[0] - at[0], pos[2] - at[2]);
                if dx * dx + dz * dz > reach2 {
                    continue;
                }
                let o = rr_trample_outcome(w.guard, w.female);
                if o.blood {
                    out.push(RidingEvent::Blood {
                        pos: [at[0] + fwd[0] * 2.0, at[1] + 1.0, at[2] + fwd[2] * 2.0],
                        forward: fwd,
                    });
                }
                if let Some(clip) = o.clip {
                    out.push(RidingEvent::Clip { clip, volume });
                }
                if o.spawn_guards {
                    out.push(RidingEvent::SpawnGuards);
                }
                if o.charge_guard {
                    out.push(RidingEvent::SpawnCityGuard {
                        walker: i,
                        pos,
                        yaw: w.facing_yaw.unwrap_or(yaw),
                        feet: at,
                    });
                }
                out.push(RidingEvent::Crime(o.crime));
                if o.remove {
                    w.trampled = true;
                    out.push(RidingEvent::Retire(i));
                }
            }
        }
        let mv = self.move_direction(at, yaw);
        for (i, f) in foes.iter_mut().enumerate() {
            if f.dead || f.puppet || f.charged {
                continue;
            }
            let Some(p) = f.feet else { continue };
            let (dx, dz) = (p[0] - at[0], p[2] - at[2]);
            if dx * dx + dz * dz > reach2 {
                continue;
            }
            if let Some(e) = Self::charge(rider, f, i, mv, rolls()) {
                out.push(e);
            }
        }
        out
    }
}
