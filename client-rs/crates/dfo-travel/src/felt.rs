//! The felt temperature (src/systems/survival/temperature.js `feltTemperature`) and the wardrobe's warmth: the world's natural temperature
//! resisted by the body, plus the body's own warmth (race, clothes, armour, a fire, less the wet), and how wet a minute
//! in the weather makes it. Worn items are dfo-items' `Item` records on the equip table's slots.

use dfo_items::equip::slot;
use dfo_items::Item;
use serde::Serialize;
use serde_json::Value;

use crate::clock::{DAWN_HOUR, DUSK_HOUR};
use crate::js::{self, JsMath};
use crate::survival::{natural_temperature, number_of, WarmthAt};

/// The equip table: one item or none a slot (`EQUIP_SLOTS`).
pub type Worn = [Option<Item>];

pub const NAKED_OFFSET: f64 = -5.0;
pub const WATER_COOLS: f64 = 10.0;
pub const HOOD_SHADE: f64 = 10.0;
pub const WET_MAX: f64 = 300.0;
pub const WET_SUBMERGED: f64 = 300.0;
pub const WET_WADING: f64 = 50.0;
pub const GEAR_DRY_MOST: f64 = 75.0;
pub const CLOTHES_BREATHE_ABOVE: f64 = 10.0;
const FLAG_FIRE: i32 = 8;
const FLAG_FROST: i32 = 16;

/// What falls on the player (src/systems/weather/weatherSim.js `fallingWeather`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Falling {
    pub word: Option<String>,
    pub level: Option<f64>,
    pub snow: Option<f64>,
}

/// Where the body stands this minute, as a host reads it (`{}` is every field absent or false).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SurvivalEnv {
    pub climate_index: Option<i64>,
    pub month: Option<f64>,
    pub hour: Option<f64>,
    pub weather: Option<String>,
    pub falling: Option<Falling>,
    pub inside_building: bool,
    pub inside_dungeon: bool,
    pub in_sunlight: bool,
    pub sheltered: bool,
    pub submerged: bool,
    pub wading: bool,
    pub swimming: bool,
    pub transport: bool,
    pub by_fire: bool,
    pub resting: bool,
    /// `bed`, `camp` or `rough`; none awake.
    pub sleeping: Option<String>,
}

impl SurvivalEnv {
    fn warmth_at(&self) -> WarmthAt {
        WarmthAt {
            climate: self.climate_index.unwrap_or(-1),
            month: self.month.unwrap_or(0.0),
            hour: self.hour,
            weather: self.weather.clone().unwrap_or_default(),
            inside_building: self.inside_building,
            inside_dungeon: self.inside_dungeon,
        }
    }
}

/// A race template's resistance flags (DFCareer.EffectFlags).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RaceFlags {
    pub resistance: f64,
    pub immunity: f64,
    pub low_tolerance: f64,
    pub critical_weakness: f64,
}

/// The wardrobe's folded channels the felt temperature reads (src/systems/survival/temperature.js `wardrobeCtx`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Wardrobe {
    pub gear_warmth: f64,
    pub gear_dry: f64,
    pub cold_degrees: f64,
    pub heat_degrees: f64,
}

/// `wardrobeCtx(entity._mods)`.
pub fn wardrobe_ctx(mods: Option<&Value>) -> Wardrobe {
    let Some(m) = mods.filter(|m| truthy(m)) else { return Wardrobe::default() };
    let n = |k: &str| nz(m.get(k).map_or(f64::NAN, number_of));
    Wardrobe {
        gear_warmth: n("warmth"),
        gear_dry: n("dry"),
        cold_degrees: n("coldDegrees"),
        heat_degrees: n("heatDegrees"),
    }
}

/// The body's context for the felt temperature.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FeltCtx {
    pub race_id: Option<i64>,
    pub race_flags: RaceFlags,
    pub frost_resist: f64,
    pub fire_resist: f64,
    pub vampire: bool,
    pub lycanthrope: bool,
    pub beast_form: bool,
    /// A drink to hand.
    pub has_water: bool,
    pub wet: f64,
    pub wardrobe: Wardrobe,
}

/// JS truthiness of a JSON value.
pub(crate) fn truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|x| x != 0.0 && !x.is_nan()),
        Value::String(s) => !s.is_empty(),
        _ => true,
    }
}
/// `x || 0` for a number.
fn nz(x: f64) -> f64 {
    if x.is_nan() {
        0.0
    } else {
        x
    }
}
fn at(worn: Option<&Worn>, s: i32) -> Option<&Item> {
    worn.and_then(|w| w.get(s as usize)).and_then(Option::as_ref)
}
/// An item's template, when it is a whole number.
fn tpl(i: &Item) -> Option<i64> {
    i.num("templateIndex").filter(|t| t.fract() == 0.0).map(|t| t as i64)
}
fn variant(i: &Item) -> f64 {
    i.num_or("variant", 0.0)
}
fn is_armor(i: &Item) -> bool {
    i.str("group") == Some("Armor")
}

fn chest_warmth(t: i64) -> f64 {
    match t {
        141 | 142 | 144 | 145 | 146 | 177 | 180 | 181 | 182 | 183 | 185 | 194 | 216 => 1.0,
        143 | 171 | 172 | 173 | 195 | 197 | 208 | 210 => 10.0,
        157 | 159 | 161 | 163 | 164 | 176 | 196 | 200 | 201 | 209 => 12.0,
        158 | 160 | 167 | 168 | 169 | 170 | 178 | 179 | 184 | 198 | 204 | 205 | 206 | 207 | 214 | 215 => 8.0,
        165 | 166 | 202 | 203 => 5.0,
        _ => 0.0,
    }
}
fn legs_warmth(t: i64) -> f64 {
    match t {
        151 | 152 | 190 => 10.0,
        153 | 174 | 211 | 213 => 4.0,
        156 | 193 => 2.0,
        162 | 199 => 1.0,
        175 | 212 => 8.0,
        _ => 0.0,
    }
}
fn feet_warmth(t: i64) -> f64 {
    match t {
        147 | 186 => 2.0,
        148 | 149 | 187 | 188 => 4.0,
        _ => 0.0,
    }
}
const CLOAK_WARMTH: [f64; 6] = [4.0, 5.0, 3.0, 2.0, 1.0, 2.0];
fn casual_cloak(t: Option<i64>) -> bool {
    matches!(t, Some(154 | 191))
}
fn formal_cloak(t: Option<i64>) -> bool {
    matches!(t, Some(155 | 192))
}
fn hooded_robe(t: Option<i64>) -> bool {
    matches!(t, Some(163 | 200))
}
fn hooded_cloak_variant(v: f64) -> bool {
    v == 1.0 || v == 2.0 || v == 5.0
}
/// Armour by slot: [leather, chain, plate] warmth and [chain, plate] metal, in the slots' numeric order.
const ARMOR_WARMTH: [(i32, [f64; 3], [f64; 2]); 7] = [
    (slot::HEAD, [1.0, 2.0, 1.0], [1.0, 1.0]),
    (slot::RIGHT_ARM, [1.0, 2.0, 1.0], [0.0, 1.0]),
    (slot::LEFT_ARM, [1.0, 2.0, 1.0], [0.0, 1.0]),
    (slot::CHEST_ARMOR, [3.0, 1.0, 3.0], [1.0, 4.0]),
    (slot::GLOVES, [1.0, 0.0, 0.0], [0.0, 0.0]),
    (slot::LEGS_ARMOR, [2.0, 1.0, 2.0], [1.0, 3.0]),
    (slot::FEET, [2.0, 1.0, 2.0], [1.0, 2.0]),
];

/// Leather 0, chain 1, plate 2 (DFU's armour material enum).
pub fn armor_material_class(material: Option<f64>) -> usize {
    match js::to_int32(material.unwrap_or(0.0)) & 0x0f00 {
        0 => 0,
        0x0100 => 1,
        _ => 2,
    }
}

/// The cloaks on either cloak slot and whether a hood is up (a hooded cloak variant, or a plain robe at variant 1).
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct CloakState {
    pub cloak: bool,
    pub hood: bool,
}
pub fn cloak_state(worn: Option<&Worn>) -> CloakState {
    let cloaks = [at(worn, slot::CLOAK1), at(worn, slot::CLOAK2)];
    let cloak = cloaks.iter().any(Option::is_some);
    let mut hood = cloaks.iter().flatten().any(|c| hooded_cloak_variant(variant(c)));
    if let Some(chest) = at(worn, slot::CHEST_CLOTHES) {
        if !hood && hooded_robe(tpl(chest)) && variant(chest) == 1.0 {
            hood = true;
        }
    }
    CloakState { cloak, hood }
}
/// A garment that carries a hood: a casual or formal cloak, or a plain robe.
pub fn hood_capable(item: &Item) -> bool {
    let t = tpl(item);
    casual_cloak(t) || formal_cloak(t) || hooded_robe(t)
}
/// Whether one garment is drawn hood up.
pub fn hood_up(item: &Item) -> bool {
    if !hood_capable(item) {
        return false;
    }
    if hooded_robe(tpl(item)) {
        variant(item) == 1.0
    } else {
        hooded_cloak_variant(variant(item))
    }
}

/// Clothing's warmth: wet-eaten, the dry figure, and the hood.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Clothing {
    pub warmth: f64,
    pub pure: f64,
    pub hood: bool,
}
/// Chest, legs, feet, the gear's lining and the cloaks; half in the heat, a hood's shade in strong sun, less the wet.
pub fn clothing_warmth(worn: Option<&Worn>, wet: f64, natural: f64, in_sunlight: bool, gear: f64) -> Clothing {
    let w = |s: i32, f: fn(i64) -> f64| at(worn, s).and_then(tpl).map_or(0.0, f);
    let feet = at(worn, slot::FEET).filter(|f| !is_armor(f)).and_then(tpl).map_or(0.0, feet_warmth);
    let mut warmth =
        w(slot::CHEST_CLOTHES, chest_warmth) + w(slot::LEGS_CLOTHES, legs_warmth) + feet + 0f64.js_max(nz(gear));
    let CloakState { hood, .. } = cloak_state(worn);
    for c in [at(worn, slot::CLOAK1), at(worn, slot::CLOAK2)].into_iter().flatten() {
        let v = variant(c);
        let v = if v.fract() == 0.0 && (0.0..6.0).contains(&v) { CLOAK_WARMTH[v as usize] } else { CLOAK_WARMTH[0] };
        let t = tpl(c);
        warmth += if formal_cloak(t) {
            3.0 * v
        } else if casual_cloak(t) {
            v
        } else {
            0.0
        };
    }
    let shade = if natural > 30.0 && in_sunlight && hood { HOOD_SHADE.js_min(natural - 30.0) } else { 0.0 };
    if natural > CLOTHES_BREATHE_ABOVE {
        warmth = ((warmth / 2.0).trunc() - shade).js_max(warmth - (natural - CLOTHES_BREATHE_ABOVE));
    }
    let pure = 0f64.js_max(warmth);
    Clothing { warmth: 0f64.js_max(pure - wet.js_min(WET_MAX)), pure, hood }
}

/// Armour's warmth and its metal's heat or chill.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Armour {
    pub warmth: f64,
    pub pieces: f64,
    pub metal: f64,
    pub heat: f64,
    pub covered: bool,
}
pub fn armor_warmth(worn: Option<&Worn>, natural: f64, wet: f64, in_sunlight: bool) -> Armour {
    let (mut warm, mut metal) = (0.0, 0.0);
    for (s, w, m) in ARMOR_WARMTH {
        let Some(item) = at(worn, s).filter(|i| is_armor(i)) else { continue };
        let cls = armor_material_class(item.num("material"));
        warm += w[cls];
        if cls > 0 {
            metal += m[cls - 1];
        }
    }
    let covered = cloak_state(worn).cloak
        || at(worn, slot::CHEST_CLOTHES).is_some_and(|c| matches!(tpl(c), Some(163 | 164 | 200 | 201)));
    let metal_temp = (metal * natural / 20.0).trunc();
    let heat = if metal_temp > 0.0 && in_sunlight && !covered {
        metal_temp
    } else if metal_temp < 0.0 {
        ((metal_temp + 1.0) / 2.0).trunc()
    } else {
        0.0
    };
    let warmth = if warm > 0.0 { 0f64.js_max(warm - wet.js_min(WET_MAX)) } else { 0.0 };
    Armour { warmth: warmth + heat, pieces: warm, metal: metal_temp, heat, covered }
}

/// A race's own warmth.
pub fn race_temp(race_id: Option<i64>) -> f64 {
    match race_id {
        Some(1 | 3) => 5.0,
        Some(2 | 4 | 7) => -5.0,
        Some(8) => -10.0,
        _ => 0.0,
    }
}

/// The world's cold or heat turned toward nought by the body's resistances, never across it.
pub fn resist_temperature(temp: f64, ctx: &FeltCtx) -> f64 {
    if temp == 0.0 {
        return 0.0;
    }
    let cold = temp < 0.0;
    let bit = if cold { FLAG_FROST } else { FLAG_FIRE };
    let has = |flags: f64| js::to_int32(flags) & bit == bit;
    let rt = &ctx.race_flags;
    let mut r = if cold { ctx.frost_resist } else { ctx.fire_resist };
    if has(rt.resistance) {
        r += 25.0;
    }
    if has(rt.immunity) {
        r += 50.0;
    }
    if has(rt.low_tolerance) {
        r -= 25.0;
    }
    if has(rt.critical_weakness) {
        r -= 50.0;
    }
    if ctx.beast_form {
        r += if cold { 100.0 } else { 80.0 };
    } else if ctx.lycanthrope {
        r += 10.0;
    }
    if cold && ctx.vampire {
        r += 25.0;
    }
    if cold {
        (temp + r).js_min(0.0)
    } else {
        (temp - r).js_max(0.0)
    }
}

/// The underground correction: cool whatever the sky, cold when deep.
pub fn dungeon_temperature(nat: f64) -> f64 {
    if nat > -20.0 {
        ((nat / 2.0).trunc() - 30.0).js_max(-20.0)
    } else {
        ((nat / 2.0).trunc() + 30.0).js_min(-20.0)
    }
}

fn weather_wet(w: &str) -> Option<[f64; 3]> {
    Some(match w {
        "rain" => [3.0, 1.0, 0.0],
        "thunder" => [5.0, 2.0, 1.0],
        "snow" | "fog" => [1.0, 0.0, 0.0],
        _ => return None,
    })
}

/// How a minute in the weather soaks a body outdoors (none under a roof, underground or in a tent).
#[allow(clippy::too_many_arguments)]
pub fn weather_wet_gain(
    weather: Option<&str>,
    cloak: bool,
    hood: bool,
    inside_building: bool,
    inside_dungeon: bool,
    sheltered: bool,
    fall: f64,
    snow: Option<f64>,
) -> f64 {
    if inside_building || inside_dungeon || sheltered {
        return 0.0;
    }
    let w = weather.unwrap_or("");
    let Some(mut row) = weather_wet(w) else { return 0.0 };
    if let Some(snow) = snow.filter(|_| matches!(w, "rain" | "thunder" | "snow")) {
        let wet = weather_wet(if w == "snow" { "rain" } else { w }).unwrap_or(row);
        let white = [1.0, 0.0, 0.0];
        let k = 0f64.js_max(1f64.js_min(snow));
        for i in 0..3 {
            row[i] = wet[i] + (white[i] - wet[i]) * k;
        }
    }
    let falls = matches!(w, "rain" | "thunder" | "snow");
    let k = if falls { 0f64.js_max(1f64.js_min(if fall.is_finite() { fall } else { 1.0 })) } else { 1.0 };
    k * if cloak {
        if hood {
            row[2]
        } else {
            row[1]
        }
    } else {
        row[0]
    }
}

/// A head under the water soaks at once; a swim on the surface soaks fifty a minute.
pub fn environment_wet(env: &SurvivalEnv) -> f64 {
    (if env.submerged { WET_SUBMERGED } else { 0.0 }) + (if env.wading { WET_WADING } else { 0.0 })
}

/// The sun reaches the body: outdoors, by day, under a sunny or cloudy sky, not under canvas.
pub fn sunlit(env: &SurvivalEnv) -> bool {
    let h = ((env.hour.unwrap_or(12.0).floor() % 24.0) + 24.0) % 24.0;
    let weather = env.weather.as_deref().unwrap_or("sunny");
    !env.inside_building
        && !env.inside_dungeon
        && !env.sheltered
        && (DAWN_HOUR..DUSK_HOUR).contains(&h)
        && (weather == "sunny" || weather == "cloudy")
}

/// The felt temperature and its parts (feltTemperature's whole answer).
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Felt {
    pub natural: f64,
    pub nat_temp: f64,
    pub own: f64,
    pub felt: f64,
    pub abs: f64,
    pub air: f64,
    pub clothes: f64,
    pub clothes_dry: f64,
    pub armour: f64,
    pub metal: f64,
    pub race: f64,
    pub water: f64,
    pub fire: f64,
    pub cloak: bool,
    pub hood: bool,
    pub wet: f64,
    pub world_resist: f64,
    pub dungeon: f64,
    pub naked: f64,
    pub water_cools: f64,
    pub degrees: f64,
    pub wet_gain: f64,
}

/// The one number the needs read: the world's air, resisted, plus the body's own warmth.
pub fn felt_temperature(env: &SurvivalEnv, worn: Option<&Worn>, ctx: &FeltCtx) -> Felt {
    let natural = natural_temperature(&env.warmth_at());
    let wet = 0f64.js_max(nz(ctx.wet)).js_min(WET_MAX).floor();
    let air = if env.inside_dungeon { dungeon_temperature(natural) } else { natural };
    let nat_temp = resist_temperature(air, ctx);
    let clothes = clothing_warmth(worn, wet, air, env.in_sunlight, ctx.wardrobe.gear_warmth);
    let armour = armor_warmth(worn, air, wet, env.in_sunlight);
    let race = race_temp(ctx.race_id);
    let water = (wet / 20.0).trunc();
    let fire = if env.by_fire { 15.0 } else { 0.0 };
    let own = race + clothes.warmth + armour.warmth + fire - water + NAKED_OFFSET;
    let mut felt = nat_temp + own;
    let unwatered = felt;
    if felt > 9.0 && ctx.has_water && !ctx.vampire {
        felt = (felt - WATER_COOLS).js_max(9.0);
    }
    let watered = felt;
    let cold_less = 0f64.js_max(nz(ctx.wardrobe.cold_degrees));
    let heat_less = 0f64.js_max(nz(ctx.wardrobe.heat_degrees));
    if felt < 0.0 {
        felt = (felt + cold_less).js_min(0.0);
    } else if felt > 0.0 {
        felt = (felt - heat_less).js_max(0.0);
    }
    let cloak = cloak_state(worn).cloak;
    let falling = env.falling.as_ref();
    let word = falling.and_then(|f| f.word.as_deref()).or(env.weather.as_deref());
    let gain = weather_wet_gain(
        word,
        cloak,
        clothes.hood,
        env.inside_building,
        env.inside_dungeon,
        env.sheltered,
        falling.and_then(|f| f.level).unwrap_or(1.0),
        falling.and_then(|f| f.snow),
    );
    let dry = GEAR_DRY_MOST.js_min(0f64.js_max(nz(ctx.wardrobe.gear_dry)));
    Felt {
        natural,
        nat_temp,
        own,
        felt,
        abs: felt.abs(),
        air,
        clothes: clothes.warmth,
        clothes_dry: clothes.pure,
        armour: armour.warmth,
        metal: armour.heat,
        race,
        water,
        fire,
        cloak,
        hood: clothes.hood,
        wet,
        world_resist: nat_temp - air,
        dungeon: air - natural,
        naked: NAKED_OFFSET,
        water_cools: watered - unwatered,
        degrees: felt - watered,
        wet_gain: gain * (1.0 - dry / 100.0) + environment_wet(env),
    }
}
