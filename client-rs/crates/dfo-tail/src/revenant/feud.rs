//! The feud (`src/systems/revenant/revenantFeud.js`): scars, adaptations, weaknesses, signatures, the band, loyalty,
//! the lair, the feud's wire fields and the record's feud fields read back. A record is the JS's JSON object.

use serde_json::{json, Map, Value};

use super::js::{self, get, hash_str, i32_of, id_stream, int, is_true, nonempty, num, obj, str_of, to_number};
use super::kinds::{self as m, faction_of, is_class_enemy_id};
use super::personality::possessive;

pub const SCAR_SHARE: f64 = 0.4;
pub const SCAR_MAX: usize = 6;
pub const SCAR_STAGGERS: i32 = 2;
pub const SCAR_DODGED: i32 = 3;
pub const SCAR_BACK: i32 = 3;
/// `ADAPT_MAX`: the most adaptations a revenant holds.
pub const ADAPT_MAX: i32 = 3;

/// `ADAPT.TAKEN`: each armour lesson's blow class and the share of it taken.
pub const ADAPT_TAKEN: [(&str, &str, f64); 5] = [
    ("mailed", "blade", 0.7),
    ("braced", "blunt", 0.75),
    ("hewnHard", "axe", 0.7),
    ("unflinching", "h2h", 0.6),
    ("arrowWise", "arrow", 0.7),
];
pub const ADAPT_TAKEN_FLOOR: f64 = 0.6;
/// `ADAPT.RESIST_OF`: each element lesson's element.
pub const ADAPT_RESIST_OF: [(&str, &str); 5] = [
    ("fireproof", "fire"),
    ("rimebound", "frost"),
    ("grounded", "shock"),
    ("venomBlooded", "poison"),
    ("spellScarred", "magic"),
];
pub const ADAPT_RESIST: f64 = 25.0;
pub const ADAPT_BRACED_POISE: f64 = 1.4;
pub const ADAPT_STEADFAST_POISE: f64 = 1.5;
pub const ADAPT_STEADFAST_IRON: f64 = 0.5;
pub const ADAPT_PATIENT_TRACK: f64 = 0.7;
pub const ADAPT_PATIENT_FEINT: f64 = 1.0 / 3.0;
pub const ADAPT_PATIENT_WIND: [f64; 2] = [0.85, 1.35];
pub const ADAPT_ARROW_SPEED: f64 = 20.0;
pub const ADAPT_ARROW_FAR: f64 = 8.0;
pub const ADAPT_RELENTLESS_SPEED: f64 = 25.0;
pub const ADAPT_NIGHT_BLOWS: f64 = 1.15;
pub const WILL_RANK: i32 = 2;
pub const WILL_STAGGERS: i32 = 1;
/// `WEAK`: a weakness's blow factor, its daylight factor and its resistance.
pub const WEAK_STRUCK: f64 = 1.5;
pub const WEAK_DAYLIGHT: f64 = 1.25;
pub const WEAK_RESIST: f64 = -50.0;
pub const FLINCH_HEALTH: f64 = 0.5;
pub const LAST_STAND_RANK: i32 = 3;
pub const LAST_STAND_ROAR: f64 = 1.2;
/// `PHASE_TWO`.
pub const PHASE_TWO_BLOWS: f64 = 1.2;
pub const PHASE_TWO_SPEED: f64 = 20.0;
pub const PHASE_TWO_WINDUP: f64 = 0.85;
pub const PHASE_TWO_COOLDOWN: f64 = 0.7;
pub const PHASE_TWO_CHAIN_MAX: f64 = 2.0;
pub const PHASE_TWO_IRON: f64 = 0.5;
pub const PHASE_TWO_SIZE: f64 = 1.1;
pub const PHASE_TWO_GLINT: [f64; 4] = [1.0, 0.36, 0.12, 0.5];
pub const SIG_RANK: i32 = 2;
/// `SIG`.
pub const SIG_MULT: f64 = 2.0;
pub const SIG_COOLDOWN: [f64; 2] = [12.0, 18.0];
pub const SIG_IRON_RANK: i32 = 3;
pub const SIG_COLOR: [f64; 3] = [0.95, 0.25, 0.04];
pub const SIG_WIND_PITCH: f64 = 0.7;
pub const SIG_PYRE_BASE: [f64; 2] = [3.0, 6.0];
pub const SIG_PYRE_PER: f64 = 1.0;
/// `RETINUE`: the band's size by rank.
pub const RETINUE: [usize; 6] = [0, 0, 1, 2, 3, 3];
pub const TOOK_MAX: usize = 3;
pub const WRATH_MAX: i32 = 3;
/// `FESTER`.
pub const FESTER_DAYS: f64 = 3.0;
pub const FESTER_EVERY: f64 = 3.0;
pub const FESTER_CATCHUP: f64 = 7.0;
pub const FESTER_HEALTH: f64 = 0.1;
pub const FESTER_BLOWS: f64 = 0.05;
/// `ROUT`.
pub const ROUT_DISTANCE: f64 = 70.0;
pub const ROUT_LOW: f64 = 0.5;

/// `festersOn(dueDay, day)`.
pub fn festers_on(due_day: f64, day: f64) -> bool {
    let past = day - due_day - FESTER_DAYS;
    past >= 0.0 && past % FESTER_EVERY == 0.0
}

/// `FEUD_CLASSES` (`src/systems/feudLedger.js`).
pub const FEUD_CLASSES: [&str; 11] =
    ["blade", "blunt", "axe", "h2h", "arrow", "fire", "frost", "shock", "poison", "magic", "other"];

/// `SCAR_KINDS`.
pub const SCAR_KINDS: [&str; 25] = [
    "blade",
    "blunt",
    "axe",
    "h2h",
    "arrow",
    "fire",
    "frost",
    "shock",
    "poison",
    "magic",
    "other",
    "silver",
    "mixed",
    "staggered",
    "dodged",
    "back",
    "night",
    "slew",
    "fled",
    "felled",
    "routed",
    "festered",
    "deserted",
    "betrayed",
    "laststand",
];

/// `feudScars(ledger, deedName)`: the scars a fight leaves.
pub fn feud_scars(ledger: Option<&Value>, deed: Option<&str>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    if let Some(l) = ledger.filter(|v| js::truthy(Some(v))) {
        let dmg = get(Some(l), "dmg");
        let (mut total, mut lead, mut lead_n) = (0.0, None, 0.0);
        for k in FEUD_CLASSES {
            let n = to_number(get(dmg, k));
            let n = if n.is_nan() || n == 0.0 { 0.0 } else { n };
            total += n;
            if n > lead_n {
                lead = Some(k);
                lead_n = n;
            }
        }
        if total > 0.0 {
            out.push(if lead_n / total >= SCAR_SHARE { lead.unwrap_or("mixed") } else { "mixed" }.into());
        }
        let silver = to_number(get(Some(l), "silver"));
        let silver = if silver.is_nan() { 0.0 } else { silver };
        if total > 0.0 && silver / total >= SCAR_SHARE {
            out.push("silver".into());
        }
        if i32_of(get(Some(l), "staggers")) >= SCAR_STAGGERS {
            out.push("staggered".into());
        }
        if i32_of(get(Some(l), "dodged")) >= SCAR_DODGED {
            out.push("dodged".into());
        }
        if i32_of(get(Some(l), "backHits")) >= SCAR_BACK || is_true(get(Some(l), "backstab")) {
            out.push("back".into());
        }
        if is_true(get(Some(l), "night")) {
            out.push("night".into());
        }
    }
    if let Some(d) = deed.filter(|d| !d.is_empty() && SCAR_KINDS.contains(d)) {
        out.push(d.into());
    }
    out
}

/// `withScars(scars, kinds, at)`: the newest `SCAR_MAX`.
pub fn with_scars(scars: Option<&Value>, kinds: &[String], at: f64) -> Value {
    let mut out: Vec<Value> = scars.and_then(Value::as_array).cloned().unwrap_or_default();
    for k in kinds {
        out.push(json!({ "k": k, "at": num(at) }));
    }
    let n = out.len();
    Value::Array(out.split_off(n.saturating_sub(SCAR_MAX)))
}

fn sanitize_scars(v: Option<&Value>) -> Value {
    let Some(a) = v.and_then(Value::as_array) else { return json!([]) };
    let mut out: Vec<Value> = a
        .iter()
        .filter(|s| {
            js::truthy(Some(s))
                && str_of(get(Some(s), "k")).is_some_and(|k| SCAR_KINDS.contains(&k))
                && js::fin(get(Some(s), "at")).is_some()
        })
        .map(|s| json!({ "k": get(Some(s), "k").cloned().unwrap_or(Value::Null), "at": get(Some(s), "at").cloned().unwrap_or(Value::Null) }))
        .collect();
    let n = out.len();
    Value::Array(out.split_off(n.saturating_sub(SCAR_MAX)))
}

/// `weaponFeudClass(weapon)`: the blow class a weapon strikes with, and whether it is silver.
pub fn weapon_feud_class(weapon: Option<&Value>) -> (&'static str, bool) {
    let Some(w) = weapon.filter(|w| js::truthy(Some(w))) else { return ("h2h", false) };
    let skill = int(get(Some(w), "templateIndex"))
        .and_then(|ti| dfo_items::weapons::weapon_skill_used(Some(ti), &dfo_items::Rri::default()));
    let cls = match skill {
        Some(28) | Some(29) => "blade",
        Some(32) => "blunt",
        Some(31) => "axe",
        Some(33) => "arrow",
        Some(30) => "h2h",
        _ => "other",
    };
    (cls, get(Some(w), "material").and_then(Value::as_f64) == Some(2.0))
}

fn weighted<T: Copy>(pool: &[(T, f64)], rolls: &mut dyn FnMut() -> f64) -> Option<T> {
    let total: f64 = pool.iter().map(|(_, w)| w).sum();
    if total.is_nan() || total <= 0.0 {
        return None;
    }
    let mut x = rolls() * total;
    for (v, w) in pool {
        x -= w;
        if x < 0.0 {
            return Some(*v);
        }
    }
    pool.last().map(|p| p.0)
}

pub const WEAKNESS_ELEMENTS: [&str; 5] = ["fire", "frost", "shock", "poison", "magic"];
pub const WEAKNESS_METALS: [&str; 3] = ["silver", "dwarven", "elven"];
pub const WEAKNESS_WEAPONS: [&str; 5] = ["blunt", "axe", "blade", "arrow", "h2h"];
/// `WEAKNESSES`, the wire's index order.
pub const WEAKNESSES: [&str; 14] = [
    "fire", "frost", "shock", "poison", "magic", "silver", "dwarven", "elven", "blunt", "axe", "blade", "arrow", "h2h",
    "daylight",
];

/// `isWeakness(v)`.
pub fn is_weakness(v: &str) -> bool {
    WEAKNESSES.contains(&v)
}

/// `weaknessKind(w)`: element, metal, sun or weapon.
pub fn weakness_kind(w: &str) -> Option<&'static str> {
    if WEAKNESS_ELEMENTS.contains(&w) {
        Some("element")
    } else if WEAKNESS_METALS.contains(&w) {
        Some("metal")
    } else if w == "daylight" {
        Some("sun")
    } else if WEAKNESS_WEAPONS.contains(&w) {
        Some("weapon")
    } else {
        None
    }
}

fn element_flag(w: &str) -> u32 {
    match w {
        "fire" => 8,
        "frost" => 16,
        "poison" => 4,
        "shock" => 32,
        "magic" => 2,
        _ => 0,
    }
}

const UNDEAD: [i64; 7] = [m::SKELETAL_WARRIOR, m::ZOMBIE, m::GHOST, m::WRAITH, m::MUMMY, m::LICH, m::ANCIENT_LICH];
const DAEDRA: [i64; 5] = [m::FROST_DAEDRA, m::FIRE_DAEDRA, m::DAEDROTH, m::DAEDRA_SEDUCER, m::DAEDRA_LORD];
const ATRONACHS: [i64; 4] = [m::FIRE_ATRONACH, m::IRON_ATRONACH, m::FLESH_ATRONACH, m::ICE_ATRONACH];
const WEREBEASTS: [i64; 2] = [m::WEREWOLF, m::WEREBOAR];
const VAMPIRES: [i64; 2] = [m::VAMPIRE, m::VAMPIRE_ANCIENT];
const ORCS_GIANTS: [i64; 5] = [m::ORC, m::ORC_SERGEANT, m::ORC_SHAMAN, m::ORC_WARLORD, m::GIANT];

fn opposite(t: i64) -> Option<&'static str> {
    match t {
        m::FIRE_DAEDRA | m::FIRE_ATRONACH => Some("frost"),
        m::FROST_DAEDRA | m::ICE_ATRONACH => Some("fire"),
        _ => None,
    }
}

/// `weaknessPool(mobileType)`: the weaknesses a kind may draw, weighted.
pub fn weakness_pool(t: i64) -> Vec<(&'static str, f64)> {
    let opp = opposite(t);
    if UNDEAD.contains(&t) {
        return vec![("fire", 3.0), ("magic", 1.0), ("silver", 2.0), ("blunt", 2.0), ("daylight", 2.0)];
    }
    if DAEDRA.contains(&t) {
        let mut v: Vec<_> = opp.map(|o| (o, 3.0)).into_iter().collect();
        v.extend([("shock", 1.0), ("magic", 1.0)]);
        return v;
    }
    if ATRONACHS.contains(&t) {
        let mut v: Vec<_> = opp.map(|o| (o, 3.0)).into_iter().collect();
        v.extend([("shock", 1.0), ("blunt", 1.0)]);
        return v;
    }
    if VAMPIRES.contains(&t) {
        return vec![("fire", 1.0), ("dwarven", 2.0), ("daylight", 2.0)];
    }
    if WEREBEASTS.contains(&t) {
        return vec![("fire", 1.0), ("dwarven", 2.0)];
    }
    if ORCS_GIANTS.contains(&t) {
        return vec![("fire", 1.0), ("shock", 1.0), ("elven", 1.0), ("arrow", 1.0), ("blade", 1.0)];
    }
    if is_class_enemy_id(t) {
        let mut v: Vec<_> = WEAKNESS_ELEMENTS.iter().map(|e| (*e, 1.0)).collect();
        v.extend([
            ("silver", 1.0),
            ("dwarven", 1.0),
            ("blunt", 1.0),
            ("axe", 1.0),
            ("blade", 1.0),
            ("arrow", 1.0),
            ("h2h", 1.0),
        ]);
        return v;
    }
    vec![("fire", 2.0), ("frost", 1.0), ("axe", 1.0), ("arrow", 1.0)]
}

fn shut_flags(career: Option<&Value>) -> u32 {
    let r = i32_of(get(career, "resistanceFlags"));
    let i = i32_of(get(career, "immunityFlags"));
    (r | i) as u32
}

/// `drawWeakness(id, mobileType, career)`: by the record's own stream, never an element its career shuts out.
pub fn draw_weakness(id: &str, t: i64, career: Option<&Value>) -> &'static str {
    let shut = shut_flags(career);
    let pool: Vec<_> =
        weakness_pool(t).into_iter().filter(|(w, _)| !(element_flag(w) != 0 && shut & element_flag(w) != 0)).collect();
    let pool = if pool.is_empty() { vec![("blunt", 1.0)] } else { pool };
    let mut rolls = id_stream(id, "weak");
    weighted(&pool, &mut rolls).unwrap_or("blunt")
}

/// `lastStandHealth(rank)`: the share a last stand refills.
pub fn last_stand_health(rank: i32) -> f64 {
    match rank.min(5) {
        3 => 0.3,
        4 => 0.35,
        5 => 0.4,
        _ => 0.0,
    }
}

/// `phaseTwo()`: the second phase's stamp.
pub fn phase_two() -> Value {
    obj(vec![
        ("windup", num(PHASE_TWO_WINDUP)),
        ("cooldown", num(PHASE_TWO_COOLDOWN)),
        ("chainMax", num(PHASE_TWO_CHAIN_MAX)),
        ("iron", num(PHASE_TWO_IRON)),
        ("size", num(PHASE_TWO_SIZE)),
    ])
}

/// `lastStandGlint(entity)`: the glint while its second phase holds.
pub fn last_stand_glint(entity: Option<&Value>) -> Option<[f64; 4]> {
    js::truthy(get(get(entity, "revenant"), "p2")).then_some(PHASE_TWO_GLINT)
}

/// `lastStandSize(entity)`.
pub fn last_stand_size(entity: Option<&Value>) -> Value {
    match get(get(get(entity, "revenant"), "p2"), "size") {
        Some(v) if !v.is_null() => v.clone(),
        _ => json!(1),
    }
}

/// `metalOf(weapon)`: silver, elven or dwarven.
pub fn metal_of(weapon: Option<&Value>) -> Option<&'static str> {
    if !js::truthy(weapon) {
        return None;
    }
    match int(get(weapon, "material")) {
        Some(2.0) => Some("silver"),
        Some(3.0) => Some("elven"),
        Some(4.0) => Some("dwarven"),
        _ => None,
    }
}

/// `isWeakBlow(weak, cls, metal, day)`.
pub fn is_weak_blow(weak: Option<&str>, cls: Option<&str>, metal: Option<&str>, day: bool) -> bool {
    let Some(w) = weak.filter(|w| is_weakness(w)) else { return false };
    if w == "daylight" {
        return day;
    }
    cls == Some(w) || metal == Some(w)
}

/// `willBroken(ledger)`.
pub fn will_broken(ledger: Option<&Value>) -> bool {
    js::truthy(ledger)
        && (i32_of(get(ledger, "weak")) > 0
            || i32_of(get(ledger, "staggers")).wrapping_add(i32_of(get(ledger, "perfect"))) >= WILL_STAGGERS)
}

/// `willMatters(rank)`.
pub fn will_matters(rank: i32) -> bool {
    rank >= WILL_RANK
}

/// `FLINCH_LINES`.
pub fn flinch_line(w: &str) -> Option<&'static str> {
    Some(match w {
        "fire" => "It keeps its eyes on your torch.",
        "frost" => "It shrinks from the chill on your breath.",
        "shock" => "It flinches at the crackle of a storm.",
        "poison" => "It covers its mouth at the reek of venom.",
        "magic" => "It flinches from the light gathering in your hands.",
        "silver" => "It flinches from the glint of silver.",
        "dwarven" => "Its eyes keep straying to your Dwarven steel.",
        "elven" => "It shrinks from the shimmer of elven steel.",
        "blunt" => "It guards its skull from every swing.",
        "axe" => "It twists away from the bite of an axe.",
        "blade" => "It turns its throat from every point.",
        "arrow" => "It keeps to cover from your arrows.",
        "h2h" => "It fears your bare hands more than any steel.",
        "daylight" => "It squints and shrinks from the daylight.",
        _ => return None,
    })
}

/// `WEAK_NAMES`.
pub fn weak_name(w: &str) -> Option<&'static str> {
    Some(match w {
        "fire" => "Fire",
        "frost" => "Frost",
        "shock" => "Shock",
        "poison" => "Poison",
        "magic" => "Magic",
        "silver" => "Silver",
        "dwarven" => "Dwarven steel",
        "elven" => "Elven steel",
        "blunt" => "Blunt weapons",
        "axe" => "Axes",
        "blade" => "Blades",
        "arrow" => "Arrows",
        "h2h" => "Bare hands",
        "daylight" => "Daylight",
        _ => return None,
    })
}

/// `WEAK_HINTS`.
pub fn weak_hint(kind: &str) -> Option<&'static str> {
    Some(match kind {
        "element" => "An element",
        "metal" => "A metal",
        "weapon" => "A weapon",
        "sun" => "The sun",
        _ => return None,
    })
}

/// `weaknessShut(weak, career)`.
pub fn weakness_shut(weak: &str, career: Option<&Value>) -> bool {
    let f = element_flag(weak);
    f != 0 && shut_flags(career) & f != 0
}

/// `SIGNATURES`.
pub const SIGNATURES: [&str; 5] = ["slam", "charge", "leap", "ring", "pyre"];

/// `isSignature(v)`.
pub fn is_signature(v: &str) -> bool {
    SIGNATURES.contains(&v)
}

const BEASTS: [i64; 8] = [
    m::GRIZZLY_BEAR,
    m::SABERTOOTH_TIGER,
    m::SPIDER,
    m::WEREWOLF,
    m::WEREBOAR,
    m::GIANT_SCORPION,
    m::DRAGONLING,
    m::DRAGONLING_ALTERNATE,
];
const BRUTES: [i64; 8] = [
    m::GIANT,
    m::ORC_WARLORD,
    m::DAEDROTH,
    m::DAEDRA_LORD,
    m::IRON_ATRONACH,
    m::FLESH_ATRONACH,
    m::GARGOYLE,
    m::DREUGH,
];
const BLADES: [i64; 11] = [
    m::CENTAUR,
    m::ORC,
    m::ORC_SERGEANT,
    m::SKELETAL_WARRIOR,
    m::MUMMY,
    m::VAMPIRE,
    m::VAMPIRE_ANCIENT,
    m::FROST_DAEDRA,
    m::FIRE_DAEDRA,
    m::DAEDRA_SEDUCER,
    m::LAMIA,
];
const CASTER_CLASSES: [i64; 3] = [m::MAGE, m::SORCERER, m::HEALER];

/// `signatureFamily(mobileType)`: beast, brute or blade (a caster class has none).
pub fn signature_family(t: i64) -> Option<&'static str> {
    if BEASTS.contains(&t) {
        Some("beast")
    } else if BRUTES.contains(&t) {
        Some("brute")
    } else if BLADES.contains(&t) {
        Some("blade")
    } else if is_class_enemy_id(t) && t != m::NONE {
        (!CASTER_CLASSES.contains(&t)).then_some("blade")
    } else {
        None
    }
}

fn sig_pool(fam: &str) -> &'static [&'static str] {
    match fam {
        "blade" => &["slam", "charge"],
        "beast" => &["charge", "leap"],
        "brute" => &["ring", "charge"],
        _ => &[],
    }
}

/// `SIG_NOUNS`.
pub fn sig_nouns(sig: &str) -> &'static [&'static str] {
    match sig {
        "slam" => &["Skullsplitter", "Gravefall", "Anvil", "Hammerfall", "Bonebreaker", "Mountainfall"],
        "sweep" => &["Widowmaker", "Red Harvest", "Reaping", "Crescent", "Scythe-Wind"],
        "lunge" => &["Heartseeker", "Viper's Kiss", "Spite", "Last Word"],
        "charge" => &["Bloodrush", "Stampede", "Bull's Folly", "Avalanche"],
        "leap" => &["Skyfall", "Raptor's Drop", "Pounce of Ruin"],
        "ring" => &["Earthbreaker", "Quake", "Ruin-Circle"],
        _ => &[],
    }
}

/// `PYRE_NOUNS`, by element.
pub const PYRE_NOUNS: [&str; 5] = ["Pyre", "Rimefall", "Blight", "Stormcall", "Unmaking"];

/// `pyreElement(mobileType)`: fire 0, frost 1, poison 2, shock 3, magic 4.
pub fn pyre_element(t: i64) -> i64 {
    match t {
        m::FIRE_ATRONACH | m::IMP => 0,
        m::ICE_ATRONACH | m::LICH | m::ANCIENT_LICH => 1,
        m::RAT | m::GIANT_BAT | m::SPRIGGAN | m::ZOMBIE | m::SLAUGHTERFISH => 2,
        m::HARPY => 3,
        _ => 4,
    }
}

fn mobile_type(r: Option<&Value>) -> i64 {
    // `PYRE_ELEMENT.get(mobileType)`: only an exact number names a kind
    get(r, "mobileType").and_then(Value::as_f64).filter(|x| x.trunc() == *x).map_or(-1, |x| x as i64)
}

/// The record's id as its template string writes it (`${r.id}`).
pub fn id_text(r: Option<&Value>) -> String {
    js::js_string(get(r, "id"))
}

/// `signatureNoun(r)`.
pub fn signature_noun(r: Option<&Value>) -> Option<String> {
    let sig = get(r, "sig").filter(|v| js::truthy(Some(v)))?;
    let sig = sig.as_str()?;
    let pyre = [PYRE_NOUNS[pyre_element(mobile_type(r)) as usize]];
    let bank: &[&str] = if sig == "pyre" { &pyre } else { sig_nouns(sig) };
    if bank.is_empty() {
        return None;
    }
    let x = id_stream(&id_text(r), "signame")();
    Some(bank[js::pick_index(x, bank.len())].to_string())
}

/// `signatureName(r)`: `Given's Noun`, or the noun alone.
pub fn signature_name(r: Option<&Value>) -> Option<String> {
    let noun = signature_noun(r)?;
    Some(match nonempty(get(r, "given")) {
        Some(g) => format!("{} {noun}", possessive(g)),
        None => noun,
    })
}

/// `signatureStamp(r)`: a ranked revenant's signature blow, or `None`.
pub fn signature_stamp(r: Option<&Value>) -> Option<Value> {
    let rank = i32_of(get(r, "rank"));
    let sig = str_of(get(r, "sig")).filter(|s| is_signature(s))?;
    if !js::truthy(r) || rank < SIG_RANK {
        return None;
    }
    let opt = |s: Option<String>| s.map_or(Value::Null, Value::String);
    Some(obj(vec![
        ("kind", json!(sig)),
        ("iron", json!(rank >= SIG_IRON_RANK)),
        ("mult", num(SIG_MULT)),
        ("cooldown", json!(SIG_COOLDOWN)),
        ("color", json!(SIG_COLOR)),
        ("windPitch", num(SIG_WIND_PITCH)),
        ("name", opt(signature_name(r))),
        ("noun", opt(signature_noun(r))),
        ("element", json!(pyre_element(mobile_type(r)))),
    ]))
}

/// `pyreSpell(name, element, mult)`: the signature's spell record.
pub fn pyre_spell(name: Option<&str>, element: Option<f64>, mult: f64) -> Value {
    let e = |t: i64, s: i64, o: &[(&str, f64)]| {
        let mut v = obj(vec![
            ("type", json!(t)),
            ("subType", json!(s)),
            ("magnitudeBaseLow", json!(0)),
            ("magnitudeBaseHigh", json!(0)),
            ("magnitudeLevelBase", json!(0)),
            ("magnitudeLevelHigh", json!(0)),
            ("magnitudePerLevel", json!(1)),
            ("durationBase", json!(0)),
            ("durationMod", json!(0)),
            ("durationPerLevel", json!(1)),
            ("chanceBase", json!(100)),
            ("chanceMod", json!(0)),
            ("chancePerLevel", json!(1)),
        ]);
        for (k, x) in o {
            v[*k] = num(*x);
        }
        v
    };
    let m = if mult > 0.0 { mult } else { 1.0 };
    let el = element.filter(|x| x.is_finite() && x.trunc() == *x).map_or(json!(4), num);
    obj(vec![
        ("name", json!(name.unwrap_or("Pyre"))),
        ("index", json!(-1)),
        ("element", el),
        ("rangeType", json!(2)),
        ("icon", json!(0)),
        (
            "effects",
            json!([
                e(
                    4,
                    0,
                    &[
                        ("magnitudeBaseLow", round(SIG_PYRE_BASE[0] * m)),
                        ("magnitudeBaseHigh", round(SIG_PYRE_BASE[1] * m)),
                        ("magnitudeLevelBase", round(SIG_PYRE_PER * m)),
                        ("magnitudeLevelHigh", round(SIG_PYRE_PER * m)),
                    ]
                ),
                { "type": -1, "subType": -1 },
                { "type": -1, "subType": -1 }
            ]),
        ),
    ])
}

use super::js::round;

/// `drawSignature(id, mobileType)`: its family's pick, or the pyre.
pub fn draw_signature(id: &str, t: i64) -> &'static str {
    let pool = signature_family(t).map(sig_pool).unwrap_or(&[]);
    if pool.is_empty() {
        return "pyre";
    }
    pool[js::pick_index(id_stream(id, "sig")(), pool.len())]
}

const CLASS_FAMILIES: [&[i64]; 4] = [
    &[m::WARRIOR, m::BARBARIAN, m::KNIGHT],
    &[m::THIEF, m::ROGUE, m::BURGLAR, m::ACROBAT, m::ASSASSIN],
    &[m::MAGE, m::SORCERER, m::BATTLEMAGE, m::SPELLSWORD, m::HEALER, m::NIGHTBLADE],
    &[m::ARCHER, m::RANGER, m::MONK, m::BARD],
];

/// `kinPool(mobileType)`: the kinds a band is drawn from.
pub fn kin_pool(t: i64) -> Vec<i64> {
    if is_class_enemy_id(t) {
        return CLASS_FAMILIES.iter().find(|f| f.contains(&t)).map(|f| f.to_vec()).unwrap_or_default();
    }
    match faction_of(t) {
        None => vec![],
        Some("ORC") => vec![m::ORC, m::ORC_SERGEANT, m::ORC_SHAMAN],
        Some("UNDEAD") => vec![m::SKELETAL_WARRIOR, m::ZOMBIE, m::GHOST, m::WRAITH],
        Some("WEREBEAST") => vec![m::WEREWOLF, m::WEREBOAR],
        Some("FAE") => vec![m::CENTAUR, m::HARPY, m::GARGOYLE],
        Some(_) => vec![t],
    }
}

/// `drawKin(id, mobileType)`: the band's kinds, as many as the largest band.
pub fn draw_kin(id: &str, t: i64) -> Vec<i64> {
    let pool = kin_pool(t);
    if pool.is_empty() {
        return vec![];
    }
    let mut rolls = id_stream(id, "kin");
    (0..3).map(|_| pool[js::pick_index(rolls(), pool.len())]).collect()
}

/// `retinueCount(rank)`.
pub fn retinue_count(rank: i32) -> usize {
    RETINUE[rank.clamp(0, 5) as usize]
}

pub const BAND_SCATTER_S: f64 = 8.0;
pub const BAND_SPACING: f64 = 6.0;
pub const RALLY_KIN: f64 = 2.0;
const CLASS_BAND_WORDS: [&str; 4] = ["Warband", "Crew", "Coven", "Crew"];

/// `bandWord(mobileType)`.
pub fn band_word(t: i64) -> Option<&'static str> {
    if is_class_enemy_id(t) {
        return CLASS_FAMILIES.iter().position(|f| f.contains(&t)).map(|i| CLASS_BAND_WORDS[i]);
    }
    match faction_of(t)? {
        "ORC" => Some("Warband"),
        "BEASTPACK" | "WEREBEAST" => Some("Pack"),
        "UNDEAD" | "FAE" => Some("Host"),
        "VERMIN" | "AQUATIC" => Some("Brood"),
        _ => None,
    }
}

/// `bandName(r)`.
pub fn band_name(r: Option<&Value>) -> Option<String> {
    if !js::truthy(r) || retinue_count(i32_of(get(r, "rank"))) < 1 {
        return None;
    }
    let kin_len = get(r, "kin").map_or(0.0, |k| match k {
        Value::Array(a) => a.len() as f64,
        Value::String(s) => js_len_f(s),
        _ => 0.0,
    });
    if kin_len == 0.0 {
        return None;
    }
    let w = band_word(mobile_type_int(r))?;
    Some(match nonempty(get(r, "given")) {
        Some(g) => format!("{} {w}", possessive(g)),
        None => w.to_string(),
    })
}

fn js_len_f(s: &str) -> f64 {
    js::js_len(s) as f64
}

/// A record's kind where it is an integer; any other value is no kind (no class bit, no faction).
pub fn mobile_type_int(r: Option<&Value>) -> i64 {
    int(get(r, "mobileType")).map_or(i64::MIN, |x| x as i64)
}

/// `bandMembers(r, playerLevel, n)`: each member's kind and, for a class, its level.
pub fn band_members(r: Option<&Value>, player_level: i32, n: Option<usize>) -> Value {
    let n = n.unwrap_or_else(|| retinue_count(i32_of(get(r, "rank"))));
    let kin = get(r, "kin").and_then(Value::as_array).cloned().unwrap_or_default();
    Value::Array(
        kin.into_iter()
            .take(n)
            .map(|t| {
                let c = t.as_f64().is_some_and(|x| is_class_enemy_id(js::to_int32(x) as i64));
                let level = if c { json!((player_level.wrapping_sub(2)).max(1)) } else { Value::Null };
                obj(vec![("mobileType", t), ("level", level)])
            })
            .collect(),
    )
}

fn sanitize_kin(v: Option<&Value>) -> Option<Value> {
    let a = v?.as_array()?;
    Some(Value::Array(
        a.iter().filter(|t| int(Some(t)).is_some_and(|x| (0.0..146.0).contains(&x))).take(3).cloned().collect(),
    ))
}

/// `LOYALTY_START`: each personality's first loyalty.
pub fn loyalty_start(personality: Option<&str>) -> f64 {
    match personality.unwrap_or("") {
        "honourable" => 80.0,
        "weary" => 70.0,
        "humorous" | "cold" => 65.0,
        "witty" | "zealous" => 60.0,
        "arrogant" | "brutal" => 55.0,
        "craven" => 45.0,
        "unhinged" => 40.0,
        _ => 60.0,
    }
}

/// `sanitizeLoyalty(v, personality)`.
pub fn sanitize_loyalty(v: Option<&Value>, personality: Option<&str>) -> f64 {
    match js::fin(v) {
        Some(x) => round(x).clamp(0.0, 100.0),
        None => loyalty_start(personality),
    }
}

/// `LOYALTY`: the moves.
pub const LOYALTY_WON: f64 = 3.0;
pub const LOYALTY_DAY_WITH: f64 = 2.0;
pub const LOYALTY_CALLED: f64 = 10.0;
pub const LOYALTY_DAY_AWAY: f64 = -1.0;
pub const LOYALTY_KNOCKED: f64 = -8.0;
pub const LOYALTY_SENT_TWICE: f64 = -10.0;
pub const LOYALTY_KIN_EXECUTED: f64 = -15.0;
/// `DEVOTED`.
pub const DEVOTED_AT: f64 = 90.0;
pub const DEVOTED_BLOWS: f64 = 1.1;
pub const DEVOTED_WARN_S: f64 = 15.0;

/// `loyaltyLabel(v)`.
pub fn loyalty_label(v: Option<&Value>) -> &'static str {
    let x = to_number(v);
    let x = if x.is_nan() { 0.0 } else { x };
    if x >= DEVOTED_AT {
        "Devoted"
    } else if x >= 50.0 {
        "Loyal"
    } else if x >= 20.0 {
        "Wavering"
    } else {
        "Restless"
    }
}

/// `movedLoyalty(v, d)`.
pub fn moved_loyalty(v: Option<f64>, d: f64) -> f64 {
    let base = v.filter(|x| x.is_finite()).unwrap_or(0.0);
    round(base + d).clamp(0.0, 100.0)
}

/// `isDevoted(v)`.
pub fn is_devoted(v: Option<&Value>) -> bool {
    js::fin(v).is_some_and(|x| x >= DEVOTED_AT)
}

/// `BETRAY`.
pub const BETRAY_AT: f64 = 10.0;
pub const BETRAY_HEALTH: f64 = 0.25;
pub const BETRAY_KINDS: [&str; 3] = ["unhinged", "craven", "brutal"];

/// `mayBetray(r)`.
pub fn may_betray(r: Option<&Value>) -> bool {
    js::truthy(get(r, "sworn"))
        && get(get(r, "companion"), "loyalty").is_some_and(|l| to_number(Some(l)) < BETRAY_AT)
        && str_of(get(r, "personality")).is_some_and(|p| BETRAY_KINDS.contains(&p))
}

/// `DESERT`.
pub const DESERT_AT: f64 = 20.0;
pub const DESERT_CHANCE: f64 = 0.15;

/// `deserterSplit(items, { value, isGold, room })`: what a deserter keeps (its most valuable half, room allowing)
/// and what it leaves.
pub fn deserter_split(
    items: Option<&Value>,
    value: &dyn Fn(&Value) -> f64,
    is_gold: &dyn Fn(&Value) -> bool,
    room: i32,
) -> (Vec<Value>, Vec<Value>) {
    let list: Vec<Value> = items
        .and_then(Value::as_array)
        .map(|a| a.iter().filter(|it| js::is_obj(Some(it))).cloned().collect())
        .unwrap_or_default();
    let mut goods: Vec<Value> = list.iter().filter(|it| !is_gold(it)).cloned().collect();
    goods.sort_by(|a, b| {
        let d = value(b) - value(a);
        d.partial_cmp(&0.0).unwrap_or(std::cmp::Ordering::Equal)
    });
    let half = goods.len().div_ceil(2) as i32;
    let keep = half.min(room).max(0) as usize;
    let back: Vec<Value> = goods[keep..].iter().cloned().chain(list.iter().filter(|it| is_gold(it)).cloned()).collect();
    goods.truncate(keep);
    (goods, back)
}

/// `sameKin(a, b)`.
pub fn same_kin(a: Option<&Value>, b: Option<&Value>) -> bool {
    match (int(a), int(b)) {
        (Some(x), Some(y)) => x == y || faction_of(x as i64).is_some_and(|f| faction_of(y as i64) == Some(f)),
        _ => false,
    }
}

/// `sanitizeLair(v)`.
pub fn sanitize_lair(v: Option<&Value>) -> Option<Value> {
    if !js::is_obj(v) {
        return None;
    }
    let px = int(get(v, "px"))?;
    let py = int(get(v, "py"))?;
    let name = nonempty(get(v, "name"))?;
    Some(obj(vec![
        ("px", num(px)),
        ("py", num(py)),
        ("name", json!(js::slice_units(name, 80))),
        ("region", int(get(v, "region")).map_or(json!(-1), num)),
    ]))
}

pub const RUMOR_CHANCE: f64 = 0.35;
pub const RUMOR_PX: f64 = 20.0;
pub const RUMOR_WEAK: f64 = 0.5;
pub const RUMOR_NAMED: f64 = 1.0 / 3.0;

/// `RUMOR_HINTS`.
pub fn rumor_hint(kind: &str) -> Option<&'static str> {
    Some(match kind {
        "element" => "some element is its bane",
        "metal" => "a metal bites it deep",
        "weapon" => "one kind of weapon hurts it more than the rest",
        "sun" => "it shuns the sun",
        _ => return None,
    })
}

pub const LAIR_RING_R: f64 = 1.5;
pub const LAIR_GOLD: f64 = 1.25;

/// `pickLair(id, px, py, dungeons)`: the dungeon nearest the record's own bearing, the nearer on a tie.
pub fn pick_lair(id: &str, px: Option<&Value>, py: Option<&Value>, dungeons: Option<&Value>) -> Option<Value> {
    let list: Vec<&Value> =
        dungeons.and_then(Value::as_array).map(|a| a.iter().filter(|d| sanitize_lair(Some(d)).is_some()).collect())?;
    let (px, py) = (int(px)?, int(py)?);
    if list.is_empty() {
        return None;
    }
    let tau = std::f64::consts::PI * 2.0;
    let bearing = id_stream(id, "lair")() * std::f64::consts::PI * 2.0;
    let (mut best, mut best_a, mut best_r) = (None, f64::INFINITY, f64::INFINITY);
    for d in list {
        let dx = to_number(get(Some(d), "px")) - px;
        let dy = to_number(get(Some(d), "py")) - py;
        let mut a = (dfo_motor::jsmath::atan2(-dy, dx) - bearing).abs() % tau;
        if a > std::f64::consts::PI {
            a = tau - a;
        }
        let r = dfo_motor::jsmath::hypot2(dx, dy);
        if a < best_a - 1e-9 || ((a - best_a).abs() <= 1e-9 && r < best_r) {
            best = Some(d);
            best_a = a;
            best_r = r;
        }
    }
    sanitize_lair(best)
}

/// `lairEnterable(lair, here)`: `enterable` is the place's test, if it has one.
pub fn lair_enterable(lair: &Value, enterable: Option<&dyn Fn(f64, f64) -> Option<bool>>) -> bool {
    match enterable {
        None => true,
        Some(f) => f(to_number(get(Some(lair), "px")), to_number(get(Some(lair), "py"))) != Some(false),
    }
}

/// Where a lair is read from (`here`): the place's pixel, its dungeons, its test of a dungeon's door and the dungeon
/// the player stands in.
pub struct LairHere<'a> {
    pub px: Option<Value>,
    pub py: Option<Value>,
    pub dungeons: Option<Value>,
    pub underground: Option<Value>,
    pub enterable: Option<&'a dyn Fn(f64, f64) -> Option<bool>>,
}

/// `lairAfter(r, here)`.
pub fn lair_after(r: Option<&Value>, here: Option<&LairHere>) -> Option<Value> {
    let kept = sanitize_lair(get(r, "lair"));
    let Some(h) = here else { return kept };
    if js::truthy(h.underground.as_ref()) {
        return sanitize_lair(h.underground.as_ref()).or(kept);
    }
    kept.filter(|k| lair_enterable(k, h.enterable))
        .or_else(|| pick_lair(&id_text(r), h.px.as_ref(), h.py.as_ref(), h.dungeons.as_ref()))
}

/// `sameLair(a, b)`.
pub fn same_lair(a: Option<&Value>, b: Option<&Value>) -> bool {
    let (ta, tb) = (js::truthy(a), js::truthy(b));
    (!ta && !tb) || (ta && tb && js::strict_eq(get(a, "px"), get(b, "px")) && js::strict_eq(get(a, "py"), get(b, "py")))
}

/// `ADAPTATIONS`, the wire's bit order.
pub const ADAPTATIONS: [&str; 16] = [
    "mailed",
    "braced",
    "hewnHard",
    "unflinching",
    "arrowWise",
    "fireproof",
    "rimebound",
    "grounded",
    "venomBlooded",
    "spellScarred",
    "silverScarred",
    "steadfast",
    "patient",
    "watchful",
    "relentless",
    "nightStalker",
];

/// `isAdaptation(v)`.
pub fn is_adaptation(v: &str) -> bool {
    ADAPTATIONS.contains(&v)
}

fn teaches(k: &str) -> Option<&'static str> {
    Some(match k {
        "blade" => "mailed",
        "blunt" => "braced",
        "axe" => "hewnHard",
        "h2h" => "unflinching",
        "arrow" => "arrowWise",
        "fire" => "fireproof",
        "frost" => "rimebound",
        "shock" => "grounded",
        "poison" => "venomBlooded",
        "magic" => "spellScarred",
        "silver" => "silverScarred",
        "staggered" => "steadfast",
        "dodged" => "patient",
        "back" => "watchful",
        "routed" => "relentless",
        _ => return None,
    })
}

/// `SILVER_DOUBLED_KINDS`.
pub const SILVER_DOUBLED_KINDS: [i64; 7] =
    [m::SKELETAL_WARRIOR, m::WEREWOLF, m::GHOST, m::WRAITH, m::VAMPIRE, m::MUMMY, m::WEREBOAR];

fn resist_of(a: &str) -> Option<&'static str> {
    ADAPT_RESIST_OF.iter().find(|(k, _)| *k == a).map(|(_, e)| *e)
}

/// `lessonOf(kinds, learned, mobileType, career)`: the first lesson a fight's scars teach that it lacks.
pub fn lesson_of(
    kinds: &[String],
    learned: &[String],
    t: Option<&Value>,
    career: Option<&Value>,
) -> Option<&'static str> {
    let slew = kinds.iter().any(|k| k == "slew");
    let mut order: Vec<&str> = Vec::new();
    if kinds.iter().any(|k| k == "routed") {
        order.push("routed");
    }
    order.extend(kinds.iter().map(String::as_str));
    for k in order {
        let a = if k == "night" { slew.then_some("nightStalker") } else { teaches(k) };
        let Some(a) = a else { continue };
        if learned.iter().any(|x| x == a) {
            continue;
        }
        if a == "silverScarred" && !int(t).is_some_and(|x| SILVER_DOUBLED_KINDS.contains(&(x as i64))) {
            continue;
        }
        if resist_of(a).is_some_and(|e| weakness_shut(e, career)) {
            continue;
        }
        return Some(a);
    }
    None
}

/// `withLesson(learned, a, rank)`.
pub fn with_lesson(learned: &[String], a: &str, rank: i32) -> Vec<String> {
    let mut out: Vec<String> = learned.iter().filter(|x| *x != a).cloned().collect();
    out.push(a.to_string());
    let keep = rank.clamp(1, ADAPT_MAX) as usize;
    let n = out.len();
    out.split_off(n.saturating_sub(keep))
}

/// `adaptMask(learned)`.
pub fn adapt_mask(learned: &[String]) -> u32 {
    learned.iter().fold(0u32, |m, a| match ADAPTATIONS.iter().position(|x| x == a) {
        Some(i) => m | (1 << i),
        None => m,
    })
}

/// `maskAdapt(mask)`: at most `ADAPT_MAX`, in bit order.
pub fn mask_adapt(mask: Option<&Value>) -> Vec<String> {
    let m = js::to_uint32(to_number(mask));
    ADAPTATIONS.iter().enumerate().filter(|(i, _)| (m >> i) & 1 == 1).map(|(_, a)| a.to_string()).take(3).collect()
}

/// `weakIndex(weak)`: -1 for none.
pub fn weak_index(weak: Option<&str>) -> i64 {
    weak.and_then(|w| WEAKNESSES.iter().position(|x| *x == w)).map_or(-1, |i| i as i64)
}

/// `weakAt(i)`.
pub fn weak_at(i: Option<&Value>) -> Option<&'static str> {
    int(i).filter(|x| *x >= 0.0 && *x < WEAKNESSES.len() as f64).map(|x| WEAKNESSES[x as usize])
}

/// `BLOWS_WIRE`.
pub const BLOWS_WIRE_PER: f64 = 1000.0;
pub const BLOWS_WIRE_MIN: f64 = 1000.0;
pub const BLOWS_WIRE_MAX: f64 = 4000.0;

/// Strings of a JSON list (only its strings).
pub fn strings(v: Option<&Value>) -> Vec<String> {
    v.and_then(Value::as_array)
        .map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect())
        .unwrap_or_default()
}

/// A JSON list read as JS reads `.includes` over it: every entry, a non-string kept as an empty marker.
fn list_or_empty(v: Option<&Value>) -> Vec<String> {
    v.and_then(Value::as_array)
        .map(|a| a.iter().map(|x| x.as_str().map_or("\u{0}".to_string(), str::to_string)).collect())
        .unwrap_or_default()
}

/// `feudWire(rev)`: a revenant's own fields on a foe record (`ad`, `wq`, `p2`, `rb`).
pub fn feud_wire(rev: Option<&Value>) -> Value {
    let mut out = Map::new();
    if !js::truthy(rev) {
        return Value::Object(out);
    }
    let ad = adapt_mask(&list_or_empty(get(rev, "learned")));
    let wq = weak_index(str_of(get(rev, "weak")));
    let blows = js::fin(get(rev, "blows")).filter(|b| *b > 1.0);
    let rb = blows.map_or(0.0, |b| round(b * BLOWS_WIRE_PER).clamp(BLOWS_WIRE_MIN, BLOWS_WIRE_MAX));
    if ad != 0 {
        out.insert("ad".into(), json!(ad));
    }
    if wq >= 0 {
        out.insert("wq".into(), json!(wq));
    }
    if js::truthy(get(rev, "p2")) {
        out.insert("p2".into(), json!(1));
    }
    if rb != 0.0 {
        out.insert("rb".into(), num(rb));
    }
    Value::Object(out)
}

/// `feudFromWire(rev, r)`: a puppet's stamp from a foe record's fields.
pub fn feud_from_wire(rev: Option<&Value>, r: Option<&Value>) -> Value {
    let learned = if js::nullish(get(r, "ad")) { vec![] } else { mask_adapt(get(r, "ad")) };
    let weak = if js::nullish(get(r, "wq")) { None } else { weak_at(get(r, "wq")) };
    let blows = int(get(r, "rb")).map_or(Value::Null, |x| num(x / BLOWS_WIRE_PER));
    let mut out = match rev {
        Some(Value::Object(m)) => m.clone(),
        _ => Map::new(),
    };
    out.insert("learned".into(), js::str_list(&learned));
    out.insert("weak".into(), weak.map_or(Value::Null, |w| json!(w)));
    out.insert("edge".into(), adapt_edge(&learned, weak).to_value());
    let p2 = if get(r, "p2").and_then(Value::as_f64) == Some(1.0) {
        match get(rev, "p2") {
            Some(v) if !v.is_null() => v.clone(),
            _ => phase_two(),
        }
    } else {
        Value::Null
    };
    out.insert("p2".into(), p2);
    out.insert("blows".into(), blows);
    Value::Object(out)
}

/// What `puppetRevenantBlows` leaves on an entity: the factor, and its new `damageScale` and `_revBlows` where they
/// change.
#[derive(Clone, Debug, PartialEq)]
pub struct PuppetBlows {
    pub factor: f64,
    pub damage_scale: Option<f64>,
    pub rev_blows: Option<f64>,
}

/// `puppetRevenantBlows(entity, r)`: a puppet's blows folded to its record's factor, its own scale kept.
pub fn puppet_revenant_blows(damage_scale: Option<f64>, rev_blows: Option<f64>, r: Option<&Value>) -> PuppetBlows {
    let rb = int(get(r, "rb")).map_or(1.0, |x| x / BLOWS_WIRE_PER);
    let p2 = if get(r, "p2").and_then(Value::as_f64) == Some(1.0) { PHASE_TWO_BLOWS } else { 1.0 };
    let factor = rb * p2;
    let was = rev_blows.filter(|x| x.is_finite() && *x > 0.0).unwrap_or(1.0);
    if factor == was {
        return PuppetBlows { factor, damage_scale: None, rev_blows: None };
    }
    let own = damage_scale.filter(|x| x.is_finite() && *x > 0.0).unwrap_or(1.0) / was;
    PuppetBlows { factor, damage_scale: Some(own * factor), rev_blows: Some(factor) }
}

/// `puppetBandName(masterName, masterType)`.
pub fn puppet_band_name(master_name: Option<&Value>, master_type: i64) -> Option<String> {
    let given = str_of(master_name).map_or("", |s| s.split([',', ' ']).next().unwrap_or(""));
    let w = band_word(master_type)?;
    (!given.is_empty()).then(|| format!("{} {w}", possessive(given)))
}

/// `ADAPT_HOW`: what each lesson answers.
pub fn adapt_how(a: &str) -> Option<&'static str> {
    Some(match a {
        "mailed" => "blade",
        "braced" => "hammer",
        "hewnHard" => "axe",
        "unflinching" => "fists",
        "arrowWise" => "arrows",
        "fireproof" => "fire",
        "rimebound" => "frost",
        "grounded" => "lightning",
        "venomBlooded" => "poison",
        "spellScarred" => "magic",
        "silverScarred" => "silver",
        "steadfast" => "heavy blows",
        "patient" => "footwork",
        "watchful" => "tricks from behind",
        "relentless" => "running",
        "nightStalker" => "night raids",
        _ => return None,
    })
}

/// `adaptEdge(learned, weak)`: what its lessons do in a fight.
#[derive(Clone, Debug, PartialEq)]
pub struct Edge {
    pub taken: Vec<(&'static str, f64)>,
    pub resist: Vec<(String, f64)>,
    pub poise: f64,
    pub iron: f64,
    pub patient: bool,
    pub far_speed: f64,
    pub closes: bool,
    pub watchful: bool,
    pub silver_scarred: bool,
    pub relentless: bool,
    pub night_stalker: bool,
    pub weak: Option<String>,
}

impl Edge {
    /// The JS's frozen object, in its key order.
    pub fn to_value(&self) -> Value {
        let taken: Map<String, Value> = self.taken.iter().map(|(k, v)| (k.to_string(), num(*v))).collect();
        let resist: Map<String, Value> = self.resist.iter().map(|(k, v)| (k.clone(), num(*v))).collect();
        let p = |x: f64| if self.patient { num(x) } else { Value::Null };
        obj(vec![
            ("taken", Value::Object(taken)),
            ("resist", Value::Object(resist)),
            ("poise", num(self.poise)),
            ("iron", num(self.iron)),
            ("track", p(ADAPT_PATIENT_TRACK)),
            ("feint", p(ADAPT_PATIENT_FEINT)),
            ("wind", if self.patient { json!(ADAPT_PATIENT_WIND) } else { Value::Null }),
            ("farSpeed", num(self.far_speed)),
            ("farAt", num(ADAPT_ARROW_FAR)),
            ("closes", json!(self.closes)),
            ("watchful", json!(self.watchful)),
            ("silverScarred", json!(self.silver_scarred)),
            ("relentless", json!(self.relentless)),
            ("nightStalker", json!(self.night_stalker)),
            ("weak", self.weak.as_ref().map_or(Value::Null, |w| json!(w))),
        ])
    }
}

/// `adaptEdge(learned, weak)`.
pub fn adapt_edge(learned: &[String], weak: Option<&str>) -> Edge {
    let has = |a: &str| learned.iter().any(|x| x == a);
    let mut taken: Vec<(&'static str, f64)> = Vec::new();
    for (a, cls, m) in ADAPT_TAKEN {
        if has(a) && Some(cls) != weak {
            taken.push((cls, ADAPT_TAKEN_FLOOR.max(m)));
        }
    }
    let mut resist = Vec::new();
    for (a, el) in ADAPT_RESIST_OF {
        if has(a) && Some(el) != weak {
            resist.push((el.to_string(), ADAPT_RESIST));
        }
    }
    Edge {
        taken,
        resist,
        poise: (if has("braced") { ADAPT_BRACED_POISE } else { 1.0 })
            * (if has("steadfast") { ADAPT_STEADFAST_POISE } else { 1.0 }),
        iron: if has("steadfast") { ADAPT_STEADFAST_IRON } else { 0.0 },
        patient: has("patient"),
        far_speed: if has("arrowWise") { ADAPT_ARROW_SPEED } else { 0.0 },
        closes: has("arrowWise"),
        watchful: has("watchful"),
        silver_scarred: has("silverScarred") && weak != Some("silver"),
        relentless: has("relentless"),
        night_stalker: has("nightStalker"),
        weak: weak.filter(|w| is_weakness(w)).map(str::to_string),
    }
}

/// `adaptBlowClass(attacker, weapon, kind)`: `attacker_is_player` and `attacker_type` are the attacker's
/// `isPlayer` and `mobileType ?? 0`.
pub fn adapt_blow_class(
    attacker_is_player: bool,
    attacker_type: i64,
    weapon: Option<&Value>,
    kind: Option<&str>,
) -> &'static str {
    if kind == Some("arrow") {
        return "arrow";
    }
    if js::truthy(weapon) {
        return weapon_feud_class(weapon).0;
    }
    if attacker_is_player || is_class_enemy_id(attacker_type) {
        "h2h"
    } else {
        "other"
    }
}

/// `feudFields(r, { id, mobileType, rank })`: the feud's fields read back from a saved record. `set_item_fields` is
/// `itemTemplates.js` setItemFields, run on each piece it took.
pub fn feud_fields(
    r: &Value,
    id: &str,
    t: i64,
    rank: i32,
    set_item_fields: &dyn Fn(&Value) -> Value,
) -> Vec<(&'static str, Value)> {
    let fights = match int(get(Some(r), "fights")) {
        Some(x) if x >= 0.0 => num(x),
        _ => json!(i32_of(get(Some(r), "kills"))
            .wrapping_add(i32_of(get(Some(r), "escapes")))
            .wrapping_add(i32_of(get(Some(r), "returns")))),
    };
    let learned = match get(Some(r), "learned").and_then(Value::as_array) {
        Some(a) => {
            let mut seen: Vec<String> = Vec::new();
            for x in a.iter().filter_map(Value::as_str).filter(|x| is_adaptation(x)) {
                if !seen.iter().any(|s| s == x) {
                    seen.push(x.to_string());
                }
            }
            // `.slice(-Math.min(rank, ADAPT_MAX))`: a rank of 0 keeps them all (`-0`), a negative one drops the first.
            let k = rank.min(ADAPT_MAX);
            let n = seen.len();
            let from = if k > 0 { n.saturating_sub(k as usize) } else { n.min(k.unsigned_abs() as usize) };
            js::str_list(&seen.split_off(from))
        }
        None => json!([]),
    };
    let weak = match str_of(get(Some(r), "weak")).filter(|w| is_weakness(w)) {
        Some(w) => json!(w),
        None => json!(draw_weakness(id, t, None)),
    };
    let wk = get(Some(r), "weakKnown").and_then(Value::as_f64);
    let weak_known = if wk == Some(1.0) || wk == Some(2.0) { num(wk.unwrap_or(0.0)) } else { json!(0) };
    let sig = if rank >= SIG_RANK {
        match str_of(get(Some(r), "sig")).filter(|s| is_signature(s)) {
            Some(s) => json!(s),
            None => json!(draw_signature(id, t)),
        }
    } else {
        Value::Null
    };
    let kin = sanitize_kin(get(Some(r), "kin")).unwrap_or_else(|| json!(draw_kin(id, t)));
    let lair = sanitize_lair(get(Some(r), "lair"));
    let lair_known = is_true(get(Some(r), "lairKnown")) && lair.is_some();
    let took = match get(Some(r), "took").and_then(Value::as_array) {
        Some(a) => Value::Array(
            a.iter()
                .filter(|it| js::is_obj(Some(it)) && int(get(Some(it), "templateIndex")).is_some())
                .take(TOOK_MAX)
                .map(set_item_fields)
                .collect(),
        ),
        None => json!([]),
    };
    let wrath = int(get(Some(r), "wrath")).map_or(json!(0), |w| num(w.clamp(0.0, f64::from(WRATH_MAX))));
    vec![
        ("scars", sanitize_scars(get(Some(r), "scars"))),
        ("learned", learned),
        ("weak", weak),
        ("weakKnown", weak_known),
        ("sig", sig),
        ("kin", kin),
        ("lair", lair.unwrap_or(Value::Null)),
        ("lairKnown", json!(lair_known)),
        ("took", took),
        ("wrath", wrath),
        ("fights", fights),
    ]
}

/// `newFeudFields(id, mobileType, rank, career)`.
pub fn new_feud_fields(id: &str, t: i64, rank: i32, career: Option<&Value>) -> Vec<(&'static str, Value)> {
    vec![
        ("scars", json!([])),
        ("learned", json!([])),
        ("weak", json!(draw_weakness(id, t, career))),
        ("weakKnown", json!(0)),
        ("sig", if rank >= SIG_RANK { json!(draw_signature(id, t)) } else { Value::Null }),
        ("kin", json!(draw_kin(id, t))),
        ("lair", Value::Null),
        ("lairKnown", json!(false)),
        ("took", json!([])),
        ("wrath", json!(0)),
        ("fights", json!(0)),
    ]
}

/// `hashStr` of the record id, as the JS's helpers seed by.
pub fn hash_id(id: &str) -> u32 {
    hash_str(id)
}
