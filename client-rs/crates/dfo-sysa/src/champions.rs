//! `src/systems/champions.js`: champion foes - one in fourteen or so of a dungeon's foes (by the place and the foe's
//! index) and of the street's, each with one trait: double health and a quarter more damage, then the trait's own.
//! The page rolls and applies them to the foes it hosts (CLIENT-DECIDES: the game server would roll the champion
//! and own its health, its drink and its thorns).

use serde_json::{json, Value};

pub const CHAMPION_PER_MILLE: u32 = 70;
pub const CHAMPION_MIN_LEVEL: f64 = 3.0;
pub const CHAMPION_HEALTH: f64 = 2.0;
pub const CHAMPION_DAMAGE: f64 = 1.25;
/// `src/characters/mobile/mobileTypes.js` KNIGHT_CITY_WATCH: the watch is never a champion.
pub const KNIGHT_CITY_WATCH: f64 = 146.0;

/// One trait.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ChampionTrait {
    pub id: &'static str,
    pub name: &'static str,
    pub text: &'static str,
    pub damage: Option<f64>,
    pub health: Option<f64>,
    pub speed: Option<f64>,
    pub drink: Option<f64>,
    pub thorns: Option<f64>,
}

const NONE: ChampionTrait =
    ChampionTrait { id: "", name: "", text: "", damage: None, health: None, speed: None, drink: None, thorns: None };

/// `CHAMPION_TRAITS`.
pub const CHAMPION_TRAITS: [ChampionTrait; 5] = [
    ChampionTrait { id: "mighty", name: "Mighty", text: "Its blows hit 50% harder", damage: Some(1.5), ..NONE },
    ChampionTrait {
        id: "stalwart",
        name: "Stalwart",
        text: "It has 50% more health, on top of a champion's double",
        health: Some(1.5),
        ..NONE
    },
    ChampionTrait {
        id: "swift",
        name: "Swift",
        text: "It has 30 more Speed, so it closes in and attacks sooner",
        speed: Some(30.0),
        ..NONE
    },
    ChampionTrait {
        id: "vampiric",
        name: "Vampiric",
        text: "It heals for half the damage it deals you",
        drink: Some(50.0),
        ..NONE
    },
    ChampionTrait {
        id: "thorned",
        name: "Thorned",
        text: "Your hits on it hurt you for a seventh of their damage",
        thorns: Some(7.0),
        ..NONE
    },
];

/// `championTrait(id)`.
pub fn champion_trait(id: &str) -> Option<&'static ChampionTrait> {
    CHAMPION_TRAITS.iter().find(|t| t.id == id)
}
/// `championIndex(id)`: -1 for none.
pub fn champion_index(id: &str) -> i64 {
    CHAMPION_TRAITS.iter().position(|t| t.id == id).map_or(-1, |i| i as i64)
}
/// `championOf(entity)`.
pub fn champion_of(entity: &Value) -> Option<&'static ChampionTrait> {
    match entity.get("champion") {
        Some(v) if crate::js::truthy(v) => v.as_str().and_then(champion_trait),
        _ => None,
    }
}

/// `properName(entity)`: a revenant's name, capitalised.
pub fn proper_name(entity: &Value) -> Option<String> {
    let n = entity.get("properName").and_then(Value::as_str).unwrap_or("");
    let mut c = n.chars();
    let first = c.next()?;
    // the JS upper-cases one UTF-16 unit; a name's first letter is never past the BMP
    Some(first.to_uppercase().collect::<String>() + c.as_str())
}

/// The FNV-1a mix of each number's low 32 bits (`Math.trunc(Number(n) || 0) >>> 0`).
pub fn mix(ns: &[f64]) -> u32 {
    let mut h: u32 = 0x811c_9dc5;
    for &n in ns {
        let mut v = crate::js::to_uint32(if n.is_nan() { 0.0 } else { n.trunc() });
        for _ in 0..4 {
            h ^= v & 0xff;
            h = h.wrapping_mul(0x0100_0193);
            v >>= 8;
        }
    }
    h
}

/// `markDungeonChampions(records, locationKey)`: the dungeon's foes made champions by place and index (only with
/// loot rarity on); how many. Each chosen record's `champion` is set to its trait's index.
pub fn mark_dungeon_champions(records: &mut [Value], location_key: f64, rarity_on: bool) -> usize {
    if !rarity_on {
        return 0;
    }
    let mut n = 0;
    for (i, e) in records.iter_mut().enumerate() {
        let skip = !e.is_object()
            || e.get("allied").is_some_and(crate::js::truthy)
            || e.get("champion").is_some_and(|c| !c.is_null());
        if skip {
            continue;
        }
        let h = mix(&[location_key, i as f64, f64::from(0x10071)]);
        if h % 1000 < CHAMPION_PER_MILLE {
            e["champion"] = json!((h >> 10) % CHAMPION_TRAITS.len() as u32);
            n += 1;
        }
    }
    n
}

/// The street's champion roll: a counter per page, so two foes stood on one spot roll apart.
#[derive(Debug, Clone, Default)]
pub struct StreetChampions {
    n: f64,
}

impl StreetChampions {
    /// `rollStreetChampion(feet, mobileType)`: a trait's index, or None.
    pub fn roll(&mut self, feet: Option<[f64; 3]>, mobile_type: f64, rarity_on: bool) -> Option<u32> {
        if !rarity_on {
            return None;
        }
        let at = |v: f64| crate::js::round((if v.is_nan() { 0.0 } else { v }) * 64.0);
        let (x, z) = feet.map_or((0.0, 0.0), |f| (f[0], f[2]));
        self.n += 1.0;
        let h = mix(&[at(x), at(z), mobile_type, self.n, f64::from(0x57ee7)]);
        (h % 1000 < CHAMPION_PER_MILLE).then_some((h >> 10) % CHAMPION_TRAITS.len() as u32)
    }
}

/// `championTraitFor(entity, traitIndex)`: the trait, where this foe may carry one.
pub fn champion_trait_for(entity: &Value, trait_index: f64, rarity_on: bool) -> Option<&'static ChampionTrait> {
    if !entity.is_object() || !crate::js::is_integer(trait_index) || !rarity_on || trait_index < 0.0 {
        return None;
    }
    let t = CHAMPION_TRAITS.get(trait_index as usize)?;
    if f64::from(crate::js::to_int32(crate::js::to_number(entity.get("level")))) < CHAMPION_MIN_LEVEL {
        return None;
    }
    let ally = |k: &str| entity.get(k).and_then(Value::as_str) == Some("PlayerAlly");
    if entity.get("mobileType").and_then(Value::as_f64) == Some(KNIGHT_CITY_WATCH) || ally("team") || ally("mobileTeam")
    {
        return None;
    }
    Some(t)
}

/// `applyChampion(entity, traitIndex)`: the trait set and its health, damage and speed stood. The unquiet mark
/// (`own`) is the revenants' (their crate marks it on a true answer).
pub fn apply_champion(entity: &mut Value, trait_index: f64, rarity_on: bool) -> bool {
    let Some(t) = champion_trait_for(entity, trait_index, rarity_on) else { return false };
    let num = |e: &Value, k: &str| e.get(k).and_then(Value::as_f64);
    let hp = CHAMPION_HEALTH * t.health.unwrap_or(1.0);
    let max = crate::js::jsmath::max(1.0, crate::js::round(num(entity, "maxHealth").unwrap_or(1.0) * hp));
    let mult = num(entity, "healthMult").unwrap_or(1.0) * hp;
    let scale =
        num(entity, "damageScale").filter(|x| x.is_finite()).unwrap_or(1.0) * CHAMPION_DAMAGE * t.damage.unwrap_or(1.0);
    entity["champion"] = json!(t.id);
    entity["maxHealth"] = crate::js::jnum(max);
    entity["health"] = crate::js::jnum(max);
    entity["healthMult"] = crate::js::jnum(mult);
    entity["damageScale"] = crate::js::jnum(scale);
    if let Some(sp) = t.speed {
        // a truthy `stats` that is no object takes the field in the JS and keeps nothing a rule reads
        if let Some(stats) = entity.get_mut("stats").and_then(Value::as_object_mut) {
            let cur = stats.get("speed").and_then(Value::as_f64).unwrap_or(50.0);
            stats.insert("speed".into(), crate::js::jnum(crate::js::jsmath::min(100.0, cur + sp)));
        }
    }
    true
}

/// `championStruck(attacker, target, damage)`: a vampiric champion's drink on a blow to the player; its new health.
pub fn champion_struck(attacker: &Value, target_is_player: bool, damage: f64) -> Option<f64> {
    let t = champion_of(attacker)?;
    let drink = t.drink?;
    let health = attacker.get("health").and_then(Value::as_f64).unwrap_or(f64::NAN);
    if !(damage > 0.0) || !target_is_player || !(health > 0.0) {
        return None;
    }
    let max = attacker.get("maxHealth").and_then(Value::as_f64).unwrap_or(health);
    Some(crate::js::jsmath::min(max, health + crate::js::jsmath::max(1.0, crate::js::round((damage * drink) / 100.0))))
}

/// `championStrike(attacker, target, damage)`: a thorned champion's hurt back on the player's blow, or None.
pub fn champion_strike(attacker_is_player: bool, attacker_is_peer: bool, target: &Value, damage: f64) -> Option<f64> {
    let thorns = champion_of(target)?.thorns?;
    if !(damage > 0.0) || !attacker_is_player || attacker_is_peer {
        return None;
    }
    Some(crate::js::jsmath::max(1.0, crate::js::round(damage / thorns)))
}

/// `championLines(entity)`: what the first blow between them says. `title` is `championName` (`src/systems/foeTitle.js` over
/// the kind's display name), None where the kind has no name.
pub fn champion_lines(entity: &Value, title: Option<&str>) -> Option<[String; 2]> {
    let t = champion_of(entity)?;
    let title = title.filter(|x| !x.is_empty())?;
    Some([format!("{title} stands as a champion."), format!("{}.", t.text)])
}
