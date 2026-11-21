//! The film's set's landmarks (`src/ui/intro/set/capitalImperial.js`): the White-Gold Tower, the walls, the
//! Colosseum, the Temple of the One, Talos's dragon, the Nine Divines, the Prison, the University, the Waterfront and
//! Talos Bridge, as the film was shot on them. Grown on dfo-scene's MeshBuilder with its capital shape kit (the set's
//! `src/ui/intro/set/capitalShapes.js` is the game's, less what the game added since), in the JS's order and arithmetic.

use super::set_city::{self as city, m, polar, P2};
use dfo_js::jsmath::hypot;
use dfo_scene::makers::js::{atan2, cos, sin, PI};
use dfo_scene::makers::meshkit::{translated, MeshBuilder, Model, Tex, V3};
use dfo_scene::makers::paint::art;
use dfo_scene::makers::shapes::{
    blob, cap, cap_art, dark_door, dome, framed, gable_roof, gated_run, hall, ledge, ledge0, limb, limb_n, merlons0,
    pyramid, ring, robed_figure, round_tower, square_tower, taper, vr, vru, wall_run, wall_run0, Blob, RoundTower,
    SquareTower, Taper,
};

const MARBLE: Tex = cap_art(art::MARBLE);
const GOLD: Tex = cap_art(art::GOLD);
const STONE: Tex = cap_art(art::WALL_STONE);
const BRIDGE: Tex = cap_art(art::BRIDGE_STONE);
const DARK: Tex = cap_art(art::DARK);
const SLATE: Tex = cap_art(art::BLUE_SLATE);
const ROOF: Tex = cap_art(art::ROOF);
const TIMBER: Tex = cap_art(art::TIMBER);
const SAND: Tex = cap_art(art::SANDSTONE);
const OCHRE: Tex = cap_art(art::OCHRE);
const BRONZE: Tex = cap_art(art::BRONZE);

fn unit3(v: V3) -> V3 {
    let l = match hypot(&v) {
        0.0 => 1.0,
        l => l,
    };
    [v[0] / l, v[1] / l, v[2] / l]
}

fn unit2(v: P2) -> P2 {
    let l = match hypot(&v) {
        0.0 => 1.0,
        l => l,
    };
    [v[0] / l, v[1] / l]
}

fn neg(v: V3) -> V3 {
    [-v[0], -v[1], -v[2]]
}

fn cross(u: V3, v: V3) -> V3 {
    [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]]
}

/// JS `Math.sign`: 0 stays 0.
fn sign(v: f64) -> f64 {
    if v > 0.0 {
        1.0
    } else if v < 0.0 {
        -1.0
    } else {
        v
    }
}

/// A face's unit normal from three of its corners, turned to face `hint`'s way.
fn face_normal(a: V3, b: V3, c: V3, hint: V3) -> V3 {
    let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
    let n = unit3(cross(u, v));
    if n[0] * hint[0] + n[1] * hint[1] + n[2] * hint[2] < 0.0 {
        neg(n)
    } else {
        n
    }
}

/// src/ui/intro/set/capitalShapes.js corner at a fractional index (the kit's takes a whole one).
fn corner_at(n: f64, i: f64, r: f64, y: f64) -> V3 {
    let a = (i / n) * PI * 2.0;
    [cos(a) * r, y, sin(a) * r]
}

fn phased(phase: f64, v_repeat: f64, u_repeat: f64) -> Taper<'static> {
    Taper { phase, v_repeat, u_repeat, skip: None }
}

/// The White-Gold Tower: its plinth, its banded shaft, its fins, gallery, crown, spire and door.
pub fn imperial_tower() -> Model {
    use m::tower::*;
    let mut mb = MeshBuilder::new();
    let (n, phase) = (8, PI / 8.0);
    let r_at = |y: f64| SHAFT_R0 + (SHAFT_R1 - SHAFT_R0) * ((y - PLINTH_H) / (SHAFT_TOP - PLINTH_H));
    taper(&mut mb, MARBLE, n, PLINTH_R, -3.0, PLINTH_R, PLINTH_H, phased(phase, 8.0, 6.0));
    ring(&mut mb, MARBLE, n, SHAFT_R0, PLINTH_R, PLINTH_H, phase, None);
    taper(&mut mb, MARBLE, n, SHAFT_R0, PLINTH_H, SHAFT_R1, SHAFT_TOP, phased(phase, 16.0, 4.0));
    let mut y = BAND;
    while y <= SHAFT_TOP - 10.0 {
        ledge(&mut mb, GOLD, n, r_at(y) + 0.8, r_at(y), y - 2.0, y, phase, None);
        y += BAND;
    }
    for i in 0..n {
        let a = (i as f64 / n as f64) * PI * 2.0 + phase;
        let (ux, uz) = (cos(a), sin(a));
        let (nx, nz, t) = (-uz, ux, FIN_THICK / 2.0);
        let in_b = [ux * (r_at(PLINTH_H) - 1.0), PLINTH_H, uz * (r_at(PLINTH_H) - 1.0)];
        let out_b = [ux * FIN_R, PLINTH_H, uz * FIN_R];
        let in_t = [ux * (r_at(FIN_TOP) - 1.0), FIN_TOP, uz * (r_at(FIN_TOP) - 1.0)];
        let out_t = [ux * (r_at(FIN_TOP) + 2.5), FIN_TOP, uz * (r_at(FIN_TOP) + 2.5)];
        let off = |p: V3, s: f64| [p[0] + nx * t * s, p[1], p[2] + nz * t * s];
        for s in [1.0, -1.0] {
            let uv = [[0.0, 0.0], [4.0, 0.0], [4.0, -24.0], [0.0, -24.0]];
            mb.quad_uv(MARBLE, off(in_b, s), off(out_b, s), off(out_t, s), off(in_t, s), [nx * s, 0.0, nz * s], uv);
        }
        let e = [out_t[0] - out_b[0], out_t[1] - out_b[1], out_t[2] - out_b[2]];
        let mut out_n = unit3([nz * e[1], -(nz * e[0] - nx * e[2]), -nx * e[1]]);
        if out_n[0] * ux + out_n[2] * uz < 0.0 {
            out_n = neg(out_n);
        }
        let uv = [[0.0, 0.0], [0.6, 0.0], [0.6, -24.0], [0.0, -24.0]];
        mb.quad_uv(MARBLE, off(out_b, 1.0), off(out_b, -1.0), off(out_t, -1.0), off(out_t, 1.0), out_n, uv);
        mb.quad(GOLD, off(out_t, 1.0), off(out_t, -1.0), off(in_t, -1.0), off(in_t, 1.0), [0.0, 1.0, 0.0]);
    }
    ledge(&mut mb, MARBLE, n, GALLERY_R, SHAFT_R1, SHAFT_TOP, GALLERY_TOP, phase, None);
    ledge(&mut mb, GOLD, n, GALLERY_R + 0.8, GALLERY_R, GALLERY_TOP - 2.0, GALLERY_TOP + 0.4, phase, None);
    taper(&mut mb, MARBLE, n, CROWN_R0, GALLERY_TOP, CROWN_R1, CROWN_TOP, phased(phase, 12.0, 1.0));
    ledge(&mut mb, GOLD, n, CROWN_R1 + 1.2, CROWN_R1, CROWN_TOP - 3.0, CROWN_TOP, phase, None);
    taper(&mut mb, GOLD, n, CROWN_R1, CROWN_TOP, 0.05, SPIRE_TOP, phased(phase, 16.0, 1.0));
    let (dx, w) = (PLINTH_R * cos(PI / 8.0) + 0.05, DOOR);
    mb.quad(DARK, [dx, 0.0, -w], [dx, 0.0, w], [dx, w * 2.4, w], [dx, w * 2.4, -w], [1.0, 0.0, 0.0]);
    let (gx, y0, y1) = (dx + 0.02, w * 2.4, w * 2.4 + 1.6);
    mb.quad(GOLD, [gx, y0, -w - 1.0], [gx, y0, w + 1.0], [gx, y1, w + 1.0], [gx, y1, -w - 1.0], [1.0, 0.0, 0.0]);
    mb.build()
}

/// A gate's half-width in degrees on a ring of radius r.
fn gate_deg(gate: f64, r: f64) -> f64 {
    (gate / 2.0 / r) * (180.0 / PI)
}

/// A ring wall's chords, from bearing e back to s, cut back where a gate stands.
fn ring_runs(r: f64, step: f64, gates: &[f64], half: f64) -> Vec<[P2; 2]> {
    let mut runs = Vec::new();
    let mut b = 0.0;
    while b < 360.0 - 1e-9 {
        let (mut s, mut e, mut skip) = (b, b + step, false);
        for &g0 in gates {
            for g in [g0, g0 + 360.0, g0 - 360.0] {
                if s >= g - half && e <= g + half {
                    skip = true;
                } else if s < g + half && s > g - half {
                    s = g + half;
                } else if e > g - half && e < g + half {
                    e = g - half;
                } else if s < g - half && e > g + half {
                    runs.push([polar(g - half, r), polar(s, r)]);
                    s = g + half;
                }
            }
        }
        if !skip && e > s {
            runs.push([polar(e, r), polar(s, r)]);
        }
        b += step;
    }
    runs
}

/// The palace wall round Green Emperor Way, a gate and two turrets to each district.
pub fn palace_wall() -> Model {
    use m::palace_wall::*;
    let mut mb = MeshBuilder::new();
    let gates: Vec<f64> = city::IMPERIAL_SECTORS.iter().map(|&(_, b)| b + 30.0).collect();
    let half = gate_deg(GATE + 0.5, R);
    for [p, q] in ring_runs(R, 360.0 / SIDES, &gates, half) {
        wall_run0(&mut mb, STONE, p, q, THICK, H);
        merlons0(&mut mb, STONE, p, q, THICK, H);
    }
    for g in gates {
        for side in [1.0, -1.0] {
            let [x, z] = polar(g + side * (half + gate_deg(TOWER_R * 2.0 + 1.0, R)), R);
            round_tower(&mut mb, x, z, TOWER_R, TOWER_H, RoundTower { sides: 12, ..RoundTower::default() });
        }
    }
    mb.build()
}

/// The emperors' tombs: a ring of marble mausolea, each door toward the tower.
pub fn emperors_tombs() -> Model {
    use m::tombs::*;
    let mut mb = MeshBuilder::new();
    for i in 0..N {
        let [x, z] = polar(22.5 + i as f64 * (360.0 / N as f64), R);
        hall(&mut mb, MARBLE, x, z, W + 2.0, W + 2.0, -1.0, 0.6, 0.25);
        hall(&mut mb, MARBLE, x, z, W, W, 0.6, H, 0.25);
        pyramid(&mut mb, MARBLE, x, z, W + 1.0, W + 1.0, H, W * 0.55);
        mb.box_(GOLD, [x, H + W * 0.55 + 0.6, z], [1.2, 1.2, 1.2], 0.5);
        let [ux, uz] = unit2([-x, -z]);
        let axis = if ux.abs() > uz.abs() { [sign(ux), 0.0] } else { [0.0, sign(uz)] };
        dark_door(&mut mb, DARK, x + axis[0] * (W / 2.0), z + axis[1] * (W / 2.0), 2.6, 5.0, axis, 0.0);
    }
    mb.build()
}

/// A watch tower of the city wall: its drum, its parapet of merlons, its turret under a slate cone.
fn watch_tower(mb: &mut MeshBuilder, x: f64, z: f64) {
    let (r, h) = (m::city_wall::WATCH_R, m::city_wall::WATCH_H);
    translated(mb, x, 0.0, z, |mb| {
        taper(mb, STONE, 20, r + 1.5, -3.0, r, 6.0, vru(6.0, 4.0));
        taper(mb, STONE, 20, r, 6.0, r, h, vru(6.0, 4.0));
        ledge0(mb, STONE, 20, r + 1.4, r - 0.5, h, h + 2.0);
        for i in 0..20 {
            let [mx, _, mz] = corner_at(20.0, i as f64 + 0.5, r + 0.8, 0.0);
            mb.box_(STONE, [mx, h + 2.9, mz], [1.6, 1.8, 1.6], 0.4);
        }
        taper(mb, STONE, 16, r * 0.55, h + 2.0, r * 0.55, h + 12.0, vru(6.0, 2.0));
        taper(mb, SLATE, 16, r * 0.55 + 1.0, h + 12.0, 0.05, h + 12.0 + r * 0.9, vru(4.0, 2.0));
    });
}

/// The city wall: its chords and towers, its four gates, its six watch towers.
pub fn city_wall() -> Model {
    use m::city_wall::*;
    let mut mb = MeshBuilder::new();
    let half = gate_deg(GATE, R);
    let watch: Vec<f64> = city::IMPERIAL_SECTORS.iter().map(|&(_, b)| b).collect();
    for [p, q] in ring_runs(R, TOWER_EVERY, &GATES, half) {
        wall_run0(&mut mb, STONE, p, q, THICK, H);
        merlons0(&mut mb, STONE, p, q, THICK, H);
    }
    let mut b = 0.0;
    while b < 360.0 {
        let clear =
            GATES.iter().all(|&g| (((b - g + 540.0) % 360.0) - 180.0).abs() > half + gate_deg(TOWER_R * 2.0 + 4.0, R));
        if !watch.contains(&b) && clear {
            let [x, z] = polar(b, R);
            round_tower(&mut mb, x, z, TOWER_R, TOWER_H, RoundTower::default());
        }
        b += TOWER_EVERY;
    }
    for [x, z] in city::watch_towers_at() {
        watch_tower(&mut mb, x, z);
    }
    for g in GATES {
        let (a, c) = (polar(g + half, R), polar(g - half, R));
        translated(&mut mb, 0.0, GATE_H, 0.0, |mb| wall_run(mb, STONE, a, c, THICK, H - GATE_H, 0.0, 6.0));
        for side in [1.0, -1.0] {
            let [x, z] = polar(g + side * (half + gate_deg(TOWER_R + 1.0, R)), R);
            round_tower(&mut mb, x, z, TOWER_R, TOWER_H + 6.0, RoundTower::default());
        }
    }
    mb.build()
}

/// The walls between the districts, a gate at each one's middle.
pub fn district_walls() -> Model {
    use m::district_wall::*;
    let mut mb = MeshBuilder::new();
    for (_, b) in city::IMPERIAL_SECTORS {
        let p = polar(b, m::palace_wall::R + m::palace_wall::THICK / 2.0 + 0.5);
        let q = polar(b, m::city_wall::R - m::city_wall::THICK / 2.0 - 0.5);
        let len = hypot(&[q[0] - p[0], q[1] - p[1]]);
        gated_run(&mut mb, STONE, p, q, THICK, H, len / 2.0, GATE, GATE_H, 3.0);
    }
    mb.build()
}

/// The Colosseum: three tiers of arches, its stands, its floor's wall and its sand, a way in on each axis.
pub fn colosseum() -> Model {
    use m::colosseum::*;
    let mut mb = MeshBuilder::new();
    let [cx, cz] = polar(B, R);
    let (n, tier_h) = (64u32, H / TIERS);
    let p = |a: f64, sx: f64, sz: f64, y: f64| [cx + cos(a) * RX * sx, y, cz + sin(a) * RZ * sz];
    let f = |a: f64, y: f64| [cx + cos(a) * FLOOR[0], y, cz + sin(a) * FLOOR[1]];
    let inner = 0.82;
    let gate_at = |a: f64| {
        let m = p(a, 0.9, 0.9, 0.0);
        city::colosseum_gate(m[0] - cx, m[2] - cz)
    };
    let tiers = TIERS as u32;
    for i in 0..n {
        let a0 = (i as f64 / n as f64) * PI * 2.0;
        let a1 = ((i + 1) as f64 / n as f64) * PI * 2.0;
        let am = (a0 + a1) / 2.0;
        let gate = gate_at(am);
        let n_out = unit3([cos(am) / RX, 0.0, sin(am) / RZ]);
        for t in 0..tiers {
            let y0 = t as f64 * tier_h;
            let y1 = y0 + tier_h;
            if t == 0 && gate {
                let yl = y0 + tier_h * 0.8;
                mb.quad(
                    SAND,
                    p(a0, 1.0, 1.0, yl),
                    p(a1, 1.0, 1.0, yl),
                    p(a1, 1.0, 1.0, y1),
                    p(a0, 1.0, 1.0, y1),
                    n_out,
                );
                continue;
            }
            let yb = if t == 0 { -3.0 } else { y0 };
            let uv = [[0.0, 0.0], [1.0, 0.0], [1.0, -tier_h / 6.0], [0.0, -tier_h / 6.0]];
            let (q0, q1, q2, q3) = (p(a0, 1.0, 1.0, yb), p(a1, 1.0, 1.0, yb), p(a1, 1.0, 1.0, y1), p(a0, 1.0, 1.0, y1));
            mb.quad_uv(SAND, q0, q1, q2, q3, n_out, uv);
            let (m0, m1, e) = (a0 * 0.78 + a1 * 0.22, a0 * 0.22 + a1 * 0.78, 1.004);
            let (ya, yt) = (y0 + 0.6, y0 + tier_h * 0.72);
            mb.quad(DARK, p(m0, e, e, ya), p(m1, e, e, ya), p(m1, e, e, yt), p(m0, e, e, yt), n_out);
        }
        let (t0, t1) = (p(a0, inner, inner, H), p(a1, inner, inner, H));
        mb.quad(SAND, p(a0, 1.0, 1.0, H), p(a1, 1.0, 1.0, H), t1, t0, [0.0, 1.0, 0.0]);
        if gate {
            continue;
        }
        let (low0, low1) = (f(a0, 4.0), f(a1, 4.0));
        let run = hypot(&[t0[0] - low0[0], t0[2] - low0[2]]);
        let nrm = face_normal(low0, low1, t1, [-cos(am), 1.0, -sin(am)]);
        mb.quad_uv(SAND, low0, low1, t1, t0, nrm, [[0.0, 0.0], [1.0, 0.0], [1.0, -run / 4.0], [0.0, -run / 4.0]]);
        let wall_n = unit3([-cos(am) / FLOOR[0], 0.0, -sin(am) / FLOOR[1]]);
        mb.quad(STONE, f(a0, 0.0), f(a1, 0.0), f(a1, 4.0), f(a0, 4.0), wall_n);
    }
    for i in 0..n {
        let a0 = (i as f64 / n as f64) * PI * 2.0;
        let a1 = ((i + 1) as f64 / n as f64) * PI * 2.0;
        mb.tri(OCHRE, [cx, 0.05, cz], f(a0, 0.05), f(a1, 0.05), [0.0, 1.0, 0.0]);
    }
    mb.build()
}

/// The Temple of the One: its nave, its slate roof, its gilt dome and its two towers either side of its doors.
pub fn temple_of_the_one() -> Model {
    use m::temple::*;
    let mut mb = MeshBuilder::new();
    let [x, z] = polar(B, R);
    hall(&mut mb, MARBLE, x, z, W + 4.0, L + 4.0, -1.0, 1.0, 0.25);
    hall(&mut mb, MARBLE, x, z, W, L, 1.0, H, 0.25);
    gable_roof(&mut mb, SLATE, MARBLE, x, z, L, W, H, W * 0.36, false, 0.8);
    translated(&mut mb, x, 0.0, z, |mb| {
        taper(mb, MARBLE, 16, DOME_R, H, DOME_R, H + 12.0, vr(6.0));
        ledge0(mb, GOLD, 16, DOME_R + 0.6, DOME_R, H + 11.0, H + 12.6);
    });
    dome(&mut mb, GOLD, x, H + 12.6, z, DOME_R, DOME_R * 0.9, 16, 6, 0.0);
    mb.box_(GOLD, [x, H + 12.6 + DOME_R * 0.9 + 2.0, z], [1.4, 4.0, 1.4], 0.5);
    let front = z - L / 2.0;
    for side in [1.0, -1.0] {
        let (tx, tz) = (x + side * (W / 2.0 - TOWER_S / 2.0), front + TOWER_S / 2.0);
        let o = SquareTower { roof_h: Some(0.0), wall: MARBLE, ..SquareTower::default() };
        square_tower(&mut mb, tx, tz, TOWER_S, TOWER_H, o);
        pyramid(&mut mb, SLATE, tx, tz, TOWER_S + 0.6, TOWER_S + 0.6, TOWER_H + 1.4, TOWER_S * 1.8);
    }
    for dx in [-9.0, 0.0, 9.0] {
        let (w, h) = if dx != 0.0 { (4.0, 8.0) } else { (6.0, 12.0) };
        dark_door(&mut mb, DARK, x + dx, front, w, h, [0.0, -1.0], 0.0);
    }
    mb.build()
}

/// Talos Plaza's bronze dragon on its stepped plinth, facing east.
pub fn talos_statue() -> Model {
    use m::statue::*;
    let mut mb = MeshBuilder::new();
    let [x, z] = polar(B, R);
    let p = PLINTH;
    hall(&mut mb, MARBLE, x, z, p + 6.0, p + 6.0, -1.0, 1.2, 0.25);
    hall(&mut mb, MARBLE, x, z, p + 2.0, p + 2.0, 1.2, 2.4, 0.25);
    hall(&mut mb, MARBLE, x, z, p, p, 2.4, 8.0, 0.25);
    let (y, f) = (8.0, 1.0);
    blob(&mut mb, BRONZE, x, y + 4.5, z, 5.2, 2.6, 2.6, Blob { n: 12, rings: 7, rough: 0.05, seed: 0x7a1 });
    limb(&mut mb, BRONZE, [x + 4.0 * f, y + 5.5, z], [x + 7.0 * f, y + 11.0, z], 1.7, 1.1, 10, 6.0);
    blob(&mut mb, BRONZE, x + 8.4 * f, y + 12.0, z, 2.2, 1.3, 1.2, Blob { n: 10, rings: 5, rough: 0.06, seed: 0x7a2 });
    for side in [1.0, -1.0] {
        let (a, b) = ([x + 9.0 * f, y + 13.0, z + side * 0.6], [x + 7.4 * f, y + 15.5, z + side * 1.2]);
        limb_n(&mut mb, BRONZE, a, b, 0.35, 0.05, 6);
    }
    limb_n(&mut mb, BRONZE, [x - 4.5 * f, y + 4.0, z], [x - 8.0 * f, y + 1.5, z + 3.0], 1.4, 0.8, 8);
    limb_n(&mut mb, BRONZE, [x - 8.0 * f, y + 1.5, z + 3.0], [x - 6.5 * f, y - 4.0, z + 5.5], 0.8, 0.25, 8);
    for [lx, lz] in [[3.0, 2.0], [3.0, -2.0], [-3.0, 2.0], [-3.0, -2.0]] {
        let (a, b) = ([x + lx * f, y + 3.5, z + lz * 0.8], [x + lx * f * 1.1, y, z + lz * 1.2]);
        limb_n(&mut mb, BRONZE, a, b, 0.9, 0.6, 8);
    }
    for side in [1.0, -1.0] {
        let root = [x + 1.5 * f, y + 6.5, z + side * 1.8];
        let tips = [
            [x + 3.0 * f, y + 15.0, z + side * 9.0],
            [x - 2.0 * f, y + 13.0, z + side * 11.0],
            [x - 6.0 * f, y + 9.0, z + side * 9.5],
            [x - 4.0 * f, y + 6.5, z + side * 4.0],
        ];
        for w in tips.windows(2) {
            let (a, b) = (w[0], w[1]);
            let u = [a[0] - root[0], a[1] - root[1], a[2] - root[2]];
            let v = [b[0] - root[0], b[1] - root[1], b[2] - root[2]];
            let nrm = unit3(cross(u, v));
            mb.tri(BRONZE, root, a, b, nrm);
            mb.tri(BRONZE, root, a, b, neg(nrm));
        }
    }
    mb.build()
}

/// The Arboretum's Nine Divines: eight robed figures round Talos at the middle of a kerbed court.
pub fn nine_divines() -> Model {
    use m::divines::*;
    let mut mb = MeshBuilder::new();
    let [cx, cz] = city::divines_at();
    for (i, [x, z]) in city::divine_plinths().into_iter().enumerate() {
        hall(&mut mb, MARBLE, x, z, PLINTH + 1.0, PLINTH + 1.0, -1.0, 0.5, 0.25);
        hall(&mut mb, MARBLE, x, z, PLINTH, PLINTH, 0.5, PLINTH_H, 0.25);
        let face = unit3([cx - x, 0.0, cz - z]);
        robed_figure(&mut mb, MARBLE, x, z, PLINTH_H, FIGURE, [face[0], face[2]], (i % 4) as i32);
    }
    let (tp, ty, k) = (TALOS_PLINTH, TALOS_PLINTH_H, TALOS / 11.0);
    let face = unit2([-cx, -cz]);
    let p = framed(cx, cz, face);
    hall(&mut mb, MARBLE, cx, cz, tp + 3.0, tp + 3.0, -1.0, ty * 0.35, 0.25);
    hall(&mut mb, MARBLE, cx, cz, tp, tp, ty * 0.35, ty, 0.25);
    for side in [1.0, -1.0] {
        let (a, b) = (p(0.0, side * 0.75 * k, ty), p(0.2 * k, side * 0.7 * k, ty + 5.0 * k));
        limb_n(&mut mb, MARBLE, a, b, 0.55 * k, 0.65 * k, 8);
    }
    translated(&mut mb, cx, ty + 5.0 * k, cz, |mb| {
        taper(mb, MARBLE, 10, 1.3 * k, 0.0, 1.6 * k, 3.4 * k, vr(2.0));
        taper(mb, MARBLE, 10, 1.6 * k, 3.4 * k, 0.5 * k, 4.0 * k, vr(1.0));
    });
    for side in [1.0, -1.0] {
        let [bx, by, bz] = p(0.0, side * 1.7 * k, ty + 8.2 * k);
        blob(&mut mb, MARBLE, bx, by, bz, 0.8 * k, 0.6 * k, 0.8 * k, Blob { n: 8, rings: 4, rough: 0.0, seed: 0xd9 });
    }
    let o = Blob { n: 8, rings: 5, rough: 0.0, seed: 0xda };
    blob(&mut mb, MARBLE, cx, ty + 9.7 * k, cz, 0.7 * k, 0.85 * k, 0.7 * k, o);
    let sword_hand = p(0.5 * k, 1.9 * k, ty + 11.2 * k);
    limb_n(&mut mb, MARBLE, p(0.0, 1.75 * k, ty + 8.2 * k), sword_hand, 0.42 * k, 0.32 * k, 6);
    limb_n(&mut mb, GOLD, sword_hand, p(0.9 * k, 2.2 * k, ty + 16.5 * k), 0.22 * k, 0.04 * k, 4);
    let (ga, gb) = (p(0.5 * k, 1.3 * k, ty + 11.2 * k), p(0.5 * k, 2.5 * k, ty + 11.2 * k));
    limb_n(&mut mb, GOLD, ga, gb, 0.12 * k, 0.12 * k, 4);
    let (sa, sb) = (p(0.0, -1.75 * k, ty + 8.2 * k), p(1.1 * k, -1.4 * k, ty + 6.4 * k));
    limb_n(&mut mb, MARBLE, sa, sb, 0.42 * k, 0.32 * k, 6);
    let sc = p(1.4 * k, -1.3 * k, ty + 6.4 * k);
    translated(&mut mb, sc[0], sc[1] - 1.6 * k, sc[2], |mb| {
        taper(mb, BRONZE, 10, 1.25 * k, 0.0, 1.25 * k, 3.2 * k, vr(1.0));
    });
    let n = 48;
    let gap = 12.0 / COURT;
    for i in 0..n {
        let a0 = (i as f64 / n as f64) * PI * 2.0;
        let a1 = ((i + 1) as f64 / n as f64) * PI * 2.0;
        let am = (a0 + a1) / 2.0;
        let to_tower = atan2(-cz, -cx);
        if (((am - to_tower + 3.0 * PI) % (2.0 * PI)) - PI).abs() < gap {
            continue;
        }
        let a = [cx + cos(a1) * COURT, cz + sin(a1) * COURT];
        let b = [cx + cos(a0) * COURT, cz + sin(a0) * COURT];
        wall_run(&mut mb, MARBLE, a, b, 0.8, 0.45, 0.5, 2.0);
    }
    mb.build()
}

/// A square compound's curtain wall, merlons out, a tower at each corner and its gates.
#[allow(clippy::too_many_arguments)]
fn compound(
    mb: &mut MeshBuilder,
    x: f64,
    z: f64,
    half: f64,
    h: f64,
    tower: impl Fn(&mut MeshBuilder, f64, f64),
    gates: &[[f64; 2]],
    gate_w: f64,
    gate_h: f64,
) {
    let c = [[x - half, z - half], [x + half, z - half], [x + half, z + half], [x - half, z + half]];
    for i in 0..4 {
        let (p, q) = (c[(i + 1) % 4], c[i]);
        match gates.iter().find(|g| g[0] == i as f64) {
            Some(g) => gated_run(mb, STONE, p, q, 4.0, h, g[1], gate_w, gate_h, 3.0),
            None => {
                wall_run0(mb, STONE, p, q, 4.0, h);
                merlons0(mb, STONE, p, q, 4.0, h);
            }
        }
    }
    for [cx, cz] in c {
        tower(mb, cx, cz);
    }
}

/// The Imperial Prison: its curtain and corner towers, the Bastion in its yard, the Legion's hall.
pub fn imperial_prison() -> Model {
    use m::prison::*;
    let mut mb = MeshBuilder::new();
    let [x, z] = city::prison_at();
    let tower =
        |mb: &mut MeshBuilder, cx: f64, cz: f64| square_tower(mb, cx, cz, TOWER, H + 10.0, SquareTower::default());
    compound(&mut mb, x, z, HALF, H, tower, &city::prison_gates(), 12.0, 10.0);
    let o = RoundTower { sides: 20, roof_h: Some(BASTION_R * 1.2), ..RoundTower::default() };
    round_tower(&mut mb, x, z, BASTION_R, BASTION_H, o);
    let (hx, hz) = (x - HALF * 0.45, z - HALF * 0.35);
    hall(&mut mb, STONE, hx, hz, 44.0, 16.0, -1.0, 10.0, 0.25);
    gable_roof(&mut mb, ROOF, STONE, hx, hz, 44.0, 16.0, 10.0, 6.0, true, 0.8);
    dark_door(&mut mb, DARK, hx, hz + 8.0, 3.0, 5.0, [0.0, 1.0], 0.0);
    mb.build()
}

/// The Arcane University: its curtain and round corner towers, the Arch-Mage's tower, its domed hall.
pub fn arcane_university() -> Model {
    use m::university::*;
    let mut mb = MeshBuilder::new();
    let [x, z] = polar(B, R);
    let tower = |mb: &mut MeshBuilder, cx: f64, cz: f64| {
        round_tower(mb, cx, cz, TOWER, H + 8.0, RoundTower { roof: SLATE, ..RoundTower::default() })
    };
    compound(&mut mb, x, z, HALF, H, tower, &city::university_gates(), 10.0, 8.0);
    let [tx, tz] = city::university_tower_at();
    translated(&mut mb, tx, 0.0, tz, |mb| {
        taper(mb, MARBLE, 16, SPIRE_R, -3.0, SPIRE_R * 0.75, SPIRE_H, vru(10.0, 2.0));
        ledge(mb, GOLD, 16, SPIRE_R * 0.75 + 1.2, SPIRE_R * 0.75, SPIRE_H - 2.0, SPIRE_H + 1.0, 0.0, None);
        taper(mb, SLATE, 16, SPIRE_R * 0.75 + 1.0, SPIRE_H + 1.0, 0.05, SPIRE_H + 34.0, vr(6.0));
    });
    dark_door(&mut mb, DARK, tx - SPIRE_R - 0.1, tz, 3.0, 6.0, [-1.0, 0.0], 0.0);
    let [hx, hz] = city::university_hall_at();
    hall(&mut mb, MARBLE, hx, hz, HALL, HALL, -1.0, 14.0, 0.25);
    translated(&mut mb, hx, 0.0, hz, |mb| cap(mb, MARBLE, 16, HALL / 2.0 - 4.0, 14.01, 1.0, 0.0));
    dome(&mut mb, SLATE, hx, 14.0, hz, HALL / 2.0 - 4.0, HALL * 0.4, 16, 6, 0.0);
    dark_door(&mut mb, DARK, hx, hz - HALL / 2.0, 5.0, 8.0, [0.0, -1.0], 0.0);
    mb.build()
}

/// The Waterfront: its quay along the shore, its piers on their posts, the light on the third.
pub fn waterfront() -> Model {
    use m::waterfront::*;
    let mut mb = MeshBuilder::new();
    let step = 2.0;
    let mut b = B0;
    while b < B1 - 1e-9 {
        let (p, q) = (polar(B1.min(b + step), R1), polar(b, R1));
        wall_run(&mut mb, STONE, p, q, 3.0, DECK, 4.0, 3.0);
        b += step;
    }
    for (i, b) in PIERS.into_iter().enumerate() {
        let [ux, uz] = polar(b, 1.0);
        let from = R1 - 1.0;
        let len = PIER_TO - from;
        let c = polar(b, from + len / 2.0);
        let (tx, tz) = (-uz, ux);
        let p = |s: f64, t: f64, y: f64| [c[0] + ux * s + tx * t, y, c[1] + uz * s + tz * t];
        let (hw, hl) = (PIER_W / 2.0, len / 2.0);
        let uv = [[0.0, 0.0], [len / 3.0, 0.0], [len / 3.0, -PIER_W / 3.0], [0.0, -PIER_W / 3.0]];
        mb.quad_uv(TIMBER, p(-hl, -hw, DECK), p(hl, -hw, DECK), p(hl, hw, DECK), p(-hl, hw, DECK), [0.0, 1.0, 0.0], uv);
        for side in [1.0, -1.0] {
            let (sw, lo) = (side * hw, DECK - 0.5);
            mb.quad(
                TIMBER,
                p(-hl, sw, lo),
                p(hl, sw, lo),
                p(hl, sw, DECK),
                p(-hl, sw, DECK),
                [tx * side, 0.0, tz * side],
            );
        }
        let lo = DECK - 0.5;
        mb.quad(TIMBER, p(hl, -hw, lo), p(hl, hw, lo), p(hl, hw, DECK), p(hl, -hw, DECK), [ux, 0.0, uz]);
        let mut s = -hl + 2.0;
        while s < hl {
            for side in [1.0, -1.0] {
                let [px, _, pz] = p(s, side * (hw - 0.4), 0.0);
                mb.box_(TIMBER, [px, (DECK - 4.0) / 2.0, pz], [0.6, DECK + 4.0, 0.6], 0.5);
            }
            s += 6.0;
        }
        if i == 2 {
            let [lx, _, lz] = p(hl - LIGHT_R - 1.0, 0.0, 0.0);
            round_tower(&mut mb, lx, lz, LIGHT_R, LIGHT_H, RoundTower { sides: 12, y: DECK, ..RoundTower::default() });
        }
    }
    mb.build()
}

/// Talos Bridge: from the west gate over the isle and the lake to its far shore, its parapets and its piers.
pub fn talos_bridge() -> Model {
    use m::bridge::*;
    let mut mb = MeshBuilder::new();
    let hw = W / 2.0;
    let x0 = -(m::city_wall::R + m::city_wall::THICK / 2.0);
    let x1 = city::bridge_line()[1][0];
    let xr = -m::ISLE;
    let xl = x1 + LANDING;
    let y_at = |x: f64| {
        if x >= xr {
            0.3 + (DECK - 0.3) * ((x0 - x) / (x0 - xr))
        } else if x <= xl {
            0.3 + (DECK - 0.3) * ((x - x1) / (xl - x1))
        } else {
            DECK
        }
    };
    let mut xs = vec![x0, xr];
    xs.extend((0..11).map(|i| xr + ((xl - xr) * (i + 1) as f64) / 11.0));
    xs.push(x1);
    for w in xs.windows(2) {
        let (a, b) = (w[0], w[1]);
        let (ya, yb, run) = (y_at(a), y_at(b), a - b);
        let slope = unit3([-(yb - ya) / (b - a), 1.0, 0.0]);
        let uv = [[0.0, 0.0], [run / 6.0, 0.0], [run / 6.0, -W / 6.0], [0.0, -W / 6.0]];
        mb.quad_uv(BRIDGE, [a, ya, -hw], [b, yb, -hw], [b, yb, hw], [a, ya, hw], slope, uv);
        for side in [1.0, -1.0] {
            let (o, i) = (side * hw, side * (hw - 0.6));
            let (ta, tb) = (ya + PARAPET, yb + PARAPET);
            mb.quad(BRIDGE, [a, ya - 2.5, o], [b, yb - 2.5, o], [b, tb, o], [a, ta, o], [0.0, 0.0, side]);
            mb.quad(BRIDGE, [a, ya, i], [b, yb, i], [b, tb, i], [a, ta, i], [0.0, 0.0, -side]);
            mb.quad(BRIDGE, [a, ta, i], [b, tb, i], [b, tb, o], [a, ta, o], [0.0, 1.0, 0.0]);
        }
    }
    let mut x = xr - PIER / 2.0;
    while x > xl + 4.0 {
        mb.box_(BRIDGE, [x, (DECK - 6.0) / 2.0, 0.0], [3.2, DECK + 6.0, W + 1.6], 0.3);
        x -= PIER;
    }
    mb.build()
}

/// INTRO_LANDMARKS: the landmarks in the order the film's mesh carries them.
pub const INTRO_LANDMARKS: [fn() -> Model; 13] = [
    imperial_tower,
    palace_wall,
    emperors_tombs,
    city_wall,
    district_walls,
    colosseum,
    temple_of_the_one,
    talos_statue,
    nine_divines,
    imperial_prison,
    arcane_university,
    waterfront,
    talos_bridge,
];
