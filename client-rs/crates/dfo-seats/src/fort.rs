//! A seat's fortifications, its siege camp and its revolt (`src/net/fortLaw.js`): the works' table, what a project asks,
//! when it stands, the drops, what each tier does, and the Seat tab's words for a work. The service funds and raises the
//! works (server-account/src/seatForts.js); the client shows them and predicts what a tier gives.

use crate::js::{clamp, locale, max, num_str, or_zero};

/// `FORT_TIER_DAYS`: the days a tier stands after its last delivery (tier 1, 2, 3).
pub const FORT_TIER_DAYS: [f64; 3] = [2.0, 4.0, 7.0];

/// Which seats may raise a work (`where`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FortWhere {
    /// Any seat.
    Any,
    /// A crown's, or a palace whose Walls stand at tier 3.
    Gate,
    /// Coastal seats alone.
    Coast,
}

/// One tier of a work: its Marks and its needs (`[material, units]`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FortTier {
    pub marks: f64,
    pub needs: &'static [(&'static str, f64)],
}

/// One work (`FORT_WORKS`' row).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FortWork {
    pub id: &'static str,
    pub name: &'static str,
    pub place: FortWhere,
    pub tiers: &'static [FortTier],
}

const fn tier(marks: f64, needs: &'static [(&'static str, f64)]) -> FortTier {
    FortTier { marks, needs }
}

/// `FORT_WORKS`, in the table's order.
pub const FORT_WORKS: [FortWork; 10] = [
    FortWork {
        id: "walls",
        name: "Walls",
        place: FortWhere::Any,
        tiers: &[
            tier(1000.0, &[("stone:cut", 400.0), ("plank:oak", 100.0)]),
            tier(3000.0, &[("stone:cut", 800.0), ("ingot:iron", 200.0)]),
            tier(8000.0, &[("stone:cut", 1600.0), ("ingot:steel", 200.0)]),
        ],
    },
    FortWork {
        id: "gatehouse",
        name: "Gatehouse",
        place: FortWhere::Gate,
        tiers: &[
            tier(2000.0, &[("stone:cut", 300.0), ("ingot:iron", 200.0)]),
            tier(5000.0, &[("stone:cut", 600.0), ("ingot:steel", 200.0)]),
            tier(12000.0, &[("stone:cut", 1000.0), ("ingot:mithril", 100.0)]),
        ],
    },
    FortWork {
        id: "watchtowers",
        name: "Watchtowers",
        place: FortWhere::Any,
        tiers: &[
            tier(800.0, &[("stone:cut", 200.0), ("plank:pine", 200.0)]),
            tier(2000.0, &[("stone:cut", 400.0), ("ingot:iron", 100.0)]),
        ],
    },
    FortWork {
        id: "barracks",
        name: "Barracks",
        place: FortWhere::Any,
        tiers: &[
            tier(1500.0, &[("plank:oak", 300.0), ("ingot:iron", 100.0)]),
            tier(4000.0, &[("plank:oak", 600.0), ("ingot:steel", 200.0)]),
            tier(9000.0, &[("plank:teak", 800.0), ("ingot:mithril", 100.0)]),
        ],
    },
    FortWork {
        id: "market",
        name: "Market Hall",
        place: FortWhere::Any,
        tiers: &[
            tier(1000.0, &[("plank:oak", 200.0), ("stone:cut", 100.0)]),
            tier(2500.0, &[("plank:cherry", 400.0), ("stone:cut", 200.0)]),
            tier(6000.0, &[("plank:mahogany", 400.0), ("metal:gold", 50.0)]),
        ],
    },
    FortWork {
        id: "shrine",
        name: "Shrine",
        place: FortWhere::Any,
        tiers: &[
            tier(1000.0, &[("stone:cut", 100.0), ("metal:silver", 20.0)]),
            tier(3000.0, &[("stone:cut", 200.0), ("gem:pearl", 10.0)]),
        ],
    },
    FortWork {
        id: "forge",
        name: "Forge",
        place: FortWhere::Any,
        tiers: &[
            tier(1000.0, &[("stone:cut", 200.0), ("ingot:iron", 100.0)]),
            tier(2500.0, &[("stone:cut", 300.0), ("ingot:steel", 100.0)]),
        ],
    },
    FortWork {
        id: "workshop",
        name: "Workshop",
        place: FortWhere::Any,
        tiers: &[
            tier(1000.0, &[("plank:oak", 200.0), ("ingot:iron", 50.0)]),
            tier(2500.0, &[("plank:teak", 300.0), ("ingot:steel", 50.0)]),
        ],
    },
    FortWork {
        id: "apothecary",
        name: "Apothecary",
        place: FortWhere::Any,
        tiers: &[
            tier(1000.0, &[("stone:cut", 100.0), ("plank:oak", 100.0)]),
            tier(2500.0, &[("stone:cut", 200.0), ("gem:pearl", 20.0)]),
        ],
    },
    FortWork {
        id: "harbour",
        name: "Harbor",
        place: FortWhere::Coast,
        tiers: &[
            tier(2000.0, &[("plank:oak", 400.0), ("stone:cut", 200.0)]),
            tier(5000.0, &[("plank:teak", 800.0), ("stone:cut", 400.0)]),
        ],
    },
];

/// `FORT_MATERIALS`: every material a work's tier asks, sorted - what a seat writ or a gift may carry.
pub const FORT_MATERIALS: [&str; 12] = [
    "gem:pearl",
    "ingot:iron",
    "ingot:mithril",
    "ingot:steel",
    "metal:gold",
    "metal:silver",
    "plank:cherry",
    "plank:mahogany",
    "plank:oak",
    "plank:pine",
    "plank:teak",
    "stone:cut",
];
/// `fortMaterialOk`.
pub fn fort_material_ok(key: &str) -> bool {
    FORT_MATERIALS.contains(&key)
}
/// `fortWork`: a work by its id.
pub fn fort_work(id: &str) -> Option<&'static FortWork> {
    FORT_WORKS.iter().find(|w| w.id == id)
}
/// `fortMaxTier`: a work's highest tier, 0 for none.
pub fn fort_max_tier(id: &str) -> usize {
    fort_work(id).map_or(0, |w| w.tiers.len())
}
/// `fortTierRow`: tier `t`'s row (1-based), or None.
pub fn fort_tier_row(id: &str, t: f64) -> Option<&'static FortTier> {
    if !(crate::js::is_safe_int(t) && t >= 1.0) {
        return None;
    }
    fort_work(id)?.tiers.get(t as usize - 1)
}

/// `APOTHECARY_OPEN`: the Apothecary's three stations stand.
pub const APOTHECARY_OPEN: bool = true;
/// `fortMayRaise`: `tier` the seat's ('palace'|'crown'), `coastal` whether its town is coastal, `walls` its Walls'
/// tier now.
pub fn fort_may_raise(id: &str, tier: Option<&str>, coastal: bool, walls: f64) -> bool {
    let Some(w) = fort_work(id) else { return false };
    if id == "apothecary" && !APOTHECARY_OPEN {
        return false;
    }
    match w.place {
        FortWhere::Gate => tier == Some("crown") || (tier == Some("palace") && walls >= 3.0),
        FortWhere::Coast => coastal,
        FortWhere::Any => true,
    }
}

/// `src/net/professionLaw.js` BUILDER_STONE_OFF_PCT: a Builder's stone a tenth less.
pub const BUILDER_STONE_OFF_PCT: f64 = 10.0;
/// Whether a material is the Stores' stone family - of the works' materials, Cut Stone alone (src/net/professionLaw.js
/// minedMaterial's `family`, checked by the fixture).
fn is_stone(key: &str) -> bool {
    key == "stone:cut"
}
/// `src/net/professionLaw.js` fortificationStone: a Builder's stone rounded up.
fn fortification_stone(need: f64, builder: bool) -> f64 {
    if !(crate::js::is_safe_int(need) && need > 0.0) {
        return 0.0;
    }
    if builder {
        (need * (100.0 - BUILDER_STONE_OFF_PCT) / 100.0).ceil()
    } else {
        need
    }
}
/// `fortNeeds`: tier `t`'s Marks and needs, a Builder's stone a tenth less.
pub fn fort_needs(id: &str, t: f64, builder: bool) -> Option<(f64, Vec<(&'static str, f64)>)> {
    let row = fort_tier_row(id, t)?;
    let needs = row.needs.iter().map(|&(k, n)| (k, if is_stone(k) { fortification_stone(n, builder) } else { n }));
    Some((row.marks, needs.collect()))
}

/// `SIEGEWRIGHT_DAYS`: a Siegewright's project stands a day sooner.
pub const SIEGEWRIGHT_DAYS: f64 = 1.0;
/// `fortStandsAt`: when a project of tier `t` stands (s), or None.
pub fn fort_stands_at(last_delivery_s: f64, t: f64, siegewright: bool) -> Option<f64> {
    if !(last_delivery_s.is_finite() && (1.0..=3.0).contains(&t)) {
        return None;
    }
    // FORT_TIER_DAYS[t - 1]: a tier between the whole ones reads no row (undefined), and the sum is NaN
    let days = if t.fract() == 0.0 { FORT_TIER_DAYS[t as usize - 1] } else { f64::NAN };
    Some(last_delivery_s + (days - if siegewright { SIEGEWRIGHT_DAYS } else { 0.0 }) * 86400.0)
}
/// `fortWanting`: how much of each need is still wanting, `held(material)` the units the project holds.
pub fn fort_wanting<K: Clone>(needs: &[(K, f64)], held: impl Fn(&K) -> f64) -> Vec<(K, f64)> {
    needs.iter().map(|(k, n)| (k.clone(), max(0.0, n - max(0.0, held(k))))).collect()
}
/// `fortMet`: every need met.
pub fn fort_met<K: Clone>(needs: &[(K, f64)], held: impl Fn(&K) -> f64) -> bool {
    fort_wanting(needs, held).iter().all(|(_, n)| *n == 0.0)
}

/// `fortDropped`: a tier one less, at least nought.
pub fn fort_dropped(t: f64) -> f64 {
    max(0.0, or_zero(t).floor() - 1.0)
}
/// `fortsAfterCapture`: each work a tier down, the Walls kept where a Fortifier saved them.
pub fn forts_after_capture(forts: &[(String, f64)], fortifier: bool) -> Vec<(String, f64)> {
    forts
        .iter()
        .map(|(id, t)| (id.clone(), if id == "walls" && fortifier { max(0.0, or_zero(*t)) } else { fort_dropped(*t) }))
        .collect()
}
/// `fortsAfterSeason`: every work a tier down.
pub fn forts_after_season(forts: &[(String, f64)]) -> Vec<(String, f64)> {
    forts.iter().map(|(id, t)| (id.clone(), fort_dropped(*t))).collect()
}

/// `WALLS_WAVE_STEP_MS`, `WALLS_WAVE_MIN_MS`.
pub const WALLS_WAVE_STEP_MS: f64 = 3000.0;
pub const WALLS_WAVE_MIN_MS: f64 = 5000.0;
/// `defendersWaveMs`: the defenders' wave 3 s faster a Walls tier, never under 5 s.
pub fn defenders_wave_ms(base_ms: f64, walls: f64) -> f64 {
    max(WALLS_WAVE_MIN_MS, base_ms - WALLS_WAVE_STEP_MS * clamp(or_zero(walls), 0.0, 3.0))
}
/// `GATEHOUSE`: vitality, +50% a tier, a blow's share.
pub const GATEHOUSE_VITALITY: f64 = 20000.0;
pub const GATEHOUSE_PER_TIER: f64 = 0.5;
pub const GATEHOUSE_BLOW_SHARE: f64 = 0.1;
/// `gatehouseVitality`.
pub fn gatehouse_vitality(t: f64) -> f64 {
    dfo_items::js::round(GATEHOUSE_VITALITY * (1.0 + GATEHOUSE_PER_TIER * clamp(or_zero(t), 0.0, 3.0)))
}
/// `RAM`: a Ram's vitality, its blow every 10 s, its crew within 3 m, a Siegewright's +50%.
pub const RAM_VITALITY: f64 = 3000.0;
pub const RAM_DAMAGE: f64 = 500.0;
pub const RAM_EVERY_MS: f64 = 10000.0;
pub const RAM_CREW: f64 = 2.0;
pub const RAM_CREW_M: f64 = 3.0;
pub const RAM_SIEGEWRIGHT: f64 = 0.5;
/// `ramVitality`.
pub fn ram_vitality(siegewright: bool) -> f64 {
    dfo_items::js::round(RAM_VITALITY * if siegewright { 1.0 + RAM_SIEGEWRIGHT } else { 1.0 })
}
/// `watchtowerShare`: half the defence at tier 1, a quarter from tier 2, or None.
pub fn watchtower_share(t: f64) -> Option<f64> {
    if t >= 2.0 {
        Some(0.25)
    } else if t == 1.0 {
        Some(0.5)
    } else {
        None
    }
}

/// One challenger the Watchtowers see.
#[derive(Debug, Clone, PartialEq)]
pub struct TowerSight {
    pub guild: String,
    pub influence: f64,
    pub share: f64,
}
/// `towersSee`: the challengers past the towers' share of the holder's defence, the most dangerous first.
/// `standings` each pledged guild's `(guild, influence)`.
pub fn towers_see(standings: &[(String, f64)], holder: &str, defence: f64, t: f64) -> Vec<TowerSight> {
    let Some(share) = watchtower_share(t) else { return Vec::new() };
    if defence.is_nan() || defence <= 0.0 {
        return Vec::new();
    }
    let line = defence * share;
    let mut out: Vec<TowerSight> = standings
        .iter()
        .filter(|(g, inf)| g != holder && *inf >= line)
        .map(|(g, inf)| TowerSight { guild: g.clone(), influence: *inf, share })
        .collect();
    dfo_js::sort_by(&mut out, |a, b| {
        let d = b.influence - a.influence;
        if d != 0.0 && !d.is_nan() {
            d
        } else if dfo_js::utf16_cmp(&a.guild, &b.guild).is_lt() {
            -1.0
        } else {
            1.0
        }
    });
    out
}
/// `towersText`: the holder's word from its Watchtowers.
pub fn towers_text(seat_name: &str, guild_name: &str, share: f64) -> String {
    format!(
        "The Watchtowers of {seat_name} see {guild_name} past {} of our defense.",
        if share <= 0.25 { "a quarter" } else { "half" }
    )
}
/// `barracksGuards`: the town guards that fight for the holder - 2, 4, 6. None for a tier between whole ones.
pub fn barracks_guards(t: f64) -> Option<f64> {
    let i = clamp(or_zero(t), 0.0, 3.0);
    (i.fract() == 0.0).then(|| [0.0, 2.0, 4.0, 6.0][i as usize])
}
/// `marketHallListings`: the town's boards list a quarter more a tier.
pub fn market_hall_listings(base: f64, t: f64) -> f64 {
    (base * (1.0 + 0.25 * clamp(or_zero(t), 0.0, 3.0)) + 1e-9).floor()
}
/// `marketHallTitheCap`: the Tithe's cap a point more a tier.
pub fn market_hall_tithe_cap(base_cap: f64, t: f64) -> f64 {
    base_cap + clamp(or_zero(t), 0.0, 3.0)
}
/// `SHRINE_GATE_INFLUENCE`.
pub const SHRINE_GATE_INFLUENCE: f64 = 50.0;
/// `shrineStanding`: Standing +1 a week a tier.
pub fn shrine_standing(t: f64) -> f64 {
    clamp(or_zero(t), 0.0, 2.0)
}
/// `shrineGateInfluence`: +50 influence a tier for each gate felled in the region.
pub fn shrine_gate_influence(t: f64) -> f64 {
    SHRINE_GATE_INFLUENCE * shrine_standing(t)
}
/// `STATION_PROFESSIONS`: the Forge's, the Workshop's and the Apothecary's crafts.
pub const STATION_PROFESSIONS: [(&str, &[&str]); 3] = [
    ("forge", &["smithing"]),
    ("workshop", &["carpentry", "outfitting", "masonry"]),
    ("apothecary", &["alchemy", "cooking", "jewelcrafting"]),
];
/// A work's tier in a seat's works (`forts[id] ?? 0`).
fn tier_in(forts: &[(String, f64)], id: &str) -> f64 {
    forts.iter().find(|(k, _)| k == id).map_or(0.0, |(_, t)| *t)
}
/// `stationSteps`: the quality steps a seat's works give a craft in `profession`.
pub fn station_steps(profession: &str, forts: &[(String, f64)]) -> f64 {
    STATION_PROFESSIONS
        .iter()
        .filter(|(_, profs)| profs.contains(&profession))
        .map(|(id, _)| max(0.0, or_zero(tier_in(forts, id))))
        .fold(0.0, |a, b| a + b)
}
/// A seat as the station's line reads it (src/scenes/world.js seatHere): its key, its holder's guild id, its works' tiers.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HallSeat {
    pub key: Option<f64>,
    pub holder_guild: Option<String>,
    pub forts: Vec<(String, f64)>,
}
/// `hallStepsFor`: the steps my guild's hall gives a craft, and the seat the craft names (None where no step stands).
pub fn hall_steps_for(seat: Option<&HallSeat>, guild: Option<&str>, profession: &str) -> (f64, Option<f64>) {
    let mine = match (seat, guild) {
        (Some(s), Some(g)) if !g.is_empty() => s.holder_guild.as_deref() == Some(g),
        _ => false,
    };
    let steps = if mine { station_steps(profession, &seat.map(|s| s.forts.clone()).unwrap_or_default()) } else { 0.0 };
    (steps, if steps > 0.0 { seat.and_then(|s| s.key) } else { None })
}
/// `harbourPort`: a port for members at tier 1 or more.
pub fn harbour_port(t: f64) -> bool {
    t >= 1.0
}
/// `coastalAt`: the town's map pixel or one of the eight about it water, or a port.
pub fn coastal_at(px: f64, py: f64, is_water: impl Fn(f64, f64) -> bool, port: bool) -> bool {
    if port {
        return true;
    }
    if !px.is_finite() || !py.is_finite() {
        return false;
    }
    (-1..=1).any(|dy| (-1..=1).any(|dx| is_water(px + dx as f64, py + dy as f64)))
}
/// `SEA_RING`: how far round a town's pixel the sea is asked for.
pub const SEA_RING: i32 = 2;
/// `seaBears`: a sea pixel within SEA_RING.
pub fn sea_bears(px: f64, py: f64, is_sea: impl Fn(f64, f64) -> bool) -> bool {
    (-SEA_RING..=SEA_RING).any(|dy| (-SEA_RING..=SEA_RING).any(|dx| is_sea(px + dx as f64, py + dy as f64)))
}
/// `harbourPortFor`: a Harbour standing at a seat my guild holds.
pub fn harbour_port_for(holder_guild: Option<&str>, harbour: f64, guild: Option<&str>) -> bool {
    matches!(guild, Some(g) if !g.is_empty() && holder_guild == Some(g)) && harbour_port(harbour)
}

/// `RAM_KIT_KEY`: a Ram Kit as the Stores hold it.
pub const RAM_KIT_KEY: &str = "work:ram";
/// `campSpent`: a Siege Camp at the Turning - its Ram Kits to a won and gated siege, the rest burnt.
pub fn camp_spent(camp: &[(String, f64)], won: bool, gated: bool) -> (f64, Vec<(String, f64)>) {
    let mut rams = 0.0;
    let mut burnt = Vec::new();
    for (k, n) in camp {
        let u = max(0.0, or_zero(*n).floor());
        if u == 0.0 || u.is_nan() {
            continue;
        }
        if k == RAM_KIT_KEY && won && gated {
            rams += u;
        } else {
            burnt.push((k.clone(), u));
        }
    }
    (rams, burnt)
}

/// `REVOLT`: the Rebel Captain's Renown, the rebels, the window.
pub const REVOLT_CAPTAIN_RENOWN: f64 = 50.0;
pub const REVOLT_REBELS: f64 = 12.0;
pub const REVOLT_WINDOW_MS: f64 = 2.0 * 3600.0 * 1000.0;
/// `revoltDue`: a seat at Standing nought revolts.
pub fn revolt_due(standing: f64) -> bool {
    standing <= 0.0
}

fn steps_word(t: f64) -> String {
    if t == 1.0 {
        "a quality step".into()
    } else {
        format!("{} quality steps", num_str(t))
    }
}
/// `FORT_EFFECT_WORDS[id](t)`: what a work's tier does, as the Seat tab says it.
pub fn fort_effect_words(id: &str, t: f64) -> Option<String> {
    Some(match id {
        "walls" => format!("the defenders' wave {} s faster", num_str((WALLS_WAVE_STEP_MS / 1000.0) * t)),
        "gatehouse" => format!("its vitality {}", locale(gatehouse_vitality(t))),
        "watchtowers" => format!(
            "the holder is warned when a challenger gets past {} of its defense",
            if t >= 2.0 { "a quarter" } else { "half" }
        ),
        "barracks" => format!(
            "{} town guards fight for the holder",
            barracks_guards(t).map_or_else(|| "undefined".into(), num_str)
        ),
        "market" => format!(
            "the town's boards list {}% more, the Tithe's cap {} {} higher",
            num_str(25.0 * t),
            num_str(t),
            if t == 1.0 { "point" } else { "points" }
        ),
        "shrine" => format!(
            "Standing +{} a week, +{} influence for each gate felled in the region",
            num_str(shrine_standing(t)),
            num_str(shrine_gate_influence(t))
        ),
        "forge" => format!("members smithing here {} better", steps_word(t)),
        "workshop" => format!("members' carpentry, outfitting and masonry here {} better", steps_word(t)),
        "apothecary" => format!(
            "members' jewelry here {} better, their dishes {} the XP, their brews +{}% Potent chance",
            steps_word(t),
            if t == 1.0 {
                "half again".to_string()
            } else if t == 2.0 {
                "twice".to_string()
            } else {
                format!("{} times", num_str((2.0 + t) / 2.0))
            },
            num_str(10.0 * t)
        ),
        "harbour" => "a port for the holder's members".into(),
        _ => return None,
    })
}

/// A work's row as the service reads it (`{ tier, building, standsAt, needs, held }`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WorkRow {
    pub tier: f64,
    /// The tier being raised, or None.
    pub building: Option<f64>,
    /// When the raised tier stands (s), once every need is met.
    pub stands_at: Option<f64>,
    pub needs: Vec<(String, f64)>,
    pub held: Vec<(String, f64)>,
}
/// `fortWorkLine`: a work's line on the Seat tab. `name_of(material, n)` a material's name for a count; `when_of(ms)`
/// a moment's words; `seat_tier` the seat's tier (a crown's Gatehouse stands from the first).
pub fn fort_work_line(
    id: &str,
    w: &WorkRow,
    name_of: impl Fn(&str, f64) -> String,
    when_of: impl Fn(f64) -> String,
    seat_tier: Option<&str>,
) -> String {
    let Some(work) = fort_work(id) else { return String::new() };
    let t = max(0.0, or_zero(w.tier));
    let head = if t > 0.0 {
        format!("{}: tier {} - {}.", work.name, num_str(t), fort_effect_words(id, t).unwrap_or_default())
    } else if id == "gatehouse" && seat_tier == Some("crown") {
        format!("{}: standing - {}.", work.name, fort_effect_words("gatehouse", 0.0).unwrap_or_default())
    } else {
        format!("{}: none raised.", work.name)
    };
    let Some(building) = w.building else { return head };
    if let Some(at) = w.stands_at {
        return format!("{head} Tier {} stands {}.", num_str(building), when_of(at * 1000.0));
    }
    // `new Map(held)`: the last row of a material wins
    let held = |k: &String| w.held.iter().rev().find(|(m, _)| m == k).map_or(0.0, |(_, n)| *n);
    let wanted: Vec<String> = fort_wanting(&w.needs, held)
        .into_iter()
        .filter(|(_, n)| *n > 0.0)
        .map(|(k, n)| format!("{} {}", locale(n), name_of(&k, n)))
        .collect();
    format!(
        "{head} Raising tier {}: {}.",
        num_str(building),
        if wanted.is_empty() { "every need met".to_string() } else { format!("{} still wanted", wanted.join(", ")) }
    )
}
