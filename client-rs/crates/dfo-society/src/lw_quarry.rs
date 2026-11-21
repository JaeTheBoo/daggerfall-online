//! A townsperson as a monster's quarry (`src/systems/livingWorld/quarry.js`): one on the street, not of the watch,
//! stands for the target machine as a body of their own, hunted by a hostile monster that fights hand to hand, and
//! struck down by its first landed blow, as Daggerfall Unity's civilian is by the player's.
//!
//! CLIENT-DECIDES: the blow that kills a townsperson is the client's (src/systems/livingWorld/quarry.js `hurtFromFoe`).

/// A townsperson's height for the target machine's eye and reach (m).
pub const QUARRY_HEIGHT: f64 = 1.8;

/// `QUARRY_BLOW()`: the blow a townsperson takes from a monster: one, whatever the monster would deal.
pub fn quarry_blow() -> f64 {
    1.0
}

/// `makeQuarry(person, struck)`: the body a townsperson stands as for the monsters. The feet are the host's to keep,
/// in the world's frame, each frame. The team is always `Civilian`.
#[derive(Clone, Debug, PartialEq)]
pub struct Quarry<P> {
    /// The street's walker.
    pub person: P,
    pub feet: [f64; 3],
    pub height: f64,
    pub centre_offset: f64,
    pub yaw: f64,
    pub health: f64,
    pub max_health: f64,
}

impl<P> Quarry<P> {
    pub fn new(person: P) -> Self {
        Quarry {
            person,
            feet: [0.0; 3],
            height: QUARRY_HEIGHT,
            centre_offset: QUARRY_HEIGHT / 2.0,
            yaw: 0.0,
            health: 1.0,
            max_health: 1.0,
        }
    }

    /// `hurtFromFoe(damage, dir, striker)`: a monster's landed blow; the first is death, whatever it dealt. Answers 1
    /// that once (the host's `struck(quarry, striker)` follows: the townsperson killed by another hand), else 0.
    pub fn hurt_from_foe(&mut self) -> f64 {
        if self.health <= 0.0 {
            return 0.0;
        }
        self.health = 0.0; // the target machine lets go of a body at no health
        1.0
    }
}
