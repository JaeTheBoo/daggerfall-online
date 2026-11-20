//! A fighter's limits under the flag in the open zone (src/systems/wild/pvpRules.js) and the rules host's poll
//! (src/scenes/pvpRulesHost.js): no Levitate (its fall spared), the PvE buffs ended, no rest, no ride, the pace capped.
//! The JS keeps the ward and the spare in module state; here they are a `PvpRulesState` the host owns.

use super::text::Text;

/// `PVP_LIMITS` (src/systems/wild/pvpRules.js): the run's cap, m/s, and the jump's.
pub const PVP_LIMITS_MPS: f64 = 11.71;
/// `PVP_LIMITS.jump` (src/systems/wild/pvpRules.js).
pub const PVP_LIMITS_JUMP: f64 = 1.6;

/// The live effects the flag ends as it goes up (src/systems/wild/pvpRules.js `PVP_DISPEL_KINDS`).
pub const PVP_DISPEL_KINDS: [&str; 19] = [
    "fortifyAttribute",
    "shield",
    "elementalResistance",
    "spellResistance",
    "spellAbsorption",
    "spellReflection",
    "regenerate",
    "invisNormal",
    "invisTrue",
    "chameleonNormal",
    "chameleonTrue",
    "shadeNormal",
    "shadeTrue",
    "jumping",
    "climbing",
    "slowfall",
    "freeAction",
    "waterWalking",
    "levitate",
];
/// The classic effect types not cast on myself while flagged (src/systems/wild/pvpRules.js `PVP_SELF_BARRED`).
pub const PVP_SELF_BARRED: [f64; 14] =
    [8.0, 9.0, 13.0, 18.0, 20.0, 21.0, 22.0, 23.0, 24.0, 25.0, 26.0, 27.0, 28.0, 31.0];
/// Levitate's effect type (src/systems/wild/pvpRules.js `PVP_LEVITATE`).
pub const PVP_LEVITATE: f64 = 14.0;
/// How often the rules host polls, ms (src/scenes/pvpRulesHost.js `PVP_RULES_POLL_MS`).
pub const PVP_RULES_POLL_MS: f64 = 250.0;

fn dispel_kind(k: &str) -> bool {
    PVP_DISPEL_KINDS.contains(&k)
}
fn self_kind(k: &str) -> bool {
    k != "shield" && dispel_kind(k)
}

/// A live effect as the flag's strip reads it (an `activeEffects` entry's flags).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ActiveEffect {
    /// Its kind (`kind`).
    pub kind: String,
    /// A curse's: never ends (`permanent`).
    pub permanent: bool,
    /// A duel's (`bundleDuel`).
    pub bundle_duel: bool,
    /// The PvP bar's (`bundleKit`).
    pub bundle_kit: bool,
    /// A worn item's (`heldItem`).
    pub held_item: bool,
    /// My own cast (`bundleSelfCast`).
    pub bundle_self_cast: bool,
    /// A party mate's gift (`bundleAlly`).
    pub bundle_ally: bool,
}

/// May this entry stay (src/systems/wild/pvpRules.js `dispelled`, negated)? `edge`: the flag just went up.
fn dispelled(a: &ActiveEffect, edge: bool) -> bool {
    !a.permanent
        && !a.bundle_duel
        && !a.bundle_kit
        && if a.held_item {
            dispel_kind(&a.kind)
        } else {
            a.kind == "levitate"
                || if edge { dispel_kind(&a.kind) } else { self_kind(&a.kind) && (a.bundle_self_cast || a.bundle_ally) }
        }
}

/// A spell as the flag's refusal reads it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SpellView {
    /// A PvP bar spell (`pvpKit` set).
    pub pvp_kit: bool,
    /// Its range type (`rangeType`, None when not a number).
    pub range_type: Option<f64>,
    /// Its effects' types (None for an entry or a type that is not a number).
    pub effect_types: Vec<Option<f64>>,
}

/// Why this spell is not cast now, or None (src/systems/wild/pvpRules.js `pvpSpellRefusal`).
pub fn pvp_spell_refusal(sp: &SpellView, limited: bool) -> Option<Text> {
    if !limited || sp.pvp_kit {
        return None;
    }
    if sp.effect_types.contains(&Some(PVP_LEVITATE)) {
        return Some(Text::new("pvp.rules.levitate", "You cannot levitate with PvP on."));
    }
    if sp.range_type == Some(0.0) && sp.effect_types.iter().flatten().any(|t| PVP_SELF_BARRED.contains(t)) {
        return Some(Text::new("pvp.rules.buff", "You cannot cast that on yourself with PvP on."));
    }
    None
}

/// The rest window's refusal while flagged (src/systems/wild/pvpRules.js `pvpRestText`).
pub fn pvp_rest_text() -> Text {
    Text::new("pvp.rules.rest", "You cannot rest or wait with PvP on.")
}
/// No saddle or cart under the flag (src/systems/wild/pvpRules.js `pvpRideText`).
pub fn pvp_ride_text() -> Text {
    Text::new("pvp.rules.ride", "You cannot ride with PvP on.")
}
/// The line said when the flag going up takes buffs (src/systems/wild/pvpRules.js `pvpDispelText`).
pub fn pvp_dispel_text() -> Text {
    Text::new("pvp.rules.dispel", "Your buffs end while PvP is on.")
}

/// The ward on a running Levitate and the fall it spares (src/systems/wild/pvpRules.js's module state).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PvpRulesState {
    warded: bool,
    spare: bool,
    held_taken: bool,
}

impl PvpRulesState {
    /// A fresh state: what `setPvpLimitedSource` leaves.
    pub fn new() -> Self {
        Self::default()
    }

    /// A new source of "limited" (`setPvpLimitedSource`): the ward, the spare and the worn note forgotten.
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    /// The ward on a running Levitate (`pvpLevitateBarred`): the first hold spares the fall that follows.
    pub fn levitate_barred(&mut self, limited: bool) -> bool {
        if !limited {
            self.warded = false;
            return false;
        }
        if !self.warded {
            self.warded = true;
            self.spare = true;
        }
        true
    }

    /// The host's poll (`notePvpGround`): on the ground the spare is spent; off the flag the ward is owed again.
    pub fn note_ground(&mut self, grounded: bool, limited: bool) {
        if grounded {
            self.spare = false;
        }
        if !limited {
            self.warded = false;
        }
    }

    /// Is the landing now the fall a ward began (`pvpFallSpared`)?
    pub fn fall_spared(&self) -> bool {
        self.spare
    }

    /// The landing's own read: spared once, then spent (`takePvpFallSpare`).
    pub fn take_fall_spare(&mut self) -> bool {
        std::mem::take(&mut self.spare)
    }

    /// End the PvE buffs in `list` (`stripPvpBuffs`; `edge`: the flag just went up). Answers how many went. A `None`
    /// entry stays.
    pub fn strip_buffs(&mut self, list: &mut Vec<Option<ActiveEffect>>, edge: bool) -> usize {
        let gone: Vec<bool> = list.iter().map(|a| a.as_ref().is_some_and(|a| dispelled(a, edge))).collect();
        let n = gone.iter().filter(|g| **g).count();
        let went = |pred: &dyn Fn(&ActiveEffect) -> bool| {
            list.iter().zip(&gone).any(|(a, g)| *g && a.as_ref().is_some_and(pred))
        };
        if n > 0 && went(&|a| a.kind == "levitate") {
            self.warded = true;
            self.spare = true;
        }
        if went(&|a| a.held_item) {
            self.held_taken = true;
        }
        let mut it = gone.iter();
        list.retain(|_| !it.next().copied().unwrap_or(false));
        n
    }

    /// Did the flag take a worn item's buff since the last ask (`takePvpHeldTaken`)?
    pub fn take_held_taken(&mut self) -> bool {
        std::mem::take(&mut self.held_taken)
    }

    /// One poll of the rules host (src/scenes/pvpRulesHost.js `tick`): `limited` my flag up in the zone (and `was` it
    /// so at the last poll), the motor's `grounded`, `levitating` and `riding`. Ends buffs in `effects`.
    pub fn host_tick(
        &mut self,
        limited: bool,
        was: bool,
        motor: (bool, bool, bool),
        effects: &mut Vec<Option<ActiveEffect>>,
    ) -> RulesTick {
        let (grounded, levitating, riding) = motor;
        self.note_ground(grounded && !levitating, limited);
        let mut out = RulesTick::default();
        if limited {
            let n = self.strip_buffs(effects, !was);
            if !was && n > 0 {
                out.lines.push(pvp_dispel_text());
            }
            if riding {
                out.ride_foot = true;
                out.lines.push(pvp_ride_text());
            }
        } else if self.take_held_taken() {
            out.recast_held = true;
        }
        out
    }
}

/// What a rules host poll asks of the page.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RulesTick {
    /// Mid-screen lines, in order.
    pub lines: Vec<Text>,
    /// A rider set on foot (src/player/mountRig.js `rideFoot`).
    pub ride_foot: bool,
    /// The worn set's buffs recast (src/systems/enchantments.js `restartHeldEnchantments`).
    pub recast_held: bool,
}
