//! The one player before and after creation: src/characters/playerEntity.js `playerEntity` (the pre-chargen
//! literal) and `surfacePlayer` (the probe handle).
//!
//! The JS keeps one module-level entity that chargen mutates in place, so a host can read it before any character
//! exists. The port holds it in a [`PlayerSlot`]: the entity is always there for the creation code to write, and
//! [`PlayerSlot::player`] answers None until `chargenDone` is set, so no reader takes the stand-in values for a
//! character.
//!
//! The file's damage door is here too ([`DamageDoor`]): `hurtPlayer` and what it consults (the staff's god and
//! freeze, the arrest veto, the blow evasions, the damage modifiers, the shield pool and its soaks, a duel's spare,
//! the full-health floor, the death saves, the avoid-death mercy), `forcePlayerDeath`, `presentHeardDeath`,
//! `presentPlayerDeath`, `damageShieldPool`, `playerDamageMods`, the door trace, `playerHeld`, `levitateWarded`,
//! `freeFlight` and the staff switches. What decides is registered as a closure; what only hears (the hurt and
//! door-open listeners, the death listeners and the presenter, the probe handle) comes back as [`DoorEvent`]s for the
//! host to hand out, in the JS's order. The power ceiling's guard scope around the modifiers is the modifiers' own.

use serde_json::{json, Value};

/// src/systems/skills.js `SKILL_COUNT`.
pub const SKILL_COUNT: usize = dfo_rulesd::systems::chargen_apply::SKILL_COUNT;
/// src/systems/skills.js `SKILLS_RECENTLY_RAISED_WORDS`.
pub const SKILLS_RECENTLY_RAISED_WORDS: usize = dfo_rulesd::systems::chargen_apply::SKILLS_RECENTLY_RAISED_WORDS;
/// src/formats/factionFile.js `SOCIAL_GROUP_COUNT`.
pub const SOCIAL_GROUP_COUNT: usize = dfo_rulesd::systems::chargen_apply::SOCIAL_GROUP_COUNT;

/// `playerEntity` as the module builds it: the pre-chargen stand-in (Breton, male, face 0, flat skills 30, 50 HP),
/// with the three counters DFU's PlayerEntity is constructed with. Keys in the literal's order.
pub fn pre_chargen_player() -> Value {
    json!({
        "isPlayer": true,
        "race": "Breton",
        "raceId": 1,
        "faceIndex": 0,
        "gender": "male",
        "level": 1,
        "reflexes": 2,
        "maxHealth": 50,
        "health": 50,
        "armor": 0,
        "armorValues": [100, 100, 100, 100, 100, 100, 100],
        "skills": 30,
        "stats": { "strength": 50, "agility": 50, "luck": 50 },
        "fatigue": 3200,
        "items": [],
        "skillUses": vec![0; SKILL_COUNT],
        "skillsRecentlyRaised": vec![0; SKILLS_RECENTLY_RAISED_WORDS],
        "reactionMods": vec![0; SOCIAL_GROUP_COUNT],
    })
}

/// The shared player entity. Creation writes [`PlayerSlot::entity_mut`]; everything else reads [`PlayerSlot::player`].
#[derive(Debug, Clone, PartialEq)]
pub struct PlayerSlot {
    entity: Value,
}

impl Default for PlayerSlot {
    fn default() -> Self {
        Self { entity: pre_chargen_player() }
    }
}

impl PlayerSlot {
    /// The entity whatever its state: the stand-in before creation, the character after.
    pub fn entity(&self) -> &Value {
        &self.entity
    }

    /// The entity for creation and a save's restore to write in place, as the JS mutates its singleton.
    pub fn entity_mut(&mut self) -> &mut Value {
        &mut self.entity
    }

    /// `playerEntity.chargenDone`, read as the JS hosts read it (a truthy field).
    pub fn chargen_done(&self) -> bool {
        dfo_items::js::truthy(self.entity.get("chargenDone"))
    }

    /// The character, or None until creation (or a load) has finished it.
    pub fn player(&self) -> Option<&Value> {
        self.chargen_done().then_some(&self.entity)
    }

    /// The character to change, or None until creation has finished it.
    pub fn player_mut(&mut self) -> Option<&mut Value> {
        if self.chargen_done() {
            Some(&mut self.entity)
        } else {
            None
        }
    }
}

/// What `surfacePlayer` does to the page's `window.__playerEntity` handle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Surface {
    /// No window (a worker or a headless run): nothing.
    Nothing,
    /// A `?shot` page (the probes'): the live entity is published.
    Publish,
    /// Any other page that carries the handle: it is taken away.
    Withdraw,
}

/// `surfacePlayer()`: the probe handle is published on a `?shot` page alone, and withdrawn from any other page that
/// still has it. `has_window` is a page at all, `shot` the address's `shot` flag, `has_handle` the handle present.
pub fn surface_player(has_window: bool, shot: bool, has_handle: bool) -> Surface {
    if !has_window {
        Surface::Nothing
    } else if shot {
        Surface::Publish
    } else if has_handle {
        Surface::Withdraw
    } else {
        Surface::Nothing
    }
}

/// A named registry (`namedRegistry`): a JS Map, so a name registered again keeps its place.
pub struct Named<T: ?Sized> {
    entries: Vec<(String, Box<T>)>,
}

impl<T: ?Sized> Default for Named<T> {
    fn default() -> Self {
        Self { entries: vec![] }
    }
}

impl<T: ?Sized> Named<T> {
    /// `register(name, fn)`: set, replace in place, or (None) delete.
    pub fn register(&mut self, name: &str, f: Option<Box<T>>) {
        let at = self.entries.iter().position(|(n, _)| n == name);
        match (at, f) {
            (Some(i), Some(f)) => self.entries[i].1 = f,
            (None, Some(f)) => self.entries.push((name.to_string(), f)),
            (Some(i), None) => {
                self.entries.remove(i);
            }
            (None, None) => {}
        }
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

/// A modifier's answer: the new damage (a non-finite one is skipped).
pub type DamageMod = dyn FnMut(&Value, f64) -> f64;
/// A death save: true turns the killing blow aside.
pub type DeathSave = dyn FnMut(&Value, f64) -> bool;
/// A blow evasion: true and the blow never lands.
pub type Evasion = dyn FnMut(&Value) -> bool;
/// A shield soak: the factor (above 1) the pool divides a blow by, given the entity and the shield effect.
pub type ShieldSoak = dyn FnMut(&Value, &Value) -> f64;
/// The guild's avoid-death consult: true spares the player.
pub type AvoidDeath = dyn FnMut(&Value) -> bool;

/// What the door tells its hearers, in order.
#[derive(Debug, Clone, PartialEq)]
pub enum DoorEvent {
    /// The door-open listeners (`registerPlayerDoorOpen`): this call is the blow's word.
    DoorOpen,
    /// The hurt listeners (`registerPlayerHurtListener`): `{ dmg, before, after, saved? }`.
    Hurt { dmg: f64, before: f64, after: f64, saved: bool },
    /// The duel's spare ran (the fighter left at 1).
    Spared,
    /// The death listeners (`setDeathListener`), then the presenter.
    Death,
    /// The presenter alone (`presentHeardDeath`: the death was heard elsewhere).
    Presented,
}

/// A blow's entry in the door trace (`openDoorTrace`): the modifiers' shares, the shield, the evasion, the save, the
/// mercy.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Seen {
    pub kept: Vec<(String, f64)>,
    pub shield: Option<f64>,
    pub evade: Option<String>,
    pub save: Option<String>,
    pub mercy: bool,
}

/// The player's damage door and its registries.
#[derive(Default)]
pub struct DamageDoor {
    pub mods: Named<DamageMod>,
    pub saves: Named<DeathSave>,
    pub evasions: Named<Evasion>,
    pub soaks: Named<ShieldSoak>,
    pub holds: Named<dyn FnMut() -> bool>,
    /// `registerPlayerDamageVeto`: the arrest's shield.
    pub veto: Option<Box<dyn FnMut() -> bool>>,
    /// `setAvoidDeathHook`: true spares the player at a tenth of their health.
    pub avoid_death: Option<Box<AvoidDeath>>,
    /// `setFoeBlowProbe`: whether the blow in hand is a foe's.
    pub foe_blow: Option<Box<dyn FnMut() -> bool>>,
    pub levitate_ward: Option<Box<dyn FnMut() -> bool>>,
    pub free_flight: Option<Box<dyn FnMut() -> bool>>,
    /// STAFF1's switches.
    pub god: bool,
    pub fly: bool,
    frozen_until: f64,
    trace: Option<Vec<Seen>>,
    served_hurt: bool,
}

/// JS `x > 0`: false for NaN.
fn pos(x: f64) -> bool {
    x > 0.0
}

fn health(e: &Value) -> f64 {
    e.get("health").and_then(Value::as_f64).unwrap_or(0.0)
}

fn set_health(e: &mut Value, h: f64) {
    e["health"] = json!(h);
}

impl DamageDoor {
    /// `setStaffFrozen(until)`: a safe whole second count above 0, else none.
    pub fn set_staff_frozen(&mut self, until: f64) {
        let safe = until.fract() == 0.0 && until.abs() <= 9_007_199_254_740_991.0;
        self.frozen_until = if safe && until > 0.0 { until } else { 0.0 };
    }

    /// `staffFrozen(nowS)`.
    pub fn staff_frozen(&self, now_s: f64) -> bool {
        self.frozen_until > now_s
    }

    /// `playerDamageWithheld()`: god, a freeze, or the veto.
    pub fn damage_withheld(&mut self, now_s: f64) -> bool {
        self.god || self.staff_frozen(now_s) || self.veto.as_mut().is_some_and(|v| v())
    }

    /// `playerHeld()`: any hold holds.
    pub fn held(&mut self) -> bool {
        self.holds.entries.iter_mut().any(|(_, f)| f())
    }

    /// `levitateWarded()`: the ward, or PvP's bar (`pvp_barred`, systems/wild/pvpRules.js pvpLevitateBarred).
    pub fn levitate_warded(&mut self, pvp_barred: bool) -> bool {
        self.levitate_ward.as_mut().is_some_and(|f| f()) || pvp_barred
    }

    /// `freeFlight()`.
    pub fn free_flight(&mut self) -> bool {
        self.free_flight.as_mut().is_some_and(|f| f())
    }

    fn foe(&mut self) -> bool {
        self.foe_blow.as_mut().is_some_and(|f| f())
    }

    /// `openDoorTrace()`.
    pub fn open_trace(&mut self) {
        self.trace = Some(vec![]);
    }

    /// `closeDoorTrace()`.
    pub fn close_trace(&mut self) -> Vec<Seen> {
        self.trace.take().unwrap_or_default()
    }

    /// `withServedHurt(fn)`: the blows inside are the server's, and the trace counts them.
    pub fn with_served_hurt<R>(&mut self, f: impl FnOnce(&mut Self) -> R) -> R {
        let was = std::mem::replace(&mut self.served_hurt, true);
        let r = f(self);
        self.served_hurt = was;
        r
    }

    /// `playerDamageMods(entity, dmg, kept)`: each modifier in turn, never below 0; `kept` gathers what each took.
    pub fn damage_mods(&mut self, entity: &Value, dmg: f64, mut kept: Option<&mut Vec<(String, f64)>>) -> f64 {
        let mut d = dmg;
        for (name, f) in &mut self.mods.entries {
            let n = f(entity, d);
            if !n.is_finite() {
                continue;
            }
            if let Some(k) = kept.as_deref_mut() {
                if n < d {
                    k.push((name.clone(), d - n.max(0.0)));
                }
            }
            d = n.max(0.0);
        }
        d
    }

    /// `damageShieldPool(entity, dmg)`: the first live shield takes the blow (divided by the soaks' factor); what
    /// passes a broken pool gets through.
    pub fn damage_shield_pool(&mut self, entity: &mut Value, dmg: f64) -> f64 {
        let n = entity.get("activeEffects").and_then(Value::as_array).map_or(0, Vec::len);
        for i in 0..n {
            let a = entity["activeEffects"][i].clone();
            if a.get("kind").and_then(Value::as_str) != Some("shield") || dfo_items::js::truthy(a.get("ended")) {
                continue;
            }
            let left = a.get("shieldRemaining").and_then(Value::as_f64).unwrap_or(f64::NAN);
            if !pos(left) {
                continue;
            }
            let mut k = 1.0;
            for (_, f) in &mut self.soaks.entries {
                let v = f(entity, &a);
                if v.is_finite() && v > 1.0 {
                    k *= v;
                }
            }
            let left = left - if k == 1.0 { dmg } else { dmg / k };
            let slot = &mut entity["activeEffects"][i];
            slot["shieldRemaining"] = json!(left);
            if left <= 0.0 {
                let overflow = left.abs();
                slot["shieldRemaining"] = json!(0);
                slot["ended"] = json!(true);
                slot["roundsRemaining"] = json!(0);
                return if k == 1.0 { overflow } else { dfo_js::round(overflow * k) };
            }
            return 0.0;
        }
        dmg
    }

    fn death_saved(&mut self, entity: &Value, dmg: f64) -> Option<String> {
        self.saves.entries.iter_mut().find_map(|(name, f)| f(entity, dmg).then(|| name.clone()))
    }

    fn evaded(&mut self, entity: &Value) -> Option<String> {
        self.evasions.entries.iter_mut().find_map(|(name, f)| f(entity).then(|| name.clone()))
    }

    /// `hurtPlayer(entity, dmg, { bypassShield, spare })`: whether the blow killed, and what the hearers are told.
    /// `spare` is a duel's blow (the fighter is left at 1 and the duel told).
    ///
    /// CLIENT-DECIDES: src/characters/playerEntity.js:428 hurtPlayer - the device moves its own health for the blows
    /// it is handed.
    pub fn hurt_player(
        &mut self,
        entity: &mut Value,
        dmg: f64,
        bypass_shield: bool,
        spare: bool,
        now_s: f64,
    ) -> (bool, Vec<DoorEvent>) {
        let mut ev = vec![DoorEvent::DoorOpen];
        if self.damage_withheld(now_s) || !pos(dmg) {
            return (false, ev);
        }
        let mut dmg = dmg;
        let port_says = !bypass_shield && !spare;
        let mut seen = (self.trace.is_some() && port_says && (self.foe() || self.served_hurt)).then(Seen::default);
        let finish = |me: &mut Self, seen: Option<Seen>| {
            if let (Some(t), Some(s)) = (me.trace.as_mut(), seen) {
                t.push(s);
            }
        };
        if port_says {
            if let Some(name) = if self.foe() { self.evaded(entity) } else { None } {
                if let Some(s) = seen.as_mut() {
                    s.evade = Some(name);
                }
                finish(self, seen);
                return (false, ev);
            }
            let mut kept = vec![];
            dmg = self.damage_mods(entity, dmg, seen.is_some().then_some(&mut kept));
            if let Some(s) = seen.as_mut() {
                s.kept = kept;
            }
            if !pos(dmg) {
                finish(self, seen);
                return (false, ev);
            }
        }
        if !bypass_shield {
            let reached = dmg;
            dmg = self.damage_shield_pool(entity, dmg);
            if let Some(s) = seen.as_mut().filter(|_| dmg < reached) {
                s.shield = Some(reached - dmg);
            }
            if !pos(dmg) {
                finish(self, seen);
                return (false, ev);
            }
        }
        let h = health(entity);
        let was_alive = h > 0.0;
        if spare && was_alive && h - dmg < 1.0 {
            set_health(entity, 1.0);
            ev.push(DoorEvent::Spared);
            finish(self, seen);
            return (false, ev);
        }
        let max = entity.get("maxHealth").and_then(Value::as_f64).unwrap_or(f64::INFINITY);
        if port_says && was_alive && h - dmg < 1.0 && h >= max && self.foe() {
            set_health(entity, 1.0);
            ev.push(DoorEvent::Hurt { dmg: h - 1.0, before: h, after: 1.0, saved: false });
            finish(self, seen);
            return (false, ev);
        }
        let save = if port_says && was_alive && h - dmg < 1.0 { self.death_saved(entity, dmg) } else { None };
        if let Some(name) = save {
            if let Some(s) = seen.as_mut() {
                s.save = Some(name);
            }
            set_health(entity, 1.0);
            ev.push(DoorEvent::Hurt { dmg: h - 1.0, before: h, after: 1.0, saved: true });
            finish(self, seen);
            return (false, ev);
        }
        let after = (h - dmg).max(0.0);
        set_health(entity, after);
        if port_says {
            ev.push(DoorEvent::Hurt { dmg, before: h, after, saved: false });
        }
        if was_alive && after == 0.0 {
            if self.avoid_death.as_mut().is_some_and(|f| f(entity)) {
                if let Some(s) = seen.as_mut() {
                    s.mercy = true;
                }
                let max = entity.get("maxHealth").and_then(Value::as_f64).unwrap_or(0.0);
                set_health(entity, (max * 0.1).trunc());
                finish(self, seen);
                return (false, ev);
            }
            ev.push(DoorEvent::Death);
            finish(self, seen);
            return (true, ev);
        }
        finish(self, seen);
        (false, ev)
    }
}

/// `forcePlayerDeath(entity)`: a living player is set to 0 and the death heard and shown; false for the dead.
pub fn force_player_death(entity: &mut Value) -> Option<DoorEvent> {
    (health(entity) > 0.0).then(|| {
        set_health(entity, 0.0);
        DoorEvent::Death
    })
}

/// `presentHeardDeath(entity)`: as forcePlayerDeath, the listeners already told.
pub fn present_heard_death(entity: &mut Value) -> Option<DoorEvent> {
    (health(entity) > 0.0).then(|| {
        set_health(entity, 0.0);
        DoorEvent::Presented
    })
}

/// `presentPlayerDeath(entity)`: a player at 0 or below is heard and shown.
pub fn present_player_death(entity: &Value) -> Option<DoorEvent> {
    (health(entity) <= 0.0).then_some(DoorEvent::Death)
}
