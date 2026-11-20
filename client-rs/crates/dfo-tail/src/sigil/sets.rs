//! The sets' rolls, a stage's numbers, the whole drink (`src/systems/sigil/sigilSets.js`) and the stat tiers' fold
//! (`src/systems/sigil/sigilSetPowers.js` awakeTiersOf, setFold). The sets' records, their state and their card are
//! `dfo_items::sigils`.

use std::collections::BTreeMap;

use dfo_items::sigils::{set_rise_line, set_state, sigil_rank, sigil_rise_line, SigilData, SigilSession};
use dfo_items::{Item, ItemRules};
use serde_json::{json, Value};

use super::grow::{band, drink_sigil, sigil_chance, sigil_party};
use super::reach::{catch_up_xp, SetReach};
use crate::js::{num, round};

/// `SET_STAGE_MAX`: Ascendant.
const STAGE_MAX: f64 = 4.0;
/// `SET_WEAPON_JOIN_IN`: a weapon sigil a win stamps joins a set of the world one time in this many.
pub const SET_WEAPON_JOIN_IN: f64 = 3.0;

/// `WORLD_SET_IDS`: the sets any win may roll (every set that is not Aetheric), in the registry's order.
pub fn world_set_ids() -> Vec<&'static str> {
    SigilData::get().sets.iter().filter(|s| !s.aetheric).map(|s| s.id.as_str()).collect()
}

/// `rollWorldSet(rolls)`: one of the sets of the world, at even odds, off one roll.
pub fn roll_world_set(rolls: &mut impl FnMut() -> f64) -> &'static str {
    let ids = world_set_ids();
    let n = ids.len() as f64;
    ids[((rolls() * n).floor().min(n - 1.0)).max(0.0) as usize]
}

/// `rollSetSigil(tier, party, rolls)`: a won armour piece's set sigil - none most times and always for a tier with no
/// band, else `{ set, party, xp: 0 }`.
pub fn roll_set_sigil(tier: &str, party: Option<&Value>, rolls: &mut impl FnMut() -> f64) -> Option<Value> {
    band(tier)?;
    if rolls() * 1000.0 >= sigil_chance(party) {
        return None;
    }
    Some(json!({ "set": roll_world_set(rolls), "party": num(sigil_party(party)), "xp": 0 }))
}

/// `rollSetJoin(rolls)`: a fresh weapon sigil's set, one time in `SET_WEAPON_JOIN_IN`.
pub fn roll_set_join(rolls: &mut impl FnMut() -> f64) -> Option<&'static str> {
    (rolls() * SET_WEAPON_JOIN_IN < 1.0).then(|| roll_world_set(rolls))
}

/// `stageValue([faint, ascendant], stage)`: a tier's number at a stage, on the line from Faint to Ascendant, rounded.
/// `stage` is `Number(stage)`, clamped to 0 to 4.
pub fn stage_value(faint: f64, asc: f64, stage: f64) -> f64 {
    let s = if stage.is_nan() { 0.0 } else { stage.trunc() }.clamp(0.0, STAGE_MAX);
    round(faint + ((asc - faint) * s) / STAGE_MAX)
}

/// `awakeTiersOf(entity)` for the local player (`me`): each worn set's three tiers' numbers, `None` for a tier
/// asleep; `None` for anyone but me or while the sets sleep. (A game server's seat roll, `asSetSeat`, is the
/// server's.)
pub type AwakeTiers = Vec<(String, Vec<Option<&'static [(String, f64)]>>)>;

/// `awakeTiersOf(entity)`.
pub fn awake_tiers(rules: &ItemRules, slots: &[Option<Item>], me: bool, session: &SigilSession) -> Option<AwakeTiers> {
    if !me || session.renown().is_none() || session.dueling {
        return None;
    }
    let out = rules
        .worn_set_pieces(slots)
        .into_iter()
        .filter_map(|(id, at)| {
            let pieces: Vec<&Item> = at.iter().filter_map(|s| slots.get(*s).and_then(Option::as_ref)).collect();
            let st = set_state(&id, &pieces, session.renown(), true)?;
            Some((id, st.tiers.iter().map(|t| t.awake.then_some(t.values)).collect()))
        })
        .collect();
    Some(out)
}

/// `setFold(entity)`'s record: the armour every body part gains, the attributes, the skills (by the skill's number),
/// the resistances and the maximum magicka. `empty` is `EMPTY_MODS`: no stat tier awake.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SetFold {
    pub empty: bool,
    pub armor: f64,
    pub stats: Vec<(String, f64)>,
    pub skills: BTreeMap<i64, f64>,
    pub resist: Vec<(String, f64)>,
    pub magicka: f64,
}

/// `SKILLS`' numbers the fold names.
const CRITICAL_STRIKE: i64 = 34;
const STEALTH: i64 = 16;
const ARCHERY: i64 = 33;
const BLUNT_WEAPON: i64 = 32;
/// `MAGIC_SKILLS`: the six schools.
const MAGIC_SKILLS: [i64; 6] = [22, 23, 24, 25, 26, 27];
/// `RESIST_ELEMENTS`.
const RESIST_ELEMENTS: [&str; 5] = ["fire", "frost", "shock", "poison", "magic"];

fn add(rec: &mut Vec<(String, f64)>, key: &str, v: f64) {
    match rec.iter_mut().find(|(k, _)| k == key) {
        Some((_, x)) => *x += v,
        None => rec.push((key.to_string(), 0.0 + v)),
    }
}

/// `setFold(entity)`: the awake 2-piece stat tiers as one mods record.
pub fn set_fold(tiers: Option<&AwakeTiers>) -> SetFold {
    let mut m = SetFold { empty: true, ..SetFold::default() };
    let Some(t) = tiers else { return m };
    let first = |id: &str| t.iter().find(|(k, _)| k == id).and_then(|(_, v)| v.first().copied().flatten());
    let val = |t: &[(String, f64)], k: &str| t.iter().find(|(x, _)| x == k).map_or(f64::NAN, |(_, v)| *v);
    let skill = |m: &mut SetFold, s: i64, v: f64| *m.skills.entry(s).or_insert(0.0) += v;
    // the fold's own order (setFold's), which is the registry's
    for id in &SigilData::get().set_ids {
        let Some(v) = first(id) else { continue };
        match id.as_str() {
            "malacath" => {
                m.armor += val(v, "armor");
                add(&mut m.stats, "endurance", val(v, "endurance"));
            }
            "dagon" => {
                add(&mut m.stats, "strength", val(v, "strength"));
                skill(&mut m, CRITICAL_STRIKE, val(v, "critical"));
            }
            "nocturnal" => {
                skill(&mut m, STEALTH, val(v, "stealth"));
                add(&mut m.stats, "agility", val(v, "agility"));
            }
            "mora" => {
                add(&mut m.stats, "intelligence", val(v, "intelligence"));
                for s in MAGIC_SKILLS {
                    skill(&mut m, s, val(v, "schools"));
                }
            }
            "ruhn" => add(&mut m.resist, "fire", val(v, "fire")),
            "oath" => {
                m.armor += val(v, "armor");
                add(&mut m.stats, "willpower", val(v, "willpower"));
            }
            "thieftaker" => {
                add(&mut m.stats, "agility", val(v, "agility"));
                skill(&mut m, ARCHERY, val(v, "archery"));
            }
            "orcsbane" => {
                add(&mut m.stats, "endurance", val(v, "endurance"));
                skill(&mut m, BLUNT_WEAPON, val(v, "blunt"));
            }
            "coilscale" => {
                add(&mut m.resist, "frost", val(v, "frost"));
                add(&mut m.stats, "endurance", val(v, "endurance"));
            }
            "numidium" => {
                add(&mut m.resist, "magic", val(v, "magic"));
                add(&mut m.resist, "shock", val(v, "shock"));
            }
            "panoply" => {
                for el in RESIST_ELEMENTS {
                    add(&mut m.resist, el, val(v, "resist"));
                }
                m.magicka += val(v, "magicka");
            }
            "wyrd" => {
                add(&mut m.stats, "willpower", val(v, "willpower"));
                add(&mut m.resist, "magic", val(v, "magic"));
            }
            "starspun" => {
                add(&mut m.resist, "poison", val(v, "poison"));
                add(&mut m.stats, "agility", val(v, "agility"));
            }
            "eltheric" => {
                add(&mut m.resist, "shock", val(v, "shock"));
                add(&mut m.stats, "speed", val(v, "speed"));
            }
            _ => continue,
        }
        m.empty = false;
    }
    m
}

/// What `drinkWorn` answers: the lines said, in order, and whether some set's own rank rose.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Drink {
    pub lines: Vec<String>,
    pub rose: bool,
}

/// A set's own rank: its lowest piece's.
fn lowest_rank(slots: &[Option<Item>], at: &[usize]) -> usize {
    at.iter()
        .filter_map(|s| slots.get(*s).and_then(Option::as_ref))
        .fold(4, |low, p| low.min(sigil_rank(p.get("sigil"))))
}

fn worn_ranks(rules: &ItemRules, slots: &[Option<Item>]) -> Vec<(String, Vec<usize>)> {
    rules
        .worn_set_pieces(slots)
        .into_iter()
        .map(|(id, at)| {
            let ranks =
                at.iter().filter_map(|s| slots.get(*s).and_then(Option::as_ref)).map(|p| sigil_rank(p.get("sigil")));
            (id, ranks.collect())
        })
        .collect()
}

/// `drinkWorn(entity, held, xp, nameOf)`: the weapon in hand (`held`, its equip slot) drinks `xp` and so does every
/// set piece worn, each once, while the sets are awake; a piece below its set's reach drinks faster. A rise is said
/// once a set, the weapon's own line unless its set just said one. `name_of` names the weapon as its tooltip does.
pub fn drink_worn(
    rules: &ItemRules,
    slots: &mut [Option<Item>],
    held: Option<usize>,
    xp: f64,
    reach: &mut SetReach,
    session: &SigilSession,
    name_of: impl Fn(&Item) -> String,
) -> Drink {
    let awake = session.renown().is_some() && !session.dueling;
    let worn = if awake { rules.worn_set_pieces(slots) } else { Vec::new() };
    let was: Vec<usize> = worn.iter().map(|(_, at)| lowest_rank(slots, at)).collect();
    let now_reach = if awake { reach.note(&worn_ranks(rules, slots)) } else { Vec::new() };
    let drink = |p: &Item| -> f64 {
        match rules.set_id_of(p) {
            Some(id) => {
                let r = now_reach.iter().find(|(k, _)| k == id).map_or(-1, |(_, v)| *v);
                let have = p.get("sigil").and_then(|s| s.get("xp"));
                let have = have.map_or(f64::NAN, |v| dfo_items::js::to_number(Some(v)));
                catch_up_xp(xp, have, r as f64)
            }
            None => xp,
        }
    };
    let held_item = held.and_then(|s| slots.get(s)).and_then(Option::as_ref);
    let held_set = held_item.and_then(|h| rules.set_id_of(h)).map(str::to_string);
    let mut rank = None;
    if let Some(h) = held_item {
        if !(held_set.is_some() && session.dueling) {
            let x = drink(h);
            rank = drink_sigil(held.and_then(|s| slots.get_mut(s)).and_then(Option::as_mut), x, session);
        }
    }
    for (_, at) in &worn {
        for &s in at {
            if Some(s) == held {
                continue;
            }
            let x = match slots.get(s).and_then(Option::as_ref) {
                Some(p) => drink(p),
                None => continue,
            };
            drink_sigil(slots.get_mut(s).and_then(Option::as_mut), x, session);
        }
    }
    if awake {
        reach.note(&worn_ranks(rules, slots));
    }
    let risen: Vec<(&str, usize)> = worn
        .iter()
        .zip(&was)
        .filter_map(|((id, at), was)| {
            let now = lowest_rank(slots, at);
            (now > *was).then_some((id.as_str(), now))
        })
        .collect();
    let mut lines = Vec::new();
    if let Some(r) = rank {
        if !risen.iter().any(|(id, _)| Some(*id) == held_set.as_deref()) {
            let name = held.and_then(|s| slots.get(s)).and_then(Option::as_ref).map(&name_of).unwrap_or_default();
            lines.extend(sigil_rise_line(&name, r, session));
        }
    }
    for (id, now) in &risen {
        lines.extend(set_rise_line(id, *now, session));
    }
    Drink { lines, rose: !risen.is_empty() }
}
