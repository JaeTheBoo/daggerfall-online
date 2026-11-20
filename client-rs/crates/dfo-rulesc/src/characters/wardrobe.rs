//! The wardrobe (src/characters/wardrobe.js): a person dressed from a role off their own seed (`dressPerson`), the
//! armour kits, the `npc` hint a look carries and the garment picks the build reads, and the role test (`wornByRole`).
//! Pure: every machine that sees the same person dresses them the same. The tables are in `wardrobe_tables`; MENS and
//! WOMENS live there already resolved into the roles' garment lists, but for the cloaks.

use crate::js::{number_to_string, to_int32, to_number, to_uint32};
use serde::Serialize;
use serde_json::{Map, Value};

pub use super::wardrobe_tables::{ARMOR_KITS, WARDROBE_ROLES};

/// Morrowind's clothing ladder, by the record ids' own prefixes.
pub const CLOTHING_TIERS: [&str; 4] = ["common", "expensive", "extravagant", "exquisite"];
/// The silhouettes: a top over breeches, a top over a skirt, one garment from shoulder to foot.
pub const SILHOUETTES: [&str; 3] = ["pants", "skirt", "robe"];
/// The races Morrowind builds on the beast skeleton.
pub const WARDROBE_BEAST_RACES: [&str; 2] = ["Khajiit", "Argonian"];
/// MENS and WOMENS `casualCloak`, `formalCloak`.
pub const MENS_CLOAKS: [i64; 2] = [154, 155];
pub const WOMENS_CLOAKS: [i64; 2] = [191, 192];

// EQUIP_SLOTS (src/systems/equip.js), ARMOR_ENUM (src/combat/enemyEquipment.js), ARMOR_MATERIAL (src/systems/armorMaterials.js)
const SLOT_RIGHT_ARM: i64 = 13;
const SLOT_CLOAK1: i64 = 14;
const SLOT_LEFT_ARM: i64 = 15;
const SLOT_CHEST_CLOTHES: i64 = 17;
const SLOT_LEGS_CLOTHES: i64 = 24;
const SLOT_FEET: i64 = 26;
const CUIRASS: i64 = 102;
const GREAVES: i64 = 104;
const LEFT_PAULDRON: i64 = 105;
const RIGHT_PAULDRON: i64 = 106;
const MAT_CHAIN: i64 = 256;
const MAT_IRON: i64 = 512;

/// A silhouette's weight and garments (`top`, `legs`, `robe`, `feet`: lists to draw one from).
#[derive(Clone, Copy, Debug)]
pub struct Silhouette {
    pub w: f64,
    pub top: Option<&'static [i64]>,
    pub legs: Option<&'static [i64]>,
    pub robe: Option<&'static [i64]>,
    pub feet: &'static [i64],
}

/// A gender's silhouettes in a role.
#[derive(Clone, Copy, Debug)]
pub struct Cut {
    pub pants: Option<Silhouette>,
    pub skirt: Option<Silhouette>,
    pub robe: Option<Silhouette>,
}

impl Cut {
    fn of(&self, k: &str) -> Option<&Silhouette> {
        match k {
            "pants" => self.pants.as_ref(),
            "skirt" => self.skirt.as_ref(),
            "robe" => self.robe.as_ref(),
            _ => None,
        }
    }
}

/// A role: the wealth ladder's weights, the palette, the odds of a matched lower dye, of a cloak and of a formal one.
#[derive(Clone, Copy, Debug)]
pub struct Role {
    pub name: &'static str,
    pub tiers: &'static [f64],
    pub dyes: &'static [i64],
    pub match_odds: f64,
    pub cloak: f64,
    pub formal: f64,
    pub male: Cut,
    pub female: Cut,
    pub armor: Option<&'static str>,
}

/// An armour kit: its pieces `(slot, equip slot, template, odds)` and its metals `(material, weight)` by tier.
#[derive(Clone, Copy, Debug)]
pub struct Kit {
    pub name: &'static str,
    pub one: bool,
    pub pieces: &'static [(&'static str, i64, i64, f64)],
    pub metals: &'static [&'static [(i64, f64)]],
}

/// A worn item a look carries: a garment (`dye`) or an armour piece (`material`).
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Worn {
    pub template_index: i64,
    pub group: &'static str,
    pub equip_slot: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dye: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub material: Option<i64>,
}

/// The `npc` hint: a seed, a tier and the rungs its role dresses in.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct NpcHint {
    pub seed: u32,
    pub tier: f64,
    pub lo: f64,
    pub hi: f64,
}

/// `dressPerson`'s answer.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Dressed {
    pub items: Vec<Worn>,
    pub npc: NpcHint,
    pub role: &'static str,
    pub cut: &'static str,
    pub tier: usize,
}

/// `wmix(h)`: splitmix's finaliser on the value's 32 bits.
pub fn wmix(h: f64) -> u32 {
    let mut h = to_uint32(h);
    h = (h ^ (h >> 16)).wrapping_mul(0x85eb_ca6b);
    h = (h ^ (h >> 13)).wrapping_mul(0xc2b2_ae35);
    h ^ (h >> 16)
}

fn mix(h: u32) -> u32 {
    wmix(f64::from(h))
}

/// `weighted(weights, h)`: the index whose weight the hash lands in (a weight of 0 is never drawn; all 0, the first).
pub fn weighted(weights: &[f64], h: u32) -> usize {
    let pos = |w: f64| if w > 0.0 { w } else { 0.0 };
    let total: f64 = weights.iter().map(|w| pos(*w)).sum();
    if !(total > 0.0) {
        return 0;
    }
    let mut r = f64::from(h) % total;
    for (i, w) in weights.iter().enumerate() {
        let w = pos(*w);
        if r < w {
            return i;
        }
        r -= w;
    }
    0
}

fn chance(p: f64, h: u32) -> bool {
    f64::from(h % 10000) < p * 10000.0
}

fn pick_of<T: Copy>(list: &[T], h: u32) -> Option<T> {
    (!list.is_empty()).then(|| list[h as usize % list.len()])
}

fn metal_of(list: &[(i64, f64)], h: u32) -> i64 {
    let w: Vec<f64> = list.iter().map(|m| m.1).collect();
    list.get(weighted(&w, h)).map_or(MAT_IRON, |m| m.0)
}

/// `armorKit(kit, tier, seed)`: the armour a kit dresses a person in, by tier, off the seed.
pub fn armor_kit(kit: &str, tier: f64, seed: f64) -> Vec<Worn> {
    let Some(k) = ARMOR_KITS.iter().find(|k| k.name == kit) else { return Vec::new() };
    let t = to_int32(tier).clamp(0, 3) as usize;
    let Some(metals) = k.metals.get(t) else { return Vec::new() };
    let seed = to_int32(seed);
    let at = |salt: i32| mix((seed ^ salt) as u32);
    let one = k.one.then(|| metal_of(metals, at(0x3e7a1)));
    let piece = |template_index, equip_slot, material| Worn {
        template_index,
        group: "Armor",
        equip_slot,
        dye: None,
        material: Some(material),
    };
    let mut out = Vec::new();
    for (i, (_, slot, template, odds)) in k.pieces.iter().enumerate() {
        let i = i as i32;
        if *odds < 1.0 && !chance(*odds, at(0xa110 + i)) {
            continue;
        }
        let mut material = one.unwrap_or_else(|| metal_of(metals, at(0xa2e0 + i)));
        // no chain helm in Morrowind: iron, its own neighbour
        if material == MAT_CHAIN && *template != CUIRASS && *template != GREAVES {
            material = MAT_IRON;
        }
        out.push(piece(*template, *slot, material));
    }
    // the pauldrons are a pair: one alone is the other's twin
    let l = out.iter().find(|w| w.template_index == LEFT_PAULDRON).and_then(|w| w.material);
    let r = out.iter().find(|w| w.template_index == RIGHT_PAULDRON).and_then(|w| w.material);
    match (l, r) {
        (Some(m), None) => out.push(piece(RIGHT_PAULDRON, SLOT_RIGHT_ARM, m)),
        (None, Some(m)) => out.push(piece(LEFT_PAULDRON, SLOT_LEFT_ARM, m)),
        _ => {}
    }
    out
}

fn rung(t: f64) -> f64 {
    f64::from(to_int32(t).clamp(0, 3))
}

/// `npcHint(seed, tier, lo, hi)`.
pub fn npc_hint(seed: f64, tier: f64, lo: f64, hi: f64) -> NpcHint {
    let t = rung(tier);
    NpcHint { seed: to_uint32(seed), tier: t, lo: rung(lo).min(t), hi: rung(hi).max(t) }
}

/// `npcHintOf(look)`: a seed, a tier and its range in range (lo <= tier <= hi), else None.
pub fn npc_hint_of(look: Option<&Value>) -> Option<&Map<String, Value>> {
    let n = look?.get("npc")?.as_object()?;
    let int = |k: &str| n.get(k).and_then(Value::as_f64).filter(|x| x.is_finite() && x.fract() == 0.0);
    int("seed").filter(|s| (0.0..=f64::from(u32::MAX)).contains(s))?;
    let tier = |k: &str| int(k).filter(|t| (0.0..=3.0).contains(t));
    let (t, lo, hi) = (tier("tier")?, tier("lo")?, tier("hi")?);
    (lo <= t && t <= hi).then_some(n)
}

/// `npcKeyOf(look)`: the key a hint adds to a body's.
pub fn npc_key_of(look: Option<&Value>) -> String {
    let Some(n) = npc_hint_of(look) else { return String::new() };
    let s = |k: &str| number_to_string(to_number(n.get(k)));
    format!("|npc{}.{}.{}{}", s("seed"), s("tier"), s("lo"), s("hi"))
}

/// `npcGarmentPick(n, piece)`: the record pick and the tier one garment asks of a hint.
pub fn npc_garment_pick(n: &NpcHint, template_index: Option<&Value>) -> (u32, f64) {
    let t = f64::from(to_int32(to_number(template_index)));
    let h = mix(n.seed ^ wmix(t * 40503.0 + 20973.0));
    let step = h & 7;
    let d = match step {
        0 | 1 => -1.0,
        2 => 1.0,
        _ => 0.0,
    };
    (h >> 8, n.lo.max(n.hi.min(n.tier + d)))
}

/// `withNpcPicks(worn, n)`: each garment of the worn list with its picks; the armour as it was.
pub fn with_npc_picks(worn: &[Value], n: &NpcHint) -> Vec<Value> {
    worn.iter()
        .map(|p| match p.as_object() {
            Some(m) if m.get("kind").and_then(Value::as_str) == Some("clothing") => {
                let (pick, tier) = npc_garment_pick(n, m.get("templateIndex"));
                let mut m = m.clone();
                m.insert("pick".into(), pick.into());
                m.insert("tier".into(), crate::net::v::num(tier));
                Value::Object(m)
            }
            _ => p.clone(),
        })
        .collect()
}

/// `npcFaceOf(n)`: the head and the hair a hint walks, each on its own.
pub fn npc_face_of(seed: u32) -> (u32, u32) {
    (mix(seed ^ 0x4ead_5eed), mix(seed ^ 0x4a12_b0b5))
}

/// `dressPerson({ role, gender, seed, cut })`: an unknown role dresses as the commoner.
pub fn dress_person(role: Option<&str>, gender: Option<&str>, seed: f64, cut: Option<&str>) -> Option<Dressed> {
    let role = role.unwrap_or("commoner");
    let r = WARDROBE_ROLES.iter().find(|r| r.name == role).or_else(|| WARDROBE_ROLES.first())?;
    let female = gender == Some("female");
    let c = if female { &r.female } else { &r.male };
    let group = if female { "WomensClothing" } else { "MensClothing" };
    let s = to_uint32(seed);
    let at = |salt: u32| mix(s ^ salt);
    let tier = weighted(r.tiers, at(0x7e1e));
    let lo = r.tiers.iter().position(|w| *w > 0.0).map_or(-1.0, |i| i as f64);
    let hi = r.tiers.iter().rposition(|w| *w > 0.0).map_or(r.tiers.len() as f64, |i| i as f64);
    let cuts: Vec<&'static str> = SILHOUETTES.iter().copied().filter(|x| c.of(x).is_some()).collect();
    let prefer: Option<[&'static str; 3]> = match cut {
        Some("robe") => Some(["robe", "skirt", "pants"]),
        Some("skirt") => Some(["skirt", "pants", "robe"]),
        Some("pants") => Some(["pants", "skirt", "robe"]),
        _ => None,
    };
    let k = match prefer {
        Some(p) => p.iter().copied().find(|x| c.of(x).is_some()).or_else(|| cuts.first().copied()),
        None => {
            let w: Vec<f64> = cuts.iter().map(|x| c.of(x).map_or(0.0, |s| s.w)).collect();
            cuts.get(weighted(&w, at(0xc07))).copied()
        }
    }?;
    let sil = c.of(k)?;
    let dye = |salt: u32| pick_of(r.dyes, at(salt));
    let top_dye = dye(0xd1);
    let low_dye = if chance(r.match_odds, at(0x3a7c)) { top_dye } else { dye(0xd2) };
    let garment = |list: &[i64], salt: u32, equip_slot: i64, dye: Option<i64>| {
        pick_of(list, at(salt)).map(|template_index| Worn { template_index, group, equip_slot, dye, material: None })
    };
    let mut items: Vec<Worn> = Vec::new();
    if let Some(robe) = sil.robe {
        items.extend(garment(robe, 0xc1, SLOT_CHEST_CLOTHES, top_dye));
    } else {
        items.extend(garment(sil.top.unwrap_or(&[]), 0xc1, SLOT_CHEST_CLOTHES, top_dye));
        items.extend(garment(sil.legs.unwrap_or(&[]), 0xc2, SLOT_LEGS_CLOTHES, low_dye));
    }
    let armor = r.armor.map_or_else(Vec::new, |kit| armor_kit(kit, tier as f64, f64::from(at(0xa4))));
    // the feet: the armour's boots where the kit gave them, else the cut's shoes
    if !armor.iter().any(|w| w.equip_slot == SLOT_FEET) {
        items.extend(garment(sil.feet, 0xc3, SLOT_FEET, dye(0xd3)));
    }
    if chance(r.cloak, at(0xc10a)) {
        let formal = usize::from(chance(r.formal, at(0xf0a1)));
        let cloak = if female { WOMENS_CLOAKS[formal] } else { MENS_CLOAKS[formal] };
        let d = if chance(0.4, at(0xc1d)) { top_dye } else { dye(0xd4) };
        items.push(Worn { template_index: cloak, group, equip_slot: SLOT_CLOAK1, dye: d, material: None });
    }
    items.extend(armor);
    Some(Dressed { items, npc: npc_hint(f64::from(s), tier as f64, lo, hi), role: r.name, cut: k, tier })
}

/// `wornByRole(look, role)`: could `role` have dressed this look?
pub fn worn_by_role(look: Option<&Value>, role: &str) -> bool {
    let Some(r) = WARDROBE_ROLES.iter().find(|r| r.name == role) else { return false };
    let Some(look) = look.filter(|l| crate::js::truthy(Some(l))) else { return false };
    let female = look.get("gender").and_then(Value::as_str) == Some("female");
    let c = if female { &r.female } else { &r.male };
    let mut ok: Vec<i64> = (if female { WOMENS_CLOAKS } else { MENS_CLOAKS }).to_vec();
    for k in SILHOUETTES {
        if let Some(s) = c.of(k) {
            for l in [s.top, s.legs, s.robe, Some(s.feet)].into_iter().flatten() {
                ok.extend_from_slice(l);
            }
        }
    }
    let kit = r.armor.and_then(|a| ARMOR_KITS.iter().find(|k| k.name == a));
    let num = |v: Option<&Value>| v.and_then(Value::as_f64);
    let empty = Vec::new();
    for it in look.get("items").and_then(Value::as_array).unwrap_or(&empty) {
        let group = it.get("group").and_then(Value::as_str);
        let t = num(it.get("templateIndex"));
        if group == Some("Armor") {
            if !kit.is_some_and(|k| k.pieces.iter().any(|p| Some(p.2 as f64) == t)) {
                return false;
            }
            continue;
        }
        if group == Some("Weapons") {
            continue;
        }
        let dye = num(it.get("dye"));
        if !ok.iter().any(|x| Some(*x as f64) == t) || !r.dyes.iter().any(|x| Some(*x as f64) == dye) {
            return false;
        }
    }
    true
}
