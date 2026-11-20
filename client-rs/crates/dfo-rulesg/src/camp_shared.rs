//! Overworld camps, the same for every player (`// src/world/campShared.js`): the camp tags a foes frame carries
//! (`cz`: `[[i, campId, kind], ...]`), read back and checked, and a pool's live camp members grouped into one mark a
//! camp with its words ("Orc camp, 4").

use serde_json::Value;

use dfo_wire::relay::limits::FOE_SEQ_MAX;

/// The kinds a group is; a kind's wire code is its place here plus one.
pub const CAMP_KINDS: [&str; 3] = ["camp", "pack", "band"];
/// The most tags one frame may carry (a frame's own record bound).
pub const CAMP_TAGS_MAX: usize = 64;

/// A kind's code (1..3), a pack's for anything unknown (`campKindCode`).
pub fn camp_kind_code(kind: Option<&str>) -> u8 {
    kind.and_then(|k| CAMP_KINDS.iter().position(|c| *c == k)).map_or(2, |i| i as u8 + 1)
}

/// A code's kind, or None (`campKindOf`). `code` is a JSON value off the wire.
pub fn camp_kind_of(code: &Value) -> Option<&'static str> {
    let c = int_of(code)?;
    (1.0..=CAMP_KINDS.len() as f64).contains(&c).then(|| CAMP_KINDS[c as usize - 1])
}

/// `Number.isInteger` over a wire value: a number with no fraction.
fn int_of(v: &Value) -> Option<f64> {
    v.as_f64().filter(|x| x.is_finite() && x.fract() == 0.0)
}

fn camp_number(n: f64) -> bool {
    n.is_finite() && n.fract() == 0.0 && (1.0..=2_147_483_647.0).contains(&n)
}

fn record_number(i: f64) -> bool {
    i.is_finite() && i.fract() == 0.0 && i >= 0.0 && i <= FOE_SEQ_MAX as f64
}

/// One record of a frame as `campTagsOf` reads it: its number `i`, its dead flag `d` (1 dead), and its foe's camp
/// (`campId`, `campKind`) where the host knows the foe.
#[derive(Clone, Debug, PartialEq)]
pub struct CampRecord {
    pub i: f64,
    pub d: f64,
    /// The foe's `(campId, campKind)`; None when `foeOf` finds no foe. A foe with no camp number has NaN.
    pub foe: Option<(f64, Option<String>)>,
}

/// The camp tags I say for the records of a frame (`campTagsOf`): `[i, campId, kind]` for each live member of a camp.
pub fn camp_tags_of(records: &[CampRecord]) -> Vec<[f64; 3]> {
    let mut out = Vec::new();
    for r in records {
        if out.len() >= CAMP_TAGS_MAX {
            break;
        }
        let Some((id, kind)) = &r.foe else { continue };
        if r.d == 1.0 || !camp_number(*id) {
            continue;
        }
        out.push([r.i, *id, f64::from(camp_kind_code(kind.as_deref()))]);
    }
    out
}

/// A frame's camp tags heard (`validCampTags`): the owner's record number to `(id, kind)`, in the order first heard.
pub fn valid_camp_tags(raw: &Value) -> Vec<(f64, f64, &'static str)> {
    let mut out: Vec<(f64, f64, &'static str)> = Vec::new();
    let Some(list) = raw.as_array() else { return out };
    for e in list {
        if out.len() >= CAMP_TAGS_MAX {
            break;
        }
        let Some([i, id, code]) = e.as_array().and_then(|a| <&[Value; 3]>::try_from(a.as_slice()).ok()) else {
            continue;
        };
        let kind = camp_kind_of(code);
        let (Some(i), Some(id)) = (int_of(i), int_of(id)) else { continue };
        if let Some(kind) = kind {
            if record_number(i) && camp_number(id) && !out.iter().any(|t| t.0 == i) {
                out.push((i, id, kind));
            }
        }
    }
    out
}

/// A living member of a pool's camp as `groupCamps` reads it: its group's key, its kind, its mobile type and its feet.
#[derive(Clone, Debug, PartialEq)]
pub struct CampMember {
    pub camp: String,
    pub kind: String,
    pub kind_type: f64,
    /// None where the feet are not an array; a short array reads its missing parts as NaN.
    pub feet: Option<Vec<f64>>,
}

/// One camp's mark: its key, kind, how many live, where they stand (their middle) and its words.
#[derive(Clone, Debug, PartialEq)]
pub struct CampMark {
    pub key: String,
    pub kind: String,
    pub n: f64,
    pub at: [f64; 3],
    pub label: String,
}

/// The camps of a pool's live members (`groupCamps`), in the order each camp was first met. `name_of` names a mobile
/// type (None: no name).
pub fn group_camps(members: &[CampMember], name_of: impl Fn(f64) -> Option<String>) -> Vec<CampMark> {
    // (key, kind, type, n, sums)
    let mut by: Vec<(String, String, f64, f64, [f64; 3])> = Vec::new();
    for m in members {
        let Some(feet) = &m.feet else { continue };
        if m.camp.is_empty() {
            continue;
        }
        let g = match by.iter().position(|g| g.0 == m.camp) {
            Some(i) => &mut by[i],
            None => {
                by.push((m.camp.clone(), m.kind.clone(), m.kind_type, 0.0, [0.0; 3]));
                by.last_mut().expect("just pushed")
            }
        };
        g.3 += 1.0;
        for (d, s) in g.4.iter_mut().enumerate() {
            *s += feet.get(d).copied().unwrap_or(f64::NAN);
        }
    }
    by.into_iter()
        .map(|(key, kind, t, n, s)| CampMark {
            label: camp_label(name_of(t).as_deref(), &kind, n),
            key,
            n,
            at: [s[0] / n, s[1] / n, s[2] / n],
            kind,
        })
        .collect()
}

/// A camp's words over its mark (`campLabel`): "Orc camp, 4", "Wolf pack, 3"; one alone, its kind's name alone.
pub fn camp_label(name: Option<&str>, kind: &str, n: f64) -> String {
    let k = dfo_js::trim(name.unwrap_or(""));
    let k = if k.is_empty() { "Enemy" } else { k };
    if n == 1.0 {
        return k.to_string();
    }
    let word = if kind == "camp" || kind == "band" { kind } else { "pack" };
    format!("{k} {word}, {}", dfo_js::num_str(n))
}
