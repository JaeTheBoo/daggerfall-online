//! A worn-armour body's cast (src/player/eyeOfTheBeholder/layeredSpell.js): the art has no cast of its own, so the
//! swing's wind-up and throw carry an orb drawn at the fists - gathering, swelling with veins, bursting ahead, its
//! specks scattering - in the element's colours.

use super::layered_weapon::{Canvas, RigFrame, FACING_X};
use dfo_mw::jsmath::{hypot, v8math};

/// One element's burst: its heart, body, rim and veins (RGB).
#[derive(Clone, Copy, Debug)]
pub struct SpellColours {
    pub core: [u8; 3],
    pub body: [u8; 3],
    pub rim: [u8; 3],
    pub vein: [u8; 3],
}

/// Fire, frost, poison, shock, magic (src/combat/fpsSpellCasting.js ELEMENT_TYPES' order).
pub const SPELL_COLOURS: [SpellColours; 5] = [
    SpellColours { core: [255, 236, 150], body: [236, 92, 36], rim: [128, 24, 12], vein: [64, 8, 6] },
    SpellColours { core: [244, 252, 255], body: [130, 196, 255], rim: [34, 78, 168], vein: [16, 34, 92] },
    SpellColours { core: [222, 255, 160], body: [96, 196, 64], rim: [34, 96, 24], vein: [18, 48, 12] },
    SpellColours { core: [255, 255, 236], body: [250, 232, 96], rim: [150, 120, 30], vein: [236, 244, 255] },
    SpellColours { core: [255, 226, 255], body: [196, 96, 236], rim: [84, 24, 116], vein: [46, 10, 66] },
];

/// One cast frame's burst: its radius, its distance past the fists, its veins' reach (radii), the share kept.
#[derive(Clone, Copy, Debug)]
pub struct BurstStage {
    pub r: f64,
    pub at: f64,
    pub vein: f64,
    pub keep: f64,
}

pub const BURST_STAGES: [BurstStage; 4] = [
    BurstStage { r: 3.0, at: 3.0, vein: 0.0, keep: 1.0 },
    BurstStage { r: 5.0, at: 5.0, vein: 1.9, keep: 1.0 },
    BurstStage { r: 11.0, at: 19.0, vein: 1.9, keep: 1.0 },
    BurstStage { r: 9.0, at: 27.0, vein: 0.0, keep: 0.35 },
];

/// Thrown toward or away from the eye, the flight is foreshortened to this share.
const END_ON: f64 = 0.35;
/// The furthest a burst thrown from behind flies on to clear the body (male px).
const CLEAR_PX: f64 = 40.0;
const MALE_CM: f64 = 0.6222;
const SPIKES: f64 = 7.0;
const VEINS: i32 = 5;

/// A number in [0, 1) from two integers, the same each time (Math.imul's wrap).
fn hash(a: i32, b: i32) -> f64 {
    let mut h = a.wrapping_mul(374761393).wrapping_add(b.wrapping_mul(668265263));
    h = (h ^ ((h as u32) >> 13) as i32).wrapping_mul(1274126177);
    ((h ^ ((h as u32) >> 16) as i32) as u32) as f64 / 4294967296.0
}

/// JS `x | 0` for the small integers the pixel loops make.
fn to_i32(x: f64) -> i32 {
    if x.is_finite() {
        x.trunc() as i64 as i32
    } else {
        0
    }
}

/// Draw a spell's burst into a cast frame, in place: at the fists along the hammer's line (`fr`); from the throw on,
/// from the throw frame's fists (`throw_fr`) along the body's facing. Thrown from behind (views 3, 4) it is drawn past
/// the body only.
pub fn draw_spell_burst(
    out: &mut Canvas,
    fr: Option<&RigFrame>,
    element: i32,
    stage: i32,
    view: i32,
    cm: f64,
    throw_fr: Option<&RigFrame>,
) {
    let c = SPELL_COLOURS.get(element as usize).filter(|_| element >= 0).unwrap_or(&SPELL_COLOURS[4]);
    let (Some(s), Some(fr)) = (BURST_STAGES.get(stage as usize).filter(|_| stage >= 0), fr) else { return };
    let k = if cm > 0.0 { cm / MALE_CM } else { 1.0 };
    let thrown = stage >= 2;
    let line = if thrown { throw_fr.unwrap_or(fr) } else { fr };
    let v = view.clamp(0, 4) as usize;
    let [lx, ly, ex, ey] = line.w.unwrap_or([line.q[0], line.q[1], line.t[0], line.t[1]]);
    let dd = hypot(&[ex - lx, ey - ly]);
    let dd = if dd == 0.0 || dd.is_nan() { 1.0 } else { dd };
    let fx = FACING_X[v];
    let (ux, uy) = if thrown && fx != 0.0 { (fx.signum(), 0.0) } else { ((ex - lx) / dd, (ey - ly) / dd) };
    let (w, h) = (out.width as i64, out.height as i64);
    let behind = v >= 3 && thrown;
    let solid = |d: &[u8], x: f64, y: f64| {
        let (x, y) = (js_round(x), js_round(y));
        x >= 0.0 && y >= 0.0 && x < w as f64 && y < h as f64 && d[((y as i64 * w + x as i64) * 4 + 3) as usize] > 0
    };
    let mut along = s.at
        * k
        * if !thrown {
            1.0
        } else if fx != 0.0 {
            fx.abs()
        } else {
            END_ON
        };
    let r0 = s.r * k;
    if behind {
        let most = along + CLEAR_PX * k;
        while along < most
            && (solid(&out.data, lx + ux * along, ly + uy * along)
                || solid(&out.data, lx + ux * (along - r0 / 2.0), ly + uy * (along - r0 / 2.0)))
        {
            along += 1.0;
        }
    }
    let (cx, cy) = (lx + ux * along, ly + uy * along);
    let phase = hash(element + 1, 7) * std::f64::consts::PI * 2.0;
    let put = |d: &mut Vec<u8>, x: i64, y: i64, col: [u8; 3]| {
        if x < 0 || y < 0 || x >= w || y >= h {
            return;
        }
        let i = ((y * w + x) * 4) as usize;
        if behind && d[i + 3] != 0 {
            return;
        }
        d[i..i + 4].copy_from_slice(&[col[0], col[1], col[2], 255]);
    };
    let reach = r0 * 1.45;
    let mut y = (cy - reach).floor();
    while y <= cy + reach {
        let mut x = (cx - reach).floor();
        while x <= cx + reach {
            let (dx, dy) = (x + 0.5 - cx, y + 0.5 - cy);
            let r = hypot(&[dx, dy]);
            let th = v8math::atan2(dy, dx);
            let big = 0.6 * v8math::cos(SPIKES * th + phase).max(0.0).powf(3.0);
            let rr = r0 * (0.72 + big);
            let gone = s.keep < 1.0 && hash(to_i32(x * 31.0 + y), stage * 977 + element) > s.keep;
            if !(r > rr || gone) {
                let t = r / rr;
                let col = if t < 0.4 {
                    c.core
                } else if t > 0.82 {
                    c.rim
                } else {
                    c.body
                };
                put(&mut out.data, x as i64, y as i64, col);
            }
            x += 1.0;
        }
        y += 1.0;
    }
    if s.vein != 0.0 {
        for vi in 0..VEINS {
            let mut a =
                phase + (vi as f64 * std::f64::consts::PI * 2.0) / VEINS as f64 + (hash(vi, stage + 11) - 0.5) * 0.8;
            let mut x = cx + v8math::cos(a) * r0 * 0.7;
            let mut y = cy + v8math::sin(a) * r0 * 0.7;
            let steps = (r0 * s.vein * 2.0).ceil() as i32;
            for st in 0..steps {
                a += (hash(vi * 97 + st, stage + element * 5) - 0.5) * 0.9;
                x += v8math::cos(a) * 0.5;
                y += v8math::sin(a) * 0.5;
                put(&mut out.data, x.floor() as i64, y.floor() as i64, c.vein);
            }
        }
    }
}

fn js_round(x: f64) -> f64 {
    dfo_mw::jsmath::js_round(x)
}
