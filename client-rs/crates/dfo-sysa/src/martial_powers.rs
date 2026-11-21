//! The martial paths' passives and riders in play (`src/systems/martialPowers.js`): the blow's extra percent and its
//! carried fraction, Flowing Steel's stacks, the windows a signature opens, the guard off a foe's blow, the evasion,
//! Stand Firm, Grit, the kill's heals and the riders a landed signature answers.
//!
//! The JS keys its marks and carries by object; here every body and weapon is a [`Body`] or a string id the host
//! hands in. What a power does to the world (a heal, fatigue, a follow-up blow, a cast, a line) comes back as an
//! [`Effect`] for the host to apply: the heal's own carry is `healMine`'s (src/systems/playerHeal.js), not this module's.

// `!(x > 0)` is the JS's test: it is true for NaN as well.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

use std::collections::HashMap;

use dfo_loot::powers::{Ceiling, TOLL_REFUND_S};

use crate::martial_paths::{martial_words, n, signature_by_id};

/// All a path's percents onto one blow, at most.
pub const MARTIAL_BLOW_MOST: f64 = 40.0;
/// The powers' registry name (the door's roll is asked by it).
pub const MARTIAL_POWERS: &str = "martialPowers";

/// What the host knows of one body when a power asks.
#[derive(Clone, Debug, PartialEq)]
pub struct Body {
    /// The body's identity: marks, dazes and first blows are kept by it.
    pub id: String,
    /// `awakeMartialId(entity)`: none in a refereed fight or in beast form.
    pub path: Option<String>,
    /// `ownPowers(entity)`.
    pub own_powers: bool,
    pub is_player: bool,
    pub warded: bool,
    /// The City Watch or a player's ally: no rider and no kill counts on it.
    pub never_counts: bool,
    /// `foeGroup(entity)`: 'undead', 'daedra', 'animal', 'humanoid' or none.
    pub group: Option<String>,
    /// `healthShare(entity) ?? 1`.
    pub share: f64,
    /// Its health when finite.
    pub health: Option<f64>,
    pub max_health: f64,
    /// Its fatigue when finite.
    pub fatigue: Option<f64>,
    /// `maxFatigue(entity)`.
    pub max_fatigue: f64,
    /// `mentorPowerScale(entity)`.
    pub mentor: f64,
}

impl Body {
    fn scaled(&self, x: f64) -> f64 {
        if self.mentor == 1.0 || !x.is_finite() {
            x
        } else {
            x * self.mentor
        }
    }
    fn foe(&self) -> bool {
        !self.is_player && !self.warded
    }
    fn undead_or_daedra(&self) -> bool {
        matches!(self.group.as_deref(), Some("undead" | "daedra"))
    }
    fn is(&self, path: &str) -> bool {
        self.path.as_deref() == Some(path)
    }
}

/// What a power does, for the host to apply.
#[derive(Clone, Debug, PartialEq)]
pub enum Effect {
    /// `healMine(me, amount)`.
    Heal(f64),
    /// My fatigue set to this.
    Fatigue(f64),
    /// The struck foe takes `n` again, its number tagged `word` (the door's hurtFoe, or owed to the relay's claim).
    Again { target: String, n: f64, word: String },
    /// A rider's bundle cast on me: `castOnPlayer` with an effect of this type and subtype lasting `rounds`.
    Cast { name: String, kind: f64, sub: f64, rounds: f64 },
    /// A line for the HUD.
    Say(String),
}

/// The passive's HUD chip (`martialHudChips`).
#[derive(Clone, Debug, PartialEq)]
pub struct Chip {
    pub key: &'static str,
    pub set: &'static str,
    pub name: String,
    pub text: String,
    pub state: &'static str,
}

/// The stat and skill folds of Light Step and Windborne (`martialFold`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Fold {
    pub stats: Vec<(&'static str, f64)>,
    pub skills: Vec<(usize, f64)>,
}

/// One seat's (or the session's) windows, stacks and marks, and its carried fractions (`fresh()` and `_carry`).
#[derive(Clone, Debug, Default)]
pub struct MartialPowers {
    flow: f64,
    flow_until: f64,
    rhythm_until: f64,
    rally_until: f64,
    quick_until: f64,
    evade_until: f64,
    guard_until: f64,
    guard_owed: f64,
    leech_until: f64,
    stand_ready: f64,
    marks: HashMap<String, f64>,
    dazed: HashMap<String, f64>,
    struck: Vec<String>,
    uses: HashMap<String, Vec<String>>,
    felling: HashMap<String, f64>,
    carry: HashMap<String, f64>,
}

/// `fatigueMine(entity, pct)`: `pct` of its most back, never past it.
fn fatigue_mine(e: &Body, pct: f64, out: &mut Vec<Effect>) {
    let Some(f) = e.fatigue else { return };
    if !(pct > 0.0) {
        return;
    }
    let most = e.max_fatigue;
    if most > 0.0 {
        out.push(Effect::Fatigue(crate::js::jsmath::min(most, f + crate::js::round(most * pct / 100.0))));
    }
}

fn again(target: &Body, amount: f64, word: &str) -> Effect {
    Effect::Again {
        target: target.id.clone(),
        n: crate::js::jsmath::max(1.0, crate::js::round(amount)),
        word: word.into(),
    }
}

fn technique_name(path: &str) -> String {
    martial_words(path).map(|w| w.technique).unwrap_or_default()
}

impl MartialPowers {
    fn flow_stacks(&self, now: f64) -> f64 {
        if now < self.flow_until {
            self.flow
        } else {
            0.0
        }
    }

    /// `martialBlowPct(attacker, target, info)`: the percent my blow at a foe lands harder now.
    pub fn blow_pct(&self, now: f64, attacker: &Body, target: &Body, unaware: bool) -> f64 {
        let Some(id) = attacker.path.as_deref() else { return 0.0 };
        let mut pct = 0.0;
        match id {
            "blademaster" => pct += n("flowingSteel", "pct") * self.flow_stacks(now),
            "warblade" if now < self.rally_until => pct += n("rallyingCleave", "pct"),
            "ranger" => {
                if target.group.as_deref() == Some("animal") {
                    pct += n("huntersInstinct", "pct");
                }
                if now < self.marks.get(&target.id).copied().unwrap_or(0.0) {
                    pct += n("huntersMark", "pct");
                }
            }
            "cutthroat" if unaware => pct += n("cheapShot", "pct"),
            "assassin" if !self.struck.contains(&target.id) => pct += n("openingStrike", "pct"),
            "berserker" if attacker.share < n("frenzy", "below") => pct += n("frenzy", "pct"),
            "crusader" if target.undead_or_daedra() => pct += n("purge", "pct"),
            _ => {}
        }
        attacker.scaled(crate::js::jsmath::min(MARTIAL_BLOW_MOST, pct))
    }

    /// `martialBlow(weapon, damage, attacker, target, info)`: the blow with the percent in whole points, the fraction
    /// carried on `weapon` (my fists: the attacker). An estimate carries nothing.
    #[allow(clippy::too_many_arguments)]
    pub fn blow(
        &mut self,
        ceiling: &mut Ceiling,
        now: f64,
        weapon: Option<&str>,
        damage: f64,
        attacker: &Body,
        target: &Body,
        unaware: bool,
        estimate: bool,
    ) -> f64 {
        if !(damage > 0.0) || !attacker.own_powers || !target.foe() {
            return damage;
        }
        let pct = ceiling.blow_room(self.blow_pct(now, attacker, target, unaware), Some("martial"));
        if !(pct > 0.0) {
            return damage;
        }
        let key = weapon.unwrap_or(&attacker.id).to_string();
        let exact = damage * pct / 100.0 + self.carry.get(&key).copied().unwrap_or(0.0);
        let more = (exact + 1e-9).floor();
        if !estimate {
            self.carry.insert(key, crate::js::jsmath::max(0.0, exact - more));
        }
        damage + more
    }

    /// `martialStrike(attacker, target, damage, weapon, info)`: a blow of mine that landed. `blow` is false for a
    /// landing that is no blow of the swing (`info.blow === false`).
    pub fn strike(&mut self, now: f64, attacker: &Body, target: &Body, damage: f64, blow: bool) -> Vec<Effect> {
        let mut out = Vec::new();
        if !(damage > 0.0) || !attacker.own_powers || !target.foe() {
            return out;
        }
        if attacker.is("blademaster") && blow {
            self.flow = crate::js::jsmath::min(n("flowingSteel", "stacks"), self.flow_stacks(now) + 1.0);
            self.flow_until = now + n("flowingSteel", "seconds");
        }
        if attacker.is("berserker") && now < self.leech_until {
            let took = target.health.map_or(damage, |h| crate::js::jsmath::min(damage, crate::js::jsmath::max(0.0, h)));
            out.push(Effect::Heal(took * attacker.scaled(n("savageWhirl", "leech")) / 100.0));
        }
        if !self.struck.contains(&target.id) {
            self.struck.push(target.id.clone());
        }
        out
    }

    /// `martialPace(ctx)`: the swing's quickening.
    pub fn pace(&self, now: f64, e: &Body) -> f64 {
        match e.path.as_deref() {
            Some("warblade") if now < self.rhythm_until => e.scaled(n("warRhythm", "pct")),
            Some("bladedancer") if now < self.quick_until => e.scaled(n("cyclone", "pace")),
            Some("berserker") if e.share < n("frenzy", "below") => e.scaled(n("frenzy", "pace")),
            _ => 0.0,
        }
    }

    /// `martialGuardPct(entity)`: the percent lighter a foe's blow lands on me. `pending`: the blow the damage door
    /// took as it opened (`pendingPlayerBlow()`), with its attacker's id when it has one.
    pub fn guard_pct(&self, now: f64, e: &Body, pending: Option<Option<&str>>) -> f64 {
        let Some(id) = e.path.as_deref() else { return 0.0 };
        let Some(attacker) = pending else { return 0.0 };
        match id {
            "vanguard" => e.scaled(n("ironDiscipline", "lighter")),
            "juggernaut" if now < self.guard_until => e.scaled(n("earthsplitter", "lighter")),
            "brawler" => match attacker {
                Some(a) if now < self.dazed.get(a).copied().unwrap_or(0.0) => e.scaled(n("knockout", "lighter")),
                _ => 0.0,
            },
            _ => 0.0,
        }
    }

    /// `martialDamageMod(entity, dmg)`: a foe's blow lighter, whole points with the fraction carried.
    pub fn damage_mod(
        &mut self,
        ceiling: &mut Ceiling,
        now: f64,
        e: &Body,
        pending: Option<Option<&str>>,
        dmg: f64,
    ) -> f64 {
        let pct = self.guard_pct(now, e, pending);
        if !(pct > 0.0) || !(dmg > 0.0) {
            return dmg;
        }
        let owed = dmg * ceiling.guard_room(pct, Some("martial")) / 100.0 + self.guard_owed;
        let cut = (owed + 1e-9).floor();
        self.guard_owed = owed - cut;
        crate::js::jsmath::max(0.0, dmg - cut)
    }

    /// `martialEvade(entity)`: Dancer's Step or Phantom Strike's window turns a foe's blow aside. `roll` is the
    /// door's roll in [0, 1) (the game server's when it serves the blow).
    pub fn evade(&self, now: f64, e: &Body, pending: bool, roll: impl FnOnce() -> f64) -> (bool, Vec<Effect>) {
        let Some(id) = e.path.as_deref() else { return (false, Vec::new()) };
        if !pending {
            return (false, Vec::new());
        }
        let one_in = match id {
            "bladedancer" => n("dancersStep", "oneIn"),
            "shadowdancer" if now < self.evade_until => n("phantomStrike", "oneIn"),
            _ => 0.0,
        };
        if !(one_in > 0.0) || !(roll() < e.mentor / one_in) {
            return (false, Vec::new());
        }
        (true, vec![Effect::Say(crate::js::t("You dodge the attack.", &[]))])
    }

    /// `martialHurt(entity, { before, after, saved })`: Stand Firm, while ready.
    pub fn hurt(&mut self, now: f64, e: &Body, before: f64, after: f64, saved: bool) -> Vec<Effect> {
        if !e.is("juggernaut") || saved || !(after > 0.0) || !(e.max_health > 0.0) {
            return Vec::new();
        }
        let line = e.max_health * n("standFirm", "below");
        if !(after < line && before >= line) || now < self.stand_ready {
            return Vec::new();
        }
        self.stand_ready = now + n("standFirm", "recover");
        vec![
            Effect::Heal(e.max_health * e.scaled(n("standFirm", "heal")) / 100.0),
            Effect::Say(crate::js::t("Stand Firm: you hold your ground.", &[])),
        ]
    }

    /// `martialRound(entity)`: Grit's health and fatigue each round. `held` is the made level's regeneration share
    /// (`regenShare(n, 'grit', entity)`, src/systems/courtRules.js).
    pub fn round(&self, e: &Body, held: impl FnOnce(f64) -> f64) -> Vec<Effect> {
        let mut out = Vec::new();
        if !e.is("brawler") {
            return out;
        }
        if let Some(h) = e.health {
            if h > 0.0 && h < e.max_health {
                let got = held(e.max_health * e.scaled(n("grit", "health")) / 100.0);
                if got > 0.0 {
                    out.push(Effect::Heal(got));
                }
            }
        }
        fatigue_mine(e, e.scaled(n("grit", "fatigue")), &mut out);
        out
    }

    /// `martialKill(foe)`: my kill's War Rhythm, Bloodlust, Tireless and Felling Strike's heal.
    pub fn kill(&mut self, now: f64, me: &Body, foe: &Body) -> Vec<Effect> {
        let mut out = Vec::new();
        if foe.never_counts {
            return out;
        }
        match me.path.as_deref() {
            Some("warblade") => self.rhythm_until = now + n("warRhythm", "seconds"),
            Some("bloodletter") => out.push(Effect::Heal(me.max_health * me.scaled(n("bloodlust", "health")) / 100.0)),
            Some("woodsman") => {
                fatigue_mine(me, me.scaled(n("tireless", "fatigue")), &mut out);
                if let Some(at) = self.felling.get(&foe.id).copied() {
                    if now - at <= TOLL_REFUND_S {
                        out.push(Effect::Heal(me.max_health * me.scaled(n("fellingStrike", "heal")) / 100.0));
                        self.felling.remove(&foe.id);
                    }
                }
            }
            _ => {}
        }
        out
    }

    /// `martialUsed({ id, entity })`: my path's signature went, and its window opens.
    pub fn used(&mut self, now: f64, signature: &str, e: &Body) {
        let Some(path) = e.path.as_deref() else { return };
        let Some(form) = signature_by_id(signature) else { return };
        if form["path"].as_str() != Some(path) {
            return;
        }
        let (slot, name) = match path {
            "warblade" => (&mut self.rally_until, "rallyingCleave"),
            "bladedancer" => (&mut self.quick_until, "cyclone"),
            "shadowdancer" => (&mut self.evade_until, "phantomStrike"),
            "juggernaut" => (&mut self.guard_until, "earthsplitter"),
            "berserker" => (&mut self.leech_until, "savageWhirl"),
            _ => return,
        };
        *slot = now + n(name, "seconds");
    }

    /// The struck foe's place among the distinct foes this press's rider answered; 0 for one answered already.
    fn foe_of_use(&mut self, token: Option<&str>, foe: &str) -> f64 {
        let Some(token) = token else { return 1.0 };
        let u = self.uses.entry(token.to_string()).or_default();
        if u.iter().any(|f| f == foe) {
            return 0.0;
        }
        u.push(foe.to_string());
        u.len() as f64
    }

    /// `martialLanded({ blow, foe, damage })`: my path's signature reached `foe`. `token`: the press's use token
    /// (none when it carries no object); `unaware`: `foeUnaware(foe)`.
    #[allow(clippy::too_many_arguments)]
    pub fn landed(
        &mut self,
        now: f64,
        me: &Body,
        signature: &str,
        token: Option<&str>,
        foe: &Body,
        unaware: bool,
        damage: f64,
    ) -> Vec<Effect> {
        let mut out = Vec::new();
        let Some(id) = me.path.as_deref() else { return out };
        let Some(form) = signature_by_id(signature) else { return out };
        if form["path"].as_str() != Some(id) || !foe.foe() || foe.never_counts {
            return out;
        }
        let landed = if damage.is_finite() && damage > 0.0 { damage } else { 0.0 };
        if landed == 0.0 {
            return out;
        }
        let name = technique_name(id);
        let k = me.mentor;
        match id {
            "blademaster" => out.push(again(foe, landed * n("thousandCuts", "share") * k, &name)),
            "vanguard" => {
                let c = self.foe_of_use(token, &foe.id);
                if c > 0.0 && c <= n("judgement", "foes") {
                    out.push(Effect::Heal(me.max_health * n("judgement", "heal") * k / 100.0));
                }
            }
            "ranger" => {
                self.marks.insert(foe.id.clone(), now + n("huntersMark", "seconds"));
            }
            "bloodletter" if foe.share < n("guttingLunge", "below") => out.push(again(foe, landed * k, &name)),
            "cutthroat" if unaware => out.push(again(foe, landed * (n("blackjack", "times") - 1.0) * k, &name)),
            "assassin" => {
                if self.foe_of_use(token, &foe.id) == 1.0 {
                    let rounds = crate::js::jsmath::max(1.0, n("vanishingStrike", "rounds").trunc()) + 1.0;
                    out.push(Effect::Cast { name, kind: 23.0, sub: 0.0, rounds });
                }
            }
            "woodsman" => {
                self.felling.insert(foe.id.clone(), now);
            }
            "crusader" if foe.undead_or_daedra() => {
                out.push(again(foe, landed * n("hallowedStrike", "share") * k, &name))
            }
            "brawler" => {
                self.dazed.insert(foe.id.clone(), now + n("knockout", "seconds"));
            }
            "windrunner" => {
                let c = self.foe_of_use(token, &foe.id);
                if c > 0.0 && c <= n("windstrike", "foes") {
                    fatigue_mine(me, n("windstrike", "fatigue") * k, &mut out);
                }
            }
            _ => {}
        }
        out
    }

    /// `martialHudChips(entity, now)`: Flowing Steel's stacks and seconds left, for the Blademaster with a stack up.
    pub fn hud_chips(&self, now: f64, e: &Body) -> Vec<Chip> {
        if !e.is("blademaster") {
            return Vec::new();
        }
        let stacks = self.flow_stacks(now);
        if stacks == 0.0 {
            return Vec::new();
        }
        let name = martial_words("blademaster").map(|w| w.passive_name).unwrap_or_default();
        vec![Chip {
            key: "flowing-steel",
            set: "martial",
            name: format!("{name} {}", crate::js::num_str(stacks)),
            text: format!("{}s", crate::js::num_str(crate::js::jsmath::max(0.0, (self.flow_until - now).ceil()))),
            state: "active",
        }]
    }
}

/// `martialFold(entity)`: Light Step's agility and dodging, Windborne's speed, running and jumping.
pub fn fold(e: &Body) -> Fold {
    use dfo_sheet::skills::id as sk;
    let at = |x: f64| crate::js::round(e.scaled(x));
    match e.path.as_deref() {
        Some("shadowdancer") => Fold {
            stats: vec![("agility", at(n("lightStep", "agility")))],
            skills: vec![(sk::DODGING, at(n("lightStep", "dodging")))],
        },
        Some("windrunner") => Fold {
            stats: vec![("speed", at(n("windborne", "speed")))],
            skills: vec![(sk::RUNNING, at(n("windborne", "running"))), (sk::JUMPING, at(n("windborne", "jumping")))],
        },
        _ => Fold::default(),
    }
}
