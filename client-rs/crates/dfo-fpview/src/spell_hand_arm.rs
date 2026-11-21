//! The Morrowind arm's spell hand (src/combat/twoHands/spellHandArm.js): which arm a readied spell or a cast borrows
//! from another clip, the stance a spell in the free hand keeps, and a group's clip held on its own clock.
//!
//! The arm always draws its weapon in the right hand, so the spell hand is the left arm: readied, the left arm takes
//! the Spell stance's idle; casting, the right arm takes the weapon stance's idle.

use std::collections::HashMap;

/// The arm a readied spell poses (0 L) and the one a cast leaves to the weapon's idle (1 R).
pub const SPELL_ARM: usize = 0;
pub const WEAPON_ARM: usize = 1;

/// The spell hand's composition: the arm posed from another clip, the clip, and the carry key.
#[derive(Clone, Debug, PartialEq)]
pub struct SpellHandLimbs<C> {
    pub side: usize,
    pub clip: C,
    pub mirror: bool,
    pub key: &'static str,
}

/// spellHandLimbs: casting, the right arm the weapon's idle; a spell readied, the left arm the Spell stance's idle;
/// None where the rig carries no such group or neither holds.
pub fn spell_hand_limbs<C>(
    casting: bool,
    ready: bool,
    weapon_idle: Option<C>,
    spell_idle: Option<C>,
) -> Option<SpellHandLimbs<C>> {
    if casting {
        return weapon_idle.map(|clip| SpellHandLimbs { side: WEAPON_ARM, clip, mirror: false, key: "spellhand:cast" });
    }
    if ready {
        return spell_idle.map(|clip| SpellHandLimbs { side: SPELL_ARM, clip, mirror: false, key: "spellhand:ready" });
    }
    None
}

/// What the arm does as the rig says a spell is readied in the free hand (spellHandStanceStep).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpellStanceStep {
    Wait,
    AfterCast,
    Drop,
    Keep,
}

/// The arm's upper-body section, as spellHandStanceStep reads it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UpperSection {
    Equipping,
    Unequipping,
    Casting,
    Other,
}

/// spellHandStanceStep: wait under an equip or an unequip, finish a cast, drop a Spell stance that stands, else keep.
pub fn spell_hand_stance_step(upper: UpperSection, spell_ready: bool) -> SpellStanceStep {
    match upper {
        UpperSection::Equipping | UpperSection::Unequipping => SpellStanceStep::Wait,
        UpperSection::Casting => SpellStanceStep::AfterCast,
        _ if spell_ready => SpellStanceStep::Drop,
        _ => SpellStanceStep::Keep,
    }
}

/// drawsIntoSpellHand: a weapon drawn with the spell kept takes the spell into the free hand.
pub fn draws_into_spell_hand(spell_hand: bool, spell_ready: bool, casting: bool) -> bool {
    spell_hand && spell_ready && !casting
}

/// createHeldClips: each rig's groups, each held on its own loop clock from its first frame. `S` is the picked clip's
/// state (its source and clock); a rig is keyed by an id the host gives it (a rebuilt rig is a new id).
pub struct HeldClips<S> {
    memo: HashMap<u64, HashMap<String, Option<S>>>,
}

impl<S> Default for HeldClips<S> {
    fn default() -> Self {
        HeldClips { memo: HashMap::new() }
    }
}

impl<S> HeldClips<S> {
    /// The group's held clip on rig `rig`, advanced by `dt` (`step`) when dt > 0; `pick` is asked once per group.
    /// None where the rig's sources carry no such group.
    pub fn clip(
        &mut self,
        rig: u64,
        group: &str,
        dt: f64,
        pick: impl FnOnce() -> Option<S>,
        step: impl FnOnce(&mut S, f64),
    ) -> Option<&S> {
        if group.is_empty() {
            return None;
        }
        let m = self.memo.entry(rig).or_default();
        let p = m.entry(group.to_string()).or_insert_with(pick).as_mut()?;
        if dt > 0.0 {
            step(p, dt);
        }
        Some(p)
    }

    /// Forget a rig (the JS's WeakMap lets a dropped rig go).
    pub fn forget(&mut self, rig: u64) {
        self.memo.remove(&rig);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn held_clips_pick_once_and_step_on_their_own_clock() {
        let mut h: HeldClips<f64> = HeldClips::default();
        let mut picks = 0;
        for _ in 0..3 {
            h.clip(
                1,
                "idlespell",
                0.5,
                || {
                    picks += 1;
                    Some(0.0)
                },
                |t, dt| *t += dt,
            );
        }
        assert_eq!(picks, 1);
        assert_eq!(h.clip(1, "idlespell", 0.0, || None, |_, _| {}), Some(&1.5));
        assert_eq!(h.clip(1, "none", 1.0, || None, |t: &mut f64, dt| *t += dt), None);
        assert_eq!(h.clip(1, "", 1.0, || Some(9.0), |_, _| {}), None);
    }
}
