//! The worn-armour sprite body (src/player/eyeOfTheBeholder/layeredArmor.js): the outfit code an equip table wears
//! (helmet, chest and legs each leather, chain or plate in a metal; a cloak's dye; a shield; what the hands hold; a
//! cast's element), the sprite a table, view and frame draws, and the picture composed from the vendored strips
//! (vendor/layered-armor): plate metals over the slot map, the weapon taken out and drawn back in the hand, the shield
//! on the free arm, the cloak and its hood fix, the spell's burst.
//!
//! Fetching and decoding a strip is the host's: [`decode_layered`] asks a [`LayeredSource`] for the pictures.

use super::layered_shield::{
    draw_layered_shield, fill_from_donor, graft_arm, outline_mask, pad_frame, remove_shield_arm, shield_cut_of,
    Composed, Donor, Graft, ShieldPicture, SHIELD_CAST, SHIELD_GUN,
};
use super::layered_spell::draw_spell_burst;
use super::layered_weapon::{
    armed_twin, art_bow_px, bare_twin, bow_from, draw_weapon, fill_from, is_bow_code, is_gun_code, loose_bow_from,
    mask_tile, off_rig_of, recolour_hammer, remove_weapon, swing_cut_of, thrust_rig_of, weapon_cm, weapon_len,
    weapon_rig_of, weapon_shown_for, Art, Canvas, Held, RigFrame, GUN_FIRE_FRAME,
};
use dfo_mw::jsmath::js_round;
use serde_json::Value;
use std::collections::BTreeMap;
use std::sync::OnceLock;

/// The texture archives the composed pictures are uploaded under, one per body.
pub const LAYERED_ARCHIVE_MALE: i32 = 1700;
pub const LAYERED_ARCHIVE_FEMALE: i32 = 1701;
/// The archive a body's pictures go under.
pub fn layered_archive(body: &str) -> i32 {
    if body == "female" {
        LAYERED_ARCHIVE_FEMALE
    } else {
        LAYERED_ARCHIVE_MALE
    }
}

/// EQUIP_SLOTS.Head, ChestArmor, LegsArmor.
pub const OUTFIT_HEAD: i32 = 12;
pub const OUTFIT_TOP: i32 = 18;
pub const OUTFIT_LEGS: i32 = 23;
/// A cloak with no dye (or one out of range) wears Light Brown.
pub const CLOAK_DEFAULT_DYE: i32 = 5;
/// Graphics.LayeredGear's value for the character's own body (the default).
pub const LAYERED_OWN: i32 = 3;

struct Manifest {
    metals: Vec<String>,
    tiles: usize,
    trim: BTreeMap<String, String>,
    /// body -> combo -> its frames ('15-0').
    outfits: BTreeMap<String, BTreeMap<String, Vec<String>>>,
}

struct CloakBody {
    frames: Vec<String>,
    over: Vec<i64>,
    over_frames: Vec<String>,
    no_slivers: bool,
}

struct CloakManifest {
    slots: Vec<i32>,
    templates: Vec<i32>,
    ramp_lum: Vec<f64>,
    dyes: Vec<Vec<[f64; 3]>>,
    bodies: BTreeMap<String, CloakBody>,
}

fn strs(v: &Value) -> Vec<String> {
    v.as_array().map(|a| a.iter().map(|s| s.as_str().unwrap().to_string()).collect()).unwrap_or_default()
}

fn manifest() -> &'static Manifest {
    static M: OnceLock<Manifest> = OnceLock::new();
    M.get_or_init(|| {
        let v: Value = serde_json::from_str(include_str!("../../../../../vendor/layered-armor/manifest.json")).unwrap();
        let outfits = ["male", "female"]
            .iter()
            .map(|b| {
                let o = v[*b]["outfits"]
                    .as_object()
                    .map(|o| o.iter().map(|(k, x)| (k.clone(), strs(&x["frames"]))).collect::<BTreeMap<_, _>>());
                (b.to_string(), o.unwrap_or_default())
            })
            .collect();
        Manifest {
            metals: strs(&v["metals"]),
            tiles: v["tiles"].as_array().unwrap().len(),
            trim: v["trim"].as_object().unwrap().iter().map(|(k, x)| (k.clone(), x.as_str().unwrap().into())).collect(),
            outfits,
        }
    })
}

fn cloak_manifest() -> &'static CloakManifest {
    static M: OnceLock<CloakManifest> = OnceLock::new();
    M.get_or_init(|| {
        let v: Value =
            serde_json::from_str(include_str!("../../../../../vendor/layered-armor/cloak/manifest.json")).unwrap();
        let ints = |x: &Value| x.as_array().unwrap().iter().map(|n| n.as_i64().unwrap() as i32).collect();
        let rgb = |c: &Value| {
            let a = c.as_array().unwrap();
            [a[0].as_f64().unwrap(), a[1].as_f64().unwrap(), a[2].as_f64().unwrap()]
        };
        let bodies = ["male", "female"]
            .iter()
            .map(|b| {
                let m = &v[*b];
                let over = m["over"].as_array().map(|a| a.iter().map(|n| n.as_i64().unwrap()).collect());
                (
                    b.to_string(),
                    CloakBody {
                        frames: strs(&m["frames"]),
                        over: over.unwrap_or_else(|| vec![3, 4]),
                        over_frames: strs(&m["overFrames"]),
                        no_slivers: m["noSlivers"] == Value::Bool(true),
                    },
                )
            })
            .collect();
        CloakManifest {
            slots: ints(&v["slots"]),
            templates: ints(&v["templates"]),
            ramp_lum: v["ramp"]
                .as_array()
                .unwrap()
                .iter()
                .map(|c| {
                    let [r, g, b] = rgb(c);
                    0.299 * r + 0.587 * g + 0.114 * b
                })
                .collect(),
            dyes: v["dyes"]
                .as_array()
                .unwrap()
                .iter()
                .map(|d| d.as_array().unwrap().iter().map(rgb).collect())
                .collect(),
            bodies,
        }
    })
}

/// The cloak items' equip slots (Cloak1, Cloak2).
pub fn cloak_slots() -> &'static [i32] {
    &cloak_manifest().slots
}

/// A piece in an equip slot as drawn (its look already applied): what the outfit reads off it.
#[derive(Clone, Copy, Debug, Default)]
pub struct WornPiece<'a> {
    pub group: Option<&'a str>,
    pub template: i32,
    pub material: Option<f64>,
    /// The garment's dye: `dye` where it is an integer, else `dye_color` (src/systems/item/itemDye.js itemDyeColor's order).
    pub dye: Option<f64>,
    pub dye_color: Option<f64>,
}

fn int_of(x: Option<f64>) -> Option<i64> {
    x.filter(|m| m.is_finite() && m.fract() == 0.0).map(|m| m as i64)
}

/// The dye (0..9) of the cloak an equip table wears, or None for none.
pub fn cloak_of_slots<'a>(slot: impl Fn(i32) -> Option<WornPiece<'a>>) -> Option<i32> {
    let cm = cloak_manifest();
    for &s in &cm.slots {
        let Some(it) = slot(s) else { continue };
        if !cm.templates.contains(&it.template) {
            continue;
        }
        let dye = if int_of(it.dye).is_some() { it.dye } else { it.dye_color };
        return Some(match int_of(dye) {
            Some(d) if (0..=9).contains(&d) => d as i32,
            _ => CLOAK_DEFAULT_DYE,
        });
    }
    None
}

/// One slot's look: 'l' leather (or nothing), 'c' chain, 'p0'..'p6' plate in its metal (Silver, Elven, Dwarven:
/// steel). `material` is the drawn piece's.
pub fn piece_code(material: Option<f64>) -> String {
    let Some(m) = int_of(material) else { return "l".into() };
    if m == 0x100 || m == 0x103 {
        return "c".into();
    }
    if m >= 0x200 {
        let metal = match m {
            0x200 => "iron",
            0x205 => "mithril",
            0x206 => "adamantium",
            0x207 => "ebony",
            0x208 => "orcish",
            0x209 => "daedric",
            _ => "steel",
        };
        let i = manifest().metals.iter().position(|x| x == metal).unwrap_or(0);
        return format!("p{i}");
    }
    "l".into()
}

/// The outfit an equip table wears: head + top + legs codes, a cloak's `~dye`, a shield's `^code` ('p6cl~2^k7').
/// `shield` is layered_shield_of's answer for the left hand.
pub fn outfit_of_slots<'a>(slot: impl Fn(i32) -> Option<WornPiece<'a>>, shield: Option<&str>) -> String {
    let cloak = cloak_of_slots(&slot);
    let code = |s: i32| piece_code(slot(s).and_then(|p| p.material));
    let mut out = format!("{}{}{}", code(OUTFIT_HEAD), code(OUTFIT_TOP), code(OUTFIT_LEGS));
    if let Some(c) = cloak {
        out.push_str(&format!("~{c}"));
    }
    if let Some(s) = shield {
        out.push_str(&format!("^{s}"));
    }
    out
}

/// An outfit code split into its parts.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OutfitPieces {
    pub head: String,
    pub top: String,
    pub legs: String,
    pub cloak: Option<i32>,
    pub shield: Option<String>,
    pub weapon: Option<String>,
    pub offhand: Option<String>,
    pub spell: Option<i32>,
    pub stage: Option<i32>,
}

/// outfitPieces: the code's parts, or None where it is not an outfit code.
pub fn outfit_pieces(outfit: &str) -> Option<OutfitPieces> {
    let b = outfit.as_bytes();
    let mut i = 0;
    let lower = |c: u8| c.is_ascii_lowercase();
    let piece = |i: &mut usize| -> Option<String> {
        match b.get(*i)? {
            b'l' | b'c' => {
                *i += 1;
                Some((b[*i - 1] as char).to_string())
            }
            b'p' if b.get(*i + 1).is_some_and(|d| (b'0'..=b'6').contains(d)) => {
                *i += 2;
                Some(outfit[*i - 2..*i].to_string())
            }
            _ => None,
        }
    };
    let mut p = OutfitPieces { head: piece(&mut i)?, top: piece(&mut i)?, legs: piece(&mut i)?, ..Default::default() };
    if b.get(i) == Some(&b'~') {
        let d = *b.get(i + 1).filter(|d| d.is_ascii_digit())?;
        p.cloak = Some((d - b'0') as i32);
        i += 2;
    }
    if b.get(i) == Some(&b'^') {
        let s = *b.get(i + 1).filter(|c| b"brkt".contains(c))?;
        let k = *b.get(i + 2).filter(|c| **c == b'l' || **c == b'c' || c.is_ascii_digit())?;
        p.shield = Some(format!("{}{}", s as char, k as char));
        i += 3;
    }
    let code3 = |at: usize| -> Option<String> {
        let (a, c, d) = (*b.get(at)?, *b.get(at + 1)?, *b.get(at + 2)?);
        (lower(a) && lower(c) && d.is_ascii_digit()).then(|| outfit[at..at + 3].to_string())
    };
    if b.get(i) == Some(&b'@') {
        if b.get(i + 1) == Some(&b'0') {
            p.weapon = Some("0".into());
            i += 2;
        } else {
            p.weapon = Some(code3(i + 1)?);
            i += 4;
        }
        if b.get(i) == Some(&b'+') {
            p.offhand = Some(code3(i + 1)?);
            i += 4;
        }
    }
    if b.get(i) == Some(&b'!') {
        let e = *b.get(i + 1).filter(|c| (b'0'..=b'4').contains(c))?;
        p.spell = Some((e - b'0') as i32);
        i += 2;
        if let Some(s) = b.get(i).filter(|c| (b'0'..=b'3').contains(c)) {
            p.stage = Some((s - b'0') as i32);
            i += 1;
        }
    }
    (i == b.len()).then_some(p)
}

fn family(p: &str) -> &'static str {
    match p.as_bytes().first() {
        Some(b'c') => "chain",
        Some(b'p') => "plate",
        _ => "leather",
    }
}

/// The art's folder for an outfit: '<head>_<top>_<legs>' families.
pub fn outfit_combo(p: &OutfitPieces) -> String {
    format!("{}_{}_{}", family(&p.head), family(&p.top), family(&p.legs))
}

fn body_of(gender: Option<&str>) -> &'static str {
    if gender == Some("female") {
        "female"
    } else {
        "male"
    }
}

/// The body a Graphics.LayeredGear choice draws: 1 female, 2 male, LAYERED_OWN the character's own; None for off.
pub fn layered_gender_of(choice: i32, own: Option<&str>) -> Option<&'static str> {
    match choice {
        1 => Some("female"),
        2 => Some("male"),
        LAYERED_OWN => Some(body_of(own)),
        _ => None,
    }
}

/// The class-sheet record group a body table reads (src/player/classSkins.js CLASS_TABLE_BASE's law).
pub fn record_base(table: &str, has_ranged: bool, has_hurt: bool) -> Option<i32> {
    Some(match table {
        "Move" | "MoveMelee" | "MoveRanged" | "MoveSpell" => 0,
        "AttackMelee" | "AttackSpell" => 5,
        "AttackRanged" => {
            if has_ranged {
                20
            } else {
                15
            }
        }
        "Death" => {
            if has_hurt {
                10
            } else {
                15
            }
        }
        "Idle" | "IdleMelee" | "IdleRanged" | "IdleSpell" => 15,
        _ => return None,
    })
}

/// A worn-armour key (`LA:...`)?
pub fn is_layered_key(key: &str) -> bool {
    key.starts_with("LA:")
}

/// The look a layered sprite is drawn in.
#[derive(Clone, Debug, Default)]
pub struct LayeredLook<'a> {
    pub gender: Option<&'a str>,
    pub outfit: Option<&'a str>,
    /// The look names what the hands hold (`'weapon' in look`), and what: None bare hands.
    pub names_weapon: bool,
    pub weapon: Option<&'a str>,
    pub offhand: Option<&'a str>,
    pub strike: Option<&'a str>,
    pub sheathed: bool,
    pub armed_table: Option<&'a str>,
    pub spell_hand: bool,
    pub cast: Option<i32>,
}

/// The worn-armour sprite of one on-foot state.
#[derive(Clone, Debug, PartialEq)]
pub struct LayeredSprite {
    pub archive: i32,
    pub record: i32,
    pub frame: i32,
    pub mirror: bool,
    pub key: String,
    pub rec: String,
    /// A pair's hand whose weapon is on the hammer's line ('R' or 'L').
    pub pair: Option<char>,
}

fn is_off_code(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() == 3 && b[0].is_ascii_lowercase() && b[1].is_ascii_lowercase() && b[2].is_ascii_digit()
}

/// layeredSprite: the sprite one on-foot state draws, or None where the body has no art for the outfit or table.
/// `offset` the wheel's record offset 0..4, `table_frames` the table's clip length.
pub fn layered_sprite(
    table_asked: &str,
    offset: i32,
    frame: i32,
    table_frames: i32,
    look: &LayeredLook,
    mirror: bool,
) -> Option<LayeredSprite> {
    let bow = |c: Option<&str>| c.is_some_and(is_bow_code);
    let table = if table_asked == "AttackRanged" && look.names_weapon && !bow(look.weapon) {
        "IdleRanged"
    } else {
        table_asked
    };
    let pieces = outfit_pieces(look.outfit.unwrap_or("lll"))?;
    let body = body_of(look.gender);
    let combo = outfit_combo(&pieces);
    let frames = manifest().outfits.get(body)?.get(&combo)?;
    let has = |k: &str| frames.iter().any(|f| f == k);
    let record = record_base(table, has("20-0"), has("10-0"))? + offset;
    let prefix = format!("{record}-");
    let n = match frames.iter().filter(|k| k.starts_with(&prefix)).count() as i32 {
        0 => 1,
        c => c,
    };
    let t = table_frames.max(1);
    let fc = frame.max(0).min(t - 1);
    let left = table == "AttackMelee" && look.strike == Some("L") && look.offhand.is_some_and(|o| !o.is_empty());
    let square = offset == 0 || offset == 4;
    let striking = if left { look.offhand } else { look.weapon };
    let gun = table == "AttackMelee" && striking.is_some_and(is_gun_code);
    let shield = pieces
        .shield
        .as_deref()
        .filter(|_| record < 20 && look.offhand.is_none_or(str::is_empty) && !bow(look.weapon) && !look.sheathed);
    let cut: Option<Vec<i32>> = if table == "AttackMelee" && !gun && n == 6 {
        shield
            .and_then(|_| shield_cut_of(striking, offset))
            .map(|c| c.to_vec())
            .or_else(|| Some(swing_cut_of(striking, left && !square)))
    } else {
        None
    };
    let stage = (table == "AttackSpell").then(|| fc.min(3));
    let f = if gun {
        (if shield.is_some() { SHIELD_GUN[offset as usize] } else { GUN_FIRE_FRAME }).min(n - 1)
    } else if let Some(cut) = &cut {
        let l = cut.len() as i32;
        cut[((l - 1).min(((fc * l) as f64 / t as f64).floor() as i32)) as usize]
    } else if let Some(st) = stage {
        (if shield.is_some() { SHIELD_CAST[offset as usize][st as usize] } else { fc }).min(n - 1)
    } else {
        ((fc * n) as f64 / t as f64).floor() as i32
    };
    let rf = format!("{record}-{f}");
    let cloak_frames = &cloak_manifest().bodies[body].frames;
    let cloak = pieces.cloak.filter(|_| cloak_frames.contains(&rf));
    let hands = match (table, look.armed_table) {
        ("Death", Some(a)) if !a.is_empty() => {
            if a == "AttackRanged" {
                "IdleRanged"
            } else {
                a
            }
        }
        _ => table,
    };
    let weapon = weapon_rig_of(body, &rf, "l").and_then(|_| weapon_shown_for(hands, look.weapon, look.spell_hand));
    let pair = weapon.as_deref().filter(|w| *w != "0" && !is_bow_code(w)).and(look.offhand.filter(|o| is_off_code(o)));
    let bare = weapon.as_deref() == Some("0") && shield.is_none();
    let twin = if bare {
        bare_twin(&rf)
    } else if weapon.as_deref().is_some_and(|w| !w.is_empty() && w != "wh0") {
        armed_twin(&rf)
    } else {
        None
    };
    let (rec, fr) = match twin {
        Some(tw) => {
            let (a, b) = tw.split_once('-').unwrap();
            (a.parse::<i32>().unwrap(), b.parse::<i32>().unwrap())
        }
        None => (record, f),
    };
    let flip = if (left && square) || (twin.is_some() && bare) { !mirror } else { mirror };
    let swap = pair.is_some() && if hands == "AttackMelee" { look.strike == Some("L") } else { flip };
    let held = match (&weapon, pair) {
        (None, _) => String::new(),
        (Some(w), Some(p)) => {
            if swap {
                format!("@{p}+{w}")
            } else {
                format!("@{w}+{p}")
            }
        }
        (Some(w), None) => format!("@{w}"),
    };
    let spell = match (table == "AttackSpell" && !held.is_empty(), look.cast) {
        (true, Some(c)) if (0..=4).contains(&c) => {
            let st = stage.unwrap();
            if st != fr {
                format!("!{c}{st}")
            } else {
                format!("!{c}")
            }
        }
        _ => String::new(),
    };
    let code = format!(
        "{}{}{}{}{}{held}{spell}",
        pieces.head,
        pieces.top,
        pieces.legs,
        cloak.map(|c| format!("~{c}")).unwrap_or_default(),
        shield.map(|s| format!("^{s}")).unwrap_or_default(),
    );
    let mirrored_bow = flip
        && weapon.as_deref().is_some_and(is_bow_code)
        && weapon_rig_of(body, &format!("{rec}-{fr}"), "l").is_some_and(|r| r.bow_m.is_some());
    let hand = if mirrored_bow { ":m" } else { "" };
    Some(LayeredSprite {
        archive: layered_archive(body),
        record: rec,
        frame: fr,
        mirror: flip,
        key: format!("LA:{body}:{combo}:{rec}-{fr}:{code}{hand}"),
        rec: format!("{code}_{rec}-{fr}{}", if flip { "m" } else { "" }),
        pair: pair.map(|_| if swap { 'L' } else { 'R' }),
    })
}

// ---- the cloak ----

/// Is this colour the cloth's green (hue 60-165, not grey, not black)?
pub fn is_cloth(r: u8, g: u8, b: u8) -> bool {
    let (r, g, b) = (r as f64, g as f64, b as f64);
    let mx = r.max(g).max(b);
    let mn = r.min(g).min(b);
    let d = mx - mn;
    if d == 0.0 || mx < 31.0 || d / mx < 0.15 {
        return false;
    }
    let mut h = if mx == r {
        (60.0 * (g - b)) / d
    } else if mx == g {
        120.0 + (60.0 * (b - r)) / d
    } else {
        return false;
    };
    if h < 0.0 {
        h += 360.0;
    }
    (60.0..=165.0).contains(&h)
}

/// A cloth colour in the dye's band: its luminance's place on the green ramp, the same place on the dye's.
pub fn dye_cloth(r: u8, g: u8, b: u8, dye: i32) -> [u8; 3] {
    let cm = cloak_manifest();
    let band = cm.dyes.get(dye as usize).filter(|_| dye >= 0).unwrap_or(&cm.dyes[0]);
    let gl = &cm.ramp_lum;
    let l = 0.299 * r as f64 + 0.587 * g as f64 + 0.114 * b as f64;
    let last = gl.len() - 1;
    let mut t = 0.0;
    if l <= gl[last] {
        t = last as f64;
    } else if l < gl[0] {
        let mut i = 0;
        while gl[i + 1] >= l {
            i += 1;
        }
        t = i as f64 + (gl[i] - l) / (gl[i] - gl[i + 1]);
    }
    let a = t.floor() as usize;
    let c = last.min(a + 1);
    let f = t - a as f64;
    let k = |i: usize| js_round(band[a][i] * (1.0 - f) + band[c][i] * f) as u8;
    [k(0), k(1), k(2)]
}

/// HOOD-GAP: a run of 1-5 empty px under the hood's lower edge, the body right below it, takes the hood's foot colour.
/// `foot` the hood's lowest px per column, or -1.
pub fn close_hood_foot(d: &mut [u8], w: usize, h: usize, foot: &[i32]) {
    let low = foot.iter().copied().fold(-1, i32::max);
    if low < 0 {
        return;
    }
    for x in 0..w {
        let f = foot[x];
        if f < 0 || f < low - 6 {
            continue;
        }
        let f = f as usize;
        let mut k = 1;
        while k <= 5 && f + k < h && d[((f + k) * w + x) * 4 + 3] == 0 {
            k += 1;
        }
        if k == 1 || k > 5 || f + k >= h {
            continue;
        }
        let s = (f * w + x) * 4;
        for y in f + 1..f + k {
            let o = (y * w + x) * 4;
            d[o] = d[s];
            d[o + 1] = d[s + 1];
            d[o + 2] = d[s + 2];
            d[o + 3] = 255;
        }
    }
}

/// Lay a cloak over a composed body, in place: `cs` the frame's seven-tile cloak strip, `head` and `top` the worn
/// helmet's and chest piece's families ('l', 'c', 'p'), `no_slivers` the body's manifest's word.
pub fn apply_cloak(out: &mut Canvas, cs: &Canvas, dye: i32, over: bool, head: char, no_slivers: bool, top: char) {
    let (w, h) = (out.width, out.height);
    let sw = cs.width;
    if sw != w * 7 || cs.height != h {
        return;
    }
    let c = &cs.data;
    let d = &mut out.data;
    let trim = match head {
        'c' => 3,
        'p' => 4,
        _ => 2,
    };
    let (loin, sho) = (5, 6);
    let top_bit: u8 = match top {
        'c' => 2,
        'p' => 4,
        _ => 1,
    };
    let at = |tile: usize, x: usize, y: usize| (y * sw + tile * w + x) * 4;
    let put = |d: &mut [u8], o: usize, q: usize| {
        let (mut r, mut g, mut b) = (c[q], c[q + 1], c[q + 2]);
        if is_cloth(r, g, b) {
            [r, g, b] = dye_cloth(r, g, b, dye);
        }
        d[o..o + 4].copy_from_slice(&[r, g, b, 255]);
    };
    for y in 0..h {
        for x in 0..w {
            let o = (y * w + x) * 4;
            if c[at(loin, x, y) + 3] != 0 && d[o + 3] != 0 && is_cloth(d[o], d[o + 1], d[o + 2]) {
                let [r, g, b] = dye_cloth(d[o], d[o + 1], d[o + 2], dye);
                d[o..o + 3].copy_from_slice(&[r, g, b]);
            }
        }
    }
    let mut hood_foot = vec![-1i32; w];
    for y in 0..h {
        for (x, hf) in hood_foot.iter_mut().enumerate() {
            if c[at(1, x, y) + 3] != 0 {
                *hf = y as i32;
            }
        }
    }
    let low_foot = hood_foot.iter().copied().fold(-1, i32::max);
    let neck = |x: usize, y: usize| hood_foot[x] >= 0 && hood_foot[x] >= low_foot - 6 && y as i32 >= hood_foot[x] - 3;
    for y in 0..h {
        for x in 0..w {
            if c[at(trim, x, y) + 3] != 0 && !neck(x, y) {
                d[(y * w + x) * 4 + 3] = 0;
            }
        }
    }
    let mut keep: Vec<(usize, [u8; 3])> = Vec::new();
    for y in 0..h {
        for x in 0..w {
            let o = (y * w + x) * 4;
            let s = at(sho, x, y);
            if c[s + 3] != 0 && d[o + 3] != 0 && (c[s] == 255 || c[s] & top_bit != 0) {
                keep.push((o, [d[o], d[o + 1], d[o + 2]]));
            }
        }
    }
    let mut drawn = if no_slivers { Some(vec![0u8; w * h]) } else { None };
    let mut under = if no_slivers { Some(vec![0u8; w * h * 4]) } else { None };
    for y in 0..h {
        for x in 0..w {
            let q = at(0, x, y);
            let o = (y * w + x) * 4;
            if c[q + 3] != 0 && (over || d[o + 3] == 0) {
                if let Some(u) = under.as_mut() {
                    u[o..o + 4].copy_from_slice(&d[o..o + 4]);
                }
                put(d, o, q);
                if let Some(dr) = drawn.as_mut() {
                    dr[y * w + x] = 1;
                }
            }
        }
    }
    if let (Some(drawn), Some(under)) = (drawn.as_mut(), under.as_ref()) {
        let restore = |d: &mut [u8], i: usize| d[i * 4..i * 4 + 4].copy_from_slice(&under[i * 4..i * 4 + 4]);
        let (wi, hi) = (w as i64, h as i64);
        let mut drop = Vec::new();
        for y in 0..hi {
            for x in 0..wi {
                if drawn[(y * wi + x) as usize] == 0 {
                    continue;
                }
                let dd =
                    |xx: i64, yy: i64| xx >= 0 && yy >= 0 && xx < wi && yy < hi && drawn[(yy * wi + xx) as usize] == 1;
                if !((dd(x - 1, y) || dd(x + 1, y)) && (dd(x, y - 1) || dd(x, y + 1))) {
                    drop.push((y * wi + x) as usize);
                }
            }
        }
        for i in drop {
            restore(d, i);
            drawn[i] = 0;
        }
        let mut seen = vec![0u8; w * h];
        for i0 in 0..w * h {
            if drawn[i0] == 0 || seen[i0] != 0 {
                continue;
            }
            let mut piece = Vec::new();
            let mut stack = vec![i0];
            seen[i0] = 1;
            while let Some(i) = stack.pop() {
                piece.push(i);
                let (x, y) = ((i % w) as i64, (i / w) as i64);
                for dy in -1..=1 {
                    for dx in -1..=1 {
                        let (xx, yy) = (x + dx, y + dy);
                        if xx >= 0 && yy >= 0 && xx < wi && yy < hi {
                            let j = (yy * wi + xx) as usize;
                            if drawn[j] != 0 && seen[j] == 0 {
                                seen[j] = 1;
                                stack.push(j);
                            }
                        }
                    }
                }
            }
            if piece.len() <= 6 {
                for i in piece {
                    restore(d, i);
                }
            }
        }
    }
    for y in 0..h {
        for x in 0..w {
            let q = at(1, x, y);
            if c[q + 3] != 0 {
                put(d, (y * w + x) * 4, q);
            }
        }
    }
    close_hood_foot(d, w, h, &hood_foot);
    for (o, [r, g, b]) in keep {
        d[o..o + 4].copy_from_slice(&[r, g, b, 255]);
    }
}

/// Lay a frame's hood fix over the cloaked picture, in place: a slot-map px takes its plate piece's metal, else the
/// base; alpha 255 the colour (dyed if cloth), 128 as it is, 1 the px cleared. `skip` the hammer's px taken out.
pub fn apply_hood_fix(out: &mut Canvas, fs: &Canvas, pieces: &OutfitPieces, dye: i32, skip: Option<&[u8]>) {
    let (w, h) = (out.width, out.height);
    let sw = fs.width;
    let tiles = if sw == w * 9 {
        9
    } else if sw == w {
        1
    } else {
        0
    };
    if tiles == 0 || fs.height != h {
        return;
    }
    let f = &fs.data;
    let d = &mut out.data;
    let slot_piece = [&pieces.head, &pieces.top, &pieces.legs];
    for y in 0..h {
        for x in 0..w {
            if skip.is_some_and(|s| s[y * w + x] != 0) {
                continue;
            }
            let mut q = (y * sw + x) * 4;
            if tiles == 9 {
                let s = (y * sw + w + x) * 4;
                if f[s + 3] != 0 {
                    let slot = if f[s] != 0 {
                        0
                    } else if f[s + 1] != 0 {
                        1
                    } else {
                        2
                    };
                    let p = slot_piece[slot];
                    if let Some(n) = p.strip_prefix('p') {
                        let m = (y * sw + (2 + n.parse::<usize>().unwrap()) * w + x) * 4;
                        if f[m + 3] != 0 {
                            q = m;
                        }
                    }
                }
            }
            let a = f[q + 3];
            if a == 0 {
                continue;
            }
            let o = (y * w + x) * 4;
            if a == 1 {
                d[o..o + 4].fill(0);
                continue;
            }
            let (mut r, mut g, mut b) = (f[q], f[q + 1], f[q + 2]);
            if a == 255 && is_cloth(r, g, b) {
                [r, g, b] = dye_cloth(r, g, b, dye);
            }
            d[o..o + 4].copy_from_slice(&[r, g, b, 255]);
        }
    }
}

/// The frame's cloak: its strip, whether the cape is drawn over the body, the body's sliver rule and the hood fix.
pub struct CloakIn<'a> {
    pub strip: &'a Canvas,
    pub over: bool,
    pub no_slivers: bool,
    pub fix: Option<&'a Canvas>,
}

/// The frame's weapon rig and what the hands draw with (decodeLayered's `weapon`).
pub struct HandIn<'a> {
    /// The art's hammer px (maskTile) and each hole px's own source (fillFrom).
    pub mask: Vec<u8>,
    pub from: Option<Vec<i32>>,
    pub fr: &'a RigFrame,
    pub len: f64,
    pub bow: Option<f64>,
    pub cm: Option<f64>,
    pub view: i32,
    pub swing: bool,
    pub frame: Option<i32>,
    pub mirror: bool,
    pub throw_fr: Option<&'a RigFrame>,
    pub pic: Option<&'a Held>,
    pub off_pic: Option<&'a Held>,
    pub shield_pic: Option<&'a ShieldPicture>,
    pub arm_from: Option<Vec<i32>>,
    pub graft: Option<Graft<'a>>,
    pub donor: Option<Donor<'a>>,
}

fn union_of(a: Option<&[u8]>, b: Option<&[u8]>) -> Option<Vec<u8>> {
    match (a, b) {
        (Some(a), Some(b)) => Some(a.iter().zip(b).map(|(x, y)| x | y).collect()),
        (Some(a), None) => Some(a.to_vec()),
        (None, Some(b)) => Some(b.to_vec()),
        (None, None) => None,
    }
}

/// An opaque px with none other within 2 px - a speck the art left in the air - cleared, in place.
pub fn drop_lone_art(img: &mut Canvas) {
    let (w, h) = (img.width as i64, img.height as i64);
    let d = &mut img.data;
    let mut lone = Vec::new();
    for y in 0..h {
        for x in 0..w {
            if d[((y * w + x) * 4 + 3) as usize] == 0 {
                continue;
            }
            let mut near = false;
            'n: for dy in -2..=2 {
                for dx in -2..=2 {
                    let (xx, yy) = (x + dx, y + dy);
                    if (dx != 0 || dy != 0)
                        && xx >= 0
                        && yy >= 0
                        && xx < w
                        && yy < h
                        && d[((yy * w + xx) * 4 + 3) as usize] != 0
                    {
                        near = true;
                        break 'n;
                    }
                }
            }
            if !near {
                lone.push(((y * w + x) * 4) as usize);
            }
        }
    }
    for k in lone {
        d[k..k + 4].fill(0);
    }
}

/// A pair's second weapon's px in a held mask become 2: those the line's weapon did not draw over.
fn mark_off(held: &mut [u8], now: &[u8], two: &[u8]) {
    for (i, hv) in held.iter_mut().enumerate() {
        let k = i * 4;
        if *hv != 0 && now[k..k + 4] == two[k..k + 4] {
            *hv = 2;
        }
    }
}

/// The weapon's own px of a composed picture, 1 each: those its drawing changed, or (with `mask`, the art's own
/// hammer) the mask's opaque px left as they were.
fn held_px(now: &[u8], was: &[u8], mask: Option<&[u8]>) -> Vec<u8> {
    (0..now.len() / 4)
        .map(|i| {
            let k = i * 4;
            let same = now[k..k + 4] == was[k..k + 4];
            match mask {
                Some(m) => u8::from(m[i] != 0 && now[k + 3] != 0 && same),
                None => u8::from(!same),
            }
        })
        .collect()
}

/// composeStrip: one strip (RGBA, top row first) composed into the outfit's picture - the base, each plate piece's
/// metal and trim over its slot, then the hands, the shield, the cloak and the cast.
pub fn compose_strip(strip: &Canvas, code: &str, cloak: Option<&CloakIn>, weapon: Option<&HandIn>) -> Composed {
    let man = manifest();
    let pieces = outfit_pieces(code);
    let plate: Vec<(usize, &str)> = pieces
        .as_ref()
        .map(|p| {
            [(0usize, p.head.as_str()), (1, p.top.as_str()), (2, p.legs.as_str())]
                .into_iter()
                .filter(|(_, x)| x.starts_with('p'))
                .collect()
        })
        .unwrap_or_default();
    let sw = strip.width;
    let w = if !plate.is_empty() && sw.is_multiple_of(man.tiles) { sw / man.tiles } else { sw };
    let h = strip.height;
    let src = &strip.data;
    let mut out = vec![0u8; w * h * 4];
    for y in 0..h {
        out[y * w * 4..(y + 1) * w * 4].copy_from_slice(&src[y * sw * 4..(y * sw + w) * 4]);
    }
    let mut res =
        Composed { canvas: Canvas { width: w, height: h, data: out }, held: None, shield: None, provisional: false };
    let held = pieces.as_ref().and_then(|p| p.weapon.clone());
    let shield = pieces.as_ref().and_then(|p| p.shield.clone());
    let hand = weapon.filter(|wp| (held.is_some() || shield.is_some()) && wp.mask.len() == w * h);
    if held.is_some() {
        drop_lone_art(&mut res.canvas);
    }
    if w != sw {
        for &(slot, p) in &plate {
            let n: usize = p[1..].parse().unwrap();
            let metal = man.metals.get(n).map_or("steel", |s| s.as_str());
            let mt = 2 + man.metals.iter().position(|m| m == metal).unwrap();
            let tt = if man.trim.get(metal).map(String::as_str) == Some("cuffs") { 10 } else { 9 };
            let rgb: [u8; 3] = match slot {
                0 => [255, 0, 0],
                1 => [0, 255, 0],
                _ => [0, 0, 255],
            };
            let out = &mut res.canvas.data;
            for y in 0..h {
                for x in 0..w {
                    let s = (y * sw + w + x) * 4;
                    if src[s + 3] == 0 || src[s..s + 3] != rgb {
                        continue;
                    }
                    let o = (y * w + x) * 4;
                    for tile in [mt, tt] {
                        let q = (y * sw + tile * w + x) * 4;
                        if src[q + 3] != 0 {
                            out[o..o + 4].copy_from_slice(&src[q..q + 4]);
                        }
                    }
                }
            }
        }
    }
    // finish
    let take_out = held.as_deref().is_some_and(|h| h == "0" || !h.starts_with("wh"));
    if let Some(hd) = hand {
        if take_out {
            remove_weapon(&mut res.canvas, &hd.mask, hd.fr.fill, hd.from.as_deref());
        } else if let Some(hl) = held.as_deref() {
            let metal = hl.get(2..).and_then(|m| m.parse::<f64>().ok()).filter(|m| *m != 0.0).unwrap_or(0.0);
            recolour_hammer(&mut res.canvas, &hd.mask, hd.fr, metal as i32);
        }
    }
    let arm = match (hand, &shield) {
        (Some(hd), Some(_)) => {
            hd.fr.sa.as_ref().map(|sa| remove_shield_arm(&mut res.canvas, sa, hd.arm_from.as_deref()))
        }
        _ => None,
    };
    let mut laid = None;
    if let (Some(arm), Some(hd)) = (&arm, hand) {
        if let Some(donor) = &hd.donor {
            fill_from_donor(&mut res.canvas, arm, donor);
        }
        laid = hd.graft.as_ref().map(|g| graft_arm(&mut res.canvas, g));
    }
    let art = (hand.is_some() && held.is_some() && !take_out).then(|| res.canvas.data.clone());
    if let (Some(ck), Some(p)) = (cloak, pieces.as_ref()) {
        if let Some(dye) = p.cloak {
            let head = p.head.chars().next().unwrap();
            let top = p.top.chars().next().unwrap();
            apply_cloak(&mut res.canvas, ck.strip, dye, ck.over, head, ck.no_slivers, top);
            if let Some(fix) = ck.fix {
                let hm = hand.filter(|_| take_out).map(|hd| hd.mask.as_slice());
                let skip = union_of(union_of(hm, arm.as_deref()).as_deref(), laid.as_deref());
                apply_hood_fix(&mut res.canvas, fix, p, dye, skip.as_deref());
            }
        }
    }
    let drawn = match (hand, &shield) {
        (Some(hd), Some(_)) => match (hd.shield_pic, &hd.fr.sh) {
            (Some(sp), Some(sh)) => Some(draw_layered_shield(&mut res.canvas, sh, sp, hd.view, hd.cm.unwrap_or(0.6))),
            _ => None,
        },
        _ => None,
    };
    if let Some(dr) = &drawn {
        res.shield = Some(dr.drawn.clone());
    }
    let off_code = pieces.as_ref().and_then(|p| p.offhand.clone());
    match (hand, held.as_deref()) {
        (Some(hd), Some(hl)) if take_out && hl != "0" => {
            let thrust = if hd.swing {
                thrust_rig_of(Some(hd.fr), Some(hl), hd.view, hd.frame.unwrap_or(-1), hd.len)
            } else {
                None
            };
            let line = thrust.as_ref().unwrap_or(hd.fr);
            let was = res.canvas.data.clone();
            let off = off_code.as_ref().and_then(|_| off_rig_of(Some(line)));
            fn art_of<'b>(hd: &HandIn, pic: Option<&'b Held>, mirror: bool) -> Art<'b> {
                Art { bow: hd.bow, pic, cm: hd.cm.unwrap_or(f64::NAN), swing: hd.swing, mirror, frame: hd.frame }
            }
            if let (Some(off), Some(oc)) = (&off, &off_code) {
                draw_weapon(&mut res.canvas, off, oc, hd.len, hd.view, &art_of(hd, hd.off_pic, false));
            }
            let two = off.as_ref().map(|_| res.canvas.data.clone());
            draw_weapon(&mut res.canvas, line, hl, hd.len, hd.view, &art_of(hd, hd.pic, hd.mirror));
            let mut hm = held_px(&res.canvas.data, &was, None);
            if let Some(two) = &two {
                mark_off(&mut hm, &res.canvas.data, two);
            }
            res.held = Some(hm);
        }
        _ => {
            if let (Some(art), Some(hd)) = (&art, hand) {
                res.held = Some(held_px(&res.canvas.data, art, Some(&hd.mask)));
            } else if hand.is_some() && held.is_some() {
                res.held = Some(vec![0u8; w * h]);
            }
        }
    }
    if let (Some(hd), Some(_), Some(spell)) = (hand, &held, pieces.as_ref().and_then(|p| p.spell)) {
        let stage = pieces.as_ref().and_then(|p| p.stage).or(hd.frame).unwrap_or(0);
        draw_spell_burst(&mut res.canvas, Some(hd.fr), spell, stage, hd.view, hd.cm.unwrap_or(0.0), hd.throw_fr);
    }
    match drawn {
        Some(dr) => pad_frame(res, &dr.spill),
        None => res,
    }
}

/// Is the cape drawn over the body on this frame (`rf` '6-2')?
pub fn cloak_over(body: &str, rf: &str) -> bool {
    let rec: i64 = rf.split('-').next().and_then(|r| r.parse().ok()).unwrap_or(0);
    let Some(m) = cloak_manifest().bodies.get(body) else { return rec % 5 == 3 || rec % 5 == 4 };
    let of = m.over_frames.iter().any(|f| f == rf);
    if rec >= 20 {
        of
    } else {
        m.over.contains(&(rec % 5)) || of
    }
}

/// Where decodeLayered's pictures come from: each strip decoded (RGBA, top row first) by its vendored key - the body
/// strip `<body>/<combo>/<rf>`, the cloak `<body>/<rf>`, the hood fix `<body>/<combo>/<rf>`, the weapon rig
/// `weapon/<body>/<rf>` (and `-arm`) - and the paper-doll pictures held. None: no such picture (or it would not load).
pub trait LayeredSource {
    fn strip(&self, key: &str) -> Option<Canvas>;
    fn cloak(&self, key: &str) -> Option<Canvas>;
    fn hood_fix(&self, key: &str) -> Option<Canvas>;
    fn weapon(&self, key: &str) -> Option<Canvas>;
    /// heldPictureOf: a weapon code's paper-doll picture as held.
    fn held(&self, code: &str, body: &str) -> Option<Held>;
    /// shieldPictureOf: a shield code's picture as drawn.
    fn shield(&self, code: &str, body: &str) -> Option<ShieldPicture>;
    /// Does `code` have a picture to wait for (one not had yet makes the frame provisional)?
    fn held_expected(&self, code: &str, body: &str) -> bool;
    fn shield_expected(&self, code: &str, body: &str) -> bool;
}

/// decodeLayered: a worn-armour key's picture, composed (top row first). Err where the body's strip is not had.
pub fn decode_layered(key: &str, src: &dyn LayeredSource) -> Result<Composed, String> {
    let parts: Vec<&str> = key.split(':').collect();
    let part = |i: usize| parts.get(i).copied().unwrap_or("");
    let (body, combo, rf, code, hand_m) = (part(1), part(2), part(3), part(4), part(5) == "m");
    let strip = src.strip(&format!("{body}/{combo}/{rf}")).ok_or_else(|| format!("{key}: no art"))?;
    let pieces = outfit_pieces(code);
    let cloak_strip = pieces.as_ref().and_then(|p| p.cloak).and_then(|_| src.cloak(&format!("{body}/{rf}")));
    let fix = cloak_strip.as_ref().and_then(|_| src.hood_fix(&format!("{body}/{combo}/{rf}")));
    let no_slivers = cloak_manifest().bodies.get(body).is_some_and(|m| m.no_slivers);
    let cloak =
        cloak_strip.as_ref().map(|s| CloakIn { strip: s, over: cloak_over(body, rf), no_slivers, fix: fix.as_ref() });
    let rec: i32 = rf.split('-').next().and_then(|r| r.parse().ok()).unwrap_or(0);
    let fno: i32 = rf.split('-').nth(1).and_then(|r| r.parse().ok()).unwrap_or(0);
    let top = pieces.as_ref().map_or("l", |p| &p.top[..1]);
    let fr =
        pieces.as_ref().filter(|p| p.weapon.is_some() || p.shield.is_some()).and_then(|_| weapon_rig_of(body, rf, top));
    // the pictures the hands draw with, held here so HandIn can borrow them
    let mut provisional = false;
    let (mut pic, mut off_pic, mut shield_pic) = (None, None, None);
    let (mut graft_img, mut donor_img) = (None::<Canvas>, None::<Canvas>);
    let mut graft_arm_px = None::<Vec<u8>>;
    let rig_pic = fr.and_then(|_| src.weapon(&format!("weapon/{body}/{rf}")));
    let mut arm_from = None;
    if let (Some(fr), Some(p), Some(_)) = (fr, pieces.as_ref(), rig_pic.as_ref()) {
        if let Some(w) = p.weapon.as_deref().filter(|w| *w != "0") {
            pic = src.held(w, body);
        }
        if let Some(o) = p.offhand.as_deref() {
            off_pic = src.held(o, body);
        }
        if let Some(s) = p.shield.as_deref() {
            shield_pic = src.shield(s, body);
            if fr.sa.is_some() {
                arm_from = src.weapon(&format!("weapon/{body}/{rf}-arm")).map(|a| fill_from(&a, top));
            }
            let sg = fr.sg.as_ref();
            let idle = sg.and_then(|sg| weapon_rig_of(body, &sg.0, top));
            if let (Some(sg), Some(idle)) = (sg, idle) {
                if let Some(sp) = &idle.sp {
                    let k = format!("LA:{body}:{combo}:{}:{}{}{}@0", sg.0, p.head, p.top, p.legs);
                    if let Ok(img) = decode_layered(&k, src) {
                        let mut polys = sp.clone();
                        if sg.3 {
                            if let Some(ss) = &idle.ss {
                                polys.extend(ss.iter().cloned());
                            }
                        }
                        graft_arm_px = Some(outline_mask(&img.canvas, &polys));
                        graft_img = Some(img.canvas);
                    }
                }
            }
            if let (Some(_), Some(sd)) = (&fr.sa, &fr.sd) {
                if graft_img.is_some() && sg.is_some_and(|sg| sg.0 == sd.0) {
                    donor_img = graft_img.clone();
                } else {
                    let k = format!("LA:{body}:{combo}:{}:{}{}{}@0", sd.0, p.head, p.top, p.legs);
                    donor_img = decode_layered(&k, src).ok().map(|c| c.canvas);
                }
            }
        }
        let late = |had: bool, c: Option<&str>, shield: bool| {
            !had && c.is_some_and(|c| !c.is_empty() && c != "0")
                && if shield { src.shield_expected(c.unwrap(), body) } else { src.held_expected(c.unwrap(), body) }
        };
        provisional = late(pic.is_some(), p.weapon.as_deref(), false)
            || late(off_pic.is_some(), p.offhand.as_deref(), false)
            || late(shield_pic.is_some(), p.shield.as_deref(), true);
    }
    let hand = match (fr, rig_pic.as_ref()) {
        (Some(fr), Some(rp)) => Some(HandIn {
            mask: mask_tile(rp, top),
            from: Some(fill_from(rp, top)),
            fr,
            len: weapon_len(body),
            bow: Some(super::layered_weapon::bow_len(body)),
            cm: Some(weapon_cm(body)),
            view: rec % 5,
            swing: rec / 5 == 1,
            frame: Some(fno),
            mirror: hand_m,
            throw_fr: weapon_rig_of(body, &format!("{rec}-2"), top),
            pic: pic.as_ref(),
            off_pic: off_pic.as_ref(),
            shield_pic: shield_pic.as_ref(),
            arm_from,
            graft: match (&graft_img, &graft_arm_px, &fr.sg) {
                (Some(img), Some(arm), Some(sg)) => Some(Graft { img, arm, at: [sg.1, sg.2] }),
                _ => None,
            },
            donor: match (&donor_img, &fr.sd) {
                (Some(img), Some(sd)) if fr.sa.is_some() => {
                    Some(Donor { img, at: [sd.1, sd.2], within: sd.3.as_ref() })
                }
                _ => None,
            },
        }),
        _ => None,
    };
    let mut res = compose_strip(&strip, code, cloak.as_ref(), hand.as_ref());
    let loose = rec / 5 == 4;
    let fams: Vec<&str> = combo.split('_').collect();
    if loose && fams.len() == 3 {
        if let Some(clean) = loose_bow_from(body, fams[1]) {
            if let Some(r) = src.strip(&format!("{body}/{}_{clean}_{}/{rf}", fams[0], fams[2])) {
                bow_from(&mut res.canvas, &r);
            }
        }
    }
    if pieces.as_ref().is_none_or(|p| p.weapon.is_none()) && loose {
        res.held = Some(art_bow_px(&res.canvas));
    }
    if provisional {
        res.provisional = true;
    }
    Ok(res)
}
