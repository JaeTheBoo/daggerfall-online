//! buildKetchShip: the static ship. The hull, the Anchor Deck and the waist, the engine house, the gun deck, the hold
//! and the Starved Engine, the mast-lift's tower, the main top and the yard, the gangway, the bridge's core, the
//! Ketchmaster's cabin, her two masts and their rigging; with them the collider's one bucket and the lamps.

use super::super::art::{rec as r, KT_NET_M};
use super::super::kit::{pack_ketch, BoxOpts, CylOpts, Kit, PrismOpts, RailOpts, SectorOpts, StairOpts};
use super::*;
use crate::makers::js::round;
use crate::makers::meshkit::Model;

const UP: V3 = [0.0, 1.0, 0.0];
const DOWN: V3 = [0.0, -1.0, 0.0];
type P2 = [f64; 2];

/// The static ship: its mesh (the dungeon's frame), the collider's soup, the lamps' lights, and the lamps' own mesh
/// (drawn casting no shadow, so no lamp's glass boxes its own light in).
#[derive(Clone, Debug)]
pub struct Ship {
    pub model: Model,
    pub hit: Vec<f64>,
    pub lights: Vec<Light>,
    pub lamps: Model,
}

fn bx(skip: &'static [&'static str]) -> BoxOpts<'static> {
    BoxOpts { skip, ..BoxOpts::default() }
}
fn bx_solid(skip: &'static [&'static str]) -> BoxOpts<'static> {
    BoxOpts { skip, solid: true, ..BoxOpts::default() }
}
fn net_rail() -> RailOpts {
    RailOpts {
        h: KT_RAIL_H,
        net: KT_HIGH_NET,
        net_rec: Some(r::NET),
        post_rec: Some(r::BRASS),
        bar_rec: Some(r::BRASS),
        ..RailOpts::default()
    }
}

/// bulwark: along a polyline at deck `y`, its inner face, its brass cap, and the rigging net over it to `net`.
fn bulwark(k: &mut Kit, pts: &[P2], y: f64, inside: P2, net: f64) {
    let (bh, bt) = (KT_BULWARK_H, KT_BULWARK_T);
    for i in 0..pts.len().saturating_sub(1) {
        let (p, q) = (pts[i], pts[i + 1]);
        let l = hypot(&[q[0] - p[0], q[1] - p[1]]);
        if l < 1e-6 {
            continue;
        }
        let (mut nx, mut nz) = (-(q[1] - p[1]) / l, (q[0] - p[0]) / l);
        let (mx, mz) = ((p[0] + q[0]) / 2.0, (p[1] + q[1]) / 2.0);
        if (inside[0] - mx) * nx + (inside[1] - mz) * nz < 0.0 {
            nx = -nx;
            nz = -nz;
        }
        let ip = [p[0] + nx * bt, p[1] + nz * bt];
        let iq = [q[0] + nx * bt, q[1] + nz * bt];
        let n = [nx, 0.0, nz];
        k.quad(
            Some(r::IRON),
            [ip[0], y, ip[1]],
            [iq[0], y, iq[1]],
            [iq[0], y + bh, iq[1]],
            [ip[0], y + bh, ip[1]],
            Some(n),
            None,
            true,
        );
        k.quad(
            Some(r::BRASS),
            [p[0], y + bh, p[1]],
            [q[0], y + bh, q[1]],
            [iq[0], y + bh, iq[1]],
            [ip[0], y + bh, ip[1]],
            Some(UP),
            None,
            false,
        );
        if net > bh {
            let uv =
                [[0.0, 0.0], [l / KT_NET_M, 0.0], [l / KT_NET_M, (net - bh) / KT_NET_M], [0.0, (net - bh) / KT_NET_M]];
            k.quad2(
                Some(r::NET),
                [p[0], y + bh, p[1]],
                [q[0], y + bh, q[1]],
                [q[0], y + net, q[1]],
                [p[0], y + net, p[1]],
                n,
                Some(uv),
                false,
            );
            k.quad(
                None,
                [ip[0], y, ip[1]],
                [iq[0], y, iq[1]],
                [iq[0], y + net, iq[1]],
                [ip[0], y + net, ip[1]],
                Some(n),
                None,
                true,
            );
            k.pipe(Some(r::BRASS), [p[0], y + net, p[1]], [q[0], y + net, q[1]], 0.05, 6, false, false);
            let m = f64::max(1.0, round(l / 4.0)) as u32;
            for j in 0..=m {
                let x = p[0] + ((q[0] - p[0]) * j as f64) / m as f64;
                let z = p[1] + ((q[1] - p[1]) * j as f64) / m as f64;
                k.pipe(Some(r::BRASS), [x, y + bh, z], [x, y + net, z], 0.06, 6, false, false);
            }
        }
    }
}

/// cradle: an iron rack and its brass clamp.
pub(super) fn cradle(k: &mut Kit, x: f64, z: f64, y: f64) {
    k.cuboid(Some(r::IRON), x - 0.6, x + 0.6, y, y + 0.7, z - 0.6, z + 0.6, bx_solid(&["bottom"]));
    for s in [-1.0, 1.0] {
        k.pipe(Some(r::BRASS), [x + s * 0.45, y + 0.7, z], [x + s * 0.45, y + 1.8, z], 0.06, 6, false, false);
    }
    k.pipe(Some(r::BRASS), [x - 0.45, y + 1.8, z], [x + 0.45, y + 1.8, z], 0.07, 6, false, false);
}

/// buildKetchShip: the same ship every call.
pub fn build_ketch_ship(d: &Deck) -> Ship {
    let mut kit = Kit::new(true);
    let k = &mut kit;
    let t = KT_FLOOR_T;
    let bh = KT_BULWARK_H;
    let tau = PI * 2.0;

    // ── the hull
    let outline = d.hull_outline(10);
    let cxz = [0.0, 118.0];
    let bilge: Vec<P2> = outline
        .iter()
        .map(|p| {
            [
                p[0] * 0.94,
                p[1] + if p[1] < 60.0 {
                    1.2
                } else if p[1] > 200.0 {
                    -1.2
                } else {
                    0.0
                },
            ]
        })
        .collect();
    let keel: Vec<P2> = outline.iter().map(|p| [p[0] * 0.32, p[1].clamp(8.0, 230.0)]).collect();
    let lift = |p: P2, kk: f64| {
        let l = hypot(&[p[0] - cxz[0], p[1] - cxz[1]]);
        let l = if l == 0.0 { 1.0 } else { l };
        [p[0] + ((p[0] - cxz[0]) / l) * kk, p[1] + ((p[1] - cxz[1]) / l) * kk]
    };
    for i in 0..outline.len() {
        let j = (i + 1) % outline.len();
        let (a, b, c, dd, e, g) = (outline[i], outline[j], bilge[i], bilge[j], keel[i], keel[j]);
        let out = [(a[0] + b[0]) / 2.0 - cxz[0], 0.0, (a[1] + b[1]) / 2.0 - cxz[1]];
        let (hb, hk) = (KT_HULL_BILGE, KT_HULL_KEEL);
        k.quad(
            Some(r::HULL),
            [a[0], bh, a[1]],
            [b[0], bh, b[1]],
            [dd[0], hb, dd[1]],
            [c[0], hb, c[1]],
            Some(out),
            None,
            false,
        );
        if d.hull_run_solid(a, b) {
            let kk = (bh + t) / (bh - hb);
            let pa = [a[0] + (c[0] - a[0]) * kk, a[1] + (c[1] - a[1]) * kk];
            let pb = [b[0] + (dd[0] - b[0]) * kk, b[1] + (dd[1] - b[1]) * kk];
            k.quad(
                None,
                [pa[0], -t, pa[1]],
                [pb[0], -t, pb[1]],
                [dd[0], hb, dd[1]],
                [c[0], hb, c[1]],
                Some(out),
                None,
                true,
            );
        }
        k.quad(
            Some(r::HULL),
            [c[0], hb, c[1]],
            [dd[0], hb, dd[1]],
            [g[0], hk, g[1]],
            [e[0], hk, e[1]],
            Some([out[0], -0.8, out[2]]),
            None,
            false,
        );
        let (ra, rb) = (lift(a, 0.08), lift(b, 0.08));
        let rub = KT_HULL_RUB;
        k.quad(
            Some(r::GILT),
            [ra[0], rub - 0.25, ra[1]],
            [rb[0], rub - 0.25, rb[1]],
            [rb[0], rub + 0.25, rb[1]],
            [ra[0], rub + 0.25, ra[1]],
            Some(out),
            None,
            false,
        );
        let l = hypot(&[b[0] - a[0], b[1] - a[1]]);
        if l > 20.0 {
            let mut s = 6.0;
            while s < l - 3.0 {
                for y in [d.gallery.y + 2.6, d.hold.y + 2.8] {
                    let (t0, t1) = ((s - 0.5) / l, (s + 0.5) / l);
                    let kk = if y < d.gallery.y { 1.0 - (d.gallery.y - y) / 20.0 } else { 1.0 };
                    let pa = lift([a[0] + (b[0] - a[0]) * t0, a[1] + (b[1] - a[1]) * t0], 0.05 * kk);
                    let pb = lift([a[0] + (b[0] - a[0]) * t1, a[1] + (b[1] - a[1]) * t1], 0.05 * kk);
                    k.quad(
                        Some(r::GLASS),
                        [pa[0], y - 0.5, pa[1]],
                        [pb[0], y - 0.5, pb[1]],
                        [pb[0], y + 0.5, pb[1]],
                        [pa[0], y + 0.5, pa[1]],
                        Some(out),
                        None,
                        false,
                    );
                }
                s += 6.0;
            }
        }
    }
    let keel_rev: Vec<P2> = keel.iter().rev().copied().collect();
    k.fan(Some(r::HULL), &keel_rev, KT_HULL_KEEL, DOWN, false);
    let (hk, hf) = (KT_HULL_KEEL, KT_HULL_FIN);
    k.quad2(
        Some(r::HULL),
        [0.0, hk, 14.0],
        [0.0, hk, 214.0],
        [0.0, hf, 196.0],
        [0.0, hf, 30.0],
        [1.0, 0.0, 0.0],
        None,
        false,
    );
    let vane_uv = [[0.5, 1.0], [0.5, 1.0], [1.0, 0.0], [0.0, 0.0]];
    for s in [-1.0, 1.0] {
        k.quad2(
            Some(r::VANE),
            [s * 12.6, -7.0, 118.0],
            [s * 12.6, -7.0, 150.0],
            [s * 34.0, -10.0, 156.0],
            [s * 36.0, -9.0, 126.0],
            UP,
            Some(vane_uv),
            false,
        );
        k.quad2(
            Some(r::VANE),
            [s * 20.0, -6.0, 206.0],
            [s * 18.0, -6.0, 226.0],
            [s * 30.0, -9.0, 236.0],
            [s * 34.0, -8.0, 214.0],
            UP,
            Some(vane_uv),
            false,
        );
        let (hx, hy, hz0, hz1) = (s * 22.0, -9.0, 70.0, 112.0);
        k.pipe(Some(r::BRASS), [hx, hy, hz0], [hx, hy, hz1], 1.6, 12, false, true);
        k.cone(Some(r::BRASS), [hx, hy, hz1 + 6.0], [hx, hy, hz1 - 2.0], 3.4, 12);
        k.cone(Some(r::COPPER), [hx, hy, hz0], [hx, hy, hz0 - 6.0], 1.6, 12);
        k.pipe(Some(r::IRON), [s * 12.8, -4.0, 84.0], [hx, hy, 84.0], 0.35, 6, false, false);
        k.pipe(Some(r::IRON), [s * 12.8, -4.0, 100.0], [hx, hy, 100.0], 0.35, 6, false, false);
    }
    k.pipe(Some(r::BRASS), [0.0, 1.2, 1.0], [0.0, 8.0, -20.0], 0.5, 10, false, true);
    k.cone(Some(r::GILT), [0.0, 8.0, -20.0], [0.0, 9.2, -25.0], 0.9, 10);
    k.pipe(Some(r::IRON), [0.0, bh, 1.5], [0.0, 9.0, 1.5], 0.25, 8, false, false);
    k.pipe(Some(r::IRON), [0.0, 9.0, 1.5], [0.0, 9.0, d.anchor_lift.z], 0.2, 6, false, false);

    // ── the Anchor Deck and the waist
    let (an, w, w0, qw) = (&d.anchor, &d.waist, &d.bow, &d.quarter_wall);
    let bow: Vec<P2> =
        vec![[-w0.tip, 0.0], [w0.tip, 0.0], [w0.beam, w0.at], [an.x1, an.z1], [an.x0, an.z1], [-w0.beam, w0.at]];
    k.fan(Some(r::DECK), &bow, 0.0, UP, true);
    let lf = &d.lift;
    let shaft = [lf.x - lf.half, lf.x + lf.half, lf.z - lf.half, lf.z + lf.half];
    let h = &d.hatch;
    let hatch = [h.x0, h.x1, h.z0, h.z1];
    k.slab_with_holes(Some(r::DECK), w.x0, w.x1, w.z0, qw.z, 0.0, &[hatch, shaft], UP, true);
    let ho = d.house();
    for s in [-1.0, 1.0] {
        k.quad(
            Some(r::DECK),
            [s * ho.x, 0.0, ho.z0],
            [s * w.x1, 0.0, ho.z0],
            [s * w.x1, 0.0, ho.z1],
            [s * ho.x, 0.0, ho.z1],
            Some(UP),
            None,
            true,
        );
    }
    k.fan(Some(r::DECK), &d.aft_deck(16), 0.0, UP, true);
    let br = &d.bridge;
    let meet = br.z - (br.r * br.r - w.x1 * w.x1).sqrt();
    let fore: Vec<P2> = vec![
        [w.x0, meet],
        [w.x0, w.z0],
        [an.x0, an.z1],
        [-w0.beam, w0.at],
        [-w0.tip, 0.0],
        [w0.tip, 0.0],
        [w0.beam, w0.at],
        [an.x1, an.z1],
        [w.x1, w.z0],
        [w.x1, meet],
    ];
    bulwark(k, &fore, 0.0, [0.0, 30.0], KT_NET_TOP);
    k.fan(None, &bow, KT_LID_Y, DOWN, true);
    k.slab_with_holes(None, w.x0, w.x1, w.z0, qw.z, KT_LID_Y, &[shaft], DOWN, true);
    for c in &d.waist_cover.capstans {
        k.cyl(
            Some(r::IRON),
            c.x,
            c.z,
            c.r,
            0.0,
            c.h * 0.6,
            14,
            CylOpts { top: false, solid: true, ..CylOpts::default() },
        );
        let o = CylOpts { solid: true, cap_rec: Some(r::GEAR), ..CylOpts::default() };
        k.cyl(Some(r::BRASS), c.x, c.z, c.r * 0.82, c.h * 0.6, c.h, 14, o);
        for j in 0..6 {
            let a = (j as f64 / 6.0) * PI * 2.0;
            let (yy, rr) = (c.h * 0.85, c.r + 0.7);
            k.pipe(Some(r::IRON), [c.x, yy, c.z], [c.x + sin(a) * rr, yy, c.z + cos(a) * rr], 0.06, 6, false, false);
        }
    }
    for c in &d.waist_cover.covers {
        let o = BoxOpts { skip: &["bottom"], solid: true, recs: &[("top", r::GRATE)], ..BoxOpts::default() };
        let (hw, hd) = (c.w / 2.0, c.d / 2.0);
        k.cuboid(Some(r::IRON), c.x - hw, c.x + hw, 0.0, c.h, c.z - hd, c.z + hd, o);
        k.cuboid(
            Some(r::BRASS),
            c.x - hw - 0.05,
            c.x + hw + 0.05,
            c.h - 0.08,
            c.h + 0.02,
            c.z - hd - 0.05,
            c.z + hd + 0.05,
            bx(&["bottom", "top"]),
        );
    }
    let al = &d.anchor_lift;
    let face = SectorOpts { face_uv: true, ..SectorOpts::default() };
    k.sector(Some(r::BRASS), al.x, al.z, 0.0, al.r, 0.0, tau, 0.02, 24, face);
    for j in 0..6 {
        let a = (j as f64 / 6.0) * PI * 2.0 + PI / 6.0;
        let (x, z) = (al.x + sin(a) * al.r, al.z + cos(a) * al.r);
        k.pipe(Some(r::BRASS), [x, 0.0, z], [x, 3.0, z], 0.06, 6, false, false);
    }
    for j in 0..24 {
        let (a0, a1) = ((j as f64 / 24.0) * PI * 2.0, ((j + 1) as f64 / 24.0) * PI * 2.0);
        k.pipe(
            Some(r::BRASS),
            [al.x + sin(a0) * al.r, 3.0, al.z + cos(a0) * al.r],
            [al.x + sin(a1) * al.r, 3.0, al.z + cos(a1) * al.r],
            0.07,
            5,
            false,
            false,
        );
    }
    k.pipe(Some(r::CHAIN), [al.x, 3.0, al.z], [al.x, 9.0, al.z], 0.12, 4, false, false);
    k.cuboid(Some(r::STONE), w.x0, w.x1, 0.0, qw.h, qw.z, qw.z + 0.6, bx_solid(&["bottom"]));
    k.cuboid(Some(r::GILT), -1.9, 1.9, 0.0, 4.0, qw.z - 0.12, qw.z, bx(&["bottom", "pz"]));
    k.cuboid(Some(r::IRON), -1.5, 1.5, 0.0, 3.6, qw.z - 0.18, qw.z - 0.12, bx(&["bottom", "pz"]));
    k.cyl(Some(r::GEAR), 0.0, qw.z - 0.2, 0.9, 1.4, 1.42, 16, CylOpts::default());
    k.cuboid(Some(r::BRASS), h.x0 - 0.2, h.x0, 0.0, 0.35, h.z0, h.z1 + 0.2, bx_solid(&["bottom"]));
    k.cuboid(Some(r::BRASS), h.x1, h.x1 + 0.2, 0.0, 0.35, h.z0, h.z1 + 0.2, bx_solid(&["bottom"]));
    k.cuboid(Some(r::BRASS), h.x0, h.x1, 0.0, 0.35, h.z1, h.z1 + 0.2, bx_solid(&["bottom"]));
    let low_rail = RailOpts { h: 0.8, post_rec: Some(r::BRASS), bar_rec: Some(r::BRASS), ..RailOpts::default() };
    k.rail(&[[h.x0 - 0.1, h.z0], [h.x0 - 0.1, h.z1]], 0.35, low_rail);
    k.rail(&[[h.x1 + 0.1, h.z0], [h.x1 + 0.1, h.z1]], 0.35, low_rail);
    let stair = StairOpts { riser_rec: Some(r::BRASS), soffit_rec: Some(r::IRON), ..StairOpts::default() };
    k.stairs(Some(r::DECK), h.x0, h.x1, h.z0, h.z1, h.y0 - t, h.y1, 20, stair);
    for x in [h.x0, h.x1] {
        let n = [if x < 0.0 { 1.0 } else { -1.0 }, 0.0, 0.0];
        k.quad(Some(r::IRON), [x, -t, h.z0], [x, -t, h.z1], [x, 0.0, h.z1], [x, 0.0, h.z0], Some(n), None, false);
    }

    // ── the engine house
    let o = BoxOpts { skip: &["bottom", "top"], recs: &[("nz", r::STONE)], solid: true, ..BoxOpts::default() };
    k.cuboid(Some(r::STONE), -ho.x, ho.x, 0.0, ho.eave, ho.z0, ho.z1, o);
    for j in 0..8 {
        let (a0, a1) = ((j as f64 / 8.0) * (PI / 2.0), ((j + 1) as f64 / 8.0) * (PI / 2.0));
        for s in [-1.0, 1.0] {
            let (x0, x1) = (s * ho.x * cos(a0), s * ho.x * cos(a1));
            let (y0, y1) = (ho.eave + (ho.ridge - ho.eave) * sin(a0), ho.eave + (ho.ridge - ho.eave) * sin(a1));
            let n = [s * cos((a0 + a1) / 2.0), sin((a0 + a1) / 2.0), 0.0];
            k.quad(
                Some(r::HULL),
                [x0, y0, ho.z0],
                [x1, y1, ho.z0],
                [x1, y1, ho.z1],
                [x0, y0, ho.z1],
                Some(n),
                None,
                true,
            );
            for z in [ho.z0, ho.z1] {
                let n = [0.0, 0.0, if z == ho.z0 { -1.0 } else { 1.0 }];
                let (pa, pb, pc) = ([x0, y0, z], [x1, y1, z], [0.0, ho.eave, z]);
                k.tri(Some(r::STONE), pa, pb, pc, [0.0, 0.0], [1.0, 0.0], [0.5, 1.0], Some(n), true);
            }
        }
    }
    for s in [-1.0, 1.0] {
        let mut z = ho.z0 + 6.0;
        while z < ho.z1 - 3.0 {
            let x = s * (ho.x + 0.03);
            k.quad(
                Some(r::GLASS),
                [x, 3.0, z - 1.2],
                [x, 3.0, z + 1.2],
                [x, 5.4, z + 1.2],
                [x, 5.4, z - 1.2],
                Some([s, 0.0, 0.0]),
                None,
                false,
            );
            z += 8.0;
        }
        let x = s * (ho.x + 0.4);
        k.pipe(Some(r::COPPER), [x, 6.6, ho.z0], [x, 6.6, ho.z1], 0.3, 8, false, false);
        k.pipe(Some(r::COPPER), [x, 1.4, ho.z0], [x, 1.4, ho.z1], 0.22, 8, false, false);
    }

    // ── the gun deck
    let (g, la) = (&d.gallery, &d.landing);
    let (gy, ceil) = (g.y, -t);
    let hh = &d.hold_hatch;
    let hold_hatch = [hh.x0, hh.x1, hh.z0, hh.z1];
    k.slab_with_holes(Some(r::DECK), g.x0, g.x1, g.z0, g.z1, gy, &[], UP, true);
    k.slab_with_holes(Some(r::DECK), la.x0, la.x1, la.z0, la.z1, gy, &[hold_hatch], UP, true);
    k.slab_with_holes(Some(r::IRON), g.x0, g.x1, g.z0, g.z1, ceil, &[hatch], DOWN, true);
    k.slab_with_holes(Some(r::IRON), la.x0, la.x1, la.z0, la.z1, ceil, &[], DOWN, true);
    let mut z = g.z0 + 3.0;
    while z < la.z1 {
        let (x0, x1) = if z >= la.z0 { (la.x0, la.x1) } else { (g.x0, g.x1) };
        k.cuboid(Some(r::BRASS), x0, x1, ceil - 0.35, ceil, z - 0.2, z + 0.2, bx(&["top"]));
        z += 6.0;
    }
    let wall = |k: &mut Kit, rec: u32, a: P2, b: P2, y0: f64, y1: f64, n: V3| {
        k.quad(Some(rec), [a[0], y0, a[1]], [b[0], y0, b[1]], [b[0], y1, b[1]], [a[0], y1, a[1]], Some(n), None, true)
    };
    let (px, nx, pz, nz) = ([1.0, 0.0, 0.0], [-1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, 0.0, -1.0]);
    wall(k, r::IRON, [g.x0, g.z0], [g.x0, la.z0], gy, ceil, px);
    wall(k, r::IRON, [g.x1, g.z0], [g.x1, la.z0], gy, ceil, nx);
    wall(k, r::IRON, [g.x0, g.z0], [g.x1, g.z0], gy, ceil, pz);
    wall(k, r::IRON, [la.x0, la.z0], [g.x0, la.z0], gy, ceil, pz);
    wall(k, r::IRON, [g.x1, la.z0], [la.x1, la.z0], gy, ceil, pz);
    wall(k, r::IRON, [la.x0, la.z0], [la.x0, la.z1], gy, ceil, px);
    wall(k, r::IRON, [la.x1, la.z0], [la.x1, la.z1], gy, ceil, nx);
    wall(k, r::STONE, [la.x0, la.z1], [la.x1, la.z1], gy, ceil, nz);
    for &z in &d.gun_zs {
        for s in [-1.0, 1.0] {
            let x = if s > 0.0 { g.x1 } else { g.x0 };
            let y = gy + 1.5;
            let skip: &'static [&'static str] = if s > 0.0 { &["px"] } else { &["nx"] };
            k.cuboid(Some(r::BRASS), x - s * 0.05, x, y - 0.75, y + 0.75, z - 0.75, z + 0.75, bx(skip));
            k.pipe(Some(r::IRON), [x - s * 1.25, y, z], [x, y, z], 0.32, 10, false, true);
            let (ea, eb) = (x - s * d.gun_depth, x - s * 0.1);
            k.cuboid(Some(r::IRON), ea.min(eb), ea.max(eb), gy, y - 0.2, z - 0.55, z + 0.55, bx_solid(&["bottom"]));
        }
    }
    for &z in &d.hammer.rows {
        for &x in &d.hammer.lanes {
            k.cuboid(Some(r::IRON), x - 1.0, x + 1.0, ceil - 1.1, ceil, z - 1.0, z + 1.0, bx(&["top"]));
            let o = CylOpts { top: false, bottom: true, ..CylOpts::default() };
            k.cyl(Some(r::BRASS), x, z, 0.55, ceil - 1.5, ceil - 1.1, 10, o);
        }
    }
    for s in [-1.0, 1.0] {
        let x = s * (g.x1 - 0.35);
        k.pipe(Some(r::COPPER), [x, ceil - 0.8, g.z0], [x, ceil - 0.8, la.z0], 0.24, 8, false, false);
        for &z in &d.steam.z {
            k.pipe(Some(r::COPPER), [x, ceil - 0.8, z], [x, gy + 0.7, z], 0.2, 8, false, false);
            let hw = d.steam.w / 2.0;
            k.cuboid(Some(r::GRATE), x - 0.25, x + 0.25, gy + 0.2, gy + 0.9, z - hw, z + hw, bx(&["bottom"]));
        }
    }
    for &[x, z] in &d.warden_posts {
        k.sector(Some(r::BRASS), x, z, 1.4, 1.7, 0.0, tau, gy + 0.01, 20, SectorOpts::default());
    }
    k.cuboid(Some(r::BRASS), hh.x0 - 0.2, hh.x0, gy, gy + 0.35, hh.z0, hh.z1 + 0.2, bx_solid(&["bottom"]));
    k.cuboid(Some(r::BRASS), hh.x1, hh.x1 + 0.2, gy, gy + 0.35, hh.z0, hh.z1 + 0.2, bx_solid(&["bottom"]));
    k.cuboid(Some(r::BRASS), hh.x0, hh.x1, gy, gy + 0.35, hh.z1, hh.z1 + 0.2, bx_solid(&["bottom"]));
    k.stairs(Some(r::DECK), hh.x0, hh.x1, hh.z0, hh.z1, hh.y0 - t, hh.y1, 20, stair);
    for x in [hh.x0, hh.x1] {
        let n = [if x < 0.0 { 1.0 } else { -1.0 }, 0.0, 0.0];
        k.quad(
            Some(r::IRON),
            [x, gy - t, hh.z0],
            [x, gy - t, hh.z1],
            [x, gy, hh.z1],
            [x, gy, hh.z0],
            Some(n),
            None,
            false,
        );
    }

    // ── the hold
    let hd = &d.hold;
    let (hy, hc) = (hd.y, gy - t);
    k.slab_with_holes(Some(r::DECK), hd.x0, hd.x1, hd.z0, hd.z1, hy, &[], UP, true);
    k.slab_with_holes(Some(r::IRON), hd.x0, hd.x1, hd.z0, hd.z1, hc, &[hold_hatch, shaft], DOWN, true);
    wall(k, r::INNER, [hd.x0, hd.z0], [hd.x0, hd.z1], hy, hc, px);
    wall(k, r::INNER, [hd.x1, hd.z0], [hd.x1, hd.z1], hy, hc, nx);
    wall(k, r::STONE, [hd.x0, hd.z0], [hd.x1, hd.z0], hy, hc, pz);
    wall(k, r::STONE, [hd.x0, hd.z1], [hd.x1, hd.z1], hy, hc, nz);
    let mut z = hd.z0 + 4.0;
    while z < hd.z1 {
        for s in [-1.0, 1.0] {
            let (x0, x1) = if s > 0.0 { (hd.x1 - 0.35, hd.x1) } else { (hd.x0, hd.x0 + 0.35) };
            k.cuboid(Some(r::IRON), x0, x1, hy, hc, z - 0.25, z + 0.25, bx(&["bottom", "top"]));
        }
        k.cuboid(Some(r::IRON), hd.x0, hd.x1, hc - 0.35, hc, z - 0.25, z + 0.25, bx(&["top"]));
        z += 6.0;
    }
    let e = &d.engine;
    let o = CylOpts { cap_rec: Some(r::GEAR), solid: true, ..CylOpts::default() };
    k.cyl(Some(r::IRON), e.x, e.z, e.r, hy, hy + e.h, 20, o);
    for y in [hy + 0.6, hy + 2.4, hy + 4.4] {
        k.cyl(Some(r::BRASS), e.x, e.z, e.r + 0.08, y, y + 0.3, 20, CylOpts { top: false, ..CylOpts::default() });
    }
    k.cyl(Some(r::GEAR), e.x, e.z, 1.4, hy + e.h, hy + e.h + 0.25, 16, CylOpts::default());
    for s in [-1.0, 1.0] {
        k.pipe(
            Some(r::COPPER),
            [e.x + s * 1.6, hy + e.h, e.z - 1.0],
            [e.x + s * 1.6, hc, e.z - 1.0],
            0.45,
            10,
            false,
            false,
        );
        let (a, b) = ([e.x + s * 2.4, hy + 3.0, e.z - 1.8], [s * (hd.x1 - 0.5), hy + 3.0, e.z - 1.8]);
        k.pipe(Some(r::COPPER), a, b, 0.3, 8, false, false);
    }
    k.pipe(Some(r::IRON), [e.x, hy + 2.8, e.z - e.r - 0.2], [e.x, hy + 2.8, e.z - e.r - 1.2], 0.3, 8, false, false);
    k.cyl(Some(r::GEAR), e.x, e.z - e.r - 1.4, 2.2, hy + 0.6, hy + 0.6, 1, CylOpts::default());
    {
        let (fz, fy, fr, n) = (e.z - e.r - 1.3, hy + 2.8, 2.4, 20);
        let p = |a: f64| [e.x + cos(a) * fr, fy + sin(a) * fr, fz];
        let uv = |a: f64| [0.5 + cos(a) / 2.0, 0.5 + sin(a) / 2.0];
        for j in 0..n {
            let (a0, a1) = ((j as f64 / n as f64) * PI * 2.0, ((j + 1) as f64 / n as f64) * PI * 2.0);
            for w in [nz, pz] {
                k.tri(Some(r::GEAR), [e.x, fy, fz], p(a0), p(a1), [0.5, 0.5], uv(a0), uv(a1), Some(w), true);
            }
        }
    }
    for &[x, z] in &d.sockets {
        let o = CylOpts { cap_rec: Some(r::BRASS), solid: true, ..CylOpts::default() };
        k.cyl(Some(r::COPPER), x, z, 0.42, hy, hy + 0.9, 10, o);
        k.cyl(Some(r::BRASS), x, z, 0.5, hy + 0.9, hy + 1.05, 10, CylOpts { top: false, ..CylOpts::default() });
    }
    for &[x, z] in &d.cradles {
        cradle(k, x, z, hy);
    }
    for &z in &d.arcs.z {
        for s in [-1.0, 1.0] {
            let x = s * d.arcs.post;
            let o = CylOpts { cap_rec: Some(r::BRASS), solid: true, ..CylOpts::default() };
            k.cyl(Some(r::COPPER), x, z, 0.42, hy, hy + 4.2, 10, o);
            let mut y = hy + 0.6;
            while y < hy + 4.0 {
                k.cyl(Some(r::BRASS), x, z, 0.5, y, y + 0.12, 10, CylOpts { top: false, ..CylOpts::default() });
                y += 0.5;
            }
            k.cone(Some(r::BRASS), [x, hy + 4.2, z], [x, hy + 5.0, z], 0.5, 8);
        }
    }
    for &[x, z] in &d.vents {
        let s = sign(x);
        let wx = if s > 0.0 { hd.x1 - 0.02 } else { hd.x0 + 0.02 };
        k.quad(
            Some(r::GRATE),
            [wx, hy, z - 1.1],
            [wx, hy, z + 1.1],
            [wx, hy + 1.6, z + 1.1],
            [wx, hy + 1.6, z - 1.1],
            Some([-s, 0.0, 0.0]),
            None,
            false,
        );
        k.cuboid(Some(r::BRASS), wx - s * 0.12, wx, hy + 1.6, hy + 1.8, z - 1.3, z + 1.3, BoxOpts::default());
    }

    // ── the mast-lift's tower
    {
        let l = &d.lift;
        let st = KT_SHAFT_T;
        let (x0, x1, z0, z1) = (l.x - l.half, l.x + l.half, l.z - l.half, l.z + l.half);
        let (dz0, dz1, dh) = (l.z - 2.0, l.z + 2.0, KT_SHAFT_DOOR_H);
        for (a, b, n) in [([x1, z0], [x1, z1], px), ([x0, z0], [x1, z0], nz), ([x0, z1], [x1, z1], pz)] {
            k.quad(
                Some(r::IRON),
                [a[0], l.y0, a[1]],
                [b[0], l.y0, b[1]],
                [b[0], l.y1, b[1]],
                [a[0], l.y1, a[1]],
                Some(n),
                None,
                true,
            );
            let i = [a[0] - n[0] * st, a[1] - n[2] * st];
            let j = [b[0] - n[0] * st, b[1] - n[2] * st];
            let m = [-n[0], 0.0, -n[2]];
            k.quad(
                Some(r::IRON),
                [i[0], l.y0, i[1]],
                [j[0], l.y0, j[1]],
                [j[0], l.y1, j[1]],
                [i[0], l.y1, i[1]],
                Some(m),
                None,
                true,
            );
        }
        let west = |k: &mut Kit, za: f64, zb: f64, ya: f64, yb: f64| {
            k.quad(Some(r::IRON), [x0, ya, za], [x0, ya, zb], [x0, yb, zb], [x0, yb, za], Some(nx), None, true);
            let xi = x0 + st;
            k.quad(Some(r::IRON), [xi, ya, za], [xi, ya, zb], [xi, yb, zb], [xi, yb, za], Some(px), None, true);
        };
        west(k, z0, dz0, l.y0, l.y1);
        west(k, dz1, z1, l.y0, l.y1);
        west(k, dz0, dz1, l.y0 + dh, l.y1);
        let none = BoxOpts::default();
        k.cuboid(Some(r::BRASS), x0 - 0.15, x0 + st + 0.15, l.y0 + dh, l.y0 + dh + 0.3, dz0 - 0.2, dz1 + 0.2, none);
        for z in [dz0 - 0.1, dz1 + 0.1] {
            k.cuboid(Some(r::BRASS), x0 - 0.15, x0 + st + 0.15, l.y0, l.y0 + dh, z - 0.1, z + 0.1, none);
        }
        for [x, z] in [[x0, z0], [x1, z0], [x0, z1], [x1, z1]] {
            k.cuboid(Some(r::BRASS), x - 0.2, x + 0.2, l.y0, l.y1 + 0.1, z - 0.2, z + 0.2, bx(&["bottom"]));
        }
        let pts = [[x0, z0 - 0.15], [x1 + 0.15, z0 - 0.15], [x1 + 0.15, z1 + 0.15], [x0, z1 + 0.15]];
        k.rail(&pts, l.y1, net_rail());
    }

    // ── the main top, the yard and the first top
    {
        let m = &d.main_top;
        let (n, half) = (48, d.lift.half);
        let sq = |a: f64| {
            let (s, c) = (sin(a), cos(a));
            let k2 = half / f64::max(s.abs(), c.abs());
            [m.x + s * k2, m.z + c * k2]
        };
        for j in 0..n {
            let (a0, a1) = ((j as f64 / n as f64) * PI * 2.0, ((j + 1) as f64 / n as f64) * PI * 2.0);
            let (i0, i1) = (sq(a0), sq(a1));
            let o0 = [m.x + sin(a0) * m.r, m.z + cos(a0) * m.r];
            let o1 = [m.x + sin(a1) * m.r, m.z + cos(a1) * m.r];
            let y = m.y;
            k.quad(
                Some(r::DECK),
                [i0[0], y, i0[1]],
                [o0[0], y, o0[1]],
                [o1[0], y, o1[1]],
                [i1[0], y, i1[1]],
                Some(UP),
                None,
                true,
            );
            let yb = m.y - t;
            k.quad(
                Some(r::IRON),
                [i0[0], yb, i0[1]],
                [o0[0], yb, o0[1]],
                [o1[0], yb, o1[1]],
                [i1[0], yb, i1[1]],
                Some(DOWN),
                None,
                false,
            );
            let out = [sin((a0 + a1) / 2.0), 0.0, cos((a0 + a1) / 2.0)];
            k.quad(
                Some(r::BRASS),
                [o0[0], yb, o0[1]],
                [o1[0], yb, o1[1]],
                [o1[0], y, o1[1]],
                [o0[0], y, o0[1]],
                Some(out),
                None,
                false,
            );
        }
        for j in 0..8 {
            let a = (j as f64 / 8.0) * PI * 2.0 + PI / 8.0;
            let lh = d.lift.half;
            k.pipe(
                Some(r::IRON),
                [m.x + sin(a) * lh, m.y - 5.0, m.z + cos(a) * lh],
                [m.x + sin(a) * (m.r - 0.4), m.y - t, m.z + cos(a) * (m.r - 0.4)],
                0.14,
                6,
                false,
                false,
            );
        }
        let y = &d.yard;
        let gap = atan2(y.half_w + 0.1, m.r);
        let pts: Vec<P2> = (0..=40)
            .map(|j| {
                let a = PI / 2.0 + gap + ((2.0 * PI - 2.0 * gap) * j as f64) / 40.0;
                [m.x + sin(a) * (m.r - 0.1), m.z + cos(a) * (m.r - 0.1)]
            })
            .collect();
        k.rail(&pts, m.y, net_rail());
        let yx0 = m.x + (m.r * m.r - y.half_w * y.half_w).sqrt() - 0.4;
        let recs: &[(&str, u32)] =
            &[("bottom", r::IRON), ("px", r::BRASS), ("nx", r::BRASS), ("pz", r::BRASS), ("nz", r::BRASS)];
        let o = BoxOpts { solid: true, recs, ..BoxOpts::default() };
        k.cuboid(Some(r::DECK), yx0, y.x1 + 0.6, y.y - t, y.y, y.z - y.half_w, y.z + y.half_w, o);
        for s in [-1.0, 1.0] {
            let zz = y.z + s * (y.half_w - 0.05);
            k.rail(&[[yx0, zz], [y.x1 + 0.2, zz]], y.y, net_rail());
        }
        k.pipe(Some(r::IRON), [d.lift.x + d.lift.half, y.y - 6.0, y.z], [y.x1, y.y - t, y.z], 0.18, 6, false, false);
        let a = &d.course_spec.start;
        let o = SectorOpts { solid: true, rim: 0.4, rim_rec: Some(r::BRASS), ..SectorOpts::default() };
        k.sector(Some(r::DECK), a.x, a.z, 0.0, a.r, 0.0, tau, a.y, 32, o);
        k.cone(Some(r::HULL), [a.x, a.y - 0.4, a.z], [a.x, a.y - 3.2, a.z], a.r, 16);
        for c in &d.course.checkpoints {
            for [p, q] in d.checkpoint_chains(c) {
                k.pipe(Some(r::CHAIN), p, q, 0.06, 4, false, false);
            }
        }
        let ln = &d.line;
        k.cyl(Some(r::BRASS), ln.x, ln.z, 0.22, m.y, m.y + 3.2, 10, CylOpts { solid: true, ..CylOpts::default() });
        k.cyl(Some(r::GEAR), ln.x, ln.z, 0.55, m.y + 3.0, m.y + 3.15, 12, CylOpts::default());
        k.sector(Some(r::EDGE), ln.x, ln.z, ln.r - 0.08, ln.r, 0.0, tau, m.y + 0.01, 20, SectorOpts::default());
    }

    // ── the gangway
    {
        let gw = &d.gangway;
        let (dx, dz) = (gw.bx - gw.ax, gw.bz - gw.az);
        let l = hypot(&[dx, dz]);
        let (ux, uz) = (dx / l, dz / l);
        let (nx, nz, hw) = (-uz, ux, gw.w / 2.0);
        let a = [gw.ax + nx * hw, gw.az + nz * hw];
        let b = [gw.bx + nx * hw, gw.bz + nz * hw];
        let c = [gw.bx - nx * hw, gw.bz - nz * hw];
        let dd = [gw.ax - nx * hw, gw.az - nz * hw];
        k.quad(
            Some(r::DECK),
            [a[0], 0.0, a[1]],
            [b[0], 0.0, b[1]],
            [c[0], 0.0, c[1]],
            [dd[0], 0.0, dd[1]],
            Some(UP),
            None,
            true,
        );
        k.quad(
            Some(r::IRON),
            [a[0], -t, a[1]],
            [b[0], -t, b[1]],
            [c[0], -t, c[1]],
            [dd[0], -t, dd[1]],
            Some(DOWN),
            None,
            false,
        );
        for (p, q, s) in [(a, b, 1.0), (dd, c, -1.0)] {
            let n = [s * nx, 0.0, s * nz];
            k.quad(
                Some(r::BRASS),
                [p[0], -t, p[1]],
                [q[0], -t, q[1]],
                [q[0], 0.0, q[1]],
                [p[0], 0.0, p[1]],
                Some(n),
                None,
                false,
            );
            let pts = [[p[0] - s * nx * 0.05, p[1] - s * nz * 0.05], [q[0] - s * nx * 0.05, q[1] - s * nz * 0.05]];
            k.rail(&pts, 0.0, net_rail());
        }
        k.prism(Some(r::BRASS), &d.gangway_sill(), -t, 0.02, PrismOpts { bottom: true, ..PrismOpts::default() });
    }

    // ── the bridge
    {
        let c = &d.bridge;
        let solid = SectorOpts { solid: true, ..SectorOpts::default() };
        k.sector(Some(r::DECK), c.x, c.z, 0.0, c.core, 0.0, tau, c.y, 48, solid);
        let down = SectorOpts { up: false, ..SectorOpts::default() };
        k.sector(Some(r::IRON), c.x, c.z, 0.0, c.core, 0.0, tau, c.y - 1.2, 48, down);
        for rr in [6.0, 13.0] {
            k.sector(Some(r::BRASS), c.x, c.z, rr - 0.12, rr + 0.12, 0.0, tau, c.y + 0.01, 64, SectorOpts::default());
        }
        for j in 0..12 {
            let a = (j as f64 / 12.0) * PI * 2.0;
            let (s, co) = (sin(a), cos(a));
            let (ppx, ppz) = (-co * 0.08, s * 0.08);
            let y = c.y + 0.01;
            k.quad(
                Some(r::BRASS),
                [c.x + s * 6.0 + ppx, y, c.z + co * 6.0 + ppz],
                [c.x + s * 13.0 + ppx, y, c.z + co * 13.0 + ppz],
                [c.x + s * 13.0 - ppx, y, c.z + co * 13.0 - ppz],
                [c.x + s * 6.0 - ppx, y, c.z + co * 6.0 - ppz],
                Some(UP),
                None,
                false,
            );
        }
        k.sector(Some(r::GILT), c.x, c.z, 0.0, 1.6, 0.0, tau, c.y + 0.01, 24, face);
        let he = &d.helm;
        let o = CylOpts { solid: true, cap_rec: Some(r::GILT), ..CylOpts::default() };
        k.cyl(Some(r::BRASS), he.x, he.z, 0.7, c.y, c.y + 1.2, 12, o);
        {
            let (wx, wy, wz, wr, n) = (he.x, c.y + 2.6, he.z + 0.2, 1.6, 24);
            let p = |a: f64| [wx + cos(a) * wr, wy + sin(a) * wr, wz];
            let uv = |a: f64| [0.5 + cos(a) / 2.0, 0.5 + sin(a) / 2.0];
            for j in 0..n {
                let (a0, a1) = ((j as f64 / n as f64) * PI * 2.0, ((j + 1) as f64 / n as f64) * PI * 2.0);
                for w in [nz, pz] {
                    k.tri(Some(r::GEAR), [wx, wy, wz], p(a0), p(a1), [0.5, 0.5], uv(a0), uv(a1), Some(w), false);
                }
            }
            for j in 0..8 {
                let a = (j as f64 / 8.0) * PI * 2.0;
                let (a2, b2) = (
                    [wx + cos(a) * wr, wy + sin(a) * wr, wz],
                    [wx + cos(a) * (wr + 0.4), wy + sin(a) * (wr + 0.4), wz],
                );
                k.pipe(Some(r::GILT), a2, b2, 0.07, 6, false, true);
            }
            k.pipe(Some(r::BRASS), [wx, wy, wz], [wx, wy, wz + 1.2], 0.15, 8, false, false);
        }
        let co = &d.console;
        let o = BoxOpts { skip: &["bottom"], solid: true, recs: &[("top", r::GILT)], ..BoxOpts::default() };
        k.cuboid(Some(r::IRON), co.x0, co.x1, c.y, c.y + co.h, co.z0, co.z1, o);
        for j in 0..8 {
            let a = j as f64 * (PI / 4.0);
            let (x, z) = (c.x + sin(a) * (c.core - 0.5), c.z + cos(a) * (c.core - 0.5));
            k.cyl(
                Some(r::BRASS),
                x,
                z,
                0.3,
                c.y,
                c.y + 7.0,
                8,
                CylOpts { top: false, solid: true, ..CylOpts::default() },
            );
            k.cone(Some(r::GILT), [x, c.y + 7.0, z], [x, c.y + 9.5, z], 0.36, 8);
            k.cyl(Some(r::BRASS), x, z, 0.42, c.y + 2.2, c.y + 2.4, 8, CylOpts { top: false, ..CylOpts::default() });
        }
        for &[x, z] in &d.bridge_cradles {
            cradle(k, x, z, c.y);
        }
        k.cone(Some(r::HULL), [c.x, c.y - 1.2, c.z], [c.x, KT_HULL_KEEL - 2.0, c.z], c.core, 24);
    }

    // ── the Ketchmaster's cabin
    {
        let (cb, dr, h, roof) = (&d.cabin, &d.cabin_door, 5.2, 6.8);
        k.slab_with_holes(Some(r::DECK), cb.x0, cb.x1, cb.z0 - 1.2, cb.z1, 0.0, &[], UP, true);
        let cw = |k: &mut Kit, a: P2, b: P2, ya: f64, yb: f64, o: V3| {
            k.quad(
                Some(r::STONE),
                [a[0], ya, a[1]],
                [b[0], ya, b[1]],
                [b[0], yb, b[1]],
                [a[0], yb, a[1]],
                Some(o),
                None,
                true,
            );
            let tt = 0.4;
            let i = [a[0] - o[0] * tt, a[1] - o[2] * tt];
            let j = [b[0] - o[0] * tt, b[1] - o[2] * tt];
            let m = [-o[0], 0.0, -o[2]];
            k.quad(
                Some(r::STONE),
                [i[0], ya, i[1]],
                [j[0], ya, j[1]],
                [j[0], yb, j[1]],
                [i[0], yb, i[1]],
                Some(m),
                None,
                true,
            );
        };
        cw(k, [cb.x0, cb.z0], [dr.x0, cb.z0], 0.0, h, nz);
        cw(k, [dr.x1, cb.z0], [cb.x1, cb.z0], 0.0, h, nz);
        cw(k, [dr.x0, cb.z0], [dr.x1, cb.z0], 3.4, h, nz);
        cw(k, [cb.x0, cb.z0], [cb.x0, cb.z1], 0.0, h, nx);
        cw(k, [cb.x1, cb.z0], [cb.x1, cb.z1], 0.0, h, px);
        cw(k, [cb.x0, cb.z1], [cb.x1, cb.z1], 0.0, h, pz);
        let none = BoxOpts::default();
        k.cuboid(Some(r::GILT), dr.x0 - 0.3, dr.x1 + 0.3, 3.4, 3.8, cb.z0 - 0.1, cb.z0 + 0.05, none);
        for x in [dr.x0 - 0.15, dr.x1 + 0.15] {
            k.cuboid(Some(r::GILT), x - 0.15, x + 0.15, 0.0, 3.4, cb.z0 - 0.1, cb.z0 + 0.05, none);
        }
        for s in [-1.0, 1.0] {
            let xr = s * (cb.x1 + 0.4);
            let (za, zb) = (cb.z0 - 0.3, cb.z1 + 0.3);
            k.quad(
                Some(r::HULL),
                [0.0, roof, za],
                [xr, h, za],
                [xr, h, zb],
                [0.0, roof, zb],
                Some([s * 0.6, 1.0, 0.0]),
                None,
                true,
            );
            for z in [cb.z0, cb.z1] {
                let n = [0.0, 0.0, if z == cb.z0 { -1.0 } else { 1.0 }];
                let (pa, pb, pc) = ([0.0, roof, z], [s * cb.x1, h, z], [0.0, h, z]);
                k.tri(Some(r::STONE), pa, pb, pc, [0.5, 1.0], [0.0, 0.0], [0.5, 0.0], Some(n), false);
            }
        }
        k.slab_with_holes(Some(r::IRON), cb.x0, cb.x1, cb.z0, cb.z1, h, &[], DOWN, true);
        for x in [-4.4, 4.4] {
            let z = cb.z0 - 0.04;
            k.quad(
                Some(r::GLASS),
                [x - 1.0, 1.6, z],
                [x + 1.0, 1.6, z],
                [x + 1.0, 3.6, z],
                [x - 1.0, 3.6, z],
                Some(nz),
                None,
                false,
            );
        }
        let v = &d.vault;
        let o = BoxOpts { skip: &["bottom"], solid: true, recs: &[("top", r::GILT)], ..BoxOpts::default() };
        k.cuboid(Some(r::IRON), v.x - 0.8, v.x + 0.8, 0.0, 0.8, v.z - 0.5, v.z + 0.5, o);
        k.cuboid(Some(r::GILT), v.x - 0.85, v.x + 0.85, 0.8, 1.0, v.z - 0.55, v.z + 0.55, bx(&["bottom"]));
        let sl = &d.stern_lift;
        k.sector(Some(r::BRASS), sl.x, sl.z, 0.0, sl.r, 0.0, tau, 0.02, 20, face);
        for j in 0..4 {
            let a = (j as f64 / 4.0) * PI * 2.0 + PI / 4.0;
            let (x, z) = (sl.x + sin(a) * sl.r, sl.z + cos(a) * sl.r);
            k.pipe(Some(r::BRASS), [x, 0.0, z], [x, 3.0, z], 0.06, 6, false, false);
        }
        k.pipe(Some(r::CHAIN), [sl.x, 3.0, sl.z], [sl.x, h, sl.z], 0.1, 4, false, false);
    }

    // ── the masts, the sail-vanes and the rigging
    let masts = d.masts();
    for m in &masts {
        let main = m.y0 == 0.0;
        let o = CylOpts { solid: main, cap_rec: Some(r::GILT), ..CylOpts::default() };
        k.cyl(Some(r::BRASS), m.x, m.z, m.r, m.y0, m.y1, 12, o);
        let mut y = m.y0 + 4.0;
        while y < m.y1 {
            k.cyl(Some(r::IRON), m.x, m.z, m.r + 0.08, y, y + 0.3, 12, CylOpts { top: false, ..CylOpts::default() });
            y += 6.0;
        }
        let [lo, hi, reach] = m.vanes;
        let vz = m.z + KT_VANE_DZ;
        for s in [-1.0, 1.0] {
            let (n, mid) = (5, (lo + hi) / 2.0);
            let p = |a: f64| [m.x + s * cos(a) * reach, mid + sin(a) * (hi - lo) * 0.9, vz];
            for j in 0..n {
                let (a0, a1) = (-0.9 + (1.8 * j as f64) / n as f64, -0.9 + (1.8 * (j + 1) as f64) / n as f64);
                let (u0, u1) = (j as f64 / n as f64, (j + 1) as f64 / n as f64);
                for w in [pz, nz] {
                    k.tri(
                        Some(r::VANE),
                        [m.x + s * m.r, mid, vz],
                        p(a0),
                        p(a1),
                        [0.5, 1.0],
                        [u0, 0.0],
                        [u1, 0.0],
                        Some(w),
                        false,
                    );
                }
            }
            k.pipe(Some(r::BRASS), [m.x, mid, vz], [m.x + s * reach, mid, vz], 0.18, 6, false, false);
            k.pipe(Some(r::CHAIN), [m.x, m.y1 - 2.0, m.z], [s * 12.8, bh, m.z - 8.0], 0.04, 4, false, false);
            k.pipe(Some(r::CHAIN), [m.x, m.y1 - 2.0, m.z], [s * 12.8, bh, m.z + 8.0], 0.04, 4, false, false);
        }
        if main {
            let o = SectorOpts { rim: 1.0, rim_rec: Some(r::BRASS), ..SectorOpts::default() };
            k.sector(Some(r::IRON), m.x, m.z, 0.0, 1.8, 0.0, tau, 36.0, 16, o);
            k.sector(
                Some(r::IRON),
                m.x,
                m.z,
                0.0,
                1.8,
                0.0,
                tau,
                35.0,
                16,
                SectorOpts { up: false, ..SectorOpts::default() },
            );
        }
    }
    let [main, mizzen] = masts;
    let mh = [main.x, main.y1 - 1.0, main.z];
    let zh = [mizzen.x, mizzen.y1 - 1.0, mizzen.z];
    k.pipe(Some(r::CHAIN), [0.0, 8.0, -20.0], mh, 0.05, 4, false, false);
    k.pipe(Some(r::CHAIN), mh, zh, 0.05, 4, false, false);
    k.pipe(Some(r::CHAIN), zh, [0.0, 6.8, d.cabin.z0 + 2.0], 0.05, 4, false, false);
    let js = d.jackstay();
    k.pipe(Some(r::BRASS), [js.x, js.fore[0], js.fore[1]], [js.x, js.aft[0], js.aft[1]], 0.14, 6, false, false);

    // ── the lamps
    let spots = d.lamp_spots();
    let mut lk = Kit::new(false);
    for s in spots.up.iter().chain(&spots.below).chain(&spots.cabin) {
        lamp(&mut lk, s);
    }

    Ship { model: pack_ketch(&kit.f), hit: kit.hit.unwrap_or_default(), lights: d.lights(), lamps: pack_ketch(&lk.f) }
}
