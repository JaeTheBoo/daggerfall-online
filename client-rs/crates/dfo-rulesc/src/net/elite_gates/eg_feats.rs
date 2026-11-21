//! The lords' feats (`src/net/eliteGates/egFeats.js`): three bits a lord, judged at its fall from what its Court saw.
//! Unbroken (no member fell in the Court), Swift (felled soon after its wake) and the lord's own signature. The page
//! reads the bits to name what a band holds.

use serde_json::Value;

use crate::js::{to_number, truthy};

/// `EG_FEAT_SWIFT_MS`: a lord felled this soon after its wake is Swift.
pub const EG_FEAT_SWIFT_MS: f64 = 180_000.0;
/// `EG_FEAT_TWINS_MS`: the Twin Lords' signature, both falling this close together.
pub const EG_FEAT_TWINS_MS: f64 = 3000.0;
/// `EG_FEAT_BRIDGE`: Grath's burning bridge, by its blow's name.
pub const EG_FEAT_BRIDGE: &str = "Burning Bridge";
/// `EG_FEAT_UNBROKEN`.
pub const EG_FEAT_UNBROKEN: &str = "Unbroken";
/// `EG_FEAT_SWIFT`.
pub const EG_FEAT_SWIFT: &str = "Swift";
/// `EG_FEATS_ALL`: all three of a lord's feats.
pub const EG_FEATS_ALL: i32 = 0b111;
/// `EG_FEAT_BANDS`: the bands' lords, whose feats, all held, are the band's Master.
pub const EG_FEAT_BANDS: [&[&str]; 4] = [
    &["hound", "spellmaster", "armsmaster", "ilthys"],
    &["cairnkeeper", "twins", "morvayn"],
    &["dusk", "stalker", "seyth"],
    &["colossus", "wyrm", "garoth"],
];
/// `EG_HERALD_TELL_MAX` (src/net/eliteGates/egHerald.js): the most herald lines a breach tells.
pub const EG_HERALD_TELL_MAX: usize = 16;

/// `v ?? d` read as a number (JS compares the value itself; a nullish one is `d`).
fn or(v: Option<&Value>, d: f64) -> f64 {
    match v {
        None | Some(Value::Null) => d,
        x => to_number(x),
    }
}

/// `egCaughtBy(F, nm).length`.
fn caught(f: &Value, nm: &str) -> usize {
    match f.get("cg").and_then(|c| c.get(nm)) {
        Some(Value::Array(a)) => a.len(),
        Some(Value::String(s)) => crate::js::utf16_len(s),
        _ => 0,
    }
}

fn bodies(f: &Value) -> &[Value] {
    f.get("bodies").and_then(Value::as_array).map_or(&[], Vec::as_slice)
}

/// `egTwinsTogether`: both twins fell, each at its own last fall, within [`EG_FEAT_TWINS_MS`] of each other.
pub fn eg_twins_together(f: &Value) -> bool {
    let t: Vec<&Value> = bodies(f).iter().filter(|b| b.get("key").and_then(Value::as_str) == Some("twins")).collect();
    t.len() == 2
        && t.iter().all(|b| or(b.get("fellAt"), 0.0) > 0.0)
        && (to_number(t[0].get("fellAt")) - to_number(t[1].get("fellAt"))).abs() <= EG_FEAT_TWINS_MS
}

/// The signature test of a lord (`EG_FEAT_SIGNS[lord].test`); None for a key with no feats.
fn sign(lord: &str, s: &Value, f: &Value, covenant: Option<&Value>) -> Option<bool> {
    let c = |k: &str, at: f64| or(s.get(k), 0.0) >= at;
    Some(match lord {
        "hound" => or(f.get("mem").and_then(|m| m.get("burnI")), -1.0) >= 0.0 && caught(f, EG_FEAT_BRIDGE) == 0,
        "spellmaster" => c("passed", 1.0) && !(to_number(s.get("failed")) > 0.0),
        "armsmaster" => c("challengewon", 2.0),
        "ilthys" => or(f.get("mem").and_then(|m| m.get("broke")).and_then(|b| b.get("banner")), 0.0) >= 3.0,
        "cairnkeeper" => c("bare", 2.0),
        "twins" => eg_twins_together(f),
        "morvayn" => c("chaining", 2.0),
        "dusk" => c("grounded", 2.0),
        "stalker" => c("tetherbroken", 2.0),
        "seyth" => c("eclipse", 2.0),
        "colossus" => {
            !(to_number(s.get("relit")) > 0.0)
                && bodies(f).iter().any(|b| {
                    b.get("key").and_then(Value::as_str) == Some("colossus") && or(b.get("kneelUntil"), 0.0) > 0.0
                })
        }
        "wyrm" => c("landed", 2.0),
        "garoth" => !truthy(covenant),
        _ => return None,
    })
}

/// `EG_FEAT_SIGNS[lord].name`.
pub fn eg_feat_sign_name(lord: &str) -> Option<&'static str> {
    Some(match lord {
        "hound" => "Unsinged",
        "spellmaster" => "Perfect Marks",
        "armsmaster" => "Every Challenge Met",
        "ilthys" => "No Ground Conceded",
        "cairnkeeper" => "The Tithe Paid",
        "twins" => "Together",
        "morvayn" => "Unchained",
        "dusk" => "Wings Clipped",
        "stalker" => "Blood Unbound",
        "seyth" => "Through the Long Night",
        "colossus" => "Hearts Stilled",
        "wyrm" => "Brought to Earth",
        "garoth" => "Before the Covenant",
        _ => return None,
    })
}

/// `egFeatBits`: a lord's three bits at its fall, from its Court's fight `f` (`said`, `fellThisHall`, `lordAt`, `mem`,
/// `bodies`, `cg`), the breach's `covenant` and `now`. 0 for a key with no feats.
pub fn eg_feat_bits(lord: &str, f: Option<&Value>, covenant: Option<&Value>, now: f64) -> i32 {
    let Some(f) = f.filter(|f| truthy(Some(f))) else { return 0 };
    let empty = Value::Object(Default::default());
    let said = match f.get("said") {
        None | Some(Value::Null) => &empty,
        Some(s) => s,
    };
    let Some(signed) = sign(lord, said, f, covenant) else { return 0 };
    let mut bits = 0;
    if !(or(f.get("fellThisHall"), 0.0) > 0.0) {
        bits |= 1;
    }
    if or(f.get("lordAt"), 0.0) > 0.0 && now - to_number(f.get("lordAt")) <= EG_FEAT_SWIFT_MS {
        bits |= 2;
    }
    if signed {
        bits |= 4;
    }
    bits
}

/// `egFeatName`: the words of a lord's feat `k` (0 Unbroken, 1 Swift, 2 its signature).
pub fn eg_feat_name(lord: &str, k: f64) -> &'static str {
    if k == 0.0 {
        EG_FEAT_UNBROKEN
    } else if k == 1.0 {
        EG_FEAT_SWIFT
    } else {
        eg_feat_sign_name(lord).unwrap_or("")
    }
}

/// `egBandMastered`: does `held` (lord key to its bits) hold every feat of band `b`'s lords?
pub fn eg_band_mastered(held: Option<&Value>, b: f64) -> bool {
    let band = if b >= 0.0 && b.fract() == 0.0 { EG_FEAT_BANDS.get(b as usize).copied() } else { None };
    band.unwrap_or(&[]).iter().all(|k| {
        let bits = crate::js::to_int32(or(held.and_then(|h| h.get(*k)), 0.0));
        bits & EG_FEATS_ALL == EG_FEATS_ALL
    })
}
