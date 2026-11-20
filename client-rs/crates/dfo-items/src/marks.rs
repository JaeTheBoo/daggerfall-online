//! The marks a piece carries beside its tier, held to the record that mints them: a sigil (`src/systems/sigil/sigil.js`
//! validSigil and its floor, `sigilSets.js` setPieceKind), an Aetheric record's (`src/systems/aetheric.js`
//! validSetMarks), a Gilded record's (`src/systems/gilded.js` validGildedMarks) and a worn look
//! (`src/net/appearanceLaw.js` validAppearanceField).

use serde_json::{Map, Value};

use crate::armor::is_shield_template;
use crate::item::Item;
use crate::js;
use crate::lawdata::{LawData, Record};
use crate::rarity::{field, list, or_null, valid_affix};
use crate::ItemRules;

/// The fields a Gilded piece never carries (gilded.js NEVER_ON_GILDED): every mark another door lays.
pub const NEVER_ON_GILDED: [&str; 11] = [
    "sigil",
    "legendary",
    "aetheric",
    "imprint",
    "cursed",
    "socket",
    "sockets",
    "reforged",
    "reforges",
    "honed",
    "exalted",
];

impl ItemRules {
    /// `setPieceKind(item)`: a shield, a piece of armour, a weapon that is no ammunition, or nothing a set takes.
    pub fn set_piece_kind(&self, item: &Item) -> Option<&'static str> {
        if item.in_group("Armor") {
            return Some(if is_shield_template(item.template_index()) {
                "shield"
            } else {
                "armor"
            });
        }
        (item.in_group("Weapons") && !self.is_ammunition(item)).then_some("weapon")
    }

    /// `validSetMarks(item)`: a sigil that fits the piece (a set's on a set piece, a blow on a weapon, an Aetheric set's
    /// on an Aetheric piece alone), rewritten to its four fields; an Aetheric piece its record's group, template, make
    /// and set, its lines its record's kinds in order (never past their values but the Regalia's) and its blow the
    /// record's. Writes the sigil, as the JS does, so the wire keeps the rewritten one.
    pub fn valid_set_marks(&self, item: &mut Item) -> bool {
        let d = LawData::get();
        let s = item.get("sigil").cloned();
        if !matches!(s, None | Some(Value::Null)) {
            let s = s.as_ref();
            let kind = self.set_piece_kind(item);
            if field(s, "set").is_some() && kind.is_none() {
                return false;
            }
            if field(s, "power").is_some() && kind != Some("weapon") {
                return false;
            }
            let aetheric_set = field(s, "set")
                .and_then(Value::as_str)
                .is_some_and(|id| d.aetheric_sets.iter().any(|x| x == id));
            if aetheric_set && item.str("rarity") != Some("aetheric") {
                return false;
            }
            let mut out = Map::new();
            for k in ["power", "set", "party", "xp"] {
                if let Some(v) = field(s, k) {
                    out.insert(k.into(), v.clone());
                }
            }
            item.set("sigil", Value::Object(out));
        }
        if item.str("rarity") == Some("aetheric") || item.has("aetheric") {
            let Some(r) = d.aetheric_by_id(item.get("aetheric")) else {
                return false;
            };
            if item.str("rarity") != Some("aetheric") || !record_is_piece(r, item) {
                return false;
            }
            let sigil = item.get("sigil");
            if let Some(set) = field(sigil, "set") {
                if set.as_str() != r.set.as_deref() {
                    return false;
                }
            }
            let want: Vec<&Value> = r.affixes.iter().filter(|a| valid_affix(Some(a))).collect();
            let have = list(item.get("affixes"));
            if have.len() != want.len() {
                return false;
            }
            for (a, w) in have.iter().zip(&want) {
                let (a, w) = (Some(a), Some(*w));
                if !js::strict_eq(field(a, "id"), field(w, "id"))
                    || !js::strict_eq(
                        Some(or_null(field(a, "param"))),
                        Some(or_null(field(w, "param"))),
                    )
                {
                    return false;
                }
                if r.set.as_deref() != Some(d.regalia_set.as_str())
                    && !js::le(field(a, "value"), field(w, "value"))
                {
                    return false;
                }
            }
            if let Some(p) = field(sigil, "power") {
                if !js::strict_eq(Some(p), r.power.as_ref()) {
                    return false;
                }
            }
        }
        true
    }
}

/// The record's piece: its group, its template, its make.
fn record_is_piece(r: &Record, item: &Item) -> bool {
    item.group() == Some(r.group.as_str())
        && item.get("templateIndex").and_then(Value::as_f64) == Some(r.template_index)
        && item.get("material").and_then(Value::as_f64) == Some(r.material)
}

/// `gildedRecordOf(item)`: the record, or its era's where the piece is an old gun's.
fn gilded_record_of(item: &Item) -> Option<&'static Record> {
    let d = LawData::get();
    let r = d.gilded_by_id(item.get("gilded"));
    let era = d.gilded_eras.iter().find(|e| {
        r.is_some_and(|r| r.id == e.id)
            && item.get("templateIndex").and_then(Value::as_f64) == Some(e.template_index)
    });
    era.or(r)
}

/// `validGildedMarks(item)`: a Gilded piece only as its record mints it - its group, template, make and exact lines,
/// none of another door's marks, and no rows but the item maker's.
pub fn valid_gilded_marks(item: &Item) -> bool {
    if item.str("rarity") != Some("gilded") && !item.has("gilded") {
        return true;
    }
    let Some(r) = gilded_record_of(item) else {
        return false;
    };
    if item.str("rarity") != Some("gilded") || !record_is_piece(r, item) {
        return false;
    }
    let have = list(item.get("affixes"));
    if have.len() != r.affixes.len() {
        return false;
    }
    for (a, w) in have.iter().zip(&r.affixes) {
        let (a, w) = (Some(a), Some(w));
        if !js::strict_eq(field(a, "id"), field(w, "id"))
            || !js::strict_eq(
                Some(or_null(field(a, "param"))),
                Some(or_null(field(w, "param"))),
            )
            || !js::strict_eq(field(a, "value"), field(w, "value"))
        {
            return false;
        }
    }
    if NEVER_ON_GILDED.iter().any(|k| item.has(k)) {
        return false;
    }
    let length = match item.get("customEnchantments") {
        Some(Value::Array(a)) => !a.is_empty(),
        Some(Value::String(s)) => !s.is_empty(),
        _ => false,
    };
    let foreign = match item.get("enchantments") {
        Some(Value::Array(rows)) => rows.iter().any(|e| field(Some(e), "enchantCost").is_none()),
        _ => false,
    };
    !length && !foreign
}

/// `partyOf(n)`: a fight's size, whole, 1 to the party's most; 1 for anything that is no finite number.
fn party_of(n: Option<&Value>) -> f64 {
    let max = LawData::get().consts.party_max;
    match n.and_then(Value::as_f64) {
        Some(x) if x.is_finite() => x.floor().clamp(1.0, max),
        _ => 1.0,
    }
}

/// `validSigil(s)`: a whole party and xp in bounds, and a whole power in the widest band or a set the sigil may name,
/// or both.
pub fn valid_sigil(s: Option<&Value>) -> bool {
    let d = LawData::get();
    if !matches!(s, Some(Value::Object(_))) {
        return false;
    }
    let in_range = |v: Option<&Value>, lo: f64, hi: f64| {
        v.and_then(Value::as_f64)
            .is_some_and(|x| x.is_finite() && x.fract() == 0.0 && x >= lo && x <= hi)
    };
    if !in_range(field(s, "party"), 1.0, d.consts.party_max)
        || !in_range(field(s, "xp"), 0.0, d.sigil_xp_max)
    {
        return false;
    }
    let (power, set) = (field(s, "power"), field(s, "set"));
    if power.is_none() && set.is_none() {
        return false;
    }
    let top = d.sigil_bands.get("legendary").map_or(f64::NAN, |b| b[1]);
    if power.is_some() && !in_range(power, 1.0, top) {
        return false;
    }
    !(set.is_some()
        && !set
            .and_then(Value::as_str)
            .is_some_and(|id| d.sigil_set_ids.iter().any(|x| x == id)))
}

/// `sigilFloor(tier, party)`: the least power a won weapon's sigil of a tier carries, more in a bigger fight.
pub fn sigil_floor(tier: &str, party: Option<&Value>) -> f64 {
    let d = LawData::get();
    let Some([lo, hi]) = d.sigil_bands.get(tier).copied() else {
        return 0.0;
    };
    hi.min(lo + js::round((hi - lo) * (party_of(party) - 1.0) / (d.consts.party_max - 1.0)))
}

/// `validAppearanceField(a)`: exactly `{ t, m, v }`, whole numbers naming a look there is.
pub fn valid_appearance_field(a: Option<&Value>) -> bool {
    let Some(Value::Object(m)) = a else {
        return false;
    };
    if !m.keys().all(|k| k == "t" || k == "m" || k == "v") {
        return false;
    }
    let whole = |k: &str| {
        m.get(k)
            .and_then(Value::as_f64)
            .filter(|x| x.is_finite() && x.fract() == 0.0)
    };
    match (whole("t"), whole("m"), whole("v")) {
        (Some(t), Some(mm), Some(v)) => {
            let code = format!(
                "{}.{}.{}",
                js::number_to_string(t),
                js::number_to_string(mm),
                js::number_to_string(v)
            );
            LawData::get().looks.contains(&code)
        }
        _ => false,
    }
}
