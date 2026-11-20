//! `src/systems/arcanePowers.js`: what an awake arcane path does in play - its passive (a share on spell power, a
//! pierce, a cheaper or quicker cast, a fold on the sheet, a hurt or kill answer) and its signature spell's rider.
//!
//! The JS registers each power on its system's hook; here each is a method the host calls from the same hook. What the
//! rules read of the world beside the caster comes through [`ArcaneWorld`], and what a rider does through [`ArcaneActs`].
//! Foes and casts are named by host keys (the JS keys them by object). Each power is decided on the client (see the
//! report's CLIENT-DECIDES).

use std::collections::{HashMap, HashSet};

use serde_json::{json, Value};

/// `PATH_BY_ID`: each path's two schools (skill ids), its signature spell's index and its two names.
pub const PATHS: [(&str, [f64; 2], f64, &str, &str); 15] = [
    ("battlemage", [25.0, 22.0], -46101.0, "Aegis Bolt", "Spellsteel"),
    ("trickster", [25.0, 24.0], -46102.0, "Fleeting Hold", "Slip Away"),
    ("riftwalker", [25.0, 27.0], -46103.0, "Rift Lance", "Between Moments"),
    ("warden", [25.0, 23.0], -46104.0, "Living Aegis", "Steadfast"),
    ("wardwright", [25.0, 26.0], -46105.0, "Prismatic Ward", "Attuned Wards"),
    ("shadowcaster", [22.0, 24.0], -46106.0, "Shadow Bolt", "Unseen Strike"),
    ("spellbreaker", [22.0, 27.0], -46107.0, "Unravel", "Sunder"),
    ("bloodmage", [22.0, 23.0], -46108.0, "Blood Boil", "Sanguine Tide"),
    ("elementalist", [22.0, 26.0], -46109.0, "Chain Lightning", "Conflux"),
    ("seer", [24.0, 27.0], -46110.0, "Psychic Lance", "Foresight"),
    ("lightbringer", [24.0, 23.0], -46111.0, "Dawnbolt", "Dawn's Ward"),
    ("enchanter", [24.0, 26.0], -46112.0, "Beguile", "Glamour"),
    ("necromancer", [23.0, 27.0], -46113.0, "Siphon Life", "Death's Due"),
    ("soulbinder", [27.0, 26.0], -46114.0, "Soul Lance", "Soul Well"),
    ("hierophant", [23.0, 26.0], -46115.0, "Sanctify", "Absolution"),
];

/// `PATH_NUMBERS`: every path power's number.
pub mod n {
    pub const SPELLSTEEL_PCT: f64 = 15.0;
    pub const SLIP_BELOW: f64 = 1.0 / 3.0;
    pub const SLIP_ROUNDS: f64 = 5.0;
    pub const SLIP_RECOVER: f64 = 120.0;
    pub const BETWEEN_MOMENTS_PCT: f64 = 20.0;
    pub const STEADFAST_PCT: f64 = 1.0;
    pub const ATTUNED_WARDS_PCT: f64 = 20.0;
    pub const UNSEEN_STRIKE_PCT: f64 = 25.0;
    pub const SUNDER_POINTS: f64 = 10.0;
    pub const SANGUINE_PER_MISSING: f64 = 2.0;
    pub const SANGUINE_MOST: f64 = 25.0;
    pub const CONFLUX_PCT: f64 = 3.0;
    pub const CONFLUX_STACKS: f64 = 5.0;
    pub const CONFLUX_SECONDS: f64 = 10.0;
    pub const FORESIGHT_ONE_IN: f64 = 8.0;
    pub const DAWNS_WARD_PCT: f64 = 20.0;
    pub const GLAMOUR_PERSONALITY: f64 = 10.0;
    pub const GLAMOUR_ETIQUETTE: f64 = 15.0;
    pub const GLAMOUR_STREETWISE: f64 = 15.0;
    pub const DEATHS_DUE_HEALTH: f64 = 5.0;
    pub const DEATHS_DUE_MAGICKA: f64 = 5.0;
    pub const SOUL_WELL_MAGICKA: f64 = 10.0;
    pub const SOUL_WELL_TRAPPED: f64 = 20.0;
    pub const ABSOLUTION_BELOW: f64 = 0.3;
    pub const ABSOLUTION_HEAL: f64 = 25.0;
    pub const ABSOLUTION_RECOVER: f64 = 180.0;
    pub const AEGIS_BOLT_TIMES: f64 = 2.0;
    pub const AEGIS_BOLT_MOST: f64 = 20.0;
    pub const AEGIS_BOLT_ROUNDS: f64 = 8.0;
    pub const FLEETING_HOLD_ROUNDS: f64 = 6.0;
    pub const RIFT_LANCE_METRES: f64 = 4.0;
    pub const RIFT_LANCE_SHARE: f64 = 1.0 / 3.0;
    pub const LIVING_AEGIS_SECONDS: f64 = 30.0;
    pub const LIVING_AEGIS_LIGHTER: f64 = 20.0;
    pub const PRISMATIC_WARD_SECONDS: f64 = 30.0;
    pub const PRISMATIC_WARD_CHANCE: f64 = 40.0;
    pub const SHADOW_BOLT_ROUNDS: f64 = 3.0;
    pub const UNRAVEL_BACK: f64 = 1.0 / 3.0;
    pub const BLOOD_BOIL_BELOW: f64 = 0.3;
    pub const CHAIN_LIGHTNING_METRES: f64 = 8.0;
    pub const CHAIN_LIGHTNING_FOES: usize = 2;
    pub const CHAIN_LIGHTNING_SHARE: f64 = 0.5;
    pub const PSYCHIC_LANCE_SECONDS: f64 = 12.0;
    pub const PSYCHIC_LANCE_POINTS: f64 = 20.0;
    pub const DAWNBOLT_HEAL: f64 = 0.2;
    pub const DAWNBOLT_BURN: f64 = 0.5;
    pub const SIPHON_LIFE_SHARE: f64 = 0.5;
    pub const SOUL_LANCE_SHARE: f64 = 0.25;
    pub const SANCTIFY_CHANCE: f64 = 30.0;
    pub const SANCTIFY_ROUNDS: f64 = 6.0;
}

/// `ARCANE_POWERS`: the name each hook knows the paths by.
pub const ARCANE_POWERS: &str = "arcanePowers";
const ALTERATION: f64 = 25.0;
const THAUMATURGY: f64 = 26.0;
const KNIGHT_CITY_WATCH: f64 = 146.0;
const ELEMENT_NAMES: [&str; 5] = ["fire", "frost", "poison", "shock", "magic"];

fn path(id: &str) -> Option<&'static (&'static str, [f64; 2], f64, &'static str, &'static str)> {
    PATHS.iter().find(|p| p.0 == id)
}

fn num(e: &Value, k: &str) -> Option<f64> {
    e.get(k).and_then(Value::as_f64)
}

/// `pathAwake(entity)?.id`: my own player's path, Master Skills in force and both its schools mastered.
pub fn path_awake(entity: &Value) -> Option<&'static str> {
    let own = entity.get("isPlayer").is_some_and(crate::js::truthy)
        && (!entity.get("peer").is_some_and(crate::js::truthy)
            || entity.get("servedPlayer") == Some(&Value::Bool(true)));
    let p = path(entity.get("arcanePath")?.as_str()?)?;
    let master =
        entity.get("_online") == Some(&Value::Bool(true)) || entity.get("masterSkills") == Some(&Value::Bool(true));
    let mastered = entity.get("masteredSkills").and_then(Value::as_array);
    let has = |s: f64| mastered.is_some_and(|m| m.iter().any(|x| x.as_f64() == Some(s)));
    (own && master && p.1.iter().all(|&s| has(s))).then_some(p.0)
}

/// `isSignatureSpell`: the spell is its path's own signature spell.
pub fn is_signature_spell(spell: &Value) -> bool {
    let Some(p) = spell.get("path").and_then(Value::as_str).and_then(path) else { return false };
    num(spell, "index") == Some(p.2)
}

/// `mentorPowerScale`: a mentored character's share of its powers.
pub fn mentor_power_scale(e: &Value) -> f64 {
    e.get("_mentor").and_then(|m| m.get("powerScale")).and_then(Value::as_f64).unwrap_or(1.0)
}

/// `mentorScaled`.
pub fn mentor_scaled(e: &Value, x: f64) -> f64 {
    let k = mentor_power_scale(e);
    if k == 1.0 || !x.is_finite() {
        x
    } else {
        x * k
    }
}

fn shield_holds(e: &Value) -> bool {
    e.get("activeEffects").and_then(Value::as_array).into_iter().flatten().any(|a| {
        a.get("kind").and_then(Value::as_str) == Some("shield")
            && !a.get("ended").is_some_and(crate::js::truthy)
            && num(a, "shieldRemaining").unwrap_or(0.0) > 0.0
    })
}

fn never_counts(e: &Value) -> bool {
    num(e, "mobileType") == Some(KNIGHT_CITY_WATCH)
        || e.get("team").and_then(Value::as_str) == Some("PlayerAlly")
        || e.get("mobileTeam").and_then(Value::as_str) == Some("PlayerAlly")
}

fn sanguine_pct(e: &Value) -> f64 {
    let (max, hp) = (num(e, "maxHealth").unwrap_or(f64::NAN), num(e, "health").unwrap_or(f64::NAN));
    if !(max > 0.0) || !hp.is_finite() {
        return 0.0;
    }
    (100.0 * (max - hp) / (max * n::SANGUINE_PER_MISSING)).floor().max(0.0)
}

/// What a self bundle (`selfBundle`) carries: the spell the host casts on the player.
pub fn self_bundle(name: &str, ty: f64, sub_type: f64, rounds: f64, magnitude: f64, chance: f64) -> Value {
    let rounds = crate::js::to_int32(rounds) as f64;
    json!({
        "name": name, "rangeType": 0, "element": 4,
        "effects": [{
            "type": ty, "subType": sub_type,
            "durationBase": rounds.max(1.0) + 1.0, "durationMod": 0, "durationPerLevel": 1,
            "chanceBase": chance, "chanceMod": 0, "chancePerLevel": 1,
            "magnitudeBaseLow": magnitude, "magnitudeBaseHigh": magnitude,
            "magnitudeLevelBase": 0, "magnitudeLevelHigh": 0, "magnitudePerLevel": 1
        }]
    })
}

fn spell_name(id: &str) -> &'static str {
    path(id).map_or("", |p| p.3)
}

/// `riderBundle`: the spell a rider casts on its caster, for the paths whose rider is one.
pub fn rider_bundle(id: &str, magnitude: f64) -> Option<Value> {
    match id {
        "battlemage" => Some(self_bundle(spell_name(id), 35.0, 255.0, n::AEGIS_BOLT_ROUNDS, magnitude, 1.0)),
        "trickster" => Some(self_bundle(spell_name(id), 23.0, 0.0, n::FLEETING_HOLD_ROUNDS, 0.0, 1.0)),
        "shadowcaster" => Some(self_bundle(spell_name(id), 24.0, 0.0, n::SHADOW_BOLT_ROUNDS, 0.0, 1.0)),
        _ => None,
    }
}

/// The world beside the caster that a power reads, each the JS function it stands for.
pub trait ArcaneWorld {
    /// `sigilDueling()`: a duel turns every path off.
    fn dueling(&self) -> bool;
    /// `isMagicallyConcealed(caster)`.
    fn concealed(&self, caster: &Value) -> bool;
    /// `foeGroup(target)`: `undead`, `daedra`, ...
    fn foe_group(&self, target: &Value) -> Option<String>;
    /// `effectSchool(effect)`: the skill an effect is cast in.
    fn effect_school(&self, effect: &Value) -> f64;
    /// `guardRoom(less, 'arcane')`: the guards' one share, as the power may take of it.
    fn guard_room(&mut self, less: f64) -> f64;
    /// `pendingPlayerBlow()`: a foe's blow is at the door.
    fn pending_blow(&self) -> bool;
    /// `doorRoll(ARCANE_POWERS, rand)`.
    fn roll(&mut self) -> f64;
    /// `healthShare(e) ?? 1`.
    fn health_share(&self, e: &Value) -> f64;
    /// `elementShare(foe, element)`: the share of an element's harm the foe takes.
    fn element_share(&self, foe: &Value, element: &str) -> f64;
    /// `regenShare(n, 'steadfast', body)`: a regeneration as a made level holds it.
    fn regen_share(&mut self, x: f64, body: &Value) -> f64;
}

/// What a power does to the world: each the JS host act it stands for.
pub trait ArcaneActs {
    /// `near(struck, metres)`: the foes near the struck one, nearest first, as `(key, entity)`.
    fn near(&mut self, foe: u64, metres: f64) -> Vec<(u64, Value)>;
    /// `hurt(foe, n)`.
    fn hurt(&mut self, foe: u64, amount: f64);
    /// `onMe(id, magnitude)`: cast the path's rider bundle on the player.
    fn on_me(&mut self, id: &str, magnitude: f64);
    /// `heal(caster, n)`.
    fn heal(&mut self, amount: f64);
    /// `mana(caster, n)`.
    fn mana(&mut self, amount: f64);
    /// A self ward to cast on the player (`castOnMe`).
    fn cast_on_me(&mut self, bundle: Value);
    /// A line the HUD says.
    fn say(&mut self, line: &str);
}

/// What a landed spell (`pathLanded`) knows of the cast.
#[derive(Clone, Debug, Default)]
pub struct Landed<'a> {
    pub caster: Option<&'a Value>,
    /// The struck body, and its key.
    pub target: Option<(u64, &'a Value)>,
    /// The struck foe's key for the acts (its AI record), and whether its AI holds it hostile.
    pub foe: Option<u64>,
    pub foe_ai_hostile: Option<bool>,
    pub spell: Option<&'a Value>,
    /// The cast's result (`r`): `damage`, `paralyzed`, `pacify`, `chanceFailed`.
    pub r: Option<&'a Value>,
    pub self_cast: bool,
    pub reflected: bool,
    pub took: Option<f64>,
    /// The cast's key and its cost.
    pub cast: Option<(u64, f64)>,
}

/// A hurt the player took (`pathHurt`'s options): health before and after, and whether a ward saved the blow.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Hurt {
    pub before: f64,
    pub after: f64,
    pub saved: bool,
}

/// The sheet fold an Enchanter's Glamour lays: Personality, Etiquette, Streetwise.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Glamour {
    pub personality: f64,
    pub etiquette: f64,
    pub streetwise: f64,
}

/// The paths' own state: the cooldowns and the timed powers (one per seat, `arcaneSeatMemory`).
#[derive(Clone, Debug, Default)]
pub struct ArcanePowers {
    slip_ready: f64,
    absolution_ready: f64,
    conflux: f64,
    conflux_until: f64,
    guard_until: f64,
    guard_owed: f64,
    ward_until: f64,
    marks: HashMap<u64, f64>,
    stacked: HashSet<u64>,
}

impl ArcanePowers {
    pub fn new() -> Self {
        Self::default()
    }

    fn awake(&self, w: &dyn ArcaneWorld, e: &Value) -> Option<&'static str> {
        if w.dueling() {
            None
        } else {
            path_awake(e)
        }
    }

    fn undead_or_daedra(w: &dyn ArcaneWorld, t: &Value) -> bool {
        matches!(w.foe_group(t).as_deref(), Some("undead" | "daedra"))
    }

    /// `pathSpellPower`: the caster's path share on a spell's power, at the mentor's scale.
    pub fn spell_power(&self, w: &dyn ArcaneWorld, now: f64, caster: &Value, target: Option<&Value>) -> f64 {
        let whole = match self.awake(w, caster) {
            Some("battlemage") if shield_holds(caster) => n::SPELLSTEEL_PCT,
            Some("shadowcaster") if w.concealed(caster) => n::UNSEEN_STRIKE_PCT,
            Some("bloodmage") => n::SANGUINE_MOST.min(sanguine_pct(caster)),
            Some("elementalist") if now < self.conflux_until => n::CONFLUX_PCT * self.conflux,
            Some("lightbringer") if target.is_some_and(|t| Self::undead_or_daedra(w, t)) => n::DAWNS_WARD_PCT,
            _ => 0.0,
        };
        mentor_scaled(caster, whole)
    }

    /// `pathSpellPierce`: the points of a target's resistance the caster's path pierces.
    pub fn spell_pierce(&self, w: &dyn ArcaneWorld, now: f64, caster: &Value, target: Option<u64>) -> f64 {
        let whole = match self.awake(w, caster) {
            Some("spellbreaker") => n::SUNDER_POINTS,
            Some("seer") if target.is_some_and(|t| now < self.marks.get(&t).copied().unwrap_or(0.0)) => {
                n::PSYCHIC_LANCE_POINTS
            }
            _ => 0.0,
        };
        crate::js::round(mentor_scaled(caster, whole))
    }

    /// `pathCastCost`: a Wardwright's Alteration and Thaumaturgy spells cost less.
    pub fn cast_cost(&self, w: &dyn ArcaneWorld, entity: &Value, sp: f64, spell: Option<&Value>) -> f64 {
        if self.awake(w, entity) != Some("wardwright") {
            return sp;
        }
        let fx: Vec<&Value> = spell
            .and_then(|s| s.get("effects"))
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter(|e| e.is_object() && num(e, "type").is_some_and(|t| t > -1.0))
            .collect();
        let warding = |e: &&Value| {
            let s = w.effect_school(e);
            s == ALTERATION || s == THAUMATURGY
        };
        if fx.is_empty() || !fx.iter().all(warding) {
            return sp;
        }
        sp * (100.0 - mentor_scaled(entity, n::ATTUNED_WARDS_PCT)) / 100.0
    }

    /// `pathCastSpeed`: a Riftwalker casts quicker.
    pub fn cast_speed(&self, w: &dyn ArcaneWorld, entity: &Value) -> f64 {
        if self.awake(w, entity) == Some("riftwalker") {
            mentor_scaled(entity, n::BETWEEN_MOMENTS_PCT)
        } else {
            0.0
        }
    }

    /// `pathFold`: an Enchanter's Glamour on the sheet, `None` for any other path.
    pub fn fold(&self, w: &dyn ArcaneWorld, entity: &Value) -> Option<Glamour> {
        (self.awake(w, entity) == Some("enchanter")).then(|| {
            let at = |x: f64| crate::js::round(mentor_scaled(entity, x));
            Glamour {
                personality: at(n::GLAMOUR_PERSONALITY),
                etiquette: at(n::GLAMOUR_ETIQUETTE),
                streetwise: at(n::GLAMOUR_STREETWISE),
            }
        })
    }

    /// `pathEvade`: a Seer's Foresight sees a foe's blow coming, one time in eight.
    pub fn evade(&self, w: &mut dyn ArcaneWorld, acts: &mut dyn ArcaneActs, entity: &Value) -> bool {
        if self.awake(w, entity) != Some("seer") || !w.pending_blow() {
            return false;
        }
        if !(w.roll() < mentor_power_scale(entity) / n::FORESIGHT_ONE_IN) {
            return false;
        }
        acts.say("Foresight: you saw the blow coming.");
        true
    }

    /// `pathDamageMod`: a Warden's Living Aegis lightens a foe's blows while it holds; the fractions carry.
    pub fn damage_mod(&mut self, w: &mut dyn ArcaneWorld, now: f64, entity: &Value, dmg: f64) -> f64 {
        if self.awake(w, entity) != Some("warden") || !w.pending_blow() || !(now < self.guard_until) {
            return dmg;
        }
        let owed = dmg * w.guard_room(mentor_scaled(entity, n::LIVING_AEGIS_LIGHTER)) / 100.0 + self.guard_owed;
        let cut = (owed + 1e-9).floor();
        self.guard_owed = owed - cut;
        crate::js::jsmath::max(0.0, dmg - cut)
    }

    /// `pathHurt`: a Trickster's Slip Away and a Hierophant's Absolution, as health crosses their line.
    pub fn hurt(&mut self, w: &dyn ArcaneWorld, acts: &mut dyn ArcaneActs, now: f64, entity: &Value, h: Hurt) {
        let Hurt { before, after, saved } = h;
        let Some(id) = self.awake(w, entity) else { return };
        let max = num(entity, "maxHealth").unwrap_or(f64::NAN);
        if saved || !(after > 0.0) || !(max > 0.0) {
            return;
        }
        let crossed = |line: f64| after < max * line && before >= max * line;
        if id == "trickster" && crossed(n::SLIP_BELOW) && now >= self.slip_ready {
            self.slip_ready = now + n::SLIP_RECOVER;
            acts.cast_on_me(self_bundle(path(id).map_or("", |p| p.4), 13.0, 0.0, n::SLIP_ROUNDS, 0.0, 1.0));
            acts.say("Slip Away: you fade from sight.");
        } else if id == "hierophant" && crossed(n::ABSOLUTION_BELOW) && now >= self.absolution_ready {
            self.absolution_ready = now + n::ABSOLUTION_RECOVER;
            acts.heal(max * mentor_scaled(entity, n::ABSOLUTION_HEAL) / 100.0);
            acts.say("Absolution: your wounds close.");
        }
    }

    /// `pathRound`: a Warden's Steadfast heals a little each magic round while a shield holds.
    pub fn round(&self, w: &mut dyn ArcaneWorld, acts: &mut dyn ArcaneActs, entity: &Value) {
        if self.awake(w, entity) != Some("warden") || !shield_holds(entity) {
            return;
        }
        let (hp, max) = (num(entity, "health").unwrap_or(f64::NAN), num(entity, "maxHealth").unwrap_or(f64::NAN));
        if hp > 0.0 && hp < max {
            let held = w.regen_share(max * mentor_scaled(entity, n::STEADFAST_PCT) / 100.0, entity);
            if held > 0.0 {
                acts.heal(held);
            }
        }
    }

    /// `pathKill`: a Necromancer's Death's Due and a Soulbinder's Soul Well, on a foe the player killed.
    pub fn kill(&self, w: &dyn ArcaneWorld, acts: &mut dyn ArcaneActs, me: &Value, foe: &Value) {
        if !foe.is_object() || never_counts(foe) {
            return;
        }
        let (max_h, max_m) = (num(me, "maxHealth").unwrap_or(f64::NAN), num(me, "maxMagicka").unwrap_or(f64::NAN));
        match self.awake(w, me) {
            Some("necromancer") => {
                acts.heal(max_h * mentor_scaled(me, n::DEATHS_DUE_HEALTH) / 100.0);
                acts.mana(max_m * mentor_scaled(me, n::DEATHS_DUE_MAGICKA) / 100.0);
            }
            Some("soulbinder") => {
                let trapped = foe.get("activeEffects").and_then(Value::as_array).into_iter().flatten().any(|a| {
                    a.get("kind").and_then(Value::as_str) == Some("soulTrap")
                        && !a.get("ended").is_some_and(crate::js::truthy)
                        && !a.get("by").is_some_and(crate::js::truthy)
                });
                let pct = if trapped { n::SOUL_WELL_TRAPPED } else { n::SOUL_WELL_MAGICKA };
                acts.mana(max_m * mentor_scaled(me, pct) / 100.0);
            }
            _ => {}
        }
    }

    /// `pathAbsorbChance`: a Wardwright's Prismatic Ward absorbs spells while it holds.
    pub fn absorb_chance(&self, w: &dyn ArcaneWorld, now: f64, target: &Value) -> f64 {
        if self.awake(w, target) == Some("wardwright") && now < self.ward_until {
            mentor_scaled(target, n::PRISMATIC_WARD_CHANCE)
        } else {
            0.0
        }
    }

    /// `signatureSelfWard`: a Hierophant's Sanctify cast on itself, its chance at the mentor's scale.
    pub fn signature_self_ward(&self, w: &dyn ArcaneWorld, caster: &Value, spell: &Value) -> Option<Value> {
        let mine = self.awake(w, caster)?;
        let own = mine == "hierophant"
            && is_signature_spell(spell)
            && spell.get("path").and_then(Value::as_str) == Some(mine)
            && num(spell, "rangeType") == Some(0.0);
        let chance = crate::js::round(mentor_scaled(caster, n::SANCTIFY_CHANCE));
        own.then(|| self_bundle(spell_name("hierophant"), 22.0, 255.0, n::SANCTIFY_ROUNDS, 0.0, chance))
    }

    /// `pathLanded`: a landed spell stacks a Conflux, and a path's signature spell lays its rider.
    pub fn landed(&mut self, w: &dyn ArcaneWorld, acts: &mut dyn ArcaneActs, now: f64, l: &Landed) {
        let Some(caster) = l.caster else { return };
        let Some(id) = self.awake(w, caster) else { return };
        let Some(r) = l.r else { return };
        let warded = l.target.is_some_and(|(_, t)| t.get("warded").is_some_and(crate::js::truthy));
        if l.reflected || warded {
            return;
        }
        let landed = match l.took.filter(|t| t.is_finite()) {
            Some(t) => t,
            None => num(r, "damage").filter(|d| d.is_finite()).unwrap_or(0.0),
        };
        let paid = l.cast.map(|c| c.1).filter(|c| c.is_finite()).unwrap_or(0.0);
        let is_player = |t: &Value| t.get("isPlayer").is_some_and(crate::js::truthy);
        let target_foe = l.target.filter(|(_, t)| !is_player(t));
        if id == "elementalist" && !l.self_cast && landed > 0.0 && target_foe.is_some() {
            let counted = l.cast.is_some_and(|(k, _)| self.stacked.contains(&k));
            if !counted {
                if let Some((k, _)) = l.cast {
                    self.stacked.insert(k);
                }
                let held = if now < self.conflux_until { self.conflux } else { 0.0 };
                self.conflux = n::CONFLUX_STACKS.min(held + 1.0);
                self.conflux_until = now + n::CONFLUX_SECONDS;
            }
        }
        let Some(spell) = l.spell.filter(|s| is_signature_spell(s)) else { return };
        if spell.get("path").and_then(Value::as_str) != Some(id) {
            return;
        }
        if l.self_cast {
            if num(spell, "rangeType") == Some(0.0) && !r.get("chanceFailed").is_some_and(crate::js::truthy) {
                match id {
                    "warden" => self.guard_until = now + n::LIVING_AEGIS_SECONDS,
                    "wardwright" => self.ward_until = now + n::PRISMATIC_WARD_SECONDS,
                    _ => {
                        if let Some(b) = self.signature_self_ward(w, caster, spell) {
                            acts.cast_on_me(b);
                        }
                    }
                }
            }
            return;
        }
        let Some((tkey, target)) = target_foe else { return };
        let k = mentor_power_scale(caster);
        let foe = l.foe.unwrap_or(0);
        let element = ELEMENT_NAMES
            .get(num(spell, "element").filter(|e| *e >= 0.0 && e.fract() == 0.0).map_or(usize::MAX, |e| e as usize))
            .copied()
            .unwrap_or("magic");
        let arc = |acts: &mut dyn ArcaneActs, f: &(u64, Value), amount: f64| {
            acts.hurt(f.0, (amount * w.element_share(&f.1, element)).floor());
        };
        let max_h = num(caster, "maxHealth").unwrap_or(f64::NAN);
        let alive = num(target, "health").is_some_and(|h| h > 0.0);
        match id {
            "battlemage" if landed > 0.0 => {
                let most = crate::js::round(max_h * n::AEGIS_BOLT_MOST / 100.0);
                let m = crate::js::jsmath::min(landed * n::AEGIS_BOLT_TIMES, most);
                acts.on_me("battlemage", crate::js::jsmath::max(1.0, crate::js::round(k * m)));
            }
            "trickster" if num(r, "paralyzed").is_some_and(|p| p > 0.0) => acts.on_me("trickster", 0.0),
            "riftwalker" if landed > 0.0 => {
                for f in acts.near(foe, n::RIFT_LANCE_METRES) {
                    arc(acts, &f, landed * n::RIFT_LANCE_SHARE * k);
                }
            }
            "shadowcaster" if landed > 0.0 => acts.on_me("shadowcaster", 0.0),
            "spellbreaker" if landed > 0.0 => acts.mana(paid * n::UNRAVEL_BACK * k),
            "bloodmage" if landed > 0.0 && alive && w.health_share(target) < n::BLOOD_BOIL_BELOW => {
                acts.hurt(foe, crate::js::round(landed * k));
            }
            "elementalist" if landed > 0.0 => {
                for f in acts.near(foe, n::CHAIN_LIGHTNING_METRES).iter().take(n::CHAIN_LIGHTNING_FOES) {
                    arc(acts, f, landed * n::CHAIN_LIGHTNING_SHARE * k);
                }
            }
            "seer" if landed > 0.0 => {
                self.marks.insert(tkey, now + n::PSYCHIC_LANCE_SECONDS);
            }
            "lightbringer" if landed > 0.0 => {
                acts.heal(landed * n::DAWNBOLT_HEAL * k);
                if Self::undead_or_daedra(w, target) && alive {
                    acts.hurt(foe, crate::js::round(landed * n::DAWNBOLT_BURN * k));
                }
            }
            "enchanter" if r.get("pacify").is_some_and(crate::js::truthy) && l.foe_ai_hostile.is_some_and(|h| h) => {
                acts.mana(paid * k);
            }
            "necromancer" if landed > 0.0 => acts.heal(landed * n::SIPHON_LIFE_SHARE * k),
            "soulbinder" if landed > 0.0 => acts.mana(landed * n::SOUL_LANCE_SHARE * k),
            _ => {}
        }
    }
}
