//! THE COLUMN RINGS, PLANNED (src/world/eliteGates/egRuin.js egRuinColumns / planRings): round every court, isle, plate and bastion at the
//! rim plus 2.5 m, the lamps first on their old bearings, then a column each 6-9 m of arc, the statues, the plates' arches
//! and the band's things among them. Pure; the lamps' columns are the same on both tiers.

use super::hall::HallIn;
use super::law::{clear, clear_tall, Law};
use super::spec::{isle_disc, Spec};
use super::{band_of_hall, clamp, cos, fixture_flame, fixture_r, form_of, h01, hypot, kit_style, lerp, sin};
use super::{EG_BRINK_HALLS, GALLOWS, PI, RUIN, TAU, V3};

/// A column's kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColKind {
    Lamp,
    Whole,
    Broken,
    Statue,
}

/// A column of the plan (hall frame).
#[derive(Clone, Debug)]
pub struct Col {
    pub d: usize,
    pub k: i32,
    pub kind: ColKind,
    pub x: f64,
    pub z: f64,
    pub a: f64,
    pub rad: f64,
    pub foot: f64,
    pub top: f64,
    pub floor: f64,
    pub band: i32,
    pub slot: i32,
    pub ring: f64,
    pub cx: f64,
    pub cz: f64,
    /// A lamp's light, and its fixture's size.
    pub flame: Option<V3>,
    pub fk: f64,
}

/// A plate's arch.
#[derive(Clone, Debug)]
pub struct Arch {
    pub d: usize,
    pub x: f64,
    pub z: f64,
    pub w: f64,
    pub h: f64,
    pub foot: f64,
    pub floor: f64,
    pub band: i32,
    pub key: i32,
}

/// One of the band's things among the columns.
#[derive(Clone, Debug)]
pub struct Among {
    pub d: usize,
    pub x: f64,
    pub z: f64,
    pub a: f64,
    pub floor: f64,
    pub band: i32,
    pub key: i32,
    pub foot: f64,
}

/// A disc's lamp on its column: its light and band.
#[derive(Clone, Debug)]
pub struct Lamp {
    pub d: usize,
    pub k: usize,
    pub at: V3,
    pub band: i32,
}

/// egRuinColumns' answer.
#[derive(Clone, Debug, Default)]
pub struct RingPlan {
    pub cols: Vec<Col>,
    pub arches: Vec<Arch>,
    pub among: Vec<Among>,
    pub lamps: Vec<Lamp>,
}

impl RingPlan {
    /// The lamp `k` of disc `d`, or None where none could stand clear.
    pub fn lamp(&self, d: usize, k: usize) -> Option<&Lamp> {
        self.lamps.iter().find(|l| l.d == d && l.k == k)
    }
}

const RING_ROLES: [&str; 5] = ["court", "isle", "arrive", "end", "bastion"];

/// egDiscLamps: the lamps a disc carries.
pub fn disc_lamps(role: &str) -> usize {
    match role {
        "court" | "isle" => 6,
        "arrive" | "end" => 2,
        "bastion" | "balcony" | "perch" => 1,
        _ => 0,
    }
}

/// bandAt: the band a hall's ruin is dressed in at (x, y, z) - a Brink hall's thirds of its route.
pub fn band_at(hin: &HallIn, seed: u32, x: f64, y: Option<f64>, z: f64, key: i32) -> i32 {
    let spec = hin.spec;
    let band = band_of_hall(spec.h);
    if !EG_BRINK_HALLS.contains(&spec.h) || band <= 0 {
        return band;
    }
    // shortcut: a Brink hall without its route's progress handed in reads its z over its length (laws 4-8's way)
    let along = hin.along.map_or(z, |f| f(x, y, z));
    let len = hin.route_len.unwrap_or(spec.len.unwrap_or(80.0));
    let t = clamp(along / len.max(1.0), 0.0, 1.0);
    if t < 1.0 / 3.0 {
        return band - 1;
    }
    if t > 2.0 / 3.0 {
        return band;
    }
    if h01(seed, 777, key, 0) < (t - 1.0 / 3.0) * 3.0 {
        band
    } else {
        band - 1
    }
}

/// A ring's lamps' gap (a ring wall's or tiers' room by the rim).
#[derive(Clone, Copy, Debug)]
struct Gap {
    r: f64,
    rad: f64,
    room: f64,
}

fn ring_of(spec: &Spec, d: &super::spec::Disc, band: i32) -> (f64, f64, Option<Gap>) {
    let rad0 = form_of(band).col_r;
    let mut r = d.r + RUIN.ring;
    let mut gap = None;
    for q in &spec.deco {
        if (q.t != "wall" && q.t != "tiers") || hypot(&[q.x - d.x, q.z - d.z]) > 0.5 || q.r <= d.r {
            continue;
        }
        if q.r - d.r >= RUIN.ring + 2.0 * rad0 + 1.2 {
            continue;
        }
        let room = q.r - 0.4 - d.r;
        gap = Some(Gap { r: d.r + room / 2.0, rad: clamp(room / 2.0 - 0.3, 0.16, 0.3), room });
        r = (if q.t == "wall" { q.r + 1.3 } else { q.r + 3.9 }) + rad0 + 0.8;
    }
    (r, rad0, gap)
}

/// flameAt: the fixture's light over its column's top.
#[allow(clippy::too_many_arguments)]
pub fn flame_at(kind: &str, x: f64, z: f64, top: f64, cx: f64, cz: f64, r_disc: f64, k: f64) -> V3 {
    let y = top + 0.05 + fixture_flame(kind) * k;
    if kind != "lantern" {
        return [x, y, z];
    }
    let d = hypot(&[x - cx, z - cz]);
    let d = if d == 0.0 || d.is_nan() { 1.0 } else { d };
    let room = d - r_disc - 0.45 - fixture_r("lantern") * k;
    if room >= GALLOWS * k {
        return [x + ((cx - x) / d) * GALLOWS * k, y, z + ((cz - z) / d) * GALLOWS * k];
    }
    [x - ((z - cz) / d) * GALLOWS * k, y, z + ((x - cx) / d) * GALLOWS * k]
}

/// egRuinColumns: the column rings of hall `hin.spec`, planned.
pub fn ruin_columns(hin: &HallIn, law: &Law, lite: bool) -> RingPlan {
    let spec = hin.spec;
    let seed = super::hall_seed(spec);
    let mut p = RingPlan::default();
    let magma = law.magma;
    for (i, d) in spec.discs.iter().enumerate() {
        let nl = disc_lamps(&d.role);
        let ring = RING_ROLES.contains(&d.role.as_str());
        let y = d.y.unwrap_or(0.0);
        if nl == 0 && !ring && d.role != "island" {
            continue;
        }
        if isle_disc(spec, d) {
            continue;
        }
        let ii = i as i32;
        let band0 = band_at(hin, seed, d.x, Some(y), d.z, ii);
        let (r_ring, rad, gap) = ring_of(spec, d, band0);
        let ds = seed ^ (ii.wrapping_add(1) as u32).wrapping_mul(0x632be5ab);
        let foot_of = |x: f64, z: f64, j: i32| -> f64 {
            let f = y - lerp(RUIN.depth[0], RUIN.depth[1], h01(ds, 5, j, 0));
            match magma {
                Some(m) if (x - m.x).abs() < m.r && (z - m.z).abs() < m.r => f.max(m.y - 0.3),
                _ => f,
            }
        };
        let mut taken: Vec<[f64; 2]> = Vec::new();
        let lrad = gap.map_or(rad, |g| g.rad);
        let fp = if gap.is_some() { 0.15 } else { RUIN.floor_pad };
        let rp = if gap.is_some() { 0.05 } else { 0.3 };
        for k in 0..nl {
            let a0 = (k as f64 / nl as f64) * TAU + PI / 4.0;
            let lim = PI / (nl.max(1) as f64) - 0.03;
            let mut got: Option<Col> = None;
            let rings: Vec<f64> = match gap {
                Some(g) => vec![g.r],
                None => vec![r_ring, r_ring + 2.5, r_ring + 5.0],
            };
            for lr in rings {
                let mut step = 0;
                while step as f64 * 0.035 <= lim && got.is_none() {
                    let sgs: &[f64] = if step > 0 { &[1.0, -1.0] } else { &[1.0] };
                    for &sg in sgs {
                        let a = a0 + sg * step as f64 * 0.035;
                        let x = d.x + cos(a) * lr;
                        let z = d.z + sin(a) * lr;
                        let cb = band_at(hin, seed, x, Some(y), z, 1000 + ii * 16 + k as i32);
                        let kind = kit_style(cb).fixture;
                        let fk = gap.map_or(1.0, |g| clamp((g.room / 2.0 - fp - 0.03) / fixture_r(kind), 0.45, 1.0));
                        if !clear_tall(law, x, z, lrad.max(fixture_r(kind) * fk), fp, rp)
                            || taken.iter().any(|t| hypot(&[t[0] - x, t[1] - z]) < 2.0 * lrad + 1.6)
                        {
                            continue;
                        }
                        let top = y + lerp(RUIN.lamp_top[0], RUIN.lamp_top[1], h01(ds, 6, k as i32, 0));
                        let flame = flame_at(kind, x, z, top, d.x, d.z, d.r, fk);
                        if kind == "lantern" && !clear_tall(law, flame[0], flame[2], fixture_r("lantern") * fk, fp, rp)
                        {
                            continue;
                        }
                        got = Some(Col {
                            d: i,
                            k: k as i32,
                            kind: ColKind::Lamp,
                            x,
                            z,
                            a,
                            rad: lrad,
                            foot: foot_of(x, z, 100 + k as i32),
                            top,
                            floor: y,
                            band: cb,
                            slot: -1,
                            ring: lr,
                            cx: d.x,
                            cz: d.z,
                            flame: Some(flame),
                            fk,
                        });
                        break;
                    }
                    step += 1;
                }
            }
            if let Some(g) = got {
                taken.push([g.x, g.z]);
                p.lamps.push(Lamp { d: i, k, at: g.flame.unwrap(), band: g.band });
                p.cols.push(g);
            }
        }
        let place = |a: f64| -> [f64; 2] { [d.x + cos(a) * r_ring, d.z + sin(a) * r_ring] };
        if d.role == "island" {
            if lite {
                continue;
            }
            for j in 0..2 {
                let a = h01(ds, 7, j, 0) * TAU;
                let [x, z] = place(a);
                if !clear(law, x, z, rad) {
                    continue;
                }
                p.cols.push(Col {
                    d: i,
                    k: -1,
                    kind: ColKind::Broken,
                    x,
                    z,
                    a,
                    rad,
                    foot: foot_of(x, z, j),
                    top: y + lerp(-2.0, 3.5, h01(ds, 8, j, 0)),
                    floor: y,
                    band: band_at(hin, seed, x, Some(y), z, 2000 + ii * 8 + j),
                    slot: -1,
                    ring: r_ring,
                    cx: d.x,
                    cz: d.z,
                    flame: None,
                    fk: 1.0,
                });
            }
            continue;
        }
        if !ring {
            continue;
        }
        let pitch = if lite { RUIN.pitch_lite } else { lerp(RUIN.pitch[0], RUIN.pitch[1], h01(ds, 9, 0, 0)) };
        let n = 4f64.max(super::js_round((TAU * r_ring) / pitch)) as usize;
        let a0 = h01(ds, 10, 0, 0) * TAU;
        let whole_at = (h01(ds, 11, 0, 0) * RUIN.whole_every as f64).floor() as usize;
        let hh = y + lerp(RUIN.whole[0], RUIN.whole[1], h01(ds, 12, 0, 0));
        let mut slots: Vec<Col> = Vec::new();
        for j in 0..n {
            let a = a0 + (j as f64 / n as f64) * TAU;
            let [x, z] = place(a);
            if taken.iter().any(|t| hypot(&[t[0] - x, t[1] - z]) < (2.0 * rad + 1.6).max(pitch * 0.55))
                || !clear(law, x, z, rad)
            {
                continue;
            }
            let whole = j % RUIN.whole_every == whole_at && d.role != "arrive" && d.role != "end";
            let jj = j as i32;
            slots.push(Col {
                d: i,
                k: -1,
                kind: if whole { ColKind::Whole } else { ColKind::Broken },
                x,
                z,
                a,
                rad,
                foot: foot_of(x, z, jj),
                top: if whole { hh } else { y + lerp(RUIN.broken[0], RUIN.broken[1], h01(ds, 13, jj, 0)) },
                floor: y,
                band: band_at(hin, seed, x, Some(y), z, 3000 + ii * 64 + jj),
                slot: jj,
                ring: r_ring,
                cx: d.x,
                cz: d.z,
                flame: None,
                fk: 1.0,
            });
        }
        if !lite && d.role == "court" {
            let want = 1 + usize::from(h01(ds, 14, 0, 0) < 0.6);
            let mut cands: Vec<usize> = (0..slots.len())
                .filter(|&s| slots[s].kind == ColKind::Broken && clear(law, slots[s].x, slots[s].z, 1.3))
                .collect();
            cands.sort_by(|&p1, &q1| {
                let (a, b) = (h01(ds, 15, slots[p1].slot, 0), h01(ds, 15, slots[q1].slot, 0));
                a.partial_cmp(&b).unwrap_or(std::cmp::Ordering::Equal)
            });
            for &c in cands.iter().take(want) {
                slots[c].kind = ColKind::Statue;
            }
        }
        p.cols.extend(slots);
        if d.role == "arrive" || d.role == "end" {
            for sx in [-1.0f64, 1.0] {
                for dz in [0.0, 1.5, -1.5, 3.0, -3.0] {
                    let x = d.x + sx * (d.r + 3.4);
                    let z = d.z + dz;
                    let w = 3.2;
                    let kk = 4000 + ii * 4 + i32::from(sx > 0.0);
                    if !clear(law, x, z - w / 2.0 - 0.4, 0.6)
                        || !clear(law, x, z + w / 2.0 + 0.4, 0.6)
                        || taken.iter().any(|t| hypot(&[t[0] - x, t[1] - z]) < w / 2.0 + 2.0)
                    {
                        continue;
                    }
                    let sxi = sx as i32 + 1;
                    p.arches.push(Arch {
                        d: i,
                        x,
                        z,
                        w,
                        h: y + 5.2 + 1.2 * h01(ds, 16, sxi, 0),
                        foot: y - lerp(14.0, 24.0, h01(ds, 17, sxi, 0)),
                        floor: y,
                        band: band_at(hin, seed, x, Some(y), z, kk),
                        key: kk,
                    });
                    break;
                }
            }
        }
        if d.role == "court" || d.role == "isle" {
            let m = if lite {
                2
            } else if d.role == "court" {
                5
            } else {
                3
            };
            for j in 0..m {
                let a = a0 + ((j as f64 + 0.5) / m as f64) * TAU + 0.3 * (h01(ds, 18, j, 0) - 0.5);
                let rr = r_ring + 2.2 + 2.5 * h01(ds, 19, j, 0);
                let x = d.x + cos(a) * rr;
                let z = d.z + sin(a) * rr;
                if !clear(law, x, z, 1.4) || p.cols.iter().any(|c| c.d == i && hypot(&[c.x - x, c.z - z]) < c.rad + 2.2)
                {
                    continue;
                }
                p.among.push(Among {
                    d: i,
                    x,
                    z,
                    a,
                    floor: y,
                    band: band_at(hin, seed, x, Some(y), z, 5000 + ii * 8 + j),
                    key: 5000 + ii * 8 + j,
                    foot: foot_of(x, z, 300 + j),
                });
            }
        }
    }
    p
}
