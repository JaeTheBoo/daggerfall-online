//! `src/systems/blowTaken.js`: what a blow's target takes. Named multipliers read the target's state (a staggered
//! foe takes more, a revenant's adaptations less); their product scales the landed damage.

use serde_json::Value;

use crate::js::round;

/// A multiplier on what a blow's target takes: `(attacker, target, weapon, info) -> multiplier`, or None where the
/// JS's would throw.
pub type BlowTakenMod = Box<dyn Fn(&Value, &Value, &Value, &Value) -> Option<f64>>;

/// The registered multipliers, in the order they were first registered (a JS Map's).
#[derive(Default)]
pub struct BlowTaken {
    mods: Vec<(String, BlowTakenMod)>,
}

impl BlowTaken {
    /// `registerBlowTakenMod(name, fn)`: re-registering a name replaces it in place; None removes it.
    pub fn register(&mut self, name: &str, f: Option<BlowTakenMod>) {
        let at = self.mods.iter().position(|(n, _)| n == name);
        match (f, at) {
            (Some(f), Some(i)) => self.mods[i].1 = f,
            (Some(f), None) => self.mods.push((name.to_string(), f)),
            (None, Some(i)) => {
                drop(self.mods.remove(i));
            }
            (None, None) => {}
        }
    }
    /// `blowTakenScale`: the product of every multiplier; one that fails or answers no positive number counts 1.
    pub fn scale(&self, attacker: &Value, target: &Value, weapon: &Value, info: &Value) -> f64 {
        let mut k = 1.0;
        for (_, f) in &self.mods {
            if let Some(m) = f(attacker, target, weapon, info) {
                if m.is_finite() && m > 0.0 {
                    k *= m;
                }
            }
        }
        k
    }
    /// `blowTaken(damage, ...)`: a landed blow (over 0) stays at least 1; nothing landed stays nothing.
    pub fn taken(&self, damage: f64, attacker: &Value, target: &Value, weapon: &Value, info: &Value) -> f64 {
        if !(damage > 0.0) {
            return damage;
        }
        let k = self.scale(attacker, target, weapon, info);
        if k == 1.0 {
            damage
        } else {
            crate::js::jsmath::max(1.0, round(damage * k))
        }
    }
    /// `blowTakenNames`.
    pub fn names(&self) -> Vec<String> {
        self.mods.iter().map(|(n, _)| n.clone()).collect()
    }
}
