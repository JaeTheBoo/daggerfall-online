//! The foe pools' boss traits over the room's record: `src/scenes/foeTraitsHost.js` `traitWire`, `traitWireKey`,
//! `readTraitWire`, `traitsAuthority`, `hostLordTraits`, `strikeTraits` and `traitsFrame`. A joiner's copy takes the
//! host's word on a foe: its elite's mark (src/systems/eliteFoes.js `promoteEliteFoe`, PORTED ELSEWHERE in dfo-events
//! `elite::foes`, its peer's half here), its traits (src/systems/bossTraits.js `giveBossTraits`, PORTED ELSEWHERE in
//! dfo-rulesf `systems::boss_traits`), its wrath and its ward's share. The floating number told again where a trait
//! resisted a blow (`retellHit`) is drawing: [`strike_traits`] says only whether it was.

use serde_json::{json, Map, Value};

use dfo_events::elite::foes::{promote_elite_foe, Foe};
use dfo_items::js::to_number;
use dfo_items::rri::Rri;
use dfo_rulesf::systems::boss_traits::{
    boss_strike_at, boss_trait_words, boss_traits_met_line, boss_traits_most, boss_traits_of_mask, boss_traits_tick,
    boss_ward_broke_line, boss_ward_share, boss_wrath_line, give_boss_traits, mark_boss_wrath, relay_boss_traits,
    stand_boss_ward, BlowKind, BossClock, BossFoe, Taught,
};
use dfo_trades::hunt::mark::boss_trait_mask;

/// A foe pool's copy as the traits read it: the traits' own fields, its elite's mark and whether it leads a raid.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TraitFoe {
    pub boss: BossFoe,
    pub elite_foe: bool,
    pub raid_leader: bool,
}

/// `traitWire(entity, seeded)`: a copy's fields for the room's record (`bw` its wrath, `bv` its ward's share; on an own
/// lane's record its elite's mark `z` and its traits `bt`). `clock_s` is `bossClockS()`.
pub fn trait_wire(e: &TraitFoe, seeded: bool, clock_s: f64) -> Map<String, Value> {
    let mut out = Map::new();
    if e.boss.boss_traits.is_empty() {
        return out;
    }
    if e.boss.boss_wrath {
        out.insert("bw".into(), json!(1));
    }
    if e.boss.boss_ward.is_some() {
        out.insert("bv".into(), json!(boss_ward_share(&e.boss, clock_s)));
    }
    if seeded && e.elite_foe {
        out.insert("z".into(), json!(1));
        out.insert("bt".into(), json!(boss_trait_mask(&e.boss.boss_traits)));
    }
    out
}

/// `traitWireKey(r)`: the fields' share of the record's change key.
pub fn trait_wire_key(r: &Value) -> String {
    let part = |k: &str, none: &str| match r.get(k) {
        None | Some(Value::Null) => none.to_string(),
        Some(Value::Number(n)) => dfo_js::num_str(n.as_f64().unwrap_or(f64::NAN)),
        Some(Value::String(s)) => s.clone(),
        Some(v) => v.to_string(),
    };
    format!("{},{}", part("bw", "0"), part("bv", "-1"))
}

fn is_int(v: Option<&Value>) -> Option<f64> {
    v.and_then(Value::as_f64).filter(|x| x.is_finite() && x.fract() == 0.0)
}

/// `readTraitWire(entity, r, say, nameOf)`: a joiner's copy takes the host's word on it (an own lane's elite and its
/// traits, at most what it carries; its wrath; its ward's share). Answers the lines said, in `name`.
pub fn read_trait_wire(e: &mut TraitFoe, r: &Value, name: &str) -> Vec<String> {
    let mut said = Vec::new();
    if r.get("z").and_then(Value::as_f64) == Some(1.0) && !e.elite_foe {
        let mut f = Foe { elite_foe: false, damage_scale: e.boss.damage_scale, ..Foe::default() };
        promote_elite_foe(&mut f, false, false, false, true);
        e.elite_foe = f.elite_foe;
        e.boss.damage_scale = f.damage_scale;
    }
    if let Some(bt) = is_int(r.get("bt")).filter(|_| e.elite_foe && e.boss.boss_traits.is_empty()) {
        let traits = boss_traits_of_mask(bt, Some(boss_traits_most(e.raid_leader, false)));
        give_boss_traits(&mut e.boss, &traits, false, 0.0);
    }
    if r.get("bw").and_then(Value::as_f64) == Some(1.0) && mark_boss_wrath(&mut e.boss) {
        said.push(boss_wrath_line(name));
    }
    if let Some(bv) = r.get("bv").filter(|_| e.boss.has("warded")) {
        if e.boss.boss_ward_shown.is_some_and(|s| s > 0.0) && bv.as_f64() == Some(0.0) {
            said.push(boss_ward_broke_line(name));
        }
        e.boss.boss_ward_shown = Some(to_number(Some(bv)) / 100.0);
    }
    said
}

/// `traitsAuthority(entity, on)`: the room changes hands - a copy I step now stands a ward (its last shown share), one
/// I only draw keeps none.
pub fn traits_authority(e: &mut TraitFoe, on: bool, clock_s: f64) {
    if !e.boss.has("warded") {
        return;
    }
    if on {
        stand_boss_ward(&mut e.boss, clock_s);
    } else {
        if e.boss.boss_ward.is_some() {
            e.boss.boss_ward_shown = Some(boss_ward_share(&e.boss, clock_s) / 100.0);
        }
        e.boss.boss_ward = None;
    }
}

/// `hostLordTraits(q, say)`: a host body that is a lord carries its two traits off its name (`q.name ?? entity.name ??
/// ''`) and kind, said once when met. Answers the line said.
pub fn host_lord_traits(e: &mut TraitFoe, lord: bool, name: &str, kind: &str) -> Option<String> {
    if !lord || !e.boss.boss_traits.is_empty() {
        return None;
    }
    let traits = relay_boss_traits(name, kind);
    give_boss_traits(&mut e.boss, &traits, false, 0.0)
        .then(|| boss_traits_met_line(name, &boss_trait_words(&e.boss.boss_traits)))
}

/// What the striker's door answers: the damage landed, whether a trait resisted it (the number told again), the
/// thorns handed back and each trait's rule taught at the first blow on one.
#[derive(Clone, Debug, PartialEq)]
pub struct Struck {
    pub damage: f64,
    pub resisted: bool,
    pub thorns: Vec<f64>,
    pub taught: Vec<String>,
}

/// `strikeTraits(entity, damage, kind, weapon, element, whole, thorns, say)`: the striker's door for my blow.
/// `taught` is the session's (`bossTraitsTaught`'s own list).
#[allow(clippy::too_many_arguments)]
pub fn strike_traits(
    e: &TraitFoe,
    damage: f64,
    kind: BlowKind,
    weapon: Option<&Value>,
    whole: bool,
    rri: &Rri,
    taught: &mut Taught,
) -> Struck {
    let mut thorns = Vec::new();
    let d = boss_strike_at(&e.boss.boss_traits, damage, kind, weapon, whole, rri, &mut |t| thorns.push(t));
    Struck { damage: d, resisted: d != damage, thorns, taught: taught.teach(&e.boss.boss_traits) }
}

/// A foe in the room's frame.
pub struct FrameFoe<'a> {
    pub dead: bool,
    pub name: &'a str,
    pub foe: &'a mut TraitFoe,
}

/// `traitsFrame(foes, authority, dt, say, nameOf)`: on the client that steps the room's foes, a wrath come due turned
/// on. `s` is the traits' clock as the frame ticked it first ([`frame_clock`]). Answers the lines said.
pub fn traits_frame(s: f64, foes: &mut [FrameFoe], authority: bool) -> Vec<String> {
    let mut said = Vec::new();
    if !authority {
        return said;
    }
    for f in foes.iter_mut() {
        if !f.dead && f.foe.boss.boss_wrath_from.is_some() && boss_traits_tick(&mut f.foe.boss, s) {
            said.push(boss_wrath_line(f.name));
        }
    }
    said
}

/// The frame's tick of the traits' clock: `tickBossClock(now, !(dt > 0))` - a `dt` not above 0 holds it.
pub fn frame_clock(clock: &mut BossClock, now_ms: f64, dt: f64) -> f64 {
    clock.tick(now_ms, dt.partial_cmp(&0.0) != Some(std::cmp::Ordering::Greater))
}
