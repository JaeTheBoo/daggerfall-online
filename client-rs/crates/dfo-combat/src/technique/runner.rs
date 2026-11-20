//! The technique key's words, prices, cooldowns, refusals and HUD chip (`src/combat/techniques.js`). The runner's own
//! step (the aim held, the act in flight, the loose) drives the rig and the host's doors and stays with the app.

use super::aim::{CANNOT_LEAP_TEXT, NOT_HERE_TEXT};
use super::roster::{Mech, Technique, TECHNIQUES, TECHNIQUE_ACTION};
use dfo_sheet::js::{self, number_to_string};

pub const NO_TECHNIQUE_TEXT: &str = "This weapon has no technique.";
pub const LADDER_OFF_TEXT: &str = "Weapon techniques need Loot rarity turned on.";
pub const DUEL_TEXT: &str = "Techniques can't be used in a duel.";
pub const TIRED_TEXT: &str = "You are too tired.";
pub const SHEATHED_TEXT: &str = "Draw your weapon first.";
pub const NO_AMMO_TEXT: &str = "You have nothing to shoot.";
pub const BEAST_TEXT: &str = "You can't use techniques in beast form.";
/// The signature key's refusal in English (the JS reads it through the text manager, key `technique.noSignature`).
pub const NO_SIGNATURE_TEXT: &str = "You have no martial technique for this weapon.";
pub const GAUNTLETS_TEXT: &str = "Your gauntlets' technique is for bare hands.";
/// What a technique is called before its piece is identified.
pub const UNKNOWN_TECHNIQUE: &str = "Your technique";
/// The chip's foot with no key bound.
pub const CHIP_UNBOUND: &str = "unbound";
/// The player's marks on the ground, and a mark that cannot be reached (RGB).
pub const TECH_COLOR: [f64; 3] = [0.35, 0.78, 1.0];
pub const TECH_BAD_COLOR: [f64; 3] = [0.95, 0.32, 0.3];

/// src/systems/statMods.js FATIGUE_MULTIPLIER: the entity's fatigue units a sheet point.
pub const FATIGUE_MULTIPLIER: f64 = 64.0;
/// src/scenes/hostCombat.js SWING_FATIGUE_COST: trunc(SWING_WEAPON_FATIGUE_LOSS 11 x FATIGUE_DRAIN_SCALE 0.75).
pub const SWING_FATIGUE_COST: f64 = 8.0;

/// `"<name> is not ready (<s>s)."`
pub fn not_ready_text(name: &str, s: f64) -> String {
    format!("{name} is not ready ({}s).", number_to_string(s))
}

/// `"<name> is ready again."`
pub fn ready_again_text(name: &str) -> String {
    format!("{name} is ready again.")
}

/// The fatigue a technique costs in the entity's units (techniqueFatigue).
pub fn technique_fatigue(sheet_points: f64) -> f64 {
    js::max(0.0, js::round(sheet_points * FATIGUE_MULTIPLIER))
}

/// The technique in hand: its id, its line's power, whether its piece is known, its path when it is a martial
/// signature, and the English name a signature is said by (`tech.en`).
#[derive(Debug, Clone, PartialEq)]
pub struct Hand<'a> {
    pub tech: &'a Technique,
    pub value: f64,
    pub known: bool,
    pub signature: Option<String>,
    pub en: Option<String>,
}

/// The name a technique is said by (techniqueName): its own once known, else UNKNOWN_TECHNIQUE.
pub fn technique_name(hand: Option<&Hand>) -> String {
    match hand {
        Some(h) if h.known => h.tech.name.to_string(),
        _ => UNKNOWN_TECHNIQUE.to_string(),
    }
}

/// Seconds of play left on each roster technique's cooldown, in roster order (the runner's `wait`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Cooldowns {
    pub wait: [f64; TECHNIQUES.len()],
}

fn index_of(id: &str) -> Option<usize> {
    TECHNIQUES.iter().position(|t| t.id == id)
}

impl Cooldowns {
    /// Seconds left on a technique's cooldown, 0 when ready or unknown (techniqueWait).
    pub fn left(&self, id: &str) -> f64 {
        index_of(id).map_or(0.0, |i| js::max(0.0, self.wait[i]))
    }
    /// A technique paid: its cooldown starts.
    pub fn start(&mut self, id: &str) {
        if let Some(i) = index_of(id) {
            self.wait[i] = TECHNIQUES[i].cooldown;
        }
    }
    /// A load: every cooldown cleared.
    pub fn clear(&mut self) {
        self.wait = [0.0; TECHNIQUES.len()];
    }
    /// A frame of `dt` seconds (held to 0.25, nothing for a bad dt): answers the ids that came ready this frame.
    pub fn tick(&mut self, dt: f64) -> Vec<&'static str> {
        let step = if dt.is_finite() && dt > 0.0 { js::min(dt, 0.25) } else { 0.0 };
        let mut ready = Vec::new();
        for (i, w) in self.wait.iter_mut().enumerate() {
            if (*w).partial_cmp(&0.0) != Some(std::cmp::Ordering::Greater) {
                continue;
            }
            let next = *w - step;
            if next > 0.0 {
                *w = next;
            } else {
                *w = 0.0;
                ready.push(TECHNIQUES[i].id);
            }
        }
        ready
    }
}

/// The motor's flags a leap or a dash reads.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct MotorFlags {
    pub climbing: bool,
    pub on_wall: bool,
    pub parkour_move: bool,
    pub swimming: bool,
    pub on_exterior_water: bool,
    pub player_swimming: bool,
    pub levitating: bool,
    pub slow_falling: bool,
    pub grounded: bool,
    pub riding: bool,
    pub down: bool,
}

/// What a refusal reads: the player, its weapon and the host now.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct RefusalInput<'a> {
    /// 1 the technique key, 2 the signature key.
    pub key: u8,
    pub hand: Option<Hand<'a>>,
    /// The weapon in hand is the beast's claws.
    pub claws: bool,
    /// A weapon is in hand (not bare).
    pub weapon_in_hand: bool,
    /// The gloves worn carry a technique line.
    pub gloves_have_line: bool,
    pub loot_rarity_on: bool,
    pub dueling: bool,
    pub sheathed: bool,
    /// A technique is already in flight.
    pub acting: bool,
    /// The rig's own gate: drawn, no spell, no cast, no climb, no equip pause.
    pub ready: bool,
    /// A gun mid-shot or reloading (src/characters/weaponStates.js machineGunBusy).
    pub gun_busy: bool,
    /// Seconds left on this technique's cooldown.
    pub wait_left: f64,
    /// The entity's fatigue, in its own units.
    pub fatigue: f64,
    /// The host can loose a shaft (`door.fireArrow`).
    pub can_fire: bool,
    /// The ammunition the weapon spends, counted.
    pub ammo: f64,
    /// The motor, where the host hands one.
    pub motor: Option<MotorFlags>,
    /// The made level refuses a technique's flight here, on its traverse ground: the line it says.
    pub made_refuses_flight: Option<String>,
}

/// Why a press does nothing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    /// The hands are busy: nothing said.
    Silent,
    /// A line to say.
    Say(String),
}

/// Why a press of the key does nothing now (refusal), None when it may go.
pub fn refusal(c: &RefusalInput) -> Option<Refusal> {
    let say = |s: &str| Some(Refusal::Say(s.to_string()));
    if c.claws {
        return say(BEAST_TEXT);
    }
    let Some(hand) = &c.hand else {
        if c.key == 2 {
            return say(NO_SIGNATURE_TEXT);
        }
        return say(if c.weapon_in_hand && c.gloves_have_line { GAUNTLETS_TEXT } else { NO_TECHNIQUE_TEXT });
    };
    if hand.signature.is_none() && !c.loot_rarity_on {
        return say(LADDER_OFF_TEXT);
    }
    if c.dueling {
        return say(DUEL_TEXT);
    }
    if c.sheathed {
        return say(SHEATHED_TEXT);
    }
    if c.acting || !c.ready || c.gun_busy {
        return Some(Refusal::Silent);
    }
    if c.wait_left > 0.0 {
        let name = hand.en.clone().unwrap_or_else(|| technique_name(Some(hand)));
        return Some(Refusal::Say(not_ready_text(&name, c.wait_left.ceil())));
    }
    if c.fatigue <= technique_fatigue(hand.tech.fatigue) + SWING_FATIGUE_COST {
        return say(TIRED_TEXT);
    }
    let mech = hand.tech.mech;
    if mech == Mech::Rain || mech == Mech::Pierce {
        if !c.can_fire {
            return say(NOT_HERE_TEXT);
        }
        if c.ammo < 1.0 {
            return say(NO_AMMO_TEXT);
        }
    }
    if mech == Mech::Leap || mech == Mech::Dash {
        let Some(m) = c.motor else { return say(NOT_HERE_TEXT) };
        if m.climbing
            || m.on_wall
            || m.parkour_move
            || m.swimming
            || m.on_exterior_water
            || m.player_swimming
            || m.levitating
            || (m.slow_falling && !m.grounded)
            || m.riding
            || m.down
            || (!m.grounded && !hand.tech.airborne)
        {
            return say(CANNOT_LEAP_TEXT);
        }
        if let Some(line) = &c.made_refuses_flight {
            return Some(Refusal::Say(line.clone()));
        }
    }
    None
}

/// The HUD's chip for a technique (fillChip): its name, its seconds while it recovers or its key's word while ready.
#[derive(Debug, Clone, PartialEq)]
pub struct Chip {
    pub name: String,
    pub text: String,
    /// `"recovering"` or `"active"`.
    pub state: &'static str,
}

/// The chip of a technique in hand with `left` seconds of cooldown; `key_word` the bound key's word for `action`.
pub fn technique_chip(hand: &Hand, left: f64, action: &str, key_word: &str) -> Chip {
    let name = technique_name(Some(hand));
    if left > 0.0 {
        return Chip { name, text: format!("{}s", number_to_string(left.ceil())), state: "recovering" };
    }
    let word = if action == TECHNIQUE_ACTION { key_word } else { "" };
    Chip { name, text: if word.is_empty() { CHIP_UNBOUND.into() } else { word.into() }, state: "active" }
}
