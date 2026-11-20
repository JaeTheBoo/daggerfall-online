//! buildKetchParts, buildKetchAnchorLift and buildKetchGround: the parts that move or come and go (each a mesh, and
//! a collider for the solid ones, about its own origin unless it lives in the dungeon's frame), the anchor-lift as
//! the world outside sees it, and the land below the keel.

use super::super::art::rec as r;
use super::super::kit::{pack_ketch, BoxOpts, CylOpts, Kit, PrismOpts, RailOpts, SectorOpts, DECK_ORIGIN};
use super::*;
use crate::makers::js::round;
use crate::makers::meshkit::Model;

/// A part: its mesh and, when solid, its collider's soup.
#[derive(Clone, Debug)]
pub struct Part {
    pub model: Model,
    pub hit: Option<Vec<f64>>,
}
/// Two leaves (a hatch's grates, the cabin's doors) and the collider they share.
#[derive(Clone, Debug)]
pub struct Leaves {
    pub left: Part,
    pub right: Part,
    pub hit: Vec<f64>,
}
/// Every moving part. `sections` and `line` are in the dungeon's frame; the rest about their own origin.
#[derive(Clone, Debug)]
pub struct Parts {
    pub hammer: Part,
    pub cage: Part,
    pub gate_hold: Part,
    pub gate_top: Part,
    pub grate_watch: Leaves,
    pub grate_hold: Leaves,
    pub doors: Leaves,
    pub sections: Vec<Part>,
    /// The resonators' heads: true (the aether) and false (the ember).
    pub resonator: [Part; 2],
    pub cell: Part,
    pub fork: Part,
    pub arc: Vec<Part>,
    pub line: Part,
    pub lodestone: Part,
}
/// The anchor-lift lowered: the cage about its floor, the chain a metre down from its head.
#[derive(Clone, Debug)]
pub struct AnchorLift {
    pub cage: Model,
    pub chain: Model,
}

fn part(solid: bool, build: impl FnOnce(&mut Kit)) -> Part {
    let mut k = Kit::new(solid);
    build(&mut k);
    Part { model: pack_ketch(&k.f), hit: k.hit }
}
/// The packed positions back about the deck's origin (Float32 as the JS's array keeps them).
fn local_model(mut m: Model) -> Model {
    for (i, v) in m.positions.iter_mut().enumerate() {
        *v = (*v as f64 - DECK_ORIGIN[i % 3]) as f32;
    }
    m
}
fn local(p: Part) -> Part {
    let hit = p.hit.map(|h| h.iter().enumerate().map(|(i, v)| v - DECK_ORIGIN[i % 3]).collect());
    Part { model: local_model(p.model), hit }
}
fn rec_box(recs: &'static [(&'static str, u32)]) -> BoxOpts<'static> {
    BoxOpts { recs, ..BoxOpts::default() }
}
fn pipe(k: &mut Kit, rec: u32, a: V3, b: V3, rr: f64, n: u32) {
    k.pipe(Some(rec), a, b, rr, n, false, false);
}

/// buildKetchParts: every part, the same every call.
pub fn build_ketch_parts(d: &Deck) -> Parts {
    let hammer = local(part(false, |k| {
        k.cuboid(Some(r::IRON), -1.25, 1.25, 0.0, 0.9, -1.25, 1.25, rec_box(&[("bottom", r::IRON), ("top", r::BRASS)]));
        let o = BoxOpts { skip: &["top", "bottom"], ..BoxOpts::default() };
        k.cuboid(Some(r::BRASS), -1.32, 1.32, 0.6, 0.78, -1.32, 1.32, o);
        pipe(k, r::BRASS, [0.0, 0.9, 0.0], [0.0, 6.5, 0.0], 0.32, 10);
    }));
    let (ch, cht, chp) = (KT_CAGE_HALF, KT_CAGE_H, KT_CAGE_PEAK);
    let cage = local(part(true, |k| {
        let o = BoxOpts { solid: true, recs: &[("top", r::DECK)], ..BoxOpts::default() };
        k.cuboid(Some(r::IRON), -ch, ch, -0.25, KT_CAGE_LIFT_M, -ch, ch, o);
        let walls = [
            ([ch, -ch], [ch, ch], [-1.0, 0.0, 0.0]),
            ([-ch, -ch], [ch, -ch], [0.0, 0.0, 1.0]),
            ([-ch, ch], [ch, ch], [0.0, 0.0, -1.0]),
        ];
        for (a, b, n) in walls {
            let uv = [[0.0, 0.0], [2.6, 0.0], [2.6, 1.4], [0.0, 1.4]];
            k.quad2(
                Some(r::NET),
                [a[0], 0.1, a[1]],
                [b[0], 0.1, b[1]],
                [b[0], cht, b[1]],
                [a[0], cht, a[1]],
                n,
                Some(uv),
                false,
            );
            k.quad(
                None,
                [a[0], 0.0, a[1]],
                [b[0], 0.0, b[1]],
                [b[0], cht, b[1]],
                [a[0], cht, a[1]],
                Some(n),
                None,
                true,
            );
            pipe(k, r::BRASS, [a[0], cht, a[1]], [b[0], cht, b[1]], 0.08, 6);
            pipe(k, r::BRASS, [a[0], 1.1, a[1]], [b[0], 1.1, b[1]], 0.05, 6);
        }
        for [x, z] in [[ch, ch], [ch, -ch], [-ch, ch], [-ch, -ch]] {
            pipe(k, r::BRASS, [x, 0.0, z], [x, cht, z], 0.1, 6);
        }
        let roof = [
            ([-ch, -ch], [ch, -ch], [0.0, 0.6, -1.0]),
            ([ch, -ch], [ch, ch], [1.0, 0.6, 0.0]),
            ([ch, ch], [-ch, ch], [0.0, 0.6, 1.0]),
            ([-ch, ch], [-ch, -ch], [-1.0, 0.6, 0.0]),
        ];
        for (a, b, n) in roof {
            let (pa, pb, top) = ([a[0], cht, a[1]], [b[0], cht, b[1]], [0.0, chp + cht, 0.0]);
            let uvs = ([0.0, 0.0], [1.0, 0.0], [0.5, 1.0]);
            k.tri(Some(r::IRON), pa, pb, top, uvs.0, uvs.1, uvs.2, Some(n), true);
            k.tri(Some(r::IRON), pa, pb, top, uvs.0, uvs.1, uvs.2, Some([-n[0], -n[1], -n[2]]), false);
        }
        k.cuboid(Some(r::LAMP), -0.16, 0.16, cht - 0.4, cht - 0.08, -0.16, 0.16, BoxOpts::default());
    }));
    let l = &d.lift;
    let (dz0, dz1) = (l.z - 2.0, l.z + 2.0);
    let bars = |k: &mut Kit, x: f64, za: f64, zb: f64, ya: f64, yb: f64, pitch: f64| {
        let mut z = za + pitch / 2.0;
        while z < zb {
            pipe(k, r::IRON, [x, ya, z], [x, yb, z], 0.06, 6);
            z += pitch;
        }
        for y in [ya + 0.2, (ya + yb) / 2.0, yb - 0.1] {
            pipe(k, r::BRASS, [x, y, za], [x, y, zb], 0.07, 6);
        }
        k.quad(None, [x, ya, za], [x, ya, zb], [x, yb, zb], [x, yb, za], Some([-1.0, 0.0, 0.0]), None, true);
    };
    let gx = l.x - l.half - 0.15;
    let gate_hold = local(part(true, |k| bars(k, gx, dz0, dz1, l.y0, l.y0 + KT_SHAFT_DOOR_H, 0.3)));
    let gate_top = local(part(true, |k| bars(k, gx, l.z - l.half, l.z + l.half, l.y1, l.y1 + KT_HIGH_NET, 0.25)));
    let leaf = |h: &Hatch, xa: f64, xb: f64| {
        local(part(false, |k| {
            k.cuboid(Some(r::GRATE), xa, xb, h.y0, h.y0 + 0.1, h.z0, h.z1, rec_box(&[("bottom", r::GRATE)]));
            for z in [h.z0 + 0.1, (h.z0 + h.z1) / 2.0, h.z1 - 0.1] {
                k.cuboid(Some(r::BRASS), xa, xb, h.y0 + 0.1, h.y0 + 0.16, z - 0.08, z + 0.08, BoxOpts::default());
            }
        }))
    };
    let solid = BoxOpts { solid: true, ..BoxOpts::default() };
    let grate = |h: &Hatch| Leaves {
        left: leaf(h, h.x0 - 0.05, (h.x0 + h.x1) / 2.0),
        right: leaf(h, (h.x0 + h.x1) / 2.0, h.x1 + 0.05),
        hit: local(part(true, |k| k.cuboid(None, h.x0 - 0.05, h.x1 + 0.05, h.y0, h.y0 + 0.1, h.z0, h.z1, solid)))
            .hit
            .unwrap_or_default(),
    };
    let grate_watch = grate(&d.hatch);
    let grate_hold = grate(&d.hold_hatch);
    let dr = &d.cabin_door;
    let door_leaf = |xa: f64, xb: f64| {
        local(part(false, |k| {
            k.cuboid(Some(r::IRON), xa, xb, 0.0, 3.4, dr.z - 0.12, dr.z + 0.12, rec_box(&[("nz", r::GILT)]));
            k.cyl(Some(r::GEAR), (xa + xb) / 2.0, dr.z - 0.14, 0.45, 1.6, 1.62, 12, CylOpts::default());
        }))
    };
    let doors = Leaves {
        left: door_leaf(dr.x0, 0.0),
        right: door_leaf(0.0, dr.x1),
        hit: local(part(true, |k| k.cuboid(None, dr.x0, dr.x1, 0.0, 3.4, dr.z - 0.12, dr.z + 0.12, solid)))
            .hit
            .unwrap_or_default(),
    };
    let bc = &d.bridge;
    let sections = (0..d.sections)
        .map(|s| {
            part(true, |k| {
                let (a0, a1) = ((s as f64 * PI) / 4.0, ((s + 1) as f64 * PI) / 4.0);
                let o = SectorOpts {
                    solid: true,
                    rim: 1.2,
                    rim_rec: Some(r::HULL),
                    inner: true,
                    ends: true,
                    ..SectorOpts::default()
                };
                k.sector(Some(r::DECK), bc.x, bc.z, bc.core, bc.r, a0, a1, bc.y, 8, o);
                let down = SectorOpts { up: false, ..SectorOpts::default() };
                k.sector(Some(r::HULL), bc.x, bc.z, bc.core, bc.r, a0, a1, bc.y - 1.2, 8, down);
                k.sector(Some(r::EDGE), bc.x, bc.z, bc.r - 0.08, bc.r, a0, a1, bc.y + 0.01, 8, SectorOpts::default());
                for [r0, r1] in d.rail_runs(a0, a1) {
                    let n = f64::max(1.0, (((r1 - r0) / (a1 - a0)) * 8.0).ceil()) as u32;
                    let pts: Vec<[f64; 2]> = (0..=n)
                        .map(|j| {
                            let a = r0 + ((r1 - r0) * j as f64) / n as f64;
                            [bc.x + sin(a) * d.rail_r, bc.z + cos(a) * d.rail_r]
                        })
                        .collect();
                    let o =
                        RailOpts { h: 0.95, post_rec: Some(r::BRASS), bar_rec: Some(r::BRASS), ..RailOpts::default() };
                    k.rail(&pts, bc.y, o);
                }
                if let Some(&[x, z]) = d.resonators.iter().find(|&&[x, z]| d.section_at(x, z) == Some(s)) {
                    let o = CylOpts { solid: true, cap_rec: Some(r::BRASS), ..CylOpts::default() };
                    k.cyl(Some(r::IRON), x, z, 1.1, bc.y, bc.y + 0.5, 12, o);
                    let o = CylOpts { solid: true, top: false, ..CylOpts::default() };
                    k.cyl(Some(r::BRASS), x, z, 0.45, bc.y + 0.5, bc.y + 3.4, 10, o);
                    for j in 0..4 {
                        let a = (j as f64 / 4.0) * PI * 2.0;
                        let p = [x + sin(a) * 0.9, bc.y + 0.5, z + cos(a) * 0.9];
                        let q = [x + sin(a) * 0.3, bc.y + 3.4, z + cos(a) * 0.3];
                        pipe(k, r::COPPER, p, q, 0.1, 6);
                    }
                    k.cyl(Some(r::BRASS), x, z, 0.7, bc.y + 3.4, bc.y + 3.6, 12, CylOpts::default());
                }
            })
        })
        .collect();
    let crystal = |rec: u32| {
        local(part(false, |k| {
            let (h, w) = (0.9, 0.55);
            let pts: [V3; 4] = [[w, 0.0, 0.0], [0.0, 0.0, w], [-w, 0.0, 0.0], [0.0, 0.0, -w]];
            for j in 0..4 {
                let (p, q) = (pts[j], pts[(j + 1) % 4]);
                let (u0, u1, u2) = ([0.0, 0.0], [1.0, 0.0], [0.5, 1.0]);
                k.tri(Some(rec), p, q, [0.0, h, 0.0], u0, u1, u2, Some([p[0] + q[0], 0.5, p[2] + q[2]]), false);
                k.tri(Some(rec), p, q, [0.0, -h, 0.0], u0, u1, u2, Some([p[0] + q[0], -0.5, p[2] + q[2]]), false);
            }
        }))
    };
    let resonator = [crystal(r::AETHER), crystal(r::EMBER)];
    let cell = local(part(false, |k| {
        k.cyl(
            Some(r::AETHER),
            0.0,
            0.0,
            0.24,
            0.12,
            0.72,
            10,
            CylOpts { top: false, wrap: true, ..CylOpts::default() },
        );
        let both = CylOpts { top: true, bottom: true, ..CylOpts::default() };
        k.cyl(Some(r::BRASS), 0.0, 0.0, 0.28, 0.0, 0.12, 10, both);
        k.cyl(Some(r::BRASS), 0.0, 0.0, 0.28, 0.72, 0.84, 10, both);
        for s in [-1.0, 1.0] {
            pipe(k, r::BRASS, [s * 0.2, 0.84, 0.0], [s * 0.12, 1.02, 0.0], 0.03, 5);
        }
        pipe(k, r::BRASS, [-0.12, 1.02, 0.0], [0.12, 1.02, 0.0], 0.035, 5);
    }));
    let fork = local(part(false, |k| {
        k.cyl(Some(r::IRON), 0.0, 0.0, 0.55, 0.0, 0.25, 10, CylOpts::default());
        pipe(k, r::BRASS, [0.0, 0.25, 0.0], [0.0, 0.9, 0.0], 0.14, 8);
        pipe(k, r::BRASS, [-0.3, 0.9, 0.0], [0.3, 0.9, 0.0], 0.12, 8);
        for s in [-1.0, 1.0] {
            pipe(k, r::BRASS, [s * 0.3, 0.9, 0.0], [s * 0.3, 2.0, 0.0], 0.11, 8);
            let x = s * 0.3;
            k.cuboid(Some(r::AETHER), x - 0.13, x + 0.13, 2.0, 2.25, -0.13, 0.13, BoxOpts::default());
        }
    }));
    let arc = [r::ARC0, r::ARC1, r::ARC2, r::ARC3]
        .into_iter()
        .map(|rec| {
            local(part(false, |k| {
                let (x0, x1, w) = (-d.arcs.post + 0.5, d.arcs.post - 0.5, d.arcs.w * 0.45);
                let uv = [[0.0, 0.0], [3.0, 0.0], [3.0, 1.0], [0.0, 1.0]];
                k.quad2(
                    Some(rec),
                    [x0, -w, 0.0],
                    [x1, -w, 0.0],
                    [x1, w, 0.0],
                    [x0, w, 0.0],
                    [0.0, 0.0, 1.0],
                    Some(uv),
                    false,
                );
                k.quad2(
                    Some(rec),
                    [x0, 0.0, -w],
                    [x1, 0.0, -w],
                    [x1, 0.0, w],
                    [x0, 0.0, w],
                    [0.0, 1.0, 0.0],
                    Some(uv),
                    false,
                );
            }))
        })
        .collect();
    let line = part(false, |k| {
        let n = 16;
        let mut p = d.bosun_line_at(0.0);
        for j in 1..=n {
            let q = d.bosun_line_at(j as f64 / n as f64);
            pipe(k, r::CHAIN, p, q, 0.06, 4);
            p = q;
        }
    });
    let lodestone = local(part(false, |k| {
        let (lift, rr) = (KT_LODESTONE_LIFT, KT_LODESTONE_R);
        k.cyl(Some(r::BRASS), 0.0, 0.0, 0.32, 0.0, 0.12, 12, CylOpts { cap_rec: Some(r::GILT), ..CylOpts::default() });
        pipe(k, r::BRASS, [0.0, 0.12, 0.0], [0.0, lift - rr - 0.05, 0.0], 0.07, 6);
        let ring = [[rr, 0.0], [0.0, rr], [-rr, 0.0], [0.0, -rr]];
        for tip in [1.0, -1.0] {
            for j in 0..4 {
                let ([ax, az], [bx, bz]) = (ring[j], ring[(j + 1) % 4]);
                let p = [0.0, lift + tip * rr * 1.35, 0.0];
                let (a, b) = ([ax, lift, az], [bx, lift, bz]);
                let w = [(ax + bx) / 2.0, tip * rr, (az + bz) / 2.0];
                k.tri(Some(r::AETHER), p, a, b, [0.5, 1.0], [0.0, 0.0], [1.0, 0.0], Some(w), false);
            }
        }
        let (hr, n) = (rr + 0.14, 20);
        for j in 0..n {
            let (a0, a1) = ((j as f64 / n as f64) * PI * 2.0, ((j + 1) as f64 / n as f64) * PI * 2.0);
            let p = [cos(a0) * hr, lift + sin(a0) * hr, 0.0];
            let q = [cos(a1) * hr, lift + sin(a1) * hr, 0.0];
            pipe(k, r::BRASS, p, q, 0.035, 5);
        }
    }));
    Parts {
        hammer,
        cage,
        gate_hold,
        gate_top,
        grate_watch,
        grate_hold,
        doors,
        sections,
        resonator,
        cell,
        fork,
        arc,
        line,
        lodestone,
    }
}

/// buildKetchAnchorLift: the lift whole about its own floor, and its chain a metre down from its head.
pub fn build_ketch_anchor_lift(d: &Deck) -> AnchorLift {
    let tau = PI * 2.0;
    let (rr, h) = (d.anchor_lift.r, KT_LIFT_CROWN);
    let mut c = Kit::new(false);
    let o = SectorOpts { face_uv: true, rim: 0.05, rim_rec: Some(r::BRASS), ..SectorOpts::default() };
    c.sector(Some(r::BRASS), 0.0, 0.0, 0.0, rr, 0.0, tau, 0.05, 24, o);
    c.sector(Some(r::AETHER), 0.0, 0.0, rr - 0.18, rr + 0.06, 0.0, tau, 0.07, 24, SectorOpts::default());
    for j in 0..6 {
        let a = (j as f64 / 6.0) * PI * 2.0 + PI / 6.0;
        pipe(&mut c, r::BRASS, [sin(a) * rr, 0.0, cos(a) * rr], [sin(a) * rr, h, cos(a) * rr], 0.06, 6);
    }
    for j in 0..24 {
        let (a0, a1) = ((j as f64 / 24.0) * PI * 2.0, ((j + 1) as f64 / 24.0) * PI * 2.0);
        pipe(&mut c, r::BRASS, [sin(a0) * rr, h, cos(a0) * rr], [sin(a1) * rr, h, cos(a1) * rr], 0.07, 5);
    }
    for j in 0..3 {
        let a = (j as f64 / 3.0) * PI * 2.0;
        pipe(&mut c, r::CHAIN, [sin(a) * rr, h, cos(a) * rr], [0.0, h + 1.6, 0.0], 0.05, 4);
    }
    c.cuboid(Some(r::LAMP), -0.18, 0.18, h + 1.3, h + 1.66, -0.18, 0.18, BoxOpts::default());
    let mut l = Kit::new(false);
    pipe(&mut l, r::CHAIN, [0.0, 0.0, 0.0], [0.0, -1.0, 0.0], 0.12, 4);
    AnchorLift { cage: local_model(pack_ketch(&c.f)), chain: local_model(pack_ketch(&l.f)) }
}

/// mulberry32 as the JS writes it: the city's houses' rolls.
struct Rng(u32);
impl Rng {
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x6d2b79f5);
        let mut t = self.0;
        t = (t ^ (t >> 15)).wrapping_mul(t | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        (t ^ (t >> 14)) as f64 / 4294967296.0
    }
}

/// buildKetchGround: the fields under the keel and the city of Daggerfall off the starboard beam. Never collided.
pub fn build_ketch_ground(d: &Deck) -> Model {
    let mut kit = Kit::new(false);
    let k = &mut kit;
    let (y, h) = (KT_GROUND_Y, KT_GROUND_HALF);
    let kk = (2.0 * h) / KT_GROUND_TILE;
    let uv = [[0.0, 0.0], [kk, 0.0], [kk, kk], [0.0, kk]];
    let up = Some([0.0, 1.0, 0.0]);
    k.quad(
        Some(r::GROUND),
        [-h, y, -h + 120.0],
        [h, y, -h + 120.0],
        [h, y, h + 120.0],
        [-h, y, h + 120.0],
        up,
        Some(uv),
        false,
    );
    let [cx, cz] = d.city_centre();
    let cr = KT_CITY_R;
    let mut rng = Rng(KT_CITY_SEED);
    let towers = KT_CITY_TOWERS as f64;
    for j in 0..KT_CITY_TOWERS {
        let (a0, a1) = ((j as f64 / towers) * PI * 2.0, ((j + 1) as f64 / towers) * PI * 2.0);
        let p = [cx + sin(a0) * cr, cz + cos(a0) * cr];
        let q = [cx + sin(a1) * cr, cz + cos(a1) * cr];
        let (sm, cm) = (sin((a0 + a1) / 2.0) * 4.0, cos((a0 + a1) / 2.0) * 4.0);
        let pts = [p, q, [q[0] - sm, q[1] - cm], [p[0] - sm, p[1] - cm]];
        k.prism(Some(r::STONE), &pts, y, y + 14.0, PrismOpts::default());
        k.cyl(
            Some(r::STONE),
            p[0],
            p[1],
            6.0,
            y,
            y + 22.0,
            8,
            CylOpts { cap_rec: Some(r::COPPER), ..CylOpts::default() },
        );
    }
    for _ in 0..KT_CITY_HOUSES {
        let a = rng.next() * PI * 2.0;
        let dist = rng.next().sqrt() * (cr - 18.0) + 8.0;
        let (x, z) = (cx + sin(a) * dist, cz + cos(a) * dist);
        if hypot(&[x - cx, z - cz]) < 30.0 {
            continue;
        }
        let w = 6.0 + rng.next() * 8.0;
        let l = 8.0 + rng.next() * 10.0;
        let hh = 5.0 + rng.next() * 6.0;
        let yaw = round(rng.next() * 4.0) * (PI / 4.0);
        let (cs, sn) = (cos(yaw), sin(yaw));
        let p = |u: f64, v: f64| [x + u * cs - v * sn, z + u * sn + v * cs];
        let o = PrismOpts { top: false, ..PrismOpts::default() };
        let foot = [p(-w / 2.0, -l / 2.0), p(w / 2.0, -l / 2.0), p(w / 2.0, l / 2.0), p(-w / 2.0, l / 2.0)];
        k.prism(Some(r::STONE), &foot, y, y + hh, o);
        let ridge = y + hh + w * 0.45;
        let (ra, rb) = (p(0.0, -l / 2.0), p(0.0, l / 2.0));
        for sd in [-1.0, 1.0] {
            let (ea, eb) = (p((sd * w) / 2.0, -l / 2.0), p((sd * w) / 2.0, l / 2.0));
            k.quad(
                Some(r::COPPER),
                [ea[0], y + hh, ea[1]],
                [eb[0], y + hh, eb[1]],
                [rb[0], ridge, rb[1]],
                [ra[0], ridge, ra[1]],
                Some([sd * cs, 0.8, sd * sn]),
                None,
                false,
            );
        }
        for v in [-l / 2.0, l / 2.0] {
            let (pa, pb, pr) = (p(-w / 2.0, v), p(w / 2.0, v), p(0.0, v));
            let sv = sign(v);
            k.tri(
                Some(r::STONE),
                [pa[0], y + hh, pa[1]],
                [pb[0], y + hh, pb[1]],
                [pr[0], ridge, pr[1]],
                [0.0, 0.0],
                [1.0, 0.0],
                [0.5, 1.0],
                Some([-sn * sv, 0.0, cs * sv]),
                false,
            );
        }
    }
    let keep = [[cx - 14.0, cz - 14.0], [cx + 14.0, cz - 14.0], [cx + 14.0, cz + 14.0], [cx - 14.0, cz + 14.0]];
    k.prism(Some(r::STONE), &keep, y, y + 30.0, PrismOpts { top_rec: Some(r::IRON), ..PrismOpts::default() });
    for [dx, dz] in [[-16.0, -16.0], [16.0, -16.0], [16.0, 16.0], [-16.0, 16.0]] {
        let o = CylOpts { cap_rec: Some(r::COPPER), ..CylOpts::default() };
        k.cyl(Some(r::STONE), cx + dx, cz + dz, 5.0, y, y + 38.0, 10, o);
    }
    pack_ketch(&kit.f)
}
