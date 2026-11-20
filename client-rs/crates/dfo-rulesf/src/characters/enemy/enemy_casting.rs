//! A foe's cast once it is queued (`src/characters/enemy/enemyCasting.js` castEnemySpell): the silence gate, the
//! magicka spent, the point it is cast from, the sparkles, and which arm the spell takes (onto the caster, a blast at
//! the caster, or a missile). The engines it calls (applySpell, the blast, the missile, the sound) are the host's: this
//! answers the plan and the host carries it out.
//!
//! Already ported elsewhere: the ranged band (`MIN_RANGED_DISTANCE`, `MAX_RANGED_DISTANCE`) and the caster's decisions
//! in dfo-rulesd `ai::enemy_motor`; the spell picks (`pickRangedSpell`, `pickTouchSpell`) and the magicka tests in
//! dfo-actors `enemy::attack`. `clearPathToShootSpell` asks the motor's collider, which the host owns.
//!
//! The JS client casts for the foes it hosts (outside the game server's reach): the spell and its cost are the client's.

/// The arm a cast takes, by the spell's range type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CastArm {
    /// Range type 0 (CasterOnly): the spell lands on the caster (the server's served self-cast first, if it holds it).
    OnCaster,
    /// Range type 3 (AreaAroundCaster): a blast at the cast point, the caster left out.
    Blast,
    /// Every other range type: a missile from the cast point.
    Missile,
}

/// What the host does with a queued cast.
#[derive(Clone, Debug, PartialEq)]
pub struct CastPlan {
    /// The caster's magicka after the cost, or None when the cast is free (nothing spent).
    pub magicka: Option<f64>,
    /// Where the cast leaves from: the feet, raised to the body's centre.
    pub from: [f64; 3],
    /// Whether the magic sparkles show at the caster (not for range types 2 and 4).
    pub sparkles: bool,
    /// The arm the spell takes.
    pub arm: CastArm,
}

/// The facts of the caster `castEnemySpell` reads.
#[derive(Clone, Debug, PartialEq)]
pub struct Caster {
    /// The foe's feet.
    pub feet: [f64; 3],
    /// The motor's centre offset, if it has one.
    pub centre_offset: Option<f64>,
    /// The motor's height, if it has one (1.8 m otherwise).
    pub height: Option<f64>,
    /// The foe's magicka now (`undefined` reads as 0).
    pub magicka: Option<f64>,
}

/// `castEnemySpell(f, spell, { noSpellPointCost, silenceBlocksCast, calculateCastCost })`: None when silence blocks a
/// paid cast; else the plan. `cost` is the spell's price off the player's magic skills (calculateCastCost's `sp`).
pub fn cast_enemy_spell(free: bool, silenced: bool, caster: &Caster, cost: f64, range_type: i64) -> Option<CastPlan> {
    if !free && silenced {
        return None;
    }
    let magicka = (!free).then(|| dfo_motor::jsmath::max(0.0, caster.magicka.unwrap_or(0.0) - cost));
    let y = caster.feet[1] + caster.centre_offset.unwrap_or(caster.height.unwrap_or(1.8) / 2.0);
    let arm = match range_type {
        0 => CastArm::OnCaster,
        3 => CastArm::Blast,
        _ => CastArm::Missile,
    };
    Some(CastPlan {
        magicka,
        from: [caster.feet[0], y, caster.feet[2]],
        sparkles: range_type != 2 && range_type != 4,
        arm,
    })
}
