//! What a captain knows of a ship she sights (src/systems/naval/shipKnowledge.js): the eye's and the glass's reach,
//! the knowledge a frame earns, a pirate's false colours, and the glass's card in words.

#![allow(clippy::neg_cmp_op_on_partial_ord)]

use dfo_motor::jsmath::{atan2, max, min};
use dfo_sea::captain::{night_sight, SHIP_CLASSES};
use dfo_sea::gunnery::battery_of;
use dfo_sea::tables::CROWNS;

use crate::js::{mulberry32, round, to_int32, to_uint32};

/// What is known of her (`KNOW`): her hull, her colours, studied.
pub const KNOW_HULL: f64 = 0.0;
pub const KNOW_COLOURS: f64 = 1.0;
pub const KNOW_STUDIED: f64 = 2.0;
pub const NAKED_EYE_M: f64 = 220.0;
pub const NAKED_EYE_DARK_M: f64 = 100.0;
pub const LOOKOUT_ID_M: f64 = 320.0;
pub const GLASS_FAR_M: f64 = 1800.0;
pub const GLASS_NEAR_M: f64 = 900.0;
pub const GLASS_STUDY_S: f64 = 0.6;
pub const GLASS_STUDY_NEAR_S: f64 = 1.4;
pub const GLASS_ZOOM: f64 = 4.0;
pub const GLASS_ZOOM_MIN: f64 = 2.0;
pub const GLASS_ZOOM_MAX: f64 = 8.0;
pub const RETICLE_DEG: f64 = 4.0;
pub const DECEIT_SHARE: f64 = 0.35;
pub const DECEIT_SALT: u32 = 0xfa15e;
pub const KNOTS: f64 = 1.944;

/// The words a hull is called by before her colours are read (`hullWord`).
pub fn hull_word(hull: f64) -> &'static str {
    const WORDS: [&str; 5] = ["rowboat", "sloop", "two-master", "galley", "carrack"];
    if hull >= 0.0 && hull.fract() == 0.0 {
        WORDS.get(hull as usize).copied().unwrap_or("ship")
    } else {
        "ship"
    }
}
fn article(w: &str) -> &'static str {
    if w.starts_with(['a', 'e', 'i', 'o', 'u']) {
        "an"
    } else {
        "a"
    }
}
/// "a sloop", "an ..." (`aHull`).
pub fn a_hull(hull: f64) -> String {
    format!("{} {}", article(hull_word(hull)), hull_word(hull))
}
/// `unknownName`.
pub fn unknown_name(hull: f64) -> String {
    format!("Unknown {}", hull_word(hull))
}
/// The merchant class of her own hull, a disguised pirate's (`merchantOfHull`): its id.
pub fn merchant_of_hull(hull: f64) -> Option<&'static str> {
    SHIP_CLASSES.iter().find(|c| c.faction == "merchant" && c.hull as f64 == hull).map(|c| c.id)
}

/// A pirate's false colours (`falseFlagOf`): the crown whose merchant flag she flies, or `None`.
pub fn false_flag_of(
    faction: &str,
    flagship: bool,
    hull: f64,
    seed: f64,
    temper: &str,
    plain: bool,
) -> Option<&'static str> {
    if faction != "pirate" || flagship || temper != "wary" || plain || merchant_of_hull(hull).is_none() {
        return None;
    }
    let mut r = mulberry32(to_uint32(seed) ^ DECEIT_SALT);
    if !(r() < DECEIT_SHARE) {
        return None;
    }
    let n = CROWNS.len() as f64;
    Some(CROWNS[((r() * n).floor() % n) as usize])
}

/// How far the glass and the eye reach her (`glassReach`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Reach {
    pub far: f64,
    pub near: f64,
    pub eye: f64,
    pub lookout: f64,
}

/// `glassReach({ night, lit, sight, lookout })`.
pub fn glass_reach(night: bool, lit: bool, sight: f64, lookout: bool) -> Reach {
    let s = if sight.is_nan() || sight == 0.0 { 1.0 } else { sight };
    let k = max(1.0, s);
    let at = |m: f64| night_sight(m * k, night, lit);
    Reach {
        far: at(GLASS_FAR_M),
        near: at(GLASS_NEAR_M),
        eye: if night && !lit { NAKED_EYE_DARK_M } else { NAKED_EYE_M },
        lookout: if lookout { at(LOOKOUT_ID_M) } else { 0.0 },
    }
}

/// THE KNOWLEDGE A FRAME EARNS (`knowledgeOf`), never lowered.
pub fn knowledge_of(known: f64, dist: f64, reach: &Reach, held: f64, revealed: bool, struck: bool) -> f64 {
    let mut k = max(KNOW_HULL, min(KNOW_STUDIED, f64::from(to_int32(known))));
    if struck {
        return KNOW_STUDIED;
    }
    if revealed || dist <= reach.eye || dist <= reach.lookout {
        k = max(k, KNOW_COLOURS);
    }
    if held >= GLASS_STUDY_S && dist <= reach.far {
        k = max(k, KNOW_COLOURS);
    }
    if held >= GLASS_STUDY_NEAR_S && dist <= reach.near {
        k = KNOW_STUDIED;
    }
    k
}

/// Whether the glass holds her (`glassHolds`); `field` is PI where the JS caller gives none.
pub fn glass_holds(angle: f64, dist: f64, half: f64, zoom: f64, field: f64) -> bool {
    angle
        <= min(
            field,
            max(atan2(max(1.0, half), max(1.0, dist)), (RETICLE_DEG * std::f64::consts::PI) / 180.0 / max(1.0, zoom)),
        )
}

fn own(name: &str) -> String {
    if name.ends_with('s') {
        format!("{name}'")
    } else {
        format!("{name}'s")
    }
}

/// Her colours in words (`coloursWords`).
pub fn colours_words(faction: Option<&str>, flag: Option<&str>) -> String {
    if faction == Some("pirate") && flag.is_none_or(str::is_empty) {
        return "the black flag".into();
    }
    if faction == Some("navy") {
        return format!("{} royal ensign", own(flag.unwrap_or("a crown")));
    }
    format!("{} merchant colors", own(flag.unwrap_or("a trader")))
}

/// How she rides, by her hold's worth (`cargoWords`).
pub fn cargo_words(cargo: f64) -> &'static str {
    if !(cargo > 0.0) {
        return "riding high - hold empty";
    }
    let c = to_int32(cargo).clamp(1, 4);
    ["riding high, a light hold", "riding easy - some cargo", "riding low, a full hold", "riding deep, a rich hold"]
        [(c - 1) as usize]
}

/// `batteriesOf(hull)`: the sides that carry guns, their gun and muzzle count.
fn batteries(hull: f64) -> Vec<(&'static str, &'static str, usize)> {
    if hull.fract() != 0.0 || !hull.is_finite() {
        return vec![];
    }
    ["starboard", "port", "bow", "stern"]
        .iter()
        .filter_map(|s| battery_of(hull as i64, s).map(|(g, m)| (*s, g, m.len())))
        .collect()
}

/// Her guns in words, off her hull's batteries (`gunsWords`).
pub fn guns_words(hull: f64) -> String {
    let bats = batteries(hull);
    if bats.is_empty() {
        return "no guns".into();
    }
    let is_broad = |b: &&(&str, &str, usize)| b.0 == "starboard" || b.0 == "port";
    let broad: usize = bats.iter().filter(is_broad).map(|b| b.2).sum();
    let mut parts = Vec::new();
    if broad > 0 {
        if let Some(g0) = bats.iter().find(is_broad) {
            let words = match g0.1 {
                "long" => Some(["long gun", "long guns"]),
                "swivel" => Some(["swivel", "swivels"]),
                "heavy" => Some(["great gun", "great guns"]),
                "chain" => Some(["chain gun", "chain guns"]),
                _ => None,
            };
            parts.push(format!("{broad} {}", words.map_or("guns", |w| w[usize::from(broad != 1)])));
        }
    }
    let kind = |g: &'static str| match g {
        "heavy" => "great",
        g => g,
    };
    if let Some(bow) = bats.iter().find(|b| b.0 == "bow") {
        let k = kind(bow.1);
        parts.push(if bow.2 == 1 {
            format!("{} {k} gun forward", article(k))
        } else {
            format!("{} {k} guns forward", bow.2)
        });
    }
    if let Some(st) = bats.iter().find(|b| b.0 == "stern") {
        parts.push(if st.1 == "barrel" {
            "fire barrels astern".into()
        } else {
            format!("{} stern {}", st.2, if st.2 == 1 { "gun" } else { "guns" })
        });
    }
    parts.join(", ")
}

/// About how many hands she carries (`handsWords`).
pub fn hands_words(crew: f64) -> String {
    if crew <= 0.0 {
        "no hands".into()
    } else if crew < 1.5 {
        "a hand".into()
    } else if crew < 2.5 {
        "a hand or two".into()
    } else {
        format!("about {} hands", crate::js::number_to_string(round(crew / 5.0) * 5.0))
    }
}

/// What she is about, in words (`mindWords`).
pub fn mind_words(
    hostile: bool,
    faction: Option<&str>,
    temper: Option<&str>,
    mode: Option<&str>,
    bound: &str,
) -> String {
    if hostile {
        return if mode == Some("board") { "Closing to board you!" } else { "Heading straight for you!" }.into();
    }
    if faction == Some("pirate") {
        return if temper == Some("bold") { "Bold. Attacks any target" } else { "Wary. Picks its targets carefully" }
            .into();
    }
    if !bound.is_empty() {
        let mut chars = bound.chars();
        let first: String = chars.next().map(|c| c.to_uppercase().collect()).unwrap_or_default();
        return format!("{first}{}", chars.as_str());
    }
    if faction == Some("navy") { "On the crown's business" } else { "Holding course" }.into()
}

/// Her facts, as the host reads them for the glass's card.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ShipFacts {
    pub hull: f64,
    pub name: String,
    pub class_line: String,
    pub faction: Option<String>,
    pub flag: Option<String>,
    pub false_flag: Option<String>,
    pub false_name: Option<String>,
    pub false_line: Option<String>,
    pub temper: Option<String>,
    pub mode: Option<String>,
    pub hostile: bool,
    pub friendly: bool,
    pub bound: String,
    pub distance: f64,
    pub speed: f64,
    pub crew: f64,
    pub hull_share: f64,
    pub sail_share: Option<f64>,
    pub fire: bool,
    pub cargo: f64,
    pub bounty: Option<String>,
    pub lore: Option<String>,
}

/// THE GLASS'S CARD (`glassCard`).
#[derive(Debug, Clone, PartialEq)]
pub struct GlassCard {
    pub title: String,
    pub sub: String,
    pub rows: Vec<(String, String)>,
    pub tone: &'static str,
    pub study: f64,
    pub hint: String,
}

fn n(x: f64) -> String {
    crate::js::number_to_string(round(x))
}

/// `glassCard(f, known, { study, within })`.
pub fn glass_card(f: &ShipFacts, known: f64, study: f64, within: Option<f64>) -> GlassCard {
    let hint = match within {
        Some(w) if known < KNOW_STUDIED => format!(
            "Close within {} m to make out {}",
            n(w),
            if known < KNOW_COLOURS { "its colours" } else { "its guns and hold" }
        ),
        _ => String::new(),
    };
    let way = if f.speed > 0.4 { format!("making {} knots", n(f.speed * KNOTS)) } else { "lying still".into() };
    let row = |a: &str, b: String| (a.to_string(), b);
    if known <= KNOW_HULL {
        return GlassCard {
            title: unknown_name(f.hull),
            sub: "Colors not yet identified".into(),
            rows: vec![row("Range", format!("{} m", n(f.distance))), row("Way", way)],
            tone: "unknown",
            study,
            hint,
        };
    }
    let ff = f.false_flag.as_deref().filter(|s| !s.is_empty());
    let disguised = ff.is_some() && known < KNOW_STUDIED && !f.hostile;
    let faction = if disguised { Some("merchant") } else { f.faction.as_deref() };
    let colours = colours_words(faction, if disguised { ff } else { f.flag.as_deref() });
    let mut rows = vec![
        row("Colours", colours),
        row("Range", format!("{} m - {way}", n(f.distance))),
        row(
            "Bearing",
            mind_words(
                f.hostile,
                faction,
                f.temper.as_deref(),
                f.mode.as_deref(),
                if disguised { "" } else { &f.bound },
            ),
        ),
    ];
    if known >= KNOW_STUDIED {
        if ff.is_some() {
            rows.insert(0, row("False colors", "Too many gunports for a trader. This is a pirate".into()));
        }
        let sail = f.sail_share.map_or(String::new(), |s| format!(", canvas {}%", n(s * 100.0)));
        rows.push(row("Guns", guns_words(f.hull)));
        rows.push(row("Hands", hands_words(f.crew)));
        rows.push(row(
            "Hurts",
            format!("hull {}%{sail}{}", n(f.hull_share * 100.0), if f.fire { " - burning" } else { "" }),
        ));
        rows.push(row("Hold", cargo_words(f.cargo).into()));
        if let Some(b) = f.bounty.as_deref().filter(|s| !s.is_empty()) {
            rows.push(row("Wanted", b.into()));
        }
        if let Some(l) = f.lore.as_deref().filter(|s| !s.is_empty()) {
            rows.push(row("Lore", l.into()));
        }
    }
    let title = if disguised {
        f.false_name.clone().unwrap_or_else(|| format!("A merchantman of {}", ff.unwrap_or("")))
    } else {
        f.name.clone()
    };
    GlassCard {
        title,
        sub: if disguised {
            f.false_line.clone().unwrap_or_else(|| "Merchantman".into())
        } else {
            f.class_line.clone()
        },
        rows,
        tone: if f.hostile {
            "hostile"
        } else if faction == Some("pirate") {
            "pirate"
        } else if f.friendly || disguised {
            "friendly"
        } else {
            "neutral"
        },
        study: if known >= KNOW_STUDIED { 1.0 } else { study },
        hint,
    }
}
