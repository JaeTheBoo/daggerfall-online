//! The open zone's numbers and rules: rings, fees, the journey inside it, the party's truce, its foes and their loot,
//! and the record of a death in it. Ported from `src/systems/wild/wildZone.js`; the mask is `super::mask`, the
//! words `super::text`.

use std::collections::HashMap;

use dfo_motor::jsmath as m;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use super::js::{num, round, safe_int, text as jtext, to_int32, to_number};
use super::mask::{wild_inside, wild_ring_at, WildMask};
use super::store_lock::{WildStoreLock, WILD_STORE_LOCK_MS};
use super::text;

/// The zone's name (`WILD_NAME`).
pub const WILD_NAME: &str = "Cyrodiil";
/// The zone's kind (`WILD_KIND`).
pub const WILD_KIND: &str = "cyrodiil";
/// `WILD_FOE_HEALTH_MULT`.
pub const WILD_FOE_HEALTH_MULT: f64 = 4.0;
/// `WILD_FOE_DAMAGE_MULT`.
pub const WILD_FOE_DAMAGE_MULT: f64 = 4.0;
/// `WILD_LOOT_GOLD_MULT`.
pub const WILD_LOOT_GOLD_MULT: f64 = 2.0;
/// `WILD_LOOT_DROP_MULT`.
pub const WILD_LOOT_DROP_MULT: f64 = 2.0;
/// `WILD_LOOT_RARE_MULT`.
pub const WILD_LOOT_RARE_MULT: f64 = 2.0;
/// The rings, 1 the border to 4 the heart (`WILD_RINGS`).
pub const WILD_RINGS: u32 = 4;
/// Each ring's loot multiplier (`WILD_RING_LOOT`).
pub const WILD_RING_LOOT: [f64; 4] = [1.25, 1.5, 1.75, 2.0];
/// `WILD_DEATH_HOLD_S`: seconds before the dead rise.
pub const WILD_DEATH_HOLD_S: f64 = 10.0;
/// `WILD_KILL_CREDIT_MS`.
pub const WILD_KILL_CREDIT_MS: f64 = 10_000.0;
/// `WILD_NEAR_PX`: the hiding band round the zone, map pixels.
pub const WILD_NEAR_PX: f64 = 6.0;
/// `WILD_TRAVEL_FEE`.
pub const WILD_TRAVEL_FEE: f64 = 2500.0;
/// `WILD_TRAVEL_FEES`, by ring.
pub const WILD_TRAVEL_FEES: [f64; 4] = [2500.0, 5000.0, 10000.0, 15000.0];
/// `WILD_TRAVEL_COOLDOWN_MS`.
pub const WILD_TRAVEL_COOLDOWN_MS: f64 = 600_000.0;
/// `WILD_GIANT`: the giant's mobile type.
pub const WILD_GIANT: i64 = 16;
/// `WILD_GIANT_SIZE`.
pub const WILD_GIANT_SIZE: f64 = 4.0;
/// `WILD_GIANT_CHANCE`.
pub const WILD_GIANT_CHANCE: f64 = 0.15;
/// `WILD_GIANT_MAX`.
pub const WILD_GIANT_MAX: u32 = 2;
/// `WILD_GIANT_HEALTH_MULT`.
pub const WILD_GIANT_HEALTH_MULT: f64 = 10.0;
/// `WILD_GIANT_DAMAGE_MULT`.
pub const WILD_GIANT_DAMAGE_MULT: f64 = 4.0;
/// `ZONE_WATCH_SCALE`.
pub const ZONE_WATCH_SCALE: f64 = 10.0;
/// `GREATER_GIANT_NAME`.
pub const GREATER_GIANT_NAME: &str = "Greater Giant";
/// `GREATER_GIANT_CALL`.
pub const GREATER_GIANT_CALL: f64 = 10.0;
/// `GREATER_GIANT_CALL_AT`.
pub const GREATER_GIANT_CALL_AT: f64 = 0.5;
/// `WILD_STRANGER_M`.
pub const WILD_STRANGER_M: f64 = 600.0;
/// `WILD_STRANGER_SEE_M`.
pub const WILD_STRANGER_SEE_M: f64 = 1500.0;
/// `WILD_STRANGER_SLOW_M`.
pub const WILD_STRANGER_SLOW_M: f64 = 200.0;
/// `WILD_STRANGER_RGBA`.
pub const WILD_STRANGER_RGBA: [f32; 4] = [1.0, 0.23, 0.18, 1.0];
/// `WILD_PARTY_TRUCE_MS`.
pub const WILD_PARTY_TRUCE_MS: f64 = 600_000.0;

/// `wildRingLoot`: a ring's loot multiplier (the heart's past the rings).
pub fn wild_ring_loot(ring: f64) -> f64 {
    let i = i64::from(to_int32(ring)) - 1;
    usize::try_from(i).ok().and_then(|i| WILD_RING_LOOT.get(i)).copied().unwrap_or(WILD_RING_LOOT[3])
}
/// `wildRingName`.
pub fn wild_ring_name(ring: f64) -> &'static str {
    const N: [&str; 4] = ["The Borderlands", "The Wilds", "The Heartlands", "The Heart"];
    let i = i64::from(to_int32(ring)) - 1;
    usize::try_from(i).ok().and_then(|i| N.get(i)).copied().unwrap_or("The Heart")
}
/// `wildRingBonus`: "+25% loot".
pub fn wild_ring_bonus(ring: f64) -> String {
    format!("+{}% loot", super::js::num_str(round((wild_ring_loot(ring) - 1.0) * 100.0)))
}
/// `wildTravelFee`: a journey's fee by the ring it lands in.
pub fn wild_travel_fee(ring: f64) -> f64 {
    let r = to_int32(ring);
    let r = if r == 0 { 1 } else { r };
    WILD_TRAVEL_FEES[(r.clamp(1, 4) - 1) as usize]
}
/// `isWildRegion`.
pub fn is_wild_region(region_index: i64, wild_region: i64) -> bool {
    region_index == wild_region
}
/// `wildGiantSize`.
pub fn wild_giant_size(wild_giant: bool) -> f64 {
    if wild_giant {
        WILD_GIANT_SIZE
    } else {
        1.0
    }
}

/// Where the player stands in the zone (`setWildHere`, `wildHere`, `wildRing`, `wildZoneKind`): the world host sets it
/// each frame.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WildHere {
    pub here: bool,
    pub ring: u32,
    pub kind: Option<String>,
}

impl WildHere {
    /// `setWildHere`.
    pub fn set(&mut self, on: bool, ring: f64, kind: Option<&str>) {
        self.here = on;
        let r = to_int32(ring);
        let r = if r == 0 { WILD_RINGS as i32 } else { r };
        self.ring = if on { r.clamp(1, WILD_RINGS as i32) as u32 } else { 0 };
        self.kind = if on { Some(kind.filter(|k| !k.is_empty()).unwrap_or(WILD_KIND).to_string()) } else { None };
    }
}

/// A journey's answer (`wildJourney`).
#[derive(Clone, Debug, PartialEq)]
pub enum Journey {
    /// Allowed, at this fee (0 outside the zone).
    Ok { fee: f64 },
    /// Refused, said so.
    No { text: String },
}

/// `wildJourney`: may a fast journey go from `from` to `to`, and at what fee. No travel across the zone's edge; inside
/// it, one carriage every ten minutes, at the fee of the ring it lands in.
/// CLIENT-DECIDES: the fee and the wait are the client's own check; the gold is taken from its own record.
pub fn wild_journey(
    from: Option<(f64, f64)>,
    to: Option<(f64, f64)>,
    mask: Option<&WildMask>,
    now: f64,
    last_at: Option<f64>,
    gold: f64,
) -> Journey {
    let (Some(mk), Some(f), Some(t)) = (mask, from, to) else { return Journey::Ok { fee: 0.0 } };
    let a = wild_inside(Some(mk), f.0, f.1);
    let b = wild_inside(Some(mk), t.0, t.1);
    if !a && !b {
        return Journey::Ok { fee: 0.0 };
    }
    if a != b {
        return Journey::No { text: if a { text::travel_out() } else { text::travel_in() } };
    }
    let wait = match last_at {
        Some(l) if l.is_finite() => WILD_TRAVEL_COOLDOWN_MS - (now - l),
        _ => 0.0,
    };
    if wait > 0.0 {
        return Journey::No { text: text::travel_wait(m::ceil(wait / 60_000.0)) };
    }
    let fee = wild_travel_fee(f64::from(wild_ring_at(t.0, t.1, Some(mk))));
    if !(gold >= fee) {
        return Journey::No { text: text::travel_poor(fee) };
    }
    Journey::Ok { fee }
}

/// The party's truce (`createPartyTruce`): a mate who leaves the party may not fight me for `ms`.
#[derive(Clone, Debug)]
pub struct PartyTruce {
    ms: f64,
    was: Vec<String>,
    until: HashMap<String, f64>,
}

impl Default for PartyTruce {
    fn default() -> Self {
        Self::new(WILD_PARTY_TRUCE_MS)
    }
}

impl PartyTruce {
    /// `createPartyTruce(ms)`.
    pub fn new(ms: f64) -> Self {
        PartyTruce { ms, was: Vec::new(), until: HashMap::new() }
    }
    /// `frame(peers, now)`: the mates gone since the last frame, now under truce.
    pub fn frame(&mut self, peers: &[String], now: f64) -> Vec<String> {
        let mut gone = Vec::new();
        for id in &self.was {
            if !peers.contains(id) {
                self.until.insert(id.clone(), now + self.ms);
                gone.push(id.clone());
            }
        }
        for id in peers {
            self.until.remove(id);
        }
        self.until.retain(|_, t| *t > now);
        self.was = Vec::new();
        for p in peers {
            if !self.was.contains(p) {
                self.was.push(p.clone());
            }
        }
        gone
    }
    /// `holds(id, now)`.
    pub fn holds(&self, id: &str, now: f64) -> bool {
        self.until.get(id).copied().unwrap_or(0.0) > now
    }
}

/// The loot multipliers a roll reads (`wildLootOpts`' answer, beside the caller's other options).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct LootMults {
    #[serde(rename = "lootDropMult")]
    pub loot_drop_mult: f64,
    #[serde(rename = "lootQualityMult")]
    pub loot_quality_mult: f64,
}

/// `wildLootOpts`: the caller's multipliers (1 when absent) times the ring's.
/// CLIENT-DECIDES: the zone's loot is rolled by the client that kills the foe.
pub fn wild_loot_opts(drop_mult: Option<f64>, quality_mult: Option<f64>, ring: f64) -> LootMults {
    let k = wild_ring_loot(ring);
    LootMults { loot_drop_mult: drop_mult.unwrap_or(1.0) * k, loot_quality_mult: quality_mult.unwrap_or(1.0) * k }
}

/// The fields of a foe the zone reads and writes (`applyWildFoe`, `wildFoeLoot`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WildFoe {
    pub wild_foe: bool,
    pub wild_ring: Option<f64>,
    pub wild_tier_mult: Option<f64>,
    pub max_health: Option<f64>,
    pub health: Option<f64>,
    pub health_mult: Option<f64>,
    pub damage_scale: Option<f64>,
}

/// `wildFoeLoot`: a zone foe's loot multiplier, 1 for another.
pub fn wild_foe_loot(e: &WildFoe) -> f64 {
    if e.wild_foe {
        wild_ring_loot(e.wild_ring.unwrap_or(f64::NAN))
    } else {
        1.0
    }
}

/// `applyWildFoe`: make a foe the zone's - four times the health (when `own`) and damage, by its ring's tier.
/// CLIENT-DECIDES: the client that spawns a foe scales it; the servers never see the multiplier.
pub fn apply_wild_foe(e: &mut WildFoe, own: bool, ring: f64) -> bool {
    if e.wild_foe {
        return false;
    }
    e.wild_foe = true;
    let r = to_int32(ring);
    let r = if r == 0 { WILD_RINGS as i32 } else { r };
    let ring = f64::from(r.clamp(1, WILD_RINGS as i32));
    e.wild_ring = Some(ring);
    let tier = wild_ring_loot(ring);
    e.wild_tier_mult = Some(tier);
    if own {
        let mh = e.max_health.filter(|x| *x != 0.0 && !x.is_nan()).unwrap_or(1.0);
        let mh = m::max(1.0, round(mh * WILD_FOE_HEALTH_MULT * tier));
        e.max_health = Some(mh);
        e.health = Some(mh);
        e.health_mult = Some(e.health_mult.unwrap_or(1.0) * WILD_FOE_HEALTH_MULT * tier);
    }
    let prior = e.damage_scale.filter(|d| d.is_finite() && *d > 0.0).unwrap_or(1.0);
    e.damage_scale = Some(prior * WILD_FOE_DAMAGE_MULT * tier);
    true
}

/// `wildPileMore`: the ring's extra pile - a second roll always in the heart, else by chance of the ring's extra.
/// CLIENT-DECIDES: the extra loot pile is rolled by the client.
pub fn wild_pile_more<T>(
    items: &mut Vec<T>,
    roll: impl FnOnce() -> Option<Vec<T>>,
    ring: f64,
    rand: &mut impl FnMut() -> f64,
) {
    let extra = wild_ring_loot(ring) - 1.0;
    if extra >= 1.0 || rand() < extra {
        if let Some(more) = roll() {
            items.extend(more);
        }
    }
}

/// The letters of credit a death took (`wildLettersOf`'s answer).
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct WildLetters {
    pub n: f64,
    pub gold: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tenth: Option<f64>,
}

/// The letter of credit's template (`src/net/realm/realmGoldLaw.js` `REALM_LETTER_TEMPLATE`).
pub const REALM_LETTER_TEMPLATE: f64 = 275.0;

/// `wildLettersOf(items)`: the letters among `items` and their worth; `tenth_gold` is the list's `letters.gold` (a
/// tenth of the letters, lowered in place, the service's word).
pub fn wild_letters_of(items: Option<&Value>, tenth_gold: Option<&Value>) -> WildLetters {
    let empty = Vec::new();
    let list = items.and_then(Value::as_array).unwrap_or(&empty);
    let letters: Vec<&Value> =
        list.iter().filter(|it| num(it.get("templateIndex")) == Some(REALM_LETTER_TEMPLATE)).collect();
    let mut gold = 0.0;
    for it in &letters {
        if let Some(v) = safe_int(it.get("value")).filter(|v| *v > 0.0) {
            gold += v;
        }
    }
    let t = m::max(0.0, m::floor(or_zero(to_number(tenth_gold))));
    WildLetters { n: letters.len() as f64, gold, tenth: if t > 0.0 { Some(t) } else { None } }
}

fn or_zero(x: f64) -> f64 {
    if x == 0.0 || x.is_nan() {
        0.0
    } else {
        x
    }
}

/// A death in the zone as the page shows it (`setWildDeath`'s record).
#[derive(Clone, Debug, PartialEq)]
pub struct WildDeath {
    pub killer: Option<String>,
    pub kill: bool,
    pub dropped: f64,
    pub claimed: Option<String>,
    pub held: bool,
    pub burnt: f64,
    pub letters: WildLetters,
    pub insured: f64,
    pub shield: bool,
    pub last: f64,
    pub away: bool,
    pub kind: String,
    /// Seconds of the hold already served.
    pub served: f64,
}

impl WildDeath {
    /// The record as the JS holds it, for a reader or a test.
    pub fn to_value(&self) -> Value {
        json!({
            "killer": self.killer, "kill": self.kill, "dropped": self.dropped, "claimed": self.claimed,
            "held": self.held, "burnt": self.burnt, "letters": self.letters, "insured": self.insured,
            "shield": self.shield, "last": self.last, "away": self.away, "kind": self.kind, "served": self.served,
        })
    }
}

/// The page's death in the zone (`setWildDeath`, `wildDeath`, `wildDeathKill`, `wildFallHeard`, `wildDeathAtHand`).
#[derive(Clone, Debug, Default)]
pub struct WildDeathState {
    pub death: Option<WildDeath>,
    killed: bool,
    fell: Option<Value>,
}

fn int_of(v: Option<&Value>) -> f64 {
    f64::from(to_int32(to_number(v)))
}

impl WildDeathState {
    /// `setWildDeath(d)`: `None` clears it. `d`'s `letters` is a list; `letters_gold` is the list's `letters.gold`.
    pub fn set(&mut self, d: Option<&Value>, letters_gold: Option<&Value>, here: &WildHere) {
        let Some(d) = d.filter(|d| !d.is_null()) else {
            self.killed = false;
            self.fell = None;
            self.death = None;
            return;
        };
        let prev = self.death.as_ref();
        let served_in = match d.get("served") {
            None | Some(Value::Null) => prev.map_or(f64::NAN, |p| p.served),
            v => to_number(v),
        };
        let served = m::min(WILD_DEATH_HOLD_S, or_zero(m::max(0.0, served_in)));
        let killer = jtext(d.get("killer")).map(str::to_string);
        if d.get("kill") == Some(&Value::Bool(true)) || killer.is_some() {
            self.killed = true;
        }
        let away =
            d.get("away") == Some(&Value::Bool(true)) || (d.get("away").is_none() && prev.is_some_and(|p| p.away));
        let kind = match d.get("kind") {
            Some(Value::String(k)) => k.clone(),
            _ => prev.map(|p| p.kind.clone()).or_else(|| here.kind.clone()).unwrap_or_else(|| WILD_KIND.into()),
        };
        self.death = Some(WildDeath {
            killer,
            kill: self.killed,
            dropped: m::max(0.0, int_of(d.get("dropped"))),
            claimed: jtext(d.get("claimed")).map(str::to_string),
            held: d.get("held") == Some(&Value::Bool(true)),
            burnt: m::max(0.0, int_of(d.get("burnt"))),
            letters: wild_letters_of(d.get("letters"), letters_gold),
            insured: m::max(0.0, int_of(d.get("insured"))),
            shield: d.get("shield") == Some(&Value::Bool(true)),
            last: m::max(0.0, m::floor(or_zero(to_number(d.get("last"))))),
            away,
            kind,
            served,
        });
    }
    /// `wildDeathKill`.
    pub fn killed(&self) -> bool {
        self.killed
    }
    /// `wildFallHeard`.
    pub fn fell(&self) -> Option<&Value> {
        self.fell.as_ref()
    }
    /// `wildDeathAtHand(fell, name)`: a player's hand felled me - the store locks a pick's minute past now.
    pub fn at_hand(&mut self, fell: Option<Value>, name: Option<&str>, lock: &mut WildStoreLock, now: f64) {
        if let Some(f) = fell.filter(|f| !f.is_null()) {
            self.fell = Some(f);
        }
        self.killed = true;
        lock.note_blow(now + WILD_STORE_LOCK_MS);
        if let Some(d) = &mut self.death {
            d.kill = true;
            if d.killer.is_none() {
                d.killer = name.filter(|n| !n.is_empty()).map(str::to_string);
            }
        }
    }
}

/// `wildDeathSlain`: the death screen's head, "" for no player's kill or one while away.
pub fn wild_death_slain(d: Option<&WildDeath>) -> String {
    match d {
        Some(d) if !d.away && (d.killer.is_some() || d.kill) => text::death_slain(d.killer.as_deref()),
        _ => String::new(),
    }
}

/// `wildDeathLines`: the death screen's lines.
pub fn wild_death_lines(d: Option<&WildDeath>) -> Vec<String> {
    let Some(d) = d else { return vec![] };
    if d.away {
        let mut out = vec![text::death_away(d.killer.as_deref())];
        out.extend(wild_death_lines(Some(&WildDeath { away: false, ..d.clone() })));
        return out;
    }
    let k = d.killer.as_deref();
    let head = if d.shield {
        text::death_shield()
    } else if d.killer.is_some() || d.kill {
        match &d.claimed {
            Some(c) if d.held => text::death_held(k, Some(c)),
            Some(c) => text::death_claim(k, Some(c)),
            None => text::death_pvp(k),
        }
    } else {
        text::death_kept()
    };
    [
        head,
        text::death_drop(d.dropped),
        text::death_insured(d.insured),
        text::death_burnt(d.burnt),
        text::death_letters(d.letters.n, d.letters.gold),
        if d.last != 0.0 {
            text::death_last(k, d.last)
        } else {
            text::death_letters_tenth(d.letters.tenth.unwrap_or(0.0))
        },
        text::zone_word("deathHold", Some(&d.kind)).unwrap_or_default(),
    ]
    .into_iter()
    .filter(|s| !s.is_empty())
    .collect()
}
