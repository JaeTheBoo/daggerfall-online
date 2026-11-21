//! The layered body's held weapon (src/player/eyeOfTheBeholder/layeredWeapon.js): the weapon rig (where the art's own
//! warhammer is in each frame, per chest family, vendor/layered-armor/weapon/manifest.json), the hammer taken out and
//! the body filled behind it, the weapon drawn along the hammer's shaft - as its paper-doll picture, or as its
//! procedural shape in its metal - a bow in the free hand, a flail's chain, and the swing's cuts.
//!
//! Loading a paper-doll picture (itemIconColor32) is the host's: the pure halves here take the picture's pixels.

use super::holster::{weapon_picture_axis, Axis, Picture};
use dfo_mw::jsmath::{hypot, js_round, v8math};
use serde_json::Value;
use std::sync::OnceLock;

/// One frame's rig in one chest family.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RigFrame {
    /// The hammer's grip and head.
    pub q: [f64; 2],
    pub t: [f64; 2],
    /// The head's radius.
    pub hr: f64,
    pub side: f64,
    /// The depth along the shaft: f before the body, b behind, x hidden, ? open air.
    pub d: String,
    /// The fill: [0, dx, dy] a shift or [1, c, dy] a mirror.
    pub fill: Option<[f64; 3]>,
    /// The line drawn on where the hammer hides its shaft.
    pub w: Option<[f64; 4]>,
    pub bow: Option<Vec<f64>>,
    pub bow_m: Option<Vec<f64>>,
    /// A pair's other weapon: [x0, y0, x1, y1] and its blade's depth letter.
    pub off: Option<([f64; 4], char)>,
    pub cv: Option<[f64; 2]>,
    pub wx: Option<f64>,
    /// offRigOf's depth is taken as written (settleDepth's fist rule skipped).
    pub raw_depth: bool,
    /// LAYERED-SHIELD: the free arm's outlines in a swing frame (`sa`), the shield's grip [x, y, squeeze?] (`sh`).
    pub sa: Option<Polys>,
    pub sh: Option<Vec<f64>>,
    /// The idle frame whose arm is grafted back: (frame, dx, dy, shoulder too) (`sg`).
    pub sg: Option<(String, f64, f64, bool)>,
    /// DONOR-FILL: (frame, dx, dy, outlines kept to) (`sd`).
    pub sd: Option<(String, f64, f64, Option<Polys>)>,
    /// An idle frame's free arm and shoulder outlines (`sp`, `ss`).
    pub sp: Option<Polys>,
    pub ss: Option<Polys>,
}

/// Outlines: each a polygon of [x, y] points.
pub type Polys = Vec<Vec<[f64; 2]>>;

fn polys(v: &Value) -> Option<Polys> {
    v.as_array().map(|ps| ps.iter().map(|p| p.as_array().unwrap().iter().filter_map(f2).collect()).collect())
}

pub struct Rig {
    pub span: [i32; 2],
    pub families: Vec<String>,
    pub ramps: std::collections::BTreeMap<String, Vec<[u8; 3]>>,
    pub male: RigBody,
    pub female: RigBody,
}

pub struct RigBody {
    pub len: f64,
    pub bow: f64,
    pub cm: f64,
    pub frames: std::collections::BTreeMap<String, Vec<Option<RigFrame>>>,
}

fn f2(v: &Value) -> Option<[f64; 2]> {
    let a = v.as_array()?;
    (a.len() == 2).then(|| [a[0].as_f64().unwrap(), a[1].as_f64().unwrap()])
}
fn nums(v: &Value) -> Option<Vec<f64>> {
    v.as_array().map(|a| a.iter().map(|x| x.as_f64().unwrap()).collect())
}

fn frame_of(v: &Value) -> Option<RigFrame> {
    if v.is_null() {
        return None;
    }
    let fill = nums(&v["fill"]).filter(|a| a.len() == 3).map(|a| [a[0], a[1], a[2]]);
    let w = nums(&v["w"]).filter(|a| a.len() == 4).map(|a| [a[0], a[1], a[2], a[3]]);
    let off = v["off"].as_array().map(|a| {
        let n = |i: usize| a[i].as_f64().unwrap();
        ([n(0), n(1), n(2), n(3)], a[4].as_str().unwrap().chars().next().unwrap())
    });
    Some(RigFrame {
        q: f2(&v["q"]).unwrap(),
        t: f2(&v["t"]).unwrap(),
        hr: v["hr"].as_f64().unwrap(),
        side: v["side"].as_f64().unwrap_or(0.0),
        d: v["d"].as_str().unwrap_or("").to_string(),
        fill,
        w,
        bow: nums(&v["bow"]),
        bow_m: nums(&v["bowM"]),
        off,
        cv: f2(&v["cv"]),
        wx: v["wx"].as_f64(),
        raw_depth: false,
        sa: polys(&v["sa"]),
        sh: nums(&v["sh"]),
        sg: v["sg"].as_array().map(|a| {
            (
                a[0].as_str().unwrap().to_string(),
                a[1].as_f64().unwrap(),
                a[2].as_f64().unwrap(),
                a.len() > 3 && a[3].as_f64().is_some_and(|x| x != 0.0),
            )
        }),
        sd: v["sd"].as_array().map(|a| {
            (
                a[0].as_str().unwrap().to_string(),
                a[1].as_f64().unwrap(),
                a[2].as_f64().unwrap(),
                a.get(3).and_then(polys),
            )
        }),
        sp: polys(&v["sp"]),
        ss: polys(&v["ss"]),
    })
}

/// The vendored weapon rig, read once.
pub fn rig() -> &'static Rig {
    static R: OnceLock<Rig> = OnceLock::new();
    R.get_or_init(|| {
        let v: Value =
            serde_json::from_str(include_str!("../../../../../vendor/layered-armor/weapon/manifest.json")).unwrap();
        let body = |b: &Value| RigBody {
            len: b["len"].as_f64().unwrap(),
            bow: b["bow"].as_f64().unwrap(),
            cm: b["cm"].as_f64().unwrap(),
            frames: b["frames"]
                .as_object()
                .unwrap()
                .iter()
                .map(|(k, fs)| (k.clone(), fs.as_array().unwrap().iter().map(frame_of).collect()))
                .collect(),
        };
        let span = nums(&v["span"]).unwrap();
        Rig {
            span: [span[0] as i32, span[1] as i32],
            families: v["families"].as_array().unwrap().iter().map(|s| s.as_str().unwrap().to_string()).collect(),
            ramps: v["ramps"]
                .as_object()
                .unwrap()
                .iter()
                .map(|(k, r)| {
                    let steps = r
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|c| {
                            let c = nums(c).unwrap();
                            [c[0] as u8, c[1] as u8, c[2] as u8]
                        })
                        .collect();
                    (k.clone(), steps)
                })
                .collect(),
            male: body(&v["male"]),
            female: body(&v["female"]),
        }
    })
}

fn rig_body(body: &str) -> Option<&'static RigBody> {
    match body {
        "male" => Some(&rig().male),
        "female" => Some(&rig().female),
        _ => None,
    }
}

/// The shape each weapon template is drawn as (two letters), RRI's Archer's Axe and Light Flail and the guns too.
pub fn weapon_shape(template: i32) -> Option<&'static str> {
    Some(match template {
        113 => "dg",
        114 => "tn",
        115 => "sf",
        116 => "ss",
        117 => "wk",
        118 => "bs",
        119 => "sa",
        120 => "ls",
        121 => "kt",
        122 => "cm",
        123 => "dk",
        124 => "mc",
        125 => "fl",
        126 => "wh",
        127 => "ba",
        128 => "wa",
        129 => "sb",
        130 => "lb",
        513 => "ha",
        514 => "lf",
        560 => "tl",
        562 => "pt",
        _ => return None,
    })
}

fn template_of(shape: &str) -> Option<i32> {
    [113, 114, 115, 116, 117, 118, 119, 120, 121, 122, 123, 124, 125, 126, 127, 128, 129, 130, 513, 514, 560, 562]
        .into_iter()
        .find(|&t| weapon_shape(t) == Some(shape))
}

/// A held item as drawn (its look already applied - appearanceLaw drawnPiece).
#[derive(Clone, Copy, Debug)]
pub struct HeldItem<'a> {
    pub group: Option<&'a str>,
    pub template: i32,
    pub material: Option<f64>,
}

/// The item's weapon code - its shape and metal ('ls7') - or None (bare hands, anything not a drawn weapon).
/// shortcut: a custom class weapon past RRI's two would fall back to its animation set's shape (TYPE_SHAPES); none
/// exists, so the fallback is not ported.
pub fn layered_weapon_of(item: Option<&HeldItem>) -> Option<String> {
    let it = item?;
    if it.group.is_some_and(|g| g != "Weapons") {
        return None;
    }
    let shape = weapon_shape(it.template)?;
    let m = it.material.filter(|m| m.fract() == 0.0 && *m >= 0.0 && *m <= 9.0).unwrap_or(0.0) as i32;
    Some(format!("{shape}{m}"))
}

/// The rig's state of the hands (layeredHands' input).
#[derive(Clone, Copy, Debug, Default)]
pub struct HandsIn<'a> {
    pub held_weapon: Option<HeldItem<'a>>,
    pub pair_right: Option<HeldItem<'a>>,
    pub pair_left: Option<HeldItem<'a>>,
    pub pair_strike: Option<&'a str>,
    pub cast_element: Option<i32>,
    pub spell_hand: bool,
    pub sheathed: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Hands {
    pub weapon: Option<String>,
    pub offhand: Option<String>,
    /// A pair's hand whose blow is in flight; `paired` says the hands hold a pair.
    pub strike: Option<String>,
    pub paired: bool,
    pub cast: Option<i32>,
    pub spell_hand: bool,
    pub sheathed: bool,
}

pub fn layered_hands(s: &HandsIn) -> Hands {
    let mut h = Hands { cast: s.cast_element, spell_hand: s.spell_hand, sheathed: s.sheathed, ..Default::default() };
    if s.pair_right.is_some() && s.pair_left.is_some() {
        h.paired = true;
        h.weapon = layered_weapon_of(s.pair_right.as_ref());
        h.offhand = layered_weapon_of(s.pair_left.as_ref());
        h.strike = s.pair_strike.map(str::to_string);
    } else {
        h.weapon = layered_weapon_of(s.held_weapon.as_ref());
    }
    h
}

fn head(code: &str) -> &str {
    &code[..code.len().min(2)]
}

pub fn is_bow_code(code: &str) -> bool {
    matches!(head(code), "sb" | "lb")
}

/// What one table's sprite shows in the hands: Some("0") nothing, Some(code) a weapon, None the art as drawn.
pub fn weapon_shown_for(table: &str, held: Option<&str>, spell_hand: bool) -> Option<String> {
    let held = held.filter(|h| !h.is_empty());
    let zero = || Some("0".to_string());
    match table {
        "AttackSpell" | "IdleSpell" | "MoveSpell" => match held {
            Some(h) if spell_hand && !is_bow_code(h) => Some(h.to_string()),
            _ => zero(),
        },
        "AttackRanged" => None,
        "IdleRanged" | "MoveRanged" => match held {
            Some(h) if is_bow_code(h) => Some(h.to_string()),
            _ => zero(),
        },
        "IdleMelee" | "MoveMelee" | "AttackMelee" => match held {
            Some(h) if !is_bow_code(h) => Some(h.to_string()),
            _ => zero(),
        },
        _ => zero(),
    }
}

pub const SWING_THRUST: [i32; 6] = [4, 4, 2, 2, 2, 4];
pub const SWING_SLASH: [i32; 6] = [4, 2, 3, 3, 4, 4];
pub const SWING_CHOP: [i32; 6] = [0, 1, 2, 3, 4, 5];
const THRUSTS: [&str; 4] = ["dg", "tn", "ss", "wk"];
const SLASHES: [&str; 4] = ["ls", "bs", "sa", "kt"];
pub const STRIKE_SHORT: f64 = 0.45;
/// Screen x of the body's facing, per view (0 front .. 4 back).
pub const FACING_X: [f64; 5] = [0.0, -0.707, -1.0, -0.707, 0.0];
const BOW_SIDE_X: [f64; 5] = [1.0, 0.707, 0.0, -0.707, -1.0];

fn line_of(fr: &RigFrame) -> [f64; 4] {
    fr.w.unwrap_or([fr.q[0], fr.q[1], fr.t[0], fr.t[1]])
}

/// A thrust's strike, and any strike whose hammer line points at the camera, along the arms: the swing's frame 2's
/// rig as drawWeapon reads one; None for any other frame or weapon.
pub fn thrust_rig_of(fr: Option<&RigFrame>, code: Option<&str>, view: i32, frame: i32, len: f64) -> Option<RigFrame> {
    let fr = fr?;
    if frame != 2 {
        return None;
    }
    let [qx, qy, tx, ty] = line_of(fr);
    let code = code.unwrap_or("");
    let thrust = THRUSTS.contains(&head(code));
    let d0 = hypot(&[tx - qx, ty - qy]);
    let d0 = if d0 == 0.0 { 1.0 } else { d0 };
    if !thrust && d0 >= STRIKE_SHORT * len {
        return None;
    }
    if !thrust && view == 3 {
        return Some(RigFrame {
            w: Some([qx, qy, qx + ((tx - qx) / d0) * STRIKE_SHORT * len, qy + ((ty - qy) / d0) * STRIKE_SHORT * len]),
            d: fr.d.clone(),
            side: fr.side,
            ..Default::default()
        });
    }
    let [gx, gy, ax, ay] = line_of(fr);
    let dd = hypot(&[ax - gx, ay - gy]);
    let dd = if dd == 0.0 { 1.0 } else { dd };
    let v = view.clamp(0, 4) as usize;
    let fx = FACING_X[v];
    let (ux, uy) = if fx != 0.0 { (fx.signum(), 0.12) } else { ((ax - gx) / dd, (ay - gy) / dd) };
    let k = if fx != 0.0 { fx.abs() } else { 0.35 };
    let n = hypot(&[ux, uy]);
    let l = len * k;
    let [lo, hi] = rig().span;
    let blade = if v == 4 {
        'x'
    } else if v == 3 {
        'b'
    } else {
        'f'
    };
    let c = if !thrust {
        'x'
    } else if blade == 'x' {
        'b'
    } else {
        blade
    };
    let (ex, ey) = (gx + (ux / n) * l, gy + (uy / n) * l);
    let d: String = std::iter::repeat_n(c, (-lo - 3) as usize)
        .chain("bbb".chars())
        .chain(std::iter::repeat_n(blade, (hi + 1) as usize))
        .collect();
    Some(RigFrame { w: Some([gx, gy, ex, ey]), d, side: fr.side, ..Default::default() })
}

/// "thrust", "slash" or "chop": a short blade's and a bare fist's thrust, a long blade's slash, else the chop.
pub fn swing_kind_of(code: Option<&str>) -> &'static str {
    let h = head(code.unwrap_or("0"));
    if THRUSTS.contains(&h) || h == "0" {
        "thrust"
    } else if SLASHES.contains(&h) {
        "slash"
    } else {
        "chop"
    }
}

/// The cut a weapon code swings; `back` plays it reversed.
pub fn swing_cut_of(code: Option<&str>, back: bool) -> Vec<i32> {
    let mut cut = match swing_kind_of(code) {
        "thrust" => SWING_THRUST.to_vec(),
        "slash" => SWING_SLASH.to_vec(),
        _ => SWING_CHOP.to_vec(),
    };
    if back {
        cut.reverse();
    }
    cut
}

/// A frame the hammer hid an arm in is drawn as another: bare, its mirror twin; armed, the walk's next frame.
pub fn bare_twin(frame: &str) -> Option<&'static str> {
    (frame == "0-2").then_some("0-0")
}
pub fn armed_twin(frame: &str) -> Option<&'static str> {
    (frame == "0-2").then_some("0-3")
}
pub const GUN_FIRE_FRAME: i32 = 3;
pub fn is_gun_code(code: &str) -> bool {
    code.starts_with("tl") || code.starts_with("pt")
}

fn family_index(top: &str) -> usize {
    let name = match top {
        "c" => "chain",
        "p" => "plate",
        _ => "leather",
    };
    rig().families.iter().position(|f| f == name).unwrap_or(0)
}

/// One frame's rig in the chest's family ('l', 'c' or 'p'), or None where the art holds no hammer.
pub fn weapon_rig_of(body: &str, rf: &str, top: &str) -> Option<&'static RigFrame> {
    rig_body(body)?.frames.get(rf)?.get(family_index(top))?.as_ref()
}

pub fn weapon_span() -> [i32; 2] {
    rig().span
}

const OFF_GUARD: i32 = 3;

/// A pair's other weapon's rig in a frame, or None.
pub fn off_rig_of(fr: Option<&RigFrame>) -> Option<RigFrame> {
    let fr = fr?;
    let (line, blade) = fr.off?;
    let [lo, hi] = rig().span;
    let d: String = std::iter::repeat_n('b', (-lo + OFF_GUARD) as usize)
        .chain(std::iter::repeat_n(blade, (hi + 1 - OFF_GUARD) as usize))
        .collect();
    Some(RigFrame { w: Some(line), d, side: fr.side, cv: fr.cv, raw_depth: true, ..Default::default() })
}

/// An RGBA image drawn into in place (row 0 the top: a composed picture).
#[derive(Clone, Debug, PartialEq)]
pub struct Canvas {
    pub width: usize,
    pub height: usize,
    pub data: Vec<u8>,
}

/// Clear the hammer from a composed picture in place: each hammer px takes its edge's side (open air or the body),
/// and a body px the rig's copy (`fill`) or its own source (`from`), else the smooth blend round it.
pub fn remove_weapon(out: &mut Canvas, mask: &[u8], fill: Option<[f64; 3]>, from: Option<&[i32]>) {
    let (w, h) = (out.width as i64, out.height as i64);
    let n = (w * h) as usize;
    let d = &mut out.data;
    let mut side = vec![-1i8; n];
    let mut queue: Vec<usize> = Vec::with_capacity(n);
    for i in 0..n {
        if mask[i] == 0 {
            continue;
        }
        let (x, y) = (i as i64 % w, i as i64 / w);
        let (mut body, mut air) = (0, 0);
        for dy in -1..=1 {
            for dx in -1..=1 {
                let (xx, yy) = (x + dx, y + dy);
                if xx >= 0 && yy >= 0 && xx < w && yy < h {
                    let j = (yy * w + xx) as usize;
                    if mask[j] == 0 {
                        if d[j * 4 + 3] != 0 {
                            body += 1;
                        } else {
                            air += 1;
                        }
                    }
                }
            }
        }
        if body + air > 0 {
            side[i] = i8::from(body > air);
            queue.push(i);
        }
    }
    let mut qh = 0;
    while qh < queue.len() {
        let i = queue[qh];
        qh += 1;
        let (x, y) = (i as i64 % w, i as i64 / w);
        for dy in -1..=1 {
            for dx in -1..=1 {
                let (xx, yy) = (x + dx, y + dy);
                if (dx != 0 || dy != 0) && xx >= 0 && yy >= 0 && xx < w && yy < h {
                    let j = (yy * w + xx) as usize;
                    if mask[j] != 0 && side[j] < 0 {
                        side[j] = side[i];
                        queue.push(j);
                    }
                }
            }
        }
    }
    let mut smooth = Vec::new();
    for i in 0..n {
        if mask[i] == 0 {
            continue;
        }
        let own = from.map_or(-1, |f| f[i] as i64);
        if side[i] != 1 || own == -2 {
            d[i * 4..i * 4 + 4].fill(0);
            continue;
        }
        let (x, y) = (i as i64 % w, i as i64 / w);
        let known = |d: &[u8], j: usize| mask[j] == 0 && d[j * 4 + 3] > 0;
        let (cx, cy) = match fill {
            Some(c) => (if c[0] != 0.0 { (2.0 * c[1]) as i64 - x } else { x + c[1] as i64 }, y + c[2] as i64),
            None => (-1, -1),
        };
        let j = if own >= 0 && known(d, own as usize) {
            own
        } else if fill.is_some() && cx >= 0 && cy >= 0 && cx < w && cy < h {
            cy * w + cx
        } else {
            -1
        };
        if j >= 0 && known(d, j as usize) {
            let j = j as usize;
            d[i * 4] = d[j * 4];
            d[i * 4 + 1] = d[j * 4 + 1];
            d[i * 4 + 2] = d[j * 4 + 2];
        } else {
            smooth.push(i);
            d[i * 4..i * 4 + 3].fill(0);
        }
        d[i * 4 + 3] = 255;
    }
    if !smooth.is_empty() {
        blend(d, w as usize, h as usize, mask, &smooth);
    }
    if let Some(c) = fill.filter(|c| c[0] == 1.0) {
        mirror_hole(d, w, h, mask, c);
    }
}

fn blend(d: &mut [u8], w: usize, h: usize, mask: &[u8], px: &[usize]) {
    let m = px.len();
    let mut nb = vec![-1i64; m * 4];
    let mut next = vec![0f32; m * 3];
    let mut in_hole = vec![-1i64; w * h];
    for (k, &p) in px.iter().enumerate() {
        in_hole[p] = k as i64;
    }
    for k in 0..m {
        let i = px[k];
        let (x, y) = (i % w, i / w);
        let mut c = 0;
        if x + 1 < w {
            nb[k * 4 + c] = (i + 1) as i64;
            c += 1;
        }
        if x > 0 {
            nb[k * 4 + c] = i as i64 - 1;
            c += 1;
        }
        if y + 1 < h {
            nb[k * 4 + c] = (i + w) as i64;
            c += 1;
        }
        if y > 0 {
            nb[k * 4 + c] = i as i64 - w as i64;
        }
    }
    for j in nb.iter_mut() {
        if *j >= 0 && in_hole[*j as usize] < 0 && d[*j as usize * 4 + 3] == 0 {
            *j = -1;
        }
    }
    let _ = mask;
    for _ in 0..40 {
        for k in 0..m {
            let (mut r, mut g, mut b, mut c) = (0.0f64, 0.0f64, 0.0f64, 0u32);
            for e in 0..4 {
                let j = nb[k * 4 + e];
                if j < 0 {
                    continue;
                }
                let j = j as usize;
                r += d[j * 4] as f64;
                g += d[j * 4 + 1] as f64;
                b += d[j * 4 + 2] as f64;
                c += 1;
            }
            if c > 0 {
                next[k * 3] = (r / c as f64) as f32;
                next[k * 3 + 1] = (g / c as f64) as f32;
                next[k * 3 + 2] = (b / c as f64) as f32;
            }
        }
        for k in 0..m {
            let i = px[k] * 4;
            d[i] = next[k * 3] as u8;
            d[i + 1] = next[k * 3 + 1] as u8;
            d[i + 2] = next[k * 3 + 2] as u8;
        }
    }
}

fn neighbours(i: usize, w: i64, h: i64) -> impl Iterator<Item = usize> {
    let (x, y) = (i as i64 % w, i as i64 / w);
    (-1..=1i64).flat_map(move |dy| {
        (-1..=1i64).filter_map(move |dx| {
            let (xx, yy) = (x + dx, y + dy);
            ((dx != 0 || dy != 0) && xx >= 0 && yy >= 0 && xx < w && yy < h).then_some((yy * w + xx) as usize)
        })
    })
}

fn mirror_hole(d: &mut [u8], w: i64, h: i64, mask: &[u8], c: [f64; 3]) {
    let n = (w * h) as usize;
    for i in 0..n {
        if mask[i] == 0 {
            continue;
        }
        let (x, y) = (i as i64 % w, i as i64 / w);
        let (xx, yy) = ((2.0 * c[1]) as i64 - x, y + c[2] as i64);
        if xx < 0 || yy < 0 || xx >= w || yy >= h {
            continue;
        }
        let j = (yy * w + xx) as usize;
        if mask[j] != 0 {
            continue;
        }
        for k in 0..4 {
            d[i * 4 + k] = d[j * 4 + k];
        }
    }
    let mut held = vec![0u8; n];
    let mut queue = Vec::new();
    for i in 0..n {
        if mask[i] != 0 && d[i * 4 + 3] != 0 {
            for j in neighbours(i, w, h) {
                if held[i] == 0 && mask[j] == 0 && d[j * 4 + 3] != 0 {
                    held[i] = 1;
                    queue.push(i);
                }
            }
        }
    }
    while let Some(i) = queue.pop() {
        for j in neighbours(i, w, h) {
            if mask[j] != 0 && d[j * 4 + 3] != 0 && held[j] == 0 {
                held[j] = 1;
                queue.push(j);
            }
        }
    }
    for i in 0..n {
        if mask[i] != 0 && held[i] == 0 {
            d[i * 4 + 3] = 0;
        }
    }
}

// ---- the paper doll's picture held ----

fn pictured(shape: &str) -> bool {
    shape != "tl" && shape != "pt" && shape != "wh"
}

/// The item a weapon code's paper-doll picture is drawn for (loadHeldPicture's), or None (a gun, the art's own
/// hammer, no shape).
pub fn held_picture_item(code: &str) -> Option<(i32, i32)> {
    let shape = head(code);
    let t = template_of(shape)?;
    if !pictured(shape) {
        return None;
    }
    Some((t, code.get(2..).and_then(|m| m.parse::<f64>().ok()).unwrap_or(0.0) as i32))
}

/// heldImage: the katana's flat picture is the record before the pack's.
pub fn held_image_record(template: i32, record: i32) -> i32 {
    if template == 121 {
        record - 1
    } else {
        record
    }
}

fn opaque_at(img: &Picture, x: f64, y: f64) -> bool {
    let (xx, yy) = (js_round(x), js_round(y));
    xx >= 0.0
        && yy >= 0.0
        && xx < img.width as f64
        && yy < img.height as f64
        && img.colors[(yy as usize * img.width + xx as usize) * 4 + 3] > 127
}

fn gaps_of(on: &[u8]) -> Vec<[usize; 2]> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < on.len() {
        if on[i] != 0 {
            i += 1;
            continue;
        }
        let mut j = i;
        while j < on.len() && on[j] == 0 {
            j += 1;
        }
        if i > 0 && j < on.len() {
            out.push([i, j]);
        }
        i = j;
    }
    out
}

fn longest_gap(on: &[u8]) -> Option<[usize; 2]> {
    gaps_of(on).into_iter().fold(None, |best, g| match best {
        Some(b) if g[1] - g[0] <= b[1] - b[0] => Some(b),
        _ => Some(g),
    })
}

const HAFT_NOTCH: usize = 6;

fn line_origin(ax: &Axis) -> (f64, f64) {
    (ax.mx + ax.rho * ax.nx, ax.my + ax.rho * ax.ny)
}

fn guard_end(img: &Picture, ax: &Axis, lx: f64, ly: f64, n: usize) -> Option<[usize; 2]> {
    let mut wide = vec![0.0f64; n];
    for y in 0..img.height {
        for x in 0..img.width {
            if img.colors[(y * img.width + x) * 4 + 3] <= 127 {
                continue;
            }
            let (fx, fy) = (x as f64 - lx, y as f64 - ly);
            let i = js_round(fx * ax.ux + fy * ax.uy - ax.s0);
            if i >= 0.0 && i < n as f64 {
                let i = i as usize;
                wide[i] = wide[i].max((fx * ax.rx + fy * ax.ry).abs());
            }
        }
    }
    let mut top = 0;
    for i in 1..n {
        if wide[i] > wide[top] {
            top = i;
        }
    }
    if !(wide[top] >= 2.0) {
        return None;
    }
    let (mut a, mut b) = (top, top);
    while a > 0 && wide[a - 1] >= wide[top] * 0.6 {
        a -= 1;
    }
    while b < n - 1 && wide[b + 1] >= wide[top] * 0.6 {
        b += 1;
    }
    Some(if (top as f64) < n as f64 / 2.0 { [a, a] } else { [b + 1, b + 1] })
}

/// A flail's chain split off its handle (heldChain).
#[derive(Clone, Debug, PartialEq)]
pub struct Chain {
    pub img: Picture,
    pub x: f64,
    pub y: f64,
    pub dx: f64,
    pub dy: f64,
    pub lead: f64,
    pub len: f64,
    pub half: f64,
}

/// A weapon picture held: its grip, the way to the head, the across, and its reach (heldPicture).
#[derive(Clone, Debug, PartialEq)]
pub struct HeldPicture {
    pub img: Picture,
    pub gx: f64,
    pub gy: f64,
    pub ux: f64,
    pub uy: f64,
    pub rx: f64,
    pub ry: f64,
    pub from: f64,
    pub to: f64,
    pub half: f64,
    pub bridge: Option<Picture>,
    pub handle: Option<Picture>,
    pub chain: Option<Chain>,
}

pub fn held_picture(img: &Picture) -> Option<HeldPicture> {
    let ax = weapon_picture_axis(img.width, img.height, &img.colors)?;
    let (lx, ly) = line_origin(&ax);
    let n = (ax.s1 - ax.s0).ceil() as usize + 1;
    let mut on = vec![0u8; n];
    for (i, o) in on.iter_mut().enumerate() {
        let s = ax.s0 + i as f64;
        for r in [-1.5, -1.0, -0.5, 0.0, 0.5, 1.0, 1.5] {
            if opaque_at(img, lx + ax.ux * s + ax.rx * r, ly + ax.uy * s + ax.ry * r) {
                *o = 1;
                break;
            }
        }
    }
    let mut gap = longest_gap(&on);
    if gap.is_none_or(|g| g[1] - g[0] < 2) {
        gap = guard_end(img, &ax, lx, ly, n);
    }
    let gap = gap?;
    let up = n - gap[1] >= gap[0];
    let sg = ax.s0 + if up { gap[1] } else { gap[0] } as f64;
    let dir = if up { 1.0 } else { -1.0 };
    let (ux, uy) = (ax.ux * dir, ax.uy * dir);
    let (gx, gy) = (lx + ax.ux * sg, ly + ax.uy * sg);
    let (mut rx, mut ry) = (ax.rx, ax.ry);
    let (mut heavy, mut half, mut from, mut to) = (0.0, 0.0f64, 0.0f64, 0.0f64);
    for y in 0..img.height {
        for x in 0..img.width {
            if img.colors[(y * img.width + x) * 4 + 3] <= 127 {
                continue;
            }
            let (fx, fy) = (x as f64 - gx, y as f64 - gy);
            let s = fx * ux + fy * uy;
            let r = fx * rx + fy * ry;
            from = from.min(s);
            to = to.max(s);
            half = half.max(r.abs());
            if s > 0.0 {
                heavy += r * s;
            }
        }
    }
    if heavy < 0.0 {
        rx = -rx;
        ry = -ry;
    }
    let bridge = if gap[1] > gap[0] { bridge_gap(img, &ax, lx, ly, gap, up) } else { None };
    let mut pic: Option<Picture> = None;
    for g in gaps_of(&on) {
        if g[1] - g[0] > HAFT_NOTCH || (if up { g[0] < gap[1] } else { g[1] > gap[0] }) {
            continue;
        }
        let Some(b) = bridge_gap(img, &ax, lx, ly, g, up) else { continue };
        let p = pic.get_or_insert_with(|| img.clone());
        let mut i = 3;
        while i < b.colors.len() {
            if b.colors[i] > 127 && p.colors[i] <= 127 {
                p.colors[i - 3..=i].copy_from_slice(&b.colors[i - 3..=i]);
            }
            i += 4;
        }
    }
    Some(HeldPicture {
        img: pic.unwrap_or_else(|| img.clone()),
        gx,
        gy,
        ux,
        uy,
        rx,
        ry,
        from: from - 1.0,
        to: to + 1.0,
        half: half + 1.0,
        bridge,
        handle: None,
        chain: None,
    })
}

fn bridge_gap(img: &Picture, ax: &Axis, lx: f64, ly: f64, gap: [usize; 2], up: bool) -> Option<Picture> {
    let e = ax.s0 + if up { gap[0] as f64 - 1.0 } else { gap[1] as f64 };
    let at = |r: f64| (lx + ax.ux * e + ax.rx * r, ly + ax.uy * e + ax.ry * r);
    let r0 = [0.0, -0.5, 0.5, -1.0, 1.0, -1.5, 1.5].into_iter().find(|&r| {
        let (x, y) = at(r);
        opaque_at(img, x, y)
    })?;
    let (mut lo, mut hi) = (r0, r0);
    while lo > r0 - 2.0 && {
        let (x, y) = at(lo - 0.5);
        opaque_at(img, x, y)
    } {
        lo -= 0.5;
    }
    while hi < r0 + 2.0 && {
        let (x, y) = at(hi + 0.5);
        opaque_at(img, x, y)
    } {
        hi += 0.5;
    }
    let mut colors = vec![0u8; img.colors.len()];
    let a = ax.s0 + gap[0] as f64 - 1.0;
    let b = ax.s0 + gap[1] as f64;
    for y in 0..img.height {
        for x in 0..img.width {
            let (fx, fy) = (x as f64 - lx, y as f64 - ly);
            let s = fx * ax.ux + fy * ax.uy;
            let r = fx * ax.rx + fy * ax.ry;
            if s <= a + 0.5 || s >= b - 0.5 || r < lo - 0.5 || r > hi + 0.5 {
                continue;
            }
            let (px, py) = at(lo.max(hi.min(r)));
            let q = ((js_round(py) as i64 * img.width as i64 + js_round(px) as i64) * 4) as usize;
            let o = (y * img.width + x) * 4;
            colors[o..o + 4].copy_from_slice(&img.colors[q..q + 4]);
        }
    }
    Some(Picture { width: img.width, height: img.height, colors })
}

/// A flail's picture held: its chain and ball split off the handle and hung from its head end.
pub fn held_chain(p: HeldPicture) -> HeldPicture {
    let img = &p.img;
    let mut chain = img.colors.clone();
    let mut handle = img.colors.clone();
    let (mut top, mut n, mut cx, mut cy) = (f64::NEG_INFINITY, 0usize, 0.0, 0.0);
    for y in 0..img.height {
        for x in 0..img.width {
            let i = (y * img.width + x) * 4;
            if img.colors[i + 3] <= 127 {
                chain[i + 3] = 0;
                continue;
            }
            let (fx, fy) = (x as f64 - p.gx, y as f64 - p.gy);
            let s = fx * p.ux + fy * p.uy;
            let r = fx * p.rx + fy * p.ry;
            if r.abs() > 3.0 && s > 0.0 {
                handle[i + 3] = 0;
                n += 1;
                cx += x as f64;
                cy += y as f64;
            } else {
                chain[i + 3] = 0;
                if s > top {
                    top = s;
                }
            }
        }
    }
    if n < 8 || !(top > 0.0) {
        return p;
    }
    let (x, y) = (p.gx + p.ux * top, p.gy + p.uy * top);
    let (mcx, mcy) = (cx / n as f64, cy / n as f64);
    let dd = hypot(&[mcx - x, mcy - y]);
    let dd = if dd == 0.0 { 1.0 } else { dd };
    let (dx, dy) = ((mcx - x) / dd, (mcy - y) / dd);
    let (mut len, mut half, mut near) = (0.0f64, 0.0f64, f64::INFINITY);
    for py in 0..img.height {
        for px in 0..img.width {
            let j = (py * img.width + px) * 4;
            if chain[j + 3] <= 127 {
                continue;
            }
            let (fx, fy) = (px as f64 - x, py as f64 - y);
            let a = fx * dx + fy * dy;
            if a < 0.0 {
                chain[j + 3] = 0;
                handle[j + 3] = img.colors[j + 3];
                continue;
            }
            len = len.max(a);
            near = near.min(a);
            half = half.max((fx * dy - fy * dx).abs());
        }
    }
    let lead = if near.is_finite() { (near - 0.5).max(0.0) } else { 0.0 };
    let pic = |colors| Picture { width: img.width, height: img.height, colors };
    let chain = Chain { img: pic(chain), x, y, dx, dy, lead, len: len + 1.0 - lead, half: half + 1.0 };
    HeldPicture { handle: Some(pic(handle)), chain: Some(chain), ..p }
}

fn line_is_thick(img: &Picture, ax: &Axis) -> bool {
    let (lx, ly) = line_origin(ax);
    let (mut on, mut near) = (0usize, 0usize);
    for y in 0..img.height {
        for x in 0..img.width {
            if img.colors[(y * img.width + x) * 4 + 3] <= 127 {
                continue;
            }
            let r = ((x as f64 - lx) * ax.rx + (y as f64 - ly) * ax.ry).abs();
            if r <= 1.5 {
                on += 1;
            } else if r <= 4.0 {
                near += 1;
            }
        }
    }
    near as f64 >= on as f64 * 0.6
}

fn off_line(img: &Picture, ax: &Axis) -> Picture {
    let (lx, ly) = line_origin(ax);
    let mut colors = img.colors.clone();
    for y in 0..img.height {
        for x in 0..img.width {
            if ((x as f64 - lx) * ax.rx + (y as f64 - ly) * ax.ry).abs() <= 4.0 {
                colors[(y * img.width + x) * 4 + 3] = 0;
            }
        }
    }
    Picture { width: img.width, height: img.height, colors }
}

/// A bow picture held (heldBow): the string its long axis, the grip the gap in the limb.
#[derive(Clone, Debug, PartialEq)]
pub struct HeldBow {
    pub img: Picture,
    pub gx: f64,
    pub gy: f64,
    pub ux: f64,
    pub uy: f64,
    pub rx: f64,
    pub ry: f64,
    pub long: f64,
    pub reach: f64,
    pub back: f64,
}

pub fn held_bow(img: &Picture) -> Option<HeldBow> {
    let mut ax = weapon_picture_axis(img.width, img.height, &img.colors)?;
    if line_is_thick(img, &ax) {
        let o = off_line(img, &ax);
        if let Some(a) = weapon_picture_axis(o.width, o.height, &o.colors) {
            ax = a;
        }
    }
    let (lx, ly) = line_origin(&ax);
    let n = (ax.s1 - ax.s0).ceil() as usize + 1;
    let mut limb = vec![f64::NAN; n];
    let mut side = 0.0;
    let opaque = |x: usize, y: usize| img.colors[(y * img.width + x) * 4 + 3] > 127;
    for y in 0..img.height {
        for x in 0..img.width {
            if !opaque(x, y) {
                continue;
            }
            let r = (x as f64 - lx) * ax.rx + (y as f64 - ly) * ax.ry;
            if r.abs() > 2.5 {
                side += r;
            }
        }
    }
    let sgn = if side < 0.0 { -1.0 } else { 1.0 };
    for y in 0..img.height {
        for x in 0..img.width {
            if !opaque(x, y) {
                continue;
            }
            let (fx, fy) = (x as f64 - lx, y as f64 - ly);
            let s = fx * ax.ux + fy * ax.uy;
            let r = (fx * ax.rx + fy * ax.ry) * sgn;
            let i = js_round(s - ax.s0);
            if r > 2.5 && i >= 0.0 && i < n as f64 && !(limb[i as usize] >= r) {
                limb[i as usize] = r;
            }
        }
    }
    let on: Vec<u8> = limb.iter().map(|v| u8::from(!v.is_nan())).collect();
    let gap = longest_gap(&on)?;
    let sg = ax.s0 + (gap[0] + gap[1]) as f64 / 2.0;
    let rg = (limb[gap[0] - 1] + limb[gap[1]]) / 2.0;
    let (rx, ry) = (ax.rx * sgn, ax.ry * sgn);
    let from = ax.s0 - sg - 1.0;
    let to = ax.s1 - sg + 1.0;
    Some(HeldBow {
        img: img.clone(),
        gx: lx + ax.ux * sg + rx * rg,
        gy: ly + ax.uy * sg + ry * rg,
        ux: ax.ux,
        uy: ax.uy,
        rx,
        ry,
        long: if to >= -from { 1.0 } else { -1.0 },
        reach: to.max(-from),
        back: rg + 1.0,
    })
}

/// What heldPictureOf answers for a code: a bow's picture, or a weapon's (a flail's with its chain split).
#[derive(Clone, Debug, PartialEq)]
pub enum Held {
    Weapon(HeldPicture),
    Bow(HeldBow),
}

/// heldPictureOf's pure half: the loaded picture held as its code draws it.
pub fn held_of(code: &str, img: &Picture) -> Option<Held> {
    if is_bow_code(code) {
        return held_bow(img).map(Held::Bow);
    }
    let p = held_picture(img)?;
    Some(Held::Weapon(if matches!(head(code), "fl" | "lf") { held_chain(p) } else { p }))
}

// ---- drawing one ----

type Rgb = [f64; 3];

fn ramp(a: [f64; 3], b: [f64; 3]) -> Vec<Rgb> {
    (0..16)
        .map(|i| {
            let mut c = [0.0; 3];
            for k in 0..3 {
                c[k] = js_round(a[k] + ((b[k] - a[k]) * i as f64) / 15.0);
            }
            c
        })
        .collect()
}

struct Palette {
    metals: Vec<Vec<Rgb>>,
    wood: Vec<Rgb>,
    grip: Vec<Rgb>,
    gold: Vec<Rgb>,
    bow_wood: Vec<Rgb>,
    l3: [f64; 3],
    h3: [f64; 3],
}

fn palette() -> &'static Palette {
    static P: OnceLock<Palette> = OnceLock::new();
    P.get_or_init(|| {
        let r = |name: &str| -> Vec<Rgb> {
            rig().ramps[name].iter().map(|c| [c[0] as f64, c[1] as f64, c[2] as f64]).collect()
        };
        let norm = |v: [f64; 3]| {
            let l = hypot(&v);
            [v[0] / l, v[1] / l, v[2] / l]
        };
        let l3 = norm([-0.5, -0.7, 0.6]);
        Palette {
            metals: vec![
                r("iron"),
                r("steel"),
                ramp([62.0, 64.0, 72.0], [250.0, 250.0, 255.0]),
                ramp([58.0, 56.0, 24.0], [248.0, 240.0, 168.0]),
                ramp([66.0, 38.0, 14.0], [252.0, 196.0, 112.0]),
                r("mithril"),
                r("adamantium"),
                r("ebony"),
                r("orcish"),
                r("daedric"),
            ],
            wood: ramp([34.0, 20.0, 10.0], [196.0, 146.0, 92.0]),
            grip: ramp([18.0, 12.0, 9.0], [118.0, 84.0, 58.0]),
            gold: ramp([64.0, 42.0, 6.0], [255.0, 228.0, 120.0]),
            bow_wood: ramp([30.0, 20.0, 9.0], [124.0, 78.0, 44.0]),
            l3,
            h3: norm([l3[0], l3[1], l3[2] + 1.0]),
        }
    })
}

fn metal_ramp(metal: i32) -> &'static [Rgb] {
    let p = palette();
    usize::try_from(metal).ok().and_then(|m| p.metals.get(m)).unwrap_or(&p.metals[0])
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Kind {
    Rod,
    Blade,
    Block,
    Ball,
}
#[derive(Clone, Copy, PartialEq, Debug)]
enum Mat {
    Metal,
    Grip,
    Gold,
    Wood,
    String,
}

#[derive(Clone, Copy, Debug)]
struct Part {
    from: f64,
    to: f64,
    w0: f64,
    w1: f64,
    mat: Mat,
    kind: Kind,
    curve: f64,
    side: f64,
    axe: f64,
    links: bool,
    r: Option<f64>,
    spikes: bool,
}

fn p(from: f64, to: f64, w0: f64, w1: f64, mat: Mat, kind: Kind) -> Part {
    Part { from, to, w0, w1, mat, kind, curve: 0.0, side: 0.0, axe: 0.0, links: false, r: None, spikes: false }
}

fn sword(blade: f64, width: f64, guard: f64, grip: f64, curve: f64, round: bool, pommel: bool) -> Vec<Part> {
    let mut v = Vec::new();
    if pommel {
        v.push(p(-grip - 3.5, -grip, 2.6, 2.6, Mat::Metal, Kind::Ball));
    }
    v.push(p(-grip, 0.0, 2.0, 2.0, Mat::Grip, Kind::Rod));
    v.push(if round {
        p(0.0, 1.8, guard, guard, Mat::Gold, Kind::Block)
    } else {
        p(0.0, 2.4, guard, guard, Mat::Metal, Kind::Rod)
    });
    v.push(Part { curve, ..p(1.8, blade * 0.8, width, width * 0.85, Mat::Metal, Kind::Blade) });
    v.push(Part { curve, ..p(blade * 0.8, blade, width * 0.85, 0.2, Mat::Metal, Kind::Blade) });
    v
}

fn shape_parts(shape: &str) -> Option<Vec<Part>> {
    use Kind::*;
    use Mat::*;
    let axe = |pt: Part, a: f64| Part { axe: a, ..pt };
    Some(match shape {
        "dg" => sword(28.0, 2.8, 5.5, 10.0, 0.0, false, true),
        "tn" => sword(30.0, 2.5, 4.0, 11.0, 1.5, true, false),
        "ss" => sword(52.0, 3.2, 8.0, 11.0, 0.0, false, true),
        "wk" => sword(52.0, 2.8, 4.2, 14.0, 2.5, true, false),
        "bs" => sword(72.0, 4.2, 11.0, 12.0, 0.0, false, true),
        "sa" => sword(70.0, 3.1, 7.5, 12.0, 5.0, false, true),
        "ls" => sword(84.0, 3.5, 12.0, 15.0, 0.0, false, true),
        "kt" => sword(72.0, 2.9, 4.8, 22.0, 3.5, true, false),
        "cm" => sword(106.0, 4.2, 17.0, 24.0, 0.0, false, true),
        "dk" => sword(92.0, 3.2, 5.4, 28.0, 4.0, true, false),
        "mc" => vec![
            p(-8.0, 42.0, 1.9, 1.9, Grip, Rod),
            p(42.0, 58.0, 5.5, 5.5, Metal, Block),
            p(44.0, 56.0, 9.0, 9.0, Metal, Blade),
            p(58.0, 62.0, 2.0, 0.8, Metal, Rod),
        ],
        "fl" => vec![
            p(-8.0, 28.0, 2.0, 2.0, Wood, Rod),
            Part { links: true, ..p(28.0, 44.0, 1.1, 1.1, Metal, Rod) },
            Part { r: Some(8.5), spikes: true, ..p(44.0, 62.0, 0.0, 0.0, Metal, Ball) },
        ],
        "lf" => vec![
            p(-6.0, 22.0, 1.7, 1.7, Wood, Rod),
            Part { links: true, ..p(22.0, 32.0, 0.9, 0.9, Metal, Rod) },
            Part { r: Some(6.5), spikes: true, ..p(32.0, 46.0, 0.0, 0.0, Metal, Ball) },
        ],
        "ba" => vec![
            p(-14.0, 66.0, 2.1, 2.1, Wood, Rod),
            axe(p(44.0, 66.0, 0.0, 15.0, Metal, Blade), 1.0),
            axe(p(44.0, 66.0, 0.0, 15.0, Metal, Blade), -1.0),
            p(66.0, 70.0, 2.0, 0.7, Metal, Rod),
        ],
        "wa" => vec![
            p(-16.0, 78.0, 2.2, 2.2, Wood, Rod),
            axe(p(50.0, 80.0, 0.0, 19.0, Metal, Blade), 1.0),
            Part { side: -1.0, ..p(58.0, 70.0, 4.5, 0.6, Metal, Block) },
            p(78.0, 84.0, 2.2, 0.4, Metal, Rod),
        ],
        "ha" => vec![p(-6.0, 40.0, 1.7, 1.7, Wood, Rod), axe(p(24.0, 40.0, 0.0, 11.0, Metal, Blade), 1.0)],
        "sf" => vec![
            p(-50.0, -46.0, 2.4, 2.4, Metal, Rod),
            p(-46.0, 86.0, 2.4, 2.4, Wood, Rod),
            p(86.0, 95.0, 4.0, 4.0, Metal, Ball),
        ],
        "tl" => vec![
            p(-26.0, -2.0, 3.8, 2.8, Wood, Block),
            p(-2.0, 9.0, 3.2, 3.2, Metal, Block),
            p(9.0, 66.0, 1.9, 1.9, Metal, Rod),
            p(63.0, 68.0, 2.5, 2.5, Metal, Rod),
        ],
        "pt" => vec![
            p(-10.0, 0.0, 3.2, 2.6, Wood, Block),
            p(0.0, 6.0, 3.0, 3.0, Metal, Block),
            p(6.0, 28.0, 1.7, 1.7, Metal, Rod),
            p(25.0, 29.0, 2.2, 2.2, Metal, Rod),
        ],
        _ => return None,
    })
}

const HAMMER_CM: f64 = 70.0;

fn bow_dims(shape: &str) -> [f64; 2] {
    if shape == "lb" {
        [1.0, 0.15]
    } else {
        [0.75, 0.11]
    }
}
const BOW_TURN: f64 = std::f64::consts::PI / 8.0;
const BOW_LEAN: f64 = std::f64::consts::PI / 15.0;

fn shade_of(n: [f64; 3]) -> usize {
    let p = palette();
    let diff = (n[0] * p.l3[0] + n[1] * p.l3[1] + n[2] * p.l3[2]).max(0.0);
    let spec = (n[0] * p.h3[0] + n[1] * p.h3[1] + n[2] * p.h3[2]).max(0.0).powf(14.0);
    js_round((0.18 + 0.82 * diff) * 13.0 + spec * 5.0).clamp(0.0, 15.0) as usize
}

fn colour_of(mat: Mat, metal: i32, n: [f64; 3]) -> Rgb {
    let k = shade_of(n);
    let p = palette();
    match mat {
        Mat::Gold => p.gold[k],
        Mat::Grip => p.grip[k],
        Mat::Wood if metal >= 2 => metal_ramp(metal)[k.saturating_sub(2)],
        Mat::Wood => p.wood[k],
        _ => metal_ramp(metal)[k],
    }
}

struct Px {
    ux: f64,
    uy: f64,
    nx: f64,
    ny: f64,
    min_s: f64,
}

fn sample(parts: &[Part], s: f64, v: f64, side: f64, px: &Px) -> Option<(Mat, [f64; 3])> {
    let mut hit = None;
    for p in parts {
        if p.kind == Kind::Ball {
            let r = p.r.unwrap_or(p.w0);
            let c = (p.from + p.to) / 2.0;
            let ds = s - c;
            let dd = hypot(&[ds, v]);
            let spike = p.spikes
                && dd <= r * 1.35
                && ((((v8math::atan2(v, ds) / (std::f64::consts::PI / 4.0)) % 1.0 + 1.0) % 1.0) - 0.5).abs() < 0.12;
            if dd > r && !spike {
                continue;
            }
            let q = (dd / r).min(1.0);
            let z = (1.0 - q * q).max(0.0).sqrt();
            hit = Some((p.mat, [(ds / r) * px.ux + (v / r) * px.nx, (ds / r) * px.uy + (v / r) * px.ny, z]));
            continue;
        }
        if p.axe != 0.0 {
            let vv = v * side * p.axe;
            let w = p.w1;
            let c = (p.from + p.to) / 2.0;
            let half = (p.to - p.from) / 2.0;
            if vv < 0.0 || vv > w {
                continue;
            }
            let hh = half * (0.3 + 0.7 * (vv / w).powf(1.2));
            let ds = s - c;
            let q = ds / hh.max(1e-6);
            if ds.abs() > hh || vv > w - 0.35 * w * (q * q) {
                continue;
            }
            let e = if vv > w * 0.82 { 0.7 } else { 0.35 };
            let t = e * p.axe * side;
            hit = Some((p.mat, [t * px.nx, t * px.ny, (1.0 - e * e).sqrt()]));
            continue;
        }
        let pad = ((px.min_s - (p.to - p.from)) / 2.0).max(0.0);
        if s < p.from - pad || s > p.to + pad {
            continue;
        }
        let a = ((s - p.from) / (p.to - p.from).max(1e-6)).clamp(0.0, 1.0);
        let mut hw = p.w0 + (p.w1 - p.w0) * a;
        let mut vv = v + if p.curve != 0.0 { side * p.curve * a * a } else { 0.0 };
        if p.side != 0.0 {
            let sv = vv * side * p.side;
            if sv < 0.0 || sv > hw {
                continue;
            }
            vv = sv - hw / 2.0;
            hw /= 2.0;
        } else if vv.abs() > hw {
            continue;
        }
        if p.links && (s / 1.6).floor() % 2.0 != 0.0 && vv.abs() > hw * 0.4 {
            continue;
        }
        let c = (vv / hw.max(0.3)).clamp(-1.0, 1.0);
        let n = match p.kind {
            Kind::Rod => {
                let z = (1.0 - c * c).sqrt();
                [c * px.nx, c * px.ny, z]
            }
            Kind::Blade => {
                let e = if c.abs() > 0.78 { 0.75 } else { 0.42 };
                let t = if c >= 0.0 { e } else { -e };
                [t * px.nx, t * px.ny, (1.0 - t * t).sqrt()]
            }
            _ => [0.18 * c * px.nx, 0.18 * c * px.ny, 0.98],
        };
        hit = Some((p.mat, n));
    }
    hit
}

/// The depth along the shaft, '?' settled to its nearest known neighbour ('f' with none), and the 4 px out of the
/// fist taking the shaft's side past them.
pub fn settle_depth(d: &str, lo: i32) -> String {
    let s: Vec<char> = d.chars().collect();
    let mut out = s.clone();
    for i in 0..out.len() {
        if out[i] != '?' {
            continue;
        }
        for k in 1..out.len() {
            let a = i.checked_sub(k).and_then(|j| s.get(j)).copied();
            let b = s.get(i + k).copied();
            if let Some(a) = a.filter(|&a| a != '?') {
                out[i] = a;
                break;
            }
            if let Some(b) = b.filter(|&b| b != '?') {
                out[i] = b;
                break;
            }
        }
        if out[i] == '?' {
            out[i] = 'f';
        }
    }
    let base = -lo;
    for t in 0..=4 {
        let from = (base + t + 1) as usize;
        let to = ((base + t + 6) as usize).min(out.len());
        if from < to && out[from..to].contains(&'f') {
            if let Some(c) = out.get_mut((base + t) as usize) {
                *c = 'f';
            }
        }
    }
    out.into_iter().collect()
}

fn depth_of(fr: &RigFrame) -> Vec<char> {
    if fr.raw_depth {
        fr.d.chars().collect()
    } else {
        settle_depth(&fr.d, rig().span[0]).chars().collect()
    }
}

/// The body's own art for drawWeapon: its bow tip to tip (px), the held picture and the body's px a centimetre,
/// an attack's frame, a flipped frame.
#[derive(Clone, Copy, Debug, Default)]
pub struct Art<'a> {
    pub bow: Option<f64>,
    pub pic: Option<&'a Held>,
    pub cm: f64,
    pub swing: bool,
    pub mirror: bool,
    pub frame: Option<i32>,
}

struct Line {
    qx: f64,
    qy: f64,
    ux: f64,
    uy: f64,
    nx: f64,
    ny: f64,
    along: f64,
    across: f64,
    side: f64,
}

/// Draw a weapon into a composed picture along a frame's shaft, in place.
pub fn draw_weapon(out: &mut Canvas, fr: &RigFrame, code: &str, len: f64, view: i32, art: &Art) {
    let shape = head(code);
    let metal = code.get(2..).and_then(|m| m.parse::<f64>().ok()).unwrap_or(0.0) as i32;
    let pic = if art.cm > 0.0 { art.pic } else { None };
    if shape == "wh" {
        return;
    }
    if is_bow_code(shape) {
        let Some(bow) = (if art.mirror { fr.bow_m.as_ref() } else { fr.bow.as_ref() }) else { return };
        let bow_px = art.bow.unwrap_or(70.0);
        match pic {
            Some(Held::Bow(b)) => draw_bow_picture(out, bow, b, view, bow_px * bow_dims(shape)[0]),
            Some(Held::Weapon(_)) => {}
            None => draw_bow(out, bow, shape, metal, view, bow_px),
        }
        return;
    }
    let (w, h) = (out.width, out.height);
    let [qx, qy, tx, ty] = line_of(fr);
    let dd = hypot(&[tx - qx, ty - qy]);
    let dd = if dd == 0.0 { 1.0 } else { dd };
    let (ux, uy) = ((tx - qx) / dd, (ty - qy) / dd);
    let (nx, ny) = (-uy, ux);
    let k = len / HAMMER_CM;
    let f = (dd / len).clamp(0.14, 1.0);
    let depth = depth_of(fr);
    let lo = rig().span[0];
    let depth_at = |proj: f64| -> char {
        let i = (js_round(proj) as i64 - lo as i64).clamp(0, depth.len() as i64 - 1);
        depth[i as usize]
    };
    let shown = |alpha: u8, proj: f64| {
        let c = depth_at(proj);
        c != 'x' && (alpha == 0 || c == 'f')
    };
    let px = Px { ux, uy, nx, ny, min_s: 1.1 / (k * f) };
    let side = if fr.side == 0.0 { 1.0 } else { fr.side };
    let wx = fr.wx.unwrap_or(1.0);
    let face = if shape == "fl" || shape == "lf" {
        if ny >= 0.0 {
            1.0
        } else {
            -1.0
        }
    } else {
        side
    };
    if let Some(Held::Weapon(pic)) = pic {
        let l = Line { qx, qy, ux, uy, nx, ny, along: art.cm * f, across: art.cm * wx, side: face };
        let was = out.data.clone();
        if let Some(b) = &pic.bridge {
            draw_picture(out, pic, &l, &|a, proj| a == 0 && shown(a, proj), b);
        }
        let img = if pic.chain.is_some() { pic.handle.as_ref().unwrap() } else { &pic.img };
        draw_picture(out, pic, &l, &shown, img);
        drop_specks(out, &was);
        if pic.chain.is_some() {
            let g = chain_way(fr.cv, (l.ux, l.uy), art.swing, art.frame);
            draw_chain(out, pic, &l, &shown, g);
        }
        return;
    }
    if pic.is_some() {
        return;
    }
    let Some(parts) = shape_parts(shape) else { return };
    let s_min = parts.iter().map(|p| p.from).fold(f64::INFINITY, f64::min);
    let s_max = parts.iter().map(|p| p.to).fold(f64::NEG_INFINITY, f64::max);
    let wide = 20.0 * k;
    let ends = [s_min, s_max].map(|sv| [qx + ux * sv * k * f, qy + uy * sv * k * f]);
    let bx = [
        ends[0][0].min(ends[1][0]) - wide,
        ends[0][1].min(ends[1][1]) - wide,
        ends[0][0].max(ends[1][0]) + wide,
        ends[0][1].max(ends[1][1]) + wide,
    ];
    let x0 = bx[0].floor().max(0.0) as i64;
    let x1 = bx[2].ceil().min(w as f64 - 1.0) as i64;
    let y0 = bx[1].floor().max(0.0) as i64;
    let y1 = bx[3].ceil().min(h as f64 - 1.0) as i64;
    let at = |x: f64, y: f64| {
        let (ex, ey) = (x - qx, y - qy);
        let proj = ex * ux + ey * uy;
        let s = proj / (k * f);
        let v = (ex * nx + ey * ny) / (k * wx);
        if s < s_min - 1.0 || s > s_max + 1.0 || v.abs() > 20.0 {
            return None;
        }
        sample(&parts, s, v, side, &px)
    };
    let d = &mut out.data;
    let mut drawn = vec![0u8; w * h];
    for y in y0..=y1 {
        for x in x0..=x1 {
            let (mut hits, mut r, mut g, mut b) = (0u32, 0.0, 0.0, 0.0);
            for sy in 0..3 {
                for sx in 0..3 {
                    let Some((mat, n)) = at(x as f64 + (sx as f64 + 0.5) / 3.0, y as f64 + (sy as f64 + 0.5) / 3.0)
                    else {
                        continue;
                    };
                    let c = if mat == Mat::String { [196.0, 190.0, 172.0] } else { colour_of(mat, metal, n) };
                    r += c[0];
                    g += c[1];
                    b += c[2];
                    hits += 1;
                }
            }
            if hits < 4 {
                continue;
            }
            let i = (y as usize * w + x as usize) * 4;
            let proj = (x as f64 + 0.5 - qx) * ux + (y as f64 + 0.5 - qy) * uy;
            if !shown(d[i + 3], proj) {
                continue;
            }
            d[i] = (r / hits as f64) as u8;
            d[i + 1] = (g / hits as f64) as u8;
            d[i + 2] = (b / hits as f64) as u8;
            d[i + 3] = 255;
            drawn[y as usize * w + x as usize] = 1;
        }
    }
    for y in y0..=y1 {
        for x in x0..=x1 {
            let (x, y) = (x as usize, y as usize);
            let j = y * w + x;
            if drawn[j] == 0 {
                continue;
            }
            let edge = x == 0
                || drawn[j - 1] == 0
                || x == w - 1
                || drawn[j + 1] == 0
                || y == 0
                || drawn[j - w] == 0
                || y == h - 1
                || drawn[j + w] == 0;
            if edge {
                let i = j * 4;
                for c in 0..3 {
                    d[i + c] = (d[i + c] as f64 * 0.72) as u8;
                }
            }
        }
    }
}

const BOW_THIN_R: i64 = 3;
const BOW_THIN_N: i64 = 16;
const BOW_PIECE: usize = 6;

/// The loose's own bow in a composed picture: its thin px in pieces of BOW_PIECE or more; 1 where the bow is.
pub fn art_bow_px(img: &Canvas) -> Vec<u8> {
    let (w, h) = (img.width as i64, img.height as i64);
    let d = &img.data;
    let on = |x: i64, y: i64| x >= 0 && y >= 0 && x < w && y < h && d[((y * w + x) * 4 + 3) as usize] > 0;
    let n = (w * h) as usize;
    let mut thin = vec![0u8; n];
    let mut out = vec![0u8; n];
    for y in 0..h {
        for x in 0..w {
            if !on(x, y) {
                continue;
            }
            let mut c = 0;
            for dy in -BOW_THIN_R..=BOW_THIN_R {
                for dx in -BOW_THIN_R..=BOW_THIN_R {
                    if on(x + dx, y + dy) {
                        c += 1;
                    }
                }
            }
            if c <= BOW_THIN_N {
                thin[(y * w + x) as usize] = 1;
            }
        }
    }
    let mut seen = vec![0u8; n];
    for i in 0..n {
        if thin[i] == 0 || seen[i] != 0 {
            continue;
        }
        let mut piece = vec![i];
        let mut st = vec![i];
        seen[i] = 1;
        while let Some(j) = st.pop() {
            for k in neighbours(j, w, h) {
                if thin[k] != 0 && seen[k] == 0 {
                    seen[k] = 1;
                    st.push(k);
                    piece.push(k);
                }
            }
        }
        if piece.len() >= BOW_PIECE {
            for k in piece {
                out[k] = 1;
            }
        }
    }
    out
}

/// The chest whose render a body's loose takes its bow from: the female in leather takes chain's.
pub fn loose_bow_from(body: &str, chest: &str) -> Option<&'static str> {
    (body == "female" && chest == "leather").then_some("chain")
}
const LOOSE_AIR_N: i64 = 20;

/// The loose's bow as `reference` draws it, in place, in open air. `ref_width` may be wider than `img`.
pub fn bow_from(img: &mut Canvas, reference: &Canvas) {
    let (w, h) = (img.width as i64, img.height as i64);
    let rw = reference.width as i64;
    let rd = &reference.data;
    let r_on = |x: i64, y: i64| x >= 0 && y >= 0 && x < w && y < h && rd[((y * rw + x) * 4 + 3) as usize] > 0;
    for y in 0..h {
        for x in 0..w {
            let i = ((y * w + x) * 4) as usize;
            let mine = img.data[i + 3] > 0;
            let theirs = r_on(x, y);
            if mine == theirs {
                continue;
            }
            let mut n = 0;
            for dy in -3..=3 {
                for dx in -3..=3 {
                    if r_on(x + dx, y + dy) {
                        n += 1;
                    }
                }
            }
            if n > LOOSE_AIR_N {
                continue;
            }
            if mine {
                img.data[i..i + 4].fill(0);
            } else {
                let k = ((y * rw + x) * 4) as usize;
                img.data[i..i + 4].copy_from_slice(&rd[k..k + 4]);
            }
        }
    }
}

/// A held picture's px alone in the air is put back as it `was`.
pub fn drop_specks(out: &mut Canvas, was: &[u8]) {
    let (w, h) = (out.width as i64, out.height as i64);
    let d = &mut out.data;
    let n = (w * h) as usize;
    let put: Vec<u8> = (0..n).map(|i| u8::from(d[i * 4..i * 4 + 4] != was[i * 4..i * 4 + 4])).collect();
    for y in 0..h {
        for x in 0..w {
            let i = (y * w + x) as usize;
            if put[i] == 0 {
                continue;
            }
            let near = neighbours(i, w, h).any(|j| put[j] != 0 || was[j * 4 + 3] != 0);
            if !near {
                let k = i * 4;
                d[k..k + 4].copy_from_slice(&was[k..k + 4]);
            }
        }
    }
}

fn spread_offs(spread: f64) -> Vec<f64> {
    if !(spread > 0.0) {
        return vec![0.0];
    }
    vec![0.0, -spread, spread, -spread / 2.0, spread / 2.0]
}

fn opaque_sums(img: &Picture) -> Vec<i32> {
    let (w, h) = (img.width, img.height);
    let ww = w + 1;
    let mut s = vec![0i32; ww * (h + 1)];
    for y in 0..h {
        let mut row = 0;
        for x in 0..w {
            if img.colors[(y * w + x) * 4 + 3] > 127 {
                row += 1;
            }
            s[(y + 1) * ww + x + 1] = s[y * ww + x + 1] + row;
        }
    }
    s
}

/// A map from a composed picture's point to the held picture's, keeping lines straight.
trait At {
    fn at(&self, x: f64, y: f64) -> (f64, f64);
}

fn empty_under(img: &Picture, sums: &[i32], x: f64, y: f64, at: &dyn At, spread: f64) -> bool {
    let p = at.at(x - spread, y);
    let (mut x0, mut x1, mut y0, mut y1) = (p.0, p.0, p.1, p.1);
    for q in [at.at(x + 1.0 + spread, y), at.at(x - spread, y + 1.0), at.at(x + 1.0 + spread, y + 1.0)] {
        if q.0 < x0 {
            x0 = q.0;
        } else if q.0 > x1 {
            x1 = q.0;
        }
        if q.1 < y0 {
            y0 = q.1;
        } else if q.1 > y1 {
            y1 = q.1;
        }
    }
    let xa = (x0.floor() - 1.0).max(0.0);
    let xb = (x1.ceil() + 1.0).min(img.width as f64 - 1.0);
    let ya = (y0.floor() - 1.0).max(0.0);
    let yb = (y1.ceil() + 1.0).min(img.height as f64 - 1.0);
    if xa > xb || ya > yb {
        return true;
    }
    let (xa, xb, ya, yb) = (xa as usize, xb as usize, ya as usize, yb as usize);
    let ww = img.width + 1;
    sums[(yb + 1) * ww + xb + 1] - sums[ya * ww + xb + 1] - sums[(yb + 1) * ww + xa] + sums[ya * ww + xa] == 0
}

/// Sample a held picture over one composed px: the mean of its opaque samples where a third of them are.
fn sample_picture(
    img: &Picture,
    sums: Option<&[i32]>,
    x: f64,
    y: f64,
    n: usize,
    at: &dyn At,
    spread: f64,
) -> Option<[f64; 3]> {
    if let Some(s) = sums {
        if empty_under(img, s, x, y, at, spread) {
            return None;
        }
    }
    let offs = spread_offs(spread);
    let (iw, ih) = (img.width as f64, img.height as f64);
    let (mut k, mut r, mut g, mut b) = (0usize, 0.0, 0.0, 0.0);
    for sy in 0..n {
        for sx in 0..n {
            for &o in &offs {
                let p = at.at(x + (sx as f64 + 0.5) / n as f64 + o, y + (sy as f64 + 0.5) / n as f64);
                let (xx, yy) = (js_round(p.0), js_round(p.1));
                if xx < 0.0 || yy < 0.0 || xx >= iw || yy >= ih {
                    continue;
                }
                let q = (yy as usize * img.width + xx as usize) * 4;
                if img.colors[q + 3] <= 127 {
                    continue;
                }
                k += 1;
                r += img.colors[q] as f64;
                g += img.colors[q + 1] as f64;
                b += img.colors[q + 2] as f64;
                break;
            }
        }
    }
    if !(k * 3 >= n * n) {
        return None;
    }
    Some([r / k as f64, g / k as f64, b / k as f64])
}

struct PicAt<'a> {
    p: &'a HeldPicture,
    l: &'a Line,
    sg: f64,
}
impl At for PicAt<'_> {
    fn at(&self, x: f64, y: f64) -> (f64, f64) {
        let l = self.l;
        let (ex, ey) = (x - l.qx, y - l.qy);
        let s = (ex * l.ux + ey * l.uy) / l.along;
        let v = ((ex * l.nx + ey * l.ny) / l.across) * self.sg;
        (self.p.gx + self.p.ux * s + self.p.rx * v, self.p.gy + self.p.uy * s + self.p.ry * v)
    }
}

fn clamp_box(v0: f64, v1: f64, wide: f64, size: usize) -> (i64, i64) {
    ((v0.min(v1) - wide).floor().max(0.0) as i64, (v0.max(v1) + wide).ceil().min(size as f64 - 1.0) as i64)
}

fn draw_picture(out: &mut Canvas, p: &HeldPicture, l: &Line, shown: &dyn Fn(u8, f64) -> bool, img: &Picture) {
    let (w, h) = (out.width, out.height);
    let sg = if l.side >= 0.0 { 1.0 } else { -1.0 };
    let ends = [p.from, p.to].map(|s| [l.qx + l.ux * s * l.along, l.qy + l.uy * s * l.along]);
    let wide = p.half * l.across + 1.0;
    let (x0, x1) = clamp_box(ends[0][0], ends[1][0], wide, w);
    let (y0, y1) = clamp_box(ends[0][1], ends[1][1], wide, h);
    let n = (2.0 / l.along.min(l.across)).ceil().clamp(3.0, 12.0) as usize;
    let at = PicAt { p, l, sg };
    let sums = opaque_sums(img);
    for y in y0..=y1 {
        for x in x0..=x1 {
            let i = (y as usize * w + x as usize) * 4;
            if !shown(out.data[i + 3], (x as f64 + 0.5 - l.qx) * l.ux + (y as f64 + 0.5 - l.qy) * l.uy) {
                continue;
            }
            let Some(c) = sample_picture(img, Some(&sums), x as f64, y as f64, n, &at, 0.25) else { continue };
            let d = &mut out.data;
            d[i] = c[0] as u8;
            d[i + 1] = c[1] as u8;
            d[i + 2] = c[2] as u8;
            d[i + 3] = 255;
        }
    }
}

const CHAIN_LAG: f64 = 0.07;
const CHAIN_TILT: f64 = 0.55;
const CHAIN_FLING: f64 = 1.0;
const CHAIN_SAG: f64 = 0.35;

/// Which way a flail's chain lies on screen: [x, y, foreshortened-along-the-handle (1 at the strike)].
pub fn chain_way(cv: Option<[f64; 2]>, l: (f64, f64), swing: bool, frame: Option<i32>) -> [f64; 3] {
    let [vx, vy] = cv.unwrap_or([0.0, 0.0]);
    let sp = hypot(&[vx, vy]);
    let (lux, luy) = l;
    if let Some(fr) = frame.filter(|f| swing && (2..=4).contains(f)) {
        let (mx, my) = if sp != 0.0 { (vx / sp, vy / sp) } else { (0.0, 0.0) };
        let (x, y) = match fr {
            2 => (lux, luy + CHAIN_SAG),
            3 => (lux / 2.0 + mx, luy / 2.0 + my + 2.0 * CHAIN_SAG),
            _ => (mx * CHAIN_SAG, 1.0),
        };
        let n = hypot(&[x, y]);
        return if n != 0.0 { [x / n, y / n, if fr == 2 { 1.0 } else { 0.0 }] } else { [0.0, 1.0, 0.0] };
    }
    if sp == 0.0 {
        return [0.0, 1.0, 0.0];
    }
    if swing {
        let x = lux * CHAIN_FLING - vx / sp;
        let y = luy * CHAIN_FLING - vy / sp + CHAIN_SAG;
        let n = hypot(&[x, y]);
        let n = if n == 0.0 { 1.0 } else { n };
        return [x / n, y / n, 0.0];
    }
    let a = v8math::atan2(-vx * CHAIN_LAG, 1.0 + vy * CHAIN_LAG * 0.5).clamp(-CHAIN_TILT, CHAIN_TILT);
    [v8math::sin(a), v8math::cos(a), 0.0]
}

struct ChainAt<'a> {
    c: &'a Chain,
    hx: f64,
    hy: f64,
    gx: f64,
    gy: f64,
    ka: f64,
    k: f64,
}
impl At for ChainAt<'_> {
    fn at(&self, x: f64, y: f64) -> (f64, f64) {
        let c = ((x - self.hx) * self.gx + (y - self.hy) * self.gy) / self.ka + self.c.lead;
        let v = ((x - self.hx) * self.gy - (y - self.hy) * self.gx) / self.k;
        (self.c.x + self.c.dx * c - self.c.dy * v, self.c.y + self.c.dy * c + self.c.dx * v)
    }
}

fn draw_chain(out: &mut Canvas, p: &HeldPicture, l: &Line, shown: &dyn Fn(u8, f64) -> bool, g: [f64; 3]) {
    let c = p.chain.as_ref().unwrap();
    let (w, h) = (out.width, out.height);
    let k = l.across;
    let sg = if l.side >= 0.0 { 1.0 } else { -1.0 };
    let rs = (c.x - p.gx) * p.ux + (c.y - p.gy) * p.uy;
    let rr = ((c.x - p.gx) * p.rx + (c.y - p.gy) * p.ry) * sg;
    let hx = l.qx + l.ux * rs * l.along + l.nx * rr * k;
    let hy = l.qy + l.uy * rs * l.along + l.ny * rr * k;
    let proj = rs * l.along;
    let wide = c.half * k + 1.0;
    let k_along = |gx: f64, gy: f64| k * (1.0 - g[2] * (gx * l.ux + gy * l.uy).abs() * (1.0 - l.along / l.across));
    let (mut gx, mut gy) = (g[0], g[1]);
    let mut reach = c.len * k_along(gx, gy);
    let mut t = 0;
    while t < 8 && (hx + gx * reach < wide || hx + gx * reach > w as f64 - wide || hy + gy * reach < wide) {
        let (x, y) = (gx * 0.7, gy * 0.7 + 0.3);
        let n = hypot(&[x, y]);
        let n = if n == 0.0 { 1.0 } else { n };
        gx = x / n;
        gy = y / n;
        reach = c.len * k_along(gx, gy);
        t += 1;
    }
    let (ex, ey) = (hx + gx * reach, hy + gy * reach);
    let ka = reach / c.len;
    let (x0, x1) = clamp_box(hx, ex, wide, w);
    let (y0, y1) = clamp_box(hy, ey, wide, h);
    let n = (2.0 / k.min(ka)).ceil().clamp(3.0, 12.0) as usize;
    let at = ChainAt { c, hx, hy, gx, gy, ka, k };
    let sums = opaque_sums(&c.img);
    for y in y0..=y1 {
        for x in x0..=x1 {
            let i = (y as usize * w + x as usize) * 4;
            if !shown(out.data[i + 3], proj) {
                continue;
            }
            let Some(col) = sample_picture(&c.img, Some(&sums), x as f64, y as f64, n, &at, 0.3) else { continue };
            let d = &mut out.data;
            d[i] = col[0] as u8;
            d[i + 1] = col[1] as u8;
            d[i + 2] = col[2] as u8;
            d[i + 3] = 255;
        }
    }
}

fn bow_hidden(alpha: u8, before: bool, dx: f64, dy: f64) -> bool {
    alpha > 0 && (!before || dx * dx + dy * dy <= 4.4)
}

struct BowAt<'a> {
    p: &'a HeldBow,
    hx: f64,
    hy: f64,
    cm: f64,
    up: f64,
    lean: f64,
    bx: f64,
}
impl At for BowAt<'_> {
    fn at(&self, x: f64, y: f64) -> (f64, f64) {
        let s = (self.hy - y) / (self.cm * self.up);
        let r = (x - self.hx - s * self.cm * self.lean) / (self.cm * self.bx);
        let sl = s.abs() * self.p.long;
        (self.p.gx + self.p.ux * sl + self.p.rx * r, self.p.gy + self.p.uy * sl + self.p.ry * r)
    }
}

fn bow_basis(bow: &[f64], view: i32) -> (f64, f64, bool, f64, f64, f64, f64) {
    let (hx, hy) = (bow[0], bow[1]);
    let before = bow.get(2).is_some_and(|b| *b != 0.0);
    let hand = bow.get(3).copied().unwrap_or(1.0);
    let v = view.clamp(0, 4) as usize;
    let bx = v8math::cos(BOW_TURN) * FACING_X[v] + v8math::sin(BOW_TURN) * BOW_SIDE_X[v] * hand;
    let lean = v8math::sin(BOW_LEAN) * FACING_X[v];
    let up = v8math::cos(BOW_LEAN);
    (hx, hy, before, hand, bx, lean, up)
}

fn draw_bow_picture(out: &mut Canvas, bow: &[f64], p: &HeldBow, view: i32, tips: f64) {
    let (w, h) = (out.width, out.height);
    let (hx, hy, before, _, bx, lean, up) = bow_basis(bow, view);
    let cm = tips / (2.0 * p.reach);
    let reach = p.reach * cm;
    let back = p.back * cm;
    let x0 = (hx - reach * lean.abs() - back - 2.0).floor().max(0.0) as i64;
    let x1 = (hx + reach * lean.abs() + back + 2.0).ceil().min(w as f64 - 1.0) as i64;
    let y0 = (hy - reach * up - 1.0).floor().max(0.0) as i64;
    let y1 = (hy + reach * up + 1.0).ceil().min(h as f64 - 1.0) as i64;
    let n = (2.0 / (cm * bx.abs())).ceil().clamp(3.0, 12.0) as usize;
    let spread = (cm * (1.0 - bx * bx).sqrt()).max(0.3);
    let at = BowAt { p, hx, hy, cm, up, lean, bx };
    for y in y0..=y1 {
        for x in x0..=x1 {
            let i = (y as usize * w + x as usize) * 4;
            if bow_hidden(out.data[i + 3], before, x as f64 + 0.5 - hx, y as f64 + 0.5 - hy) {
                continue;
            }
            let Some(c) = sample_picture(&p.img, None, x as f64, y as f64, n, &at, spread) else { continue };
            let d = &mut out.data;
            d[i] = c[0] as u8;
            d[i + 1] = c[1] as u8;
            d[i + 2] = c[2] as u8;
            d[i + 3] = 255;
        }
    }
}

fn draw_bow(out: &mut Canvas, bow: &[f64], shape: &str, metal: i32, view: i32, bow_px: f64) {
    let (w, h) = (out.width, out.height);
    let (hx, hy, before, _, bx, lean, up) = bow_basis(bow, view);
    let [lr, br] = bow_dims(shape);
    let half = (bow_px * lr) / 2.0;
    let bb = bow_px * br;
    let string = bx.abs() > 0.2;
    let at = |x: f64, y: f64| -> Option<(Mat, Option<[f64; 3]>)> {
        let u = (hy - y) / (half * up);
        if u.abs() > 1.0 {
            return None;
        }
        let lx = hx + u * half * lean - bb * u * u * bx;
        let slope = -(half * lean - 2.0 * bb * u * bx) / (half * up);
        let n = hypot(&[1.0, slope]);
        let dist = (x - lx) / n;
        let hw = if u.abs() < 0.08 { 1.0 } else { 0.8 - 0.3 * u.abs() };
        if dist.abs() <= hw {
            let c = dist / hw;
            let nrm = [c / n, (-c * slope) / n, (1.0 - c * c).sqrt()];
            return Some((if u.abs() < 0.08 { Mat::Grip } else { Mat::Wood }, Some(nrm)));
        }
        let sx = hx + u * half * lean - bb * bx;
        if string && ((x - sx) / hypot(&[1.0, lean / up])).abs() <= 0.5 {
            return Some((Mat::String, None));
        }
        None
    };
    let x0 = (hx - half * lean.abs() - bb - 2.0).floor().max(0.0) as i64;
    let x1 = (hx + half * lean.abs() + bb + 2.0).ceil().min(w as f64 - 1.0) as i64;
    let y0 = (hy - half * up - 1.0).floor().max(0.0) as i64;
    let y1 = (hy + half * up + 1.0).ceil().min(h as f64 - 1.0) as i64;
    let pal = palette();
    for y in y0..=y1 {
        for x in x0..=x1 {
            let i = (y as usize * w + x as usize) * 4;
            if bow_hidden(out.data[i + 3], before, x as f64 + 0.5 - hx, y as f64 + 0.5 - hy) {
                continue;
            }
            let (mut hits, mut r, mut g, mut b) = (0u32, 0.0, 0.0, 0.0);
            for sy in 0..3 {
                for sx in 0..3 {
                    let Some((mat, n)) = at(x as f64 + (sx as f64 + 0.5) / 3.0, y as f64 + (sy as f64 + 0.5) / 3.0)
                    else {
                        continue;
                    };
                    let k = n.map_or(0, shade_of);
                    let c = match mat {
                        Mat::String => [104.0, 96.0, 80.0],
                        Mat::Grip => pal.grip[k],
                        _ if metal >= 2 => metal_ramp(metal)[k.saturating_sub(2)],
                        _ => pal.bow_wood[k],
                    };
                    r += c[0];
                    g += c[1];
                    b += c[2];
                    hits += 1;
                }
            }
            if hits < 4 {
                continue;
            }
            let d = &mut out.data;
            d[i] = (r / hits as f64) as u8;
            d[i + 1] = (g / hits as f64) as u8;
            d[i + 2] = (b / hits as f64) as u8;
            d[i + 3] = 255;
        }
    }
}

/// Recolour the art's own warhammer head to another metal, step for step by brightness.
pub fn recolour_hammer(out: &mut Canvas, mask: &[u8], fr: &RigFrame, metal: i32) {
    if metal == 0 {
        return;
    }
    let Some(ramp) = usize::try_from(metal).ok().and_then(|m| palette().metals.get(m)) else { return };
    let w = out.width;
    let d = &mut out.data;
    let [tx, ty] = fr.t;
    let r2 = (fr.hr + 1.0) * (fr.hr + 1.0);
    for i in 0..mask.len() {
        if mask[i] == 0 || d[i * 4 + 3] == 0 {
            continue;
        }
        let (x, y) = ((i % w) as f64, (i / w) as f64);
        if (x - tx) * (x - tx) + (y - ty) * (y - ty) > r2 {
            continue;
        }
        let l = 0.299 * d[i * 4] as f64 + 0.587 * d[i * 4 + 1] as f64 + 0.114 * d[i * 4 + 2] as f64;
        let c = ramp[js_round((l / 255.0) * 15.0 * 1.25).clamp(0.0, 15.0) as usize];
        d[i * 4] = c[0] as u8;
        d[i * 4 + 1] = c[1] as u8;
        d[i * 4 + 2] = c[2] as u8;
    }
}

/// One family's tile mask in a rig strip (three tiles): 1 where the hammer is.
pub fn mask_tile(strip: &Canvas, top: &str) -> Vec<u8> {
    let tiles = rig().families.len();
    let (w, h) = (strip.width / tiles, strip.height);
    let k = family_index(top);
    let mut m = vec![0u8; w * h];
    for y in 0..h {
        for x in 0..w {
            m[y * w + x] = u8::from(strip.data[(y * strip.width + k * w + x) * 4 + 3] > 127);
        }
    }
    m
}

/// Each hole px's own source px in one family's tile; -1 none, -2 open air.
pub fn fill_from(strip: &Canvas, top: &str) -> Vec<i32> {
    let tiles = rig().families.len();
    let (w, h) = (strip.width / tiles, strip.height);
    let k = family_index(top);
    let mut from = vec![-1i32; w * h];
    let d = &strip.data;
    for y in 0..h {
        for x in 0..w {
            let i = (y * strip.width + k * w + x) * 4;
            if d[i + 3] < 128 {
                continue;
            }
            if d[i + 2] < 128 {
                if d[i + 2] != 0 {
                    from[y * w + x] = -2;
                }
                continue;
            }
            let xx = x as i64 + d[i] as i64 - 128;
            let yy = y as i64 + d[i + 1] as i64 - 128;
            if xx >= 0 && yy >= 0 && xx < w as i64 && yy < h as i64 {
                from[y * w + x] = (yy * w as i64 + xx) as i32;
            }
        }
    }
    from
}

pub fn weapon_len(body: &str) -> f64 {
    rig_body(body).map_or(30.0, |b| b.len)
}
pub fn bow_len(body: &str) -> f64 {
    rig_body(body).map_or(70.0, |b| b.bow)
}
pub fn weapon_cm(body: &str) -> f64 {
    rig_body(body).map_or(0.6, |b| b.cm)
}
