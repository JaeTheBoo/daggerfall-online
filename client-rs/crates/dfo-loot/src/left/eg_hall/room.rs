//! The rooms' law (`src/net/eliteGates/egRoomLaw.js`): the torn academy's rooms as code-built hero records. Each
//! archetype draws a few whole numbers off the hall's die (`eg_room_draw`), is built from them alone (`eg_room_build`,
//! centimetres, its natural frame), turned and moved so its way in stands at the origin (`eg_room_turned`), boxed
//! (`eg_room_box`) and said as a hero record (`eg_room_hero`).

use serde_json::{json, Value};

use super::frag::frag_of;
use crate::shared::round;

/// The room record's version.
pub const EG_ROOM_V: f64 = 1.0;
/// A rest ledge's depth between two pitches (cm).
pub const EG_CLIMB_LEDGE_CM: f64 = 120.0;
/// A pitch on the way: its least and most (cm).
pub const EG_CLIMB_PITCH_MIN_CM: f64 = 250.0;
/// A pitch on the way: its most (cm).
pub const EG_CLIMB_PITCH_CM: f64 = 290.0;
/// A climb off the way: a pitch's most (cm).
pub const EG_CLIMB_SIDE_PITCH_CM: f64 = 600.0;
/// A stair's steepest: its rise over its run at most this many fifths.
pub const EG_STAIR_FIFTHS: f64 = 3.0;
const ROUND_SW: f64 = 300.0;
const ROUND_LAND: f64 = 400.0;
const ROUND_MID: f64 = 300.0;
const ROUND_TOP: f64 = 400.0;
const DOOR_W: f64 = 500.0;
const DOOR_H: f64 = 400.0;
/// A room's roof over its highest floor (cm).
pub const EG_ROOM_HEAD_CM: f64 = 450.0;
/// A balustrade's height (cm).
pub const EG_ROOM_RAIL_CM: f64 = 110.0;
/// A doorway's depth into its room (cm).
pub const EG_ROOM_THRESHOLD_CM: f64 = 150.0;
const WIN_SILL: f64 = 110.0;
const WIN_HEAD: f64 = 300.0;
const WIN_W: f64 = 200.0;
const WIN_PIER: f64 = 300.0;
const ALCOVE_HOLDS: [&str; 3] = ["lumen", "shard", "page"];

/// Each archetype's name.
pub fn eg_room_name(k: &str) -> &'static str {
    match k {
        "stair" => "the Stair Hall",
        "tower" => "the Tower",
        "gallery" => "the Gallery Hall",
        "cloister" => "the Cloister",
        "broken" => "the Broken Hall",
        "undercroft" => "the Undercroft",
        "crossing" => "the Crossing",
        "corridor" => "the Turning Corridor",
        "switchback" => "the Switchback",
        "scarp" => "the Scarp",
        _ => "",
    }
}

fn between(r: &mut dyn FnMut() -> f64, lo: f64, hi: f64) -> f64 {
    lo + (r() * (hi - lo + 1.0)).floor()
}

fn half(v: f64) -> f64 {
    (v / 2.0).trunc()
}

/// `egIsqrt`: the integer square root (Newton's).
pub fn eg_isqrt(n: f64) -> f64 {
    let m = n.trunc();
    if !(m > 0.0) {
        return 0.0;
    }
    let mut q = m;
    let mut r = ((q + 1.0) / 2.0).trunc();
    while r < q {
        q = r;
        r = ((q + (m / q).trunc()) / 2.0).trunc();
    }
    q
}

/// A stair's least run (cm) for a rise.
pub fn eg_stair_run(rise: f64) -> f64 {
    ((rise.abs() * 5.0) / EG_STAIR_FIFTHS).ceil()
}

/// A rectangle's outline, counter-clockwise, from its two corners in any order.
pub fn eg_rect(xa: f64, za: f64, xb: f64, zb: f64) -> Vec<[f64; 2]> {
    let (x0, x1, z0, z1) = (xa.min(xb), xa.max(xb), za.min(zb), za.max(zb));
    vec![[x0, z0], [x1, z0], [x1, z1], [x0, z1]]
}

/// A floor: its height, outline, whether the fight stands on it, and its open edges.
#[derive(Clone, Debug)]
pub struct Floor {
    pub y: f64,
    pub poly: Vec<[f64; 2]>,
    pub fight: f64,
    pub open: Vec<f64>,
}
/// A stair: its four corners each at its height.
#[derive(Clone, Debug)]
pub struct Ramp {
    pub poly: Vec<[f64; 3]>,
    pub y0: f64,
    pub y1: f64,
}
/// A ceiling.
#[derive(Clone, Debug)]
pub struct Ceil {
    pub y: f64,
    pub poly: Vec<[f64; 2]>,
}
/// A wall: its plan segment, its heights and its kind.
#[derive(Clone, Debug)]
pub struct Wall {
    pub s: [f64; 4],
    pub y0: f64,
    pub y1: f64,
    pub k: &'static str,
}
/// A socket: its opening's foot, bearing, size, side way, and its two way nodes.
#[derive(Clone, Debug)]
pub struct Sock {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub yaw: f64,
    pub w: f64,
    pub h: f64,
    pub side: f64,
    pub n: usize,
    pub ni: usize,
}
/// A link of the room's ways.
#[derive(Clone, Debug, PartialEq)]
pub struct Link {
    pub a: usize,
    pub b: usize,
    pub kind: &'static str,
    pub road: f64,
    pub one: f64,
    pub climb: Option<f64>,
}
/// A climb face and its ledges.
#[derive(Clone, Debug)]
pub struct Climb {
    pub x0: f64,
    pub z0: f64,
    pub x1: f64,
    pub z1: f64,
    pub y0: f64,
    pub y1: f64,
    pub ledges: Vec<f64>,
    pub face: [f64; 2],
    pub d: f64,
    pub road: f64,
}
/// A well (a void zone inside a room).
#[derive(Clone, Debug)]
pub struct Well {
    pub poly: Vec<[f64; 2]>,
    pub y0: f64,
    pub y1: f64,
}
/// An alcove.
#[derive(Clone, Debug)]
pub struct Alcove {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub side: f64,
    pub sz: f64,
    pub holds: &'static str,
    pub seal: &'static str,
}

/// A room built (natural frame) or placed (`t`, `in_i` set by `eg_room_turned`).
#[derive(Clone, Debug)]
pub struct Room {
    pub k: &'static str,
    pub p: Vec<f64>,
    pub kit: String,
    pub band: f64,
    pub cls: &'static str,
    pub floors: Vec<Floor>,
    pub ramps: Vec<Ramp>,
    pub ceil: Vec<Ceil>,
    pub walls: Vec<Wall>,
    pub sockets: Vec<Sock>,
    pub nodes: Vec<[f64; 3]>,
    pub links: Vec<Link>,
    pub climbs: Vec<Climb>,
    pub wells: Vec<Well>,
    pub alcoves: Vec<Alcove>,
    pub lights: Vec<([f64; 3], &'static str)>,
    pub vantage: Vec<[f64; 3]>,
    pub t: f64,
    pub in_i: usize,
}

const SIDES: [&str; 4] = ["-z", "+x", "+z", "-x"];

struct K {
    s: f64,
    floors: Vec<Floor>,
    ramps: Vec<Ramp>,
    walls: Vec<Wall>,
    ceil: Vec<Ceil>,
    sockets: Vec<Sock>,
    nodes: Vec<[f64; 3]>,
    links: Vec<Link>,
    climbs: Vec<Climb>,
    wells: Vec<Well>,
    lights: Vec<([f64; 3], &'static str)>,
    vantage: Vec<[f64; 3]>,
    alcove_at: Vec<(f64, f64, f64, f64, &'static str)>,
}

struct ClimbTop {
    ax: f64,
    az: f64,
    y: f64,
    c: f64,
}

struct RoundWay {
    lo: usize,
    hi: usize,
    holes: Vec<[f64; 4]>,
}

fn sides_of(shut: &str) -> Vec<&str> {
    let b = shut.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i + 1 < b.len() {
        if (b[i] == b'-' || b[i] == b'+') && (b[i + 1] == b'x' || b[i + 1] == b'z') {
            out.push(&shut[i..i + 2]);
            i += 2;
        } else {
            i += 1;
        }
    }
    out
}

impl K {
    fn new(s: f64) -> K {
        K {
            s,
            floors: vec![],
            ramps: vec![],
            walls: vec![],
            ceil: vec![],
            sockets: vec![],
            nodes: vec![],
            links: vec![],
            climbs: vec![],
            wells: vec![],
            lights: vec![],
            vantage: vec![],
            alcove_at: vec![],
        }
    }
    fn x(&self, x: f64) -> f64 {
        x * self.s
    }
    fn side<'a>(&self, n: &'a str) -> &'a str {
        if self.s < 0.0 && (n == "-x" || n == "+x") {
            if n == "-x" {
                "+x"
            } else {
                "-x"
            }
        } else {
            n
        }
    }
    fn floor(&mut self, y: f64, xa: f64, za: f64, xb: f64, zb: f64, shut: &str, fight: f64) -> usize {
        let poly = eg_rect(self.x(xa), za, self.x(xb), zb);
        let sh: Vec<&str> = sides_of(shut).into_iter().map(|n| self.side(n)).collect();
        let open = (0..4).filter(|&e| !sh.contains(&SIDES[e])).map(|e| e as f64).collect();
        self.floors.push(Floor { y, poly, fight, open });
        self.floors.len() - 1
    }
    fn ramp(&mut self, xa: f64, za: f64, xb: f64, zb: f64, y0: f64, y1: f64, dir: &str) {
        let d = self.side(dir);
        let poly = eg_rect(self.x(xa), za, self.x(xb), zb);
        let high = |p: &[f64; 2]| match d {
            "+x" => p[0] == poly[1][0],
            "-x" => p[0] == poly[0][0],
            "+z" => p[1] == poly[2][1],
            _ => p[1] == poly[0][1],
        };
        let corners = poly.iter().map(|p| [p[0], if high(p) { y1 } else { y0 }, p[1]]).collect();
        self.ramps.push(Ramp { poly: corners, y0, y1 });
    }
    fn wall(&mut self, ax: f64, az: f64, bx: f64, bz: f64, y0: f64, y1: f64, holes: &[[f64; 4]], k: &'static str) {
        let l = (bx - ax).abs() + (bz - az).abs();
        if !(l > 0.0) || !(y1 > y0) {
            return;
        }
        let mut cuts: Vec<f64> = Vec::new();
        let mut add = |v: f64| {
            if !cuts.contains(&v) {
                cuts.push(v);
            }
        };
        add(0.0);
        add(l);
        for h in holes {
            add(h[0].min(l).max(0.0));
            add(h[1].min(l).max(0.0));
        }
        cuts.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        for i in 0..cuts.len().saturating_sub(1) {
            let (t0, t1) = (cuts[i], cuts[i + 1]);
            let tm = (t0 + t1) / 2.0;
            let mut solid = vec![[y0, y1]];
            for h in holes {
                if h[0] <= tm && tm <= h[1] {
                    solid = solid
                        .iter()
                        .flat_map(|&[a, b]| [[a, b.min(h[2])], [a.max(h[3]), b]])
                        .filter(|[a, b]| b > a)
                        .collect();
                }
            }
            let at = |t: f64| [ax + ((bx - ax) * t / l).trunc(), az + ((bz - az) * t / l).trunc()];
            let ([px, pz], [qx, qz]) = (at(t0), at(t1));
            for [a, b] in solid {
                let s = [self.x(px), pz, self.x(qx), qz];
                self.walls.push(Wall { s, y0: a, y1: b, k });
            }
        }
    }
    fn roof(&mut self, y: f64, xa: f64, za: f64, xb: f64, zb: f64) {
        let poly = eg_rect(self.x(xa), za, self.x(xb), zb);
        self.ceil.push(Ceil { y, poly });
    }
    fn sock(&mut self, x: f64, y: f64, z: f64, yaw: f64, w: f64, h: f64) -> usize {
        let yw = if self.s < 0.0 { (360.0 - yaw) % 360.0 } else { yaw };
        let n = self.node(x, y, z);
        self.sockets.push(Sock { x: self.x(x), y, z, yaw: yw, w, h, side: 0.0, n, ni: 0 });
        self.sockets.len() - 1
    }
    fn node(&mut self, x: f64, y: f64, z: f64) -> usize {
        self.nodes.push([self.x(x), y, z]);
        self.nodes.len() - 1
    }
    fn link(&mut self, a: usize, b: usize, kind: &'static str, road: f64, one: f64, climb: Option<f64>) {
        self.links.push(Link { a, b, kind, road, one, climb });
    }
    fn walk(&mut self, a: usize, b: usize) {
        self.link(a, b, "walk", 0.0, 0.0, None);
    }
    fn sn(&self, so: usize) -> usize {
        self.sockets[so].n
    }
    #[allow(clippy::too_many_arguments)]
    fn climb(
        &mut self,
        ax: f64,
        az: f64,
        bx: f64,
        bz: f64,
        nx: f64,
        nz: f64,
        y0: f64,
        pitches: &[f64],
        road: f64,
    ) -> ClimbTop {
        let (mut y, mut off) = (y0, 0.0);
        let mut ledges = vec![];
        for (k, &h) in pitches.iter().enumerate() {
            let (fx, fz) = (-nx * off, -nz * off);
            self.wall(ax + fx, az + fz, bx + fx, bz + fz, y, y + h, &[], "c");
            y += h;
            if k + 1 < pitches.len() {
                let d = EG_CLIMB_LEDGE_CM;
                let (ex, ez) = (-nx * d, -nz * d);
                self.floor(y, ax + fx, az + fz, bx + fx + ex, bz + fz + ez, "", 0.0);
                ledges.push(y);
                off += d;
            }
        }
        let (fx, fz) = (-nx * off, -nz * off);
        let face = [self.x(nx), nz];
        self.climbs.push(Climb {
            x0: self.x(ax),
            z0: az,
            x1: self.x(bx),
            z1: bz,
            y0,
            y1: y,
            ledges,
            face,
            d: EG_CLIMB_LEDGE_CM,
            road,
        });
        let _ = bx + fx;
        let _ = bz + fz;
        ClimbTop { ax: ax + fx, az: az + fz, y, c: (self.climbs.len() - 1) as f64 }
    }
    #[allow(clippy::too_many_arguments)]
    fn round(&mut self, dir: f64, xw: f64, zd: f64, zt: f64, y0: f64, y1: f64, f: f64) -> RoundWay {
        let (sw, land, mid, top) = (ROUND_SW, ROUND_LAND, ROUND_MID, ROUND_TOP);
        let xi = xw + dir * sw;
        let xo = xw + 2.0 * dir * sw;
        let ci = xw + dir * half(sw);
        let co = xw + dir * (sw + half(sw));
        let z_a = zd - land - f - mid;
        let z_e = zt + top;
        let in_s = if dir > 0.0 { "-x" } else { "+x" };
        let out_s = if dir > 0.0 { "+x" } else { "-x" };
        let head = y1 + EG_ROOM_HEAD_CM;
        self.floor(y0, xw, zd - land, xi, zd, &format!("{out_s}+z"), 0.0);
        self.ramp(xw, z_a + mid, xi, zd - land, y0, y1, "-z");
        self.floor(y1, xw, z_a, xo, z_a + mid, &format!("-z{in_s}{out_s}"), 0.0);
        self.floor(y1, xi, z_a + mid, xo, zd, &format!("{in_s}{out_s}"), 0.0);
        self.floor(y1, xw, zd, xo, z_e, &format!("{out_s}+z"), 0.0);
        self.wall(xo, z_a, xo, z_e, y0, head, &[], "w");
        self.wall(xw, z_a, xo, z_a, y0, head, &[], "w");
        self.wall(xw, z_e, xo, z_e, y0, head, &[], "w");
        self.wall(xi, z_a + mid, xi, zd, y0, y1 + EG_ROOM_RAIL_CM, &[], "w");
        self.wall(xw, zd, xi, zd, y0, y1 + EG_ROOM_RAIL_CM, &[], "w");
        let zb = zd - half(land);
        let zh = zt + half(top);
        let sh = z_a + half(mid);
        let lo = self.node(xw - dir * 100.0, y0, zb);
        let b = self.node(ci, y0, zb);
        let h = self.node(ci, y1, sh);
        let m = self.node(co, y1, sh);
        let t2 = self.node(co, y1, zh);
        let t1 = self.node(ci, y1, zh);
        let hi = self.node(xw - dir * 100.0, y1, zh);
        self.link(lo, b, "walk", 1.0, 0.0, None);
        self.link(b, h, "stair", 1.0, 0.0, None);
        self.link(h, m, "walk", 1.0, 0.0, None);
        self.link(m, t2, "walk", 1.0, 0.0, None);
        self.link(t2, t1, "walk", 1.0, 0.0, None);
        self.link(t1, hi, "walk", 1.0, 0.0, None);
        RoundWay {
            lo,
            hi,
            holes: vec![[zd - land + 50.0, zd - 50.0, y0, y0 + DOOR_H], [zt + 50.0, z_e - 50.0, y1, y1 + DOOR_H]],
        }
    }
    fn well(&mut self, xa: f64, za: f64, xb: f64, zb: f64, y0: f64, y1: f64) {
        let poly = eg_rect(self.x(xa), za, self.x(xb), zb);
        self.wells.push(Well { poly, y0, y1 });
    }
    fn light(&mut self, x: f64, y: f64, z: f64) {
        self.lights.push(([self.x(x), y, z], "band"));
    }
    fn look(&mut self, x: f64, y: f64, z: f64) {
        self.vantage.push([self.x(x), y, z]);
    }
}

fn yaw_of(k: &K, q: &Sock) -> f64 {
    if k.x(1.0) < 0.0 {
        (360.0 - q.yaw) % 360.0
    } else {
        q.yaw
    }
}

fn doors_in(k: &K, used: &[usize], ax: f64, az: f64, bx: f64, bz: f64, yaw: f64) -> Vec<[f64; 4]> {
    let mut holes = vec![];
    for &so in used {
        let Some(q) = k.sockets.get(so) else { continue };
        let ux = k.x(q.x);
        if yaw_of(k, q) != yaw {
            continue;
        }
        let along = if az == bz {
            q.z == az && ax.min(bx) <= ux && ux <= ax.max(bx)
        } else {
            ux == ax && az.min(bz) <= q.z && q.z <= az.max(bz)
        };
        if !along {
            continue;
        }
        let t = if az == bz { (ux - ax).abs() } else { (q.z - az).abs() };
        holes.push([t - half(q.w), t + half(q.w), q.y, q.y + q.h]);
    }
    holes
}

fn windows_in(l0: f64, ys: &[f64], holes: &[[f64; 4]]) -> Vec<[f64; 4]> {
    let mut out = vec![];
    for &y in ys {
        let mut t = 400.0;
        while t + WIN_W <= l0 - 300.0 {
            if !holes.iter().any(|h| h[0] < t + WIN_W + 100.0 && h[1] > t - 100.0 && h[2] < y + WIN_HEAD && h[3] > y) {
                out.push([t, t + WIN_W, y + WIN_SILL, y + WIN_HEAD]);
            }
            t += WIN_W + WIN_PIER;
        }
    }
    out
}

#[allow(clippy::too_many_arguments)]
fn walls4(k: &mut K, used: &[usize], x0: f64, x1: f64, l: f64, foot: f64, top: f64, ys: &[f64], more270: &[[f64; 4]]) {
    for (ax, az, bx, bz, yaw) in
        [(x0, 0.0, x1, 0.0, 180.0), (x1, 0.0, x1, l, 90.0), (x1, l, x0, l, 0.0), (x0, l, x0, 0.0, 270.0)]
    {
        let extra: Vec<[f64; 4]> = if yaw == 270.0 {
            more270.iter().map(|&[z0, z1, h0, h1]| [l - z1, l - z0, h0, h1]).collect()
        } else {
            vec![]
        };
        let mut holes = doors_in(k, used, ax, az, bx, bz, yaw);
        holes.extend(extra);
        let l0 = (bx - ax).abs() + (bz - az).abs();
        let mut all = holes.clone();
        all.extend(windows_in(l0, ys, &holes));
        k.wall(ax, az, bx, bz, foot, top, &all, "w");
    }
}

fn rail(k: &mut K, ax: f64, az: f64, bx: f64, bz: f64, ya: f64, yb: f64) {
    if ya == yb {
        k.wall(ax, az, bx, bz, ya, ya + EG_ROOM_RAIL_CM, &[], "r");
        return;
    }
    let l = (bx - ax).abs() + (bz - az).abs();
    let n = 4.0;
    let at = |t: f64| [ax + ((bx - ax) * t / l).trunc(), az + ((bz - az) * t / l).trunc()];
    let y_at = |t: f64| ya + ((yb - ya) * t / l).trunc();
    for kk in 0..4 {
        let kk = f64::from(kk);
        let a = (l * kk / n).trunc();
        let b = (l * (kk + 1.0) / n).trunc();
        let ([px, pz], [qx, qz]) = (at(a), at(b));
        k.wall(px, pz, qx, qz, y_at(a).min(y_at(b)), y_at(a).max(y_at(b)) + EG_ROOM_RAIL_CM, &[], "r");
    }
}

fn pairs_of(k: &str) -> &'static [[usize; 2]] {
    match k {
        "stair" => &[[0, 3], [0, 4], [0, 5], [0, 1], [0, 2], [3, 0], [4, 0], [5, 0], [4, 1], [5, 2], [3, 1]],
        "tower" => &[[0, 1], [0, 2], [1, 0], [2, 0]],
        "gallery" => &[[0, 1], [0, 2], [0, 3], [0, 4], [2, 0], [3, 0], [4, 0], [4, 1], [2, 1], [3, 1]],
        "cloister" => &[[0, 1], [0, 2], [1, 0], [2, 0]],
        "broken" => &[[0, 1], [0, 2]],
        "undercroft" => &[[0, 1], [0, 2], [0, 3], [1, 0], [2, 0], [3, 0], [2, 1], [1, 2]],
        "crossing" => &[[0, 2], [0, 3], [0, 1], [2, 0], [3, 0], [2, 3], [3, 2], [2, 1], [3, 1]],
        "corridor" | "switchback" => &[[0, 1], [1, 0]],
        "scarp" => &[[0, 1], [0, 2], [0, 3]],
        _ => &[],
    }
}

/// `egRoomPairs(k)`: the `[in, out]` socket pairs a company may take through archetype `k`.
pub fn eg_room_pairs(k: &str) -> &'static [[usize; 2]] {
    pairs_of(k)
}

/// `egRoomDraw(k, r)`: archetype `k`'s whole numbers off the die (its mirror last).
pub fn eg_room_draw(k: &str, r: &mut dyn FnMut() -> f64) -> Vec<f64> {
    match k {
        "stair" => {
            let g = between(r, 10.0, 16.0) * 50.0;
            let climb = if (2.0 * EG_CLIMB_PITCH_MIN_CM..=2.0 * EG_CLIMB_PITCH_CM).contains(&g) && r() < 0.7 {
                1.0
            } else {
                0.0
            };
            let w = between(r, 18.0, 22.0) * 100.0;
            vec![w, g, climb, between(r, 0.0, 1.0)]
        }
        "tower" => {
            let turns = between(r, 2.0, 3.0);
            let two = turns == 2.0;
            let q = between(r, if two { 22.0 } else { 21.0 }, if two { 37.0 } else { 25.0 }) * 5.0;
            let t = between(r, 9.0, 11.0) * 100.0;
            vec![t, turns, q, between(r, 0.0, 1.0)]
        }
        "gallery" => {
            let a = between(r, 15.0, 18.0) * 100.0;
            let b = between(r, 24.0, 30.0) * 100.0;
            let c = between(r, 9.0, 11.0) * 50.0;
            vec![a, b, c, between(r, 0.0, 1.0)]
        }
        "cloister" => {
            let a = between(r, 14.0, 20.0) * 100.0;
            let b = between(r, 4.0, 5.0) * 30.0;
            vec![a, b, between(r, 0.0, 1.0)]
        }
        "broken" => {
            let a = between(r, 13.0, 16.0) * 100.0;
            let b = between(r, 24.0, 30.0) * 100.0;
            let c = between(r, 40.0, 45.0) * 10.0;
            let d = between(r, 2.0 * EG_CLIMB_PITCH_MIN_CM / 10.0, 2.0 * EG_CLIMB_PITCH_CM / 10.0) * 10.0;
            let e = between(r, 7.0, 10.0) * 100.0;
            vec![a, b, c, d, e, between(r, 0.0, 1.0)]
        }
        "undercroft" => {
            let a = between(r, 12.0, 15.0) * 100.0;
            let b = between(r, 20.0, 26.0) * 100.0;
            let c = between(r, 10.0, 12.0) * 50.0;
            vec![a, b, c, between(r, 0.0, 1.0)]
        }
        "crossing" => {
            let a = between(r, 20.0, 24.0) * 100.0;
            let b = between(r, 11.0, 13.0) * 50.0;
            vec![a, b, between(r, 0.0, 1.0)]
        }
        "corridor" => {
            let a = between(r, 12.0, 22.0) * 100.0;
            let b = between(r, 12.0, 22.0) * 100.0;
            let rise = if r() < 0.4 { 0.0 } else { between(r, -3.0, 4.0) * 50.0 };
            vec![a, b, rise, between(r, 0.0, 1.0)]
        }
        "switchback" => {
            let a = between(r, 16.0, 24.0) * 100.0;
            let b = between(r, 9.0, 16.0) * 50.0;
            vec![a, b, between(r, 0.0, 1.0)]
        }
        "scarp" => {
            let two = r() < 0.6;
            let w = between(r, 14.0, 18.0) * 100.0;
            let rise = if two {
                between(r, 2.0 * EG_CLIMB_PITCH_MIN_CM / 10.0, 2.0 * EG_CLIMB_PITCH_CM / 10.0) * 10.0
            } else {
                between(r, EG_CLIMB_PITCH_MIN_CM / 10.0, EG_CLIMB_PITCH_CM / 10.0) * 10.0
            };
            vec![w, rise, between(r, 0.0, 1.0)]
        }
        _ => vec![],
    }
}

fn pv(p: &[f64], i: usize) -> f64 {
    p.get(i).copied().unwrap_or(f64::NAN)
}

fn build_stair(k: &mut K, p: &[f64], used: &[usize]) {
    let (w, g, drawn) = (pv(p, 0), pv(p, 1), pv(p, 2));
    let climb = drawn != 0.0 && !drawn.is_nan() && used.first() == Some(&0) && matches!(used.get(1), Some(3) | Some(4));
    let cl = if climb { 1.0 } else { 0.0 };
    let l = w;
    let sw = 300.0;
    let gw = 350.0;
    let top = g + EG_ROOM_HEAD_CM;
    let hw = half(w);
    let zs = half(l) - 300.0;
    k.floor(0.0, -hw, 0.0, hw, l, "-x", 1.0);
    k.ramp(-hw, 300.0, -hw + sw, l - sw, 0.0, half(g), "+z");
    k.floor(half(g), -hw, l - sw, -hw + sw, l, "-x+z", 0.0);
    k.ramp(-hw + sw, l - sw, hw - gw, l, half(g), g, "+x");
    k.floor(g, hw - gw, 0.0, hw, l, "+x", 0.0);
    k.roof(top, -hw, 0.0, hw, l);
    let xb = hw - gw - 200.0;
    let dw = 300.0;
    let run = w - sw - gw;
    let under = half(g) + ((half(g) * (xb - half(dw) - (-hw + sw))) / run).trunc() - 40.0;
    let s0 = k.sock(0.0, 0.0, 0.0, 180.0, DOOR_W, DOOR_H);
    let s1 = k.sock(xb, 0.0, l, 0.0, dw, DOOR_H.min(under));
    let s2 = k.sock(hw, 0.0, zs, 90.0, DOOR_W, DOOR_H);
    let s3 = k.sock(hw, g, zs, 90.0, DOOR_W, DOOR_H);
    let s4 = k.sock(hw - half(gw), g, 0.0, 180.0, gw - 50.0, DOOR_H);
    let s5 = k.sock(hw - half(gw), g, l, 0.0, gw - 50.0, DOOR_H);
    let c = k.node(0.0, 0.0, half(l));
    let a0 = k.node(-hw + half(sw), 0.0, 200.0);
    let a1 = k.node(-hw + half(sw), half(g), l - half(sw));
    let g1 = k.node(hw - half(gw), g, l - half(sw));
    let g0 = k.node(hw - half(gw), g, zs);
    let g4 = k.node(hw - half(gw), g, 250.0);
    for so in [s0, s1, s2] {
        let n = k.sn(so);
        k.walk(n, c);
    }
    k.link(c, a0, "walk", cl, 0.0, None);
    k.link(a0, a1, "stair", cl, 0.0, None);
    k.link(a1, g1, "stair", cl, 0.0, None);
    k.walk(g1, g0);
    k.walk(g0, g4);
    let (n3, n4, n5) = (k.sn(s3), k.sn(s4), k.sn(s5));
    k.walk(n3, g0);
    k.walk(n4, g4);
    k.walk(n5, g1);
    let (mut z0, mut z1) = (l, l);
    if climb {
        z0 = zs + 400.0;
        z1 = l - sw - 150.0;
        let p1 = half(g);
        let x = hw - gw - EG_CLIMB_LEDGE_CM;
        let t = k.climb(x, z1, x, z0, -1.0, 0.0, 0.0, &[p1, g - p1], 0.0);
        let f = k.node(hw - gw - EG_CLIMB_LEDGE_CM - 60.0, 0.0, half(z0 + z1));
        let ll = k.node(hw - gw + 50.0, g, half(z0 + z1));
        k.walk(c, f);
        k.link(f, ll, "climb", 0.0, 1.0, Some(t.c));
        k.walk(ll, g1);
        k.walk(ll, g0);
        for z in [z0, z1] {
            k.wall(t.ax, z, hw, z, 0.0, g, &[], "w");
            k.wall(hw - gw - EG_CLIMB_LEDGE_CM, z, hw - gw, z, 0.0, p1, &[], "w");
        }
    }
    walls4(k, used, -hw, hw, l, 0.0, top, &[g], &[]);
    rail(k, hw - gw, 0.0, hw - gw, z0.min(l - sw), g, g);
    if climb {
        rail(k, hw - gw, z1, hw - gw, l - sw, g, g);
    }
    let r0 = 500.0;
    let y0 = ((half(g) * (r0 - 300.0)) / (l - sw - 300.0)).trunc();
    rail(k, -hw + sw, r0, -hw + sw, l - sw, y0, half(g));
    rail(k, -hw + sw, l - sw, hw - gw, l - sw, half(g), g);
    k.light(-hw + 200.0, g + 250.0, half(l));
    k.light(hw - 200.0, g + 250.0, 300.0);
    k.light(0.0, g + 300.0, l - 300.0);
    k.well(
        -hw + sw + 50.0,
        50.0,
        hw - gw - if climb { EG_CLIMB_LEDGE_CM + 50.0 } else { 50.0 },
        l - sw - 50.0,
        300.0,
        g - 50.0,
    );
    k.alcove_at = vec![(-hw - 120.0, 0.0, half(l), -1.0, "seam")];
}

fn build_tower(k: &mut K, p: &[f64], used: &[usize]) {
    let (t, turns, q) = (pv(p, 0), pv(p, 1), pv(p, 2));
    let ht = half(t);
    let sw = 250.0;
    let n = (4.0 * turns) as usize;
    let h_t = 4.0 * turns * q;
    let top = h_t + EG_ROOM_HEAD_CM;
    k.floor(0.0, -ht, 0.0, ht, t, "+x+z-x", 0.0);
    k.roof(top, -ht, 0.0, ht, t);
    let corners =
        [[ht - sw, t - sw, ht, t], [-ht, t - sw, -ht + sw, t], [-ht, 0.0, -ht + sw, sw], [ht - sw, 0.0, ht, sw]];
    let runs: [([f64; 4], &str); 4] = [
        ([ht - sw, sw, ht, t - sw], "+z"),
        ([-ht + sw, t - sw, ht - sw, t], "-x"),
        ([-ht, sw, -ht + sw, t - sw], "-z"),
        ([-ht + sw, 0.0, ht - sw, sw], "+x"),
    ];
    let inner = [
        [ht - sw, sw, ht - sw, t - sw],
        [ht - sw, t - sw, -ht + sw, t - sw],
        [-ht + sw, t - sw, -ht + sw, sw],
        [-ht + sw, sw, ht - sw, sw],
    ];
    let s0 = k.sock(ht - 240.0, 0.0, 0.0, 180.0, 480.0, DOOR_H);
    let mut prev = k.node(ht - half(sw), 0.0, sw - 50.0);
    let n0 = k.sn(s0);
    k.walk(n0, prev);
    let mut landings: Vec<(usize, f64)> = vec![];
    let shuts = ["+x+z", "-x+z", "-x-z", "+x-z"];
    for kk in 0..n {
        let w = kk % 4;
        let ([xa, za, xb, zb], dir) = runs[w];
        let [cx0, cz0, cx1, cz1] = corners[w];
        let kf = kk as f64;
        k.ramp(xa, za, xb, zb, kf * q, (kf + 1.0) * q, dir);
        k.floor((kf + 1.0) * q, cx0, cz0, cx1, cz1, shuts[w], 0.0);
        let nd = k.node(half(cx0 + cx1), (kf + 1.0) * q, half(cz0 + cz1));
        k.link(prev, nd, "stair", 0.0, 0.0, None);
        prev = nd;
        landings.push((w, (kf + 1.0) * q));
        let [ia, ib, ic, id] = inner[w];
        k.wall(ia, ib, ic, id, kf * q, (kf + 1.0) * q + EG_ROOM_RAIL_CM, &[], "r");
    }
    let Some(&(w, _)) = landings.last() else { return };
    let [cx0, cz0, cx1, cz1] = corners[w];
    let mx = half(cx0 + cx1);
    let mz = half(cz0 + cz1);
    let outs: [[f64; 3]; 2] = [
        [[ht, mz, 90.0], [mx, t, 0.0]],
        [[mx, t, 0.0], [-ht, mz, 270.0]],
        [[-ht, mz, 270.0], [mx, 0.0, 180.0]],
        [[mx, 0.0, 180.0], [ht, mz, 90.0]],
    ][w];
    for [x, z, yaw] in outs {
        let so = k.sock(x, h_t, z, yaw, sw - 10.0, DOOR_H);
        let nn = k.sn(so);
        k.walk(nn, prev);
    }
    for (ax, az, bx, bz, yaw) in
        [(-ht, 0.0, ht, 0.0, 180.0), (ht, 0.0, ht, t, 90.0), (ht, t, -ht, t, 0.0), (-ht, t, -ht, 0.0, 270.0)]
    {
        let mut holes = doors_in(k, used, ax, az, bx, bz, yaw);
        for &(lw, y) in &landings {
            let [a0, b0, a1, b1] = corners[lw];
            let on = if yaw == 180.0 {
                b0 == 0.0
            } else if yaw == 0.0 {
                b1 == t
            } else if yaw == 90.0 {
                a1 == ht
            } else {
                a0 == -ht
            };
            if !on {
                continue;
            }
            let tt = if yaw == 180.0 || yaw == 0.0 { (half(a0 + a1) - ax).abs() } else { (half(b0 + b1) - az).abs() };
            if holes.iter().any(|h| h[0] < tt + 150.0 && h[1] > tt - 150.0 && h[2] < y + WIN_HEAD && h[3] > y) {
                continue;
            }
            holes.push([tt - 70.0, tt + 70.0, y + WIN_SILL, y + WIN_HEAD]);
        }
        k.wall(ax, az, bx, bz, 0.0, top, &holes, "w");
    }
    let mid = landings[n.saturating_sub(5)];
    let [m0, n0b, m1, n1] = corners[mid.0];
    k.look(half(m0 + m1), mid.1, half(n0b + n1));
    k.light(0.0, half(h_t), half(t));
    k.light(0.0, h_t + 200.0, half(t));
    k.well(-ht + sw + 30.0, sw + 30.0, ht - sw - 30.0, t - sw - 30.0, 300.0, h_t - 50.0);
}

fn build_gallery(k: &mut K, p: &[f64], used: &[usize]) {
    let (w, l, g) = (pv(p, 0), pv(p, 1), pv(p, 2));
    let hw = half(w);
    let gw = 300.0;
    let run = eg_stair_run(g) + 50.0;
    let z0 = 250.0;
    let zs = z0 + run;
    let top = g + EG_ROOM_HEAD_CM;
    k.floor(0.0, -hw, 0.0, hw, l, "-x+x", 1.0);
    for sd in [-1.0, 1.0] {
        k.ramp(sd * hw, z0, sd * (hw - gw), zs, 0.0, g, "+z");
        k.floor(g, sd * hw, zs, sd * (hw - gw), l - gw, if sd < 0.0 { "-x" } else { "+x" }, 0.0);
        rail(k, sd * (hw - gw), z0, sd * (hw - gw), zs, 0.0, g);
        rail(k, sd * (hw - gw), zs, sd * (hw - gw), l - gw, g, g);
    }
    k.floor(g, -hw, l - gw, hw, l, "+z", 0.0);
    rail(k, -hw + gw, l - gw, hw - gw, l - gw, g, g);
    k.roof(top, -hw, 0.0, hw, l);
    let zm = half(zs + l - gw);
    let s0 = k.sock(0.0, 0.0, 0.0, 180.0, DOOR_W, DOOR_H);
    let s1 = k.sock(0.0, 0.0, l, 0.0, DOOR_W, DOOR_H.min(g - 50.0));
    let s2 = k.sock(hw, g, zm, 90.0, gw - 40.0, DOOR_H);
    let s3 = k.sock(-hw, g, zm, 270.0, gw - 40.0, DOOR_H);
    let s4 = k.sock(hw - 900.0, g, l, 0.0, DOOR_W - 100.0, DOOR_H);
    let c = k.node(0.0, 0.0, half(l));
    let (n0, n1) = (k.sn(s0), k.sn(s1));
    k.walk(n0, c);
    k.walk(c, n1);
    for sd in [-1.0, 1.0] {
        let f = k.node(sd * (hw - half(gw)), 0.0, z0 - 60.0);
        let t = k.node(sd * (hw - half(gw)), g, zs + 60.0);
        let gg = k.node(sd * (hw - half(gw)), g, zm);
        let b = k.node(sd * (hw - half(gw)), g, l - half(gw));
        k.walk(n0, f);
        k.link(f, t, "stair", 0.0, 0.0, None);
        k.walk(t, gg);
        k.walk(gg, b);
        let ns = k.sn(if sd < 0.0 { s3 } else { s2 });
        k.walk(gg, ns);
        if sd > 0.0 {
            let e = k.node(hw - 900.0, g, l - half(gw));
            k.walk(b, e);
            let n4 = k.sn(s4);
            k.walk(e, n4);
        }
    }
    walls4(k, used, -hw, hw, l, 0.0, top, &[g], &[]);
    k.light(0.0, g + 300.0, half(l));
    k.light(hw - 150.0, g + 250.0, l - 200.0);
    k.light(-hw + 150.0, g + 250.0, l - 200.0);
    k.alcove_at =
        vec![(hw + 120.0, 0.0, half(l) - 300.0, 1.0, "seam"), (-hw - 120.0, 0.0, half(l) + 300.0, -1.0, "seam")];
    k.well(-hw + gw + 50.0, zs + 50.0, hw - gw - 50.0, l - gw - 50.0, 300.0, g - 50.0);
}

fn build_cloister(k: &mut K, p: &[f64], used: &[usize]) {
    let (c, sink) = (pv(p, 0), pv(p, 1));
    let w = 350.0;
    let s = c + 2.0 * w;
    let x0 = -half(w);
    let x1 = x0 + s;
    let top = EG_ROOM_HEAD_CM;
    let roof_y = top + 50.0;
    let cx = x0 + half(s);
    let zm = half(s);
    k.floor(0.0, x0, 0.0, x0 + w, s, "-x+z", 0.0);
    k.floor(0.0, x0 + w, s - w, x1 - w, s, "+z", 0.0);
    k.floor(0.0, x1 - w, 0.0, x1, s, "+z", 0.0);
    k.floor(-sink, x0 + w, w, x1 - w, s - w, "-z", 1.0);
    let run = eg_stair_run(sink) + 30.0;
    k.ramp(x0 + w, zm - 150.0, x0 + w + run, zm + 150.0, -sink, 0.0, "-x");
    k.ramp(x1 - w - run, zm - 150.0, x1 - w, zm + 150.0, -sink, 0.0, "+x");
    for [xa, za, xb, zb] in [[x0, 0.0, x0 + w, s], [x0 + w, s - w, x1 - w, s], [x1 - w, 0.0, x1, s]] {
        k.roof(top, xa, za, xb, zb);
    }
    let s0 = k.sock(0.0, 0.0, 0.0, 180.0, w - 40.0, DOOR_H);
    let s1 = k.sock(x1 - half(w), 0.0, 0.0, 180.0, w - 40.0, DOOR_H);
    let s2 = k.sock(x1, 0.0, w + 150.0, 90.0, 300.0, DOOR_H);
    let a = k.node(0.0, 0.0, s - half(w));
    let b = k.node(x1 - half(w), 0.0, s - half(w));
    let (n0, n1, n2) = (k.sn(s0), k.sn(s1), k.sn(s2));
    k.walk(n0, a);
    k.walk(a, b);
    k.walk(b, n1);
    k.walk(b, n2);
    let ml = k.node(x0 + half(w), 0.0, zm);
    let mr = k.node(x1 - half(w), 0.0, zm);
    let m = k.node(cx, -sink, zm);
    k.link(n0, ml, "walk", 2.0, 0.0, None);
    k.link(ml, m, "stair", 2.0, 0.0, None);
    k.link(m, mr, "stair", 2.0, 0.0, None);
    k.link(mr, n1, "walk", 2.0, 0.0, None);
    let h = roof_y + sink;
    let ps: Vec<f64> = if h > EG_CLIMB_SIDE_PITCH_CM { vec![half(h), h - half(h)] } else { vec![h] };
    let zc = s - w - (ps.len() as f64 - 1.0) * EG_CLIMB_LEDGE_CM;
    let cl = k.climb(x1 - w - 500.0, zc, x1 - w - 200.0, zc, 0.0, -1.0, -sink, &ps, 2.0);
    k.floor(roof_y, x0 + w, s - w, x1 - w, s, "+z", 0.0);
    let f = k.node(x1 - w - 350.0, -sink, zc - 80.0);
    let lip = k.node(x1 - w - 350.0, roof_y, s - w + 60.0);
    let v = k.node(cx, roof_y, s - half(w));
    k.link(m, f, "walk", 2.0, 0.0, None);
    k.link(f, lip, "climb", 2.0, 1.0, Some(cl.c));
    k.link(lip, v, "walk", 2.0, 0.0, None);
    k.look(cx, roof_y, s - half(w));
    for (ax, az, bx, bz, yaw) in [(x0, s, x0, 0.0, 270.0), (x0, s, x1, s, 0.0), (x1, s, x1, 0.0, 90.0)] {
        let holes = doors_in(k, used, ax, az, bx, bz, yaw);
        k.wall(ax, az, bx, bz, -sink, if yaw == 0.0 { roof_y + EG_ROOM_RAIL_CM } else { top }, &holes, "w");
    }
    let hl = doors_in(k, used, x0, 0.0, x0 + w, 0.0, 180.0);
    k.wall(x0, 0.0, x0 + w, 0.0, 0.0, top, &hl, "w");
    let hl = doors_in(k, used, x1 - w, 0.0, x1, 0.0, 180.0);
    k.wall(x1 - w, 0.0, x1, 0.0, 0.0, top, &hl, "w");
    k.wall(x0 + w, 0.0, x1 - w, 0.0, -sink, 150.0, &[], "w");
    k.wall(x0 + w, 0.0, x0 + w, w, -sink, top, &[], "w");
    k.wall(x1 - w, 0.0, x1 - w, w, -sink, top, &[], "w");
    for xs in [x0 + w, x1 - w] {
        k.wall(xs, w, xs, zm - 150.0, -sink, EG_ROOM_RAIL_CM, &[], "r");
        k.wall(xs, zm + 150.0, xs, s - w, -sink, EG_ROOM_RAIL_CM, &[], "r");
    }
    k.wall(x0 + w, s - w, x1 - w - 500.0, s - w, -sink, EG_ROOM_RAIL_CM, &[], "r");
    k.wall(x1 - w - 200.0, s - w, x1 - w, s - w, -sink, EG_ROOM_RAIL_CM, &[], "r");
    for xe in [x1 - w - 500.0, x1 - w - 200.0] {
        k.wall(xe, zc, xe, s - w, -sink, -sink + ps[0], &[], "w");
    }
    rail(k, x0 + w, s - w, x1 - w - 600.0, s - w, roof_y, roof_y);
    k.light(cx, 300.0, s - half(w));
    k.light(x0 + half(w), 300.0, zm);
    k.light(x1 - half(w), 300.0, zm);
    k.alcove_at = vec![(x1 + 120.0, 0.0, s - w - 300.0, 1.0, "seam")];
}

fn build_broken(k: &mut K, p: &[f64], used: &[usize]) {
    let (w, l, d, pp, hh) = (pv(p, 0), pv(p, 1), pv(p, 2), pv(p, 3), pv(p, 4));
    let hw = half(w);
    let near = 400.0;
    let far = 500.0;
    let p1 = half(pp);
    let zf = l - far - EG_CLIMB_LEDGE_CM;
    let e = pp - d;
    k.floor(0.0, -hw, 0.0, hw, near, "-x+x", 0.0);
    k.floor(-d, -hw, near, hw, zf, "-x+x", 1.0);
    let t = k.climb(-hw, zf, hw, zf, 0.0, -1.0, -d, &[p1, pp - p1], 0.0);
    k.floor(e, -hw, t.az, hw, l, "-x+x", 0.0);
    let rd = k.round(-1.0, -hw, zf, t.az, -d, e, eg_stair_run(pp));
    let s0 = k.sock(0.0, 0.0, 0.0, 180.0, DOOR_W, DOOR_H);
    let s1 = k.sock(0.0, e, l, 0.0, DOOR_W, DOOR_H);
    let s2 = k.sock(hw, e, l - half(l - t.az), 90.0, 400.0, DOOR_H);
    let en = k.node(0.0, 0.0, near - 60.0);
    let u = k.node(0.0, -d, near + 200.0);
    let f = k.node(0.0, -d, zf - 60.0);
    let tp = k.node(0.0, e, t.az + 100.0);
    let (n0, n1, n2) = (k.sn(s0), k.sn(s1), k.sn(s2));
    k.walk(n0, en);
    k.link(en, u, "drop", 0.0, 1.0, None);
    k.walk(u, f);
    k.link(f, tp, "climb", 0.0, 1.0, Some(t.c));
    k.link(u, rd.lo, "walk", 1.0, 0.0, None);
    k.link(rd.hi, tp, "walk", 1.0, 0.0, None);
    k.walk(tp, n1);
    k.walk(tp, n2);
    let zc = half(near + zf) - 100.0;
    let ps: Vec<f64> = if hh > EG_CLIMB_SIDE_PITCH_CM { vec![half(hh), hh - half(hh)] } else { vec![hh] };
    let c = k.climb(hw - 300.0, zc + 250.0, hw - 300.0, zc - 250.0, -1.0, 0.0, -d, &ps, 2.0);
    k.floor(c.y, c.ax, zc - 250.0, hw, zc + 250.0, "+x", 0.0);
    let cf = k.node(hw - 380.0, -d, zc);
    let cv = k.node(hw - 100.0, c.y, zc);
    k.link(u, cf, "walk", 2.0, 0.0, None);
    k.link(cf, cv, "climb", 2.0, 1.0, Some(c.c));
    k.look(hw - 100.0, c.y, zc);
    k.wall(c.ax, zc - 250.0, hw, zc - 250.0, -d, c.y, &[], "w");
    k.wall(c.ax, zc + 250.0, hw, zc + 250.0, -d, c.y, &[], "w");
    for kk in 1..ps.len() {
        let sum: f64 = ps[..kk].iter().fold(0.0, |a, b| a + b);
        k.wall(hw - 300.0, zc - 250.0, hw - 300.0 + EG_CLIMB_LEDGE_CM * kk as f64, zc - 250.0, -d, -d + sum, &[], "w");
    }
    walls4(k, used, -hw, hw, l, -d, (500.0 + e).max(c.y + 250.0), &[], &rd.holes);
    k.wall(-hw, near, hw, near, -d, 0.0, &[], "w");
    rail(k, -hw, near, -250.0, near, 0.0, 0.0);
    rail(k, 250.0, near, hw, near, 0.0, 0.0);
    k.light(0.0, 300.0, near + 300.0);
    k.light(0.0, 250.0 + e, l - 300.0);
    k.light(hw - 150.0, c.y + 250.0, zc);
    k.alcove_at = vec![(hw + 120.0, c.y, zc, 1.0, "jump")];
}

fn build_undercroft(k: &mut K, p: &[f64], used: &[usize]) {
    let (w, l, u) = (pv(p, 0), pv(p, 1), pv(p, 2));
    let hw = half(w);
    let bay = 400.0;
    let run = eg_stair_run(u) + 50.0;
    let top = EG_ROOM_HEAD_CM;
    let zb0 = l - run - 300.0;
    let xb = hw + bay;
    k.floor(0.0, -hw, 0.0, hw, l, "-x", 1.0);
    k.roof(top, -hw, 0.0, hw, l);
    k.floor(0.0, hw, 0.0, xb, zb0, "+x-z", 0.0);
    k.ramp(hw, zb0, xb, zb0 + run, 0.0, u, "+z");
    k.floor(u, hw, zb0 + run, xb, l, "", 0.0);
    k.roof(u + top, hw, 0.0, xb, l);
    let s0 = k.sock(0.0, 0.0, 0.0, 180.0, DOOR_W, DOOR_H);
    let s1 = k.sock(0.0, 0.0, l, 0.0, DOOR_W, DOOR_H);
    let s2 = k.sock(hw + half(bay), u, l, 0.0, bay - 40.0, DOOR_H);
    let s3 = k.sock(xb, u, l - 150.0, 90.0, 260.0, DOOR_H);
    let c = k.node(0.0, 0.0, half(l));
    let f = k.node(hw + half(bay), 0.0, zb0 - 200.0);
    let h = k.node(hw + half(bay), u, zb0 + run + 60.0);
    let (n0, n1, n2, n3) = (k.sn(s0), k.sn(s1), k.sn(s2), k.sn(s3));
    k.walk(n0, c);
    k.walk(c, n1);
    k.walk(c, f);
    k.link(f, h, "stair", 0.0, 0.0, None);
    k.walk(h, n2);
    k.walk(h, n3);
    let hl = doors_in(k, used, -hw, 0.0, hw, 0.0, 180.0);
    k.wall(-hw, 0.0, hw, 0.0, 0.0, top, &hl, "w");
    k.wall(hw, 0.0, xb, 0.0, 0.0, u + top, &[], "w");
    let hl = doors_in(k, used, hw, l, -hw, l, 0.0);
    k.wall(hw, l, -hw, l, 0.0, top, &hl, "w");
    let hl = doors_in(k, used, xb, l, hw, l, 0.0);
    k.wall(xb, l, hw, l, 0.0, u + top, &hl, "w");
    k.wall(-hw, l, -hw, 0.0, 0.0, top, &[], "w");
    let hl = doors_in(k, used, xb, 0.0, xb, l, 90.0);
    k.wall(xb, 0.0, xb, l, 0.0, u + top, &hl, "w");
    k.wall(hw, 0.0, hw, l, top, u + top, &[], "w");
    k.wall(hw, zb0, hw, zb0 + run, 0.0, top, &[], "r");
    k.light(0.0, 300.0, half(l));
    k.light(hw + half(bay), u + 250.0, l - 150.0);
    k.alcove_at = vec![(-hw - 120.0, 0.0, half(l), -1.0, "seam")];
}

fn build_crossing(k: &mut K, p: &[f64], used: &[usize]) {
    let (s, b) = (pv(p, 0), pv(p, 1));
    let hs = half(s);
    let bw = 400.0;
    let run = eg_stair_run(b) + 50.0;
    let sw = 300.0;
    let zb = 100.0 + run + half(bw);
    let top = b + EG_ROOM_HEAD_CM;
    k.floor(0.0, -hs, 0.0, hs, s, "-x+x", 1.0);
    k.floor(b, -hs, zb - half(bw), hs, zb + half(bw), "", 0.0);
    k.ramp(hs - sw, 100.0, hs, zb - half(bw), 0.0, b, "+z");
    k.roof(top, -hs, 0.0, hs, s);
    let s0 = k.sock(0.0, 0.0, 0.0, 180.0, DOOR_W, DOOR_H);
    let s1 = k.sock(0.0, 0.0, s, 0.0, DOOR_W, DOOR_H);
    let s2 = k.sock(-hs, b, zb, 270.0, bw - 40.0, DOOR_H);
    let s3 = k.sock(hs, b, zb, 90.0, bw - 40.0, DOOR_H);
    let c = k.node(0.0, 0.0, zb + half(bw) + 300.0);
    let f = k.node(hs - half(sw), 0.0, 40.0);
    let t = k.node(hs - half(sw), b, zb);
    let m = k.node(0.0, b, zb);
    let (n0, n1, n2, n3) = (k.sn(s0), k.sn(s1), k.sn(s2), k.sn(s3));
    k.walk(n0, c);
    k.walk(c, n1);
    k.walk(n0, f);
    k.link(f, t, "stair", 0.0, 0.0, None);
    k.walk(t, n3);
    k.link(t, m, "bridge", 0.0, 0.0, None);
    k.link(m, n2, "bridge", 0.0, 0.0, None);
    walls4(k, used, -hs, hs, s, 0.0, top, &[b], &[]);
    rail(k, -hs, zb - half(bw), hs - sw, zb - half(bw), b, b);
    rail(k, -hs, zb + half(bw), hs, zb + half(bw), b, b);
    rail(k, hs - sw, 100.0, hs - sw, zb - half(bw), 0.0, b);
    k.light(0.0, b + 250.0, zb);
    k.light(0.0, 300.0, zb + half(bw) + 400.0);
    k.alcove_at = vec![(-hs - 120.0, 0.0, zb + half(bw) + 400.0, -1.0, "seam")];
    k.well(-hs + 50.0, zb + half(bw) + 100.0, hs - 50.0, s - 50.0, 300.0, b - 50.0);
    k.well(-hs + 50.0, 50.0, hs - sw - 50.0, zb - half(bw) - 100.0, 300.0, b - 50.0);
}

fn build_corridor(k: &mut K, p: &[f64], used: &[usize]) {
    let (a, b, rise) = (pv(p, 0), pv(p, 1), pv(p, 2));
    let cw = 450.0;
    let h = half(cw);
    let run = b - h;
    let xe = h + run + 150.0;
    let y1 = EG_ROOM_HEAD_CM + rise.max(0.0);
    let lo = rise.min(0.0);
    k.floor(0.0, -h, 0.0, h, a + h, "-x+z", 0.0);
    if rise != 0.0 && !rise.is_nan() {
        k.ramp(h, a - h, h + run, a + h, lo, rise.max(0.0), if rise > 0.0 { "+x" } else { "-x" });
        k.floor(rise, h + run, a - h, xe, a + h, "-z+z", 0.0);
    } else {
        k.floor(0.0, h, a - h, xe, a + h, "-z+z", 0.0);
    }
    k.roof(y1, -h, 0.0, h, a + h);
    k.roof(y1, h, a - h, xe, a + h);
    let s0 = k.sock(0.0, 0.0, 0.0, 180.0, cw - 50.0, DOOR_H);
    let s1 = k.sock(xe, rise, a, 90.0, cw - 50.0, DOOR_H);
    let c = k.node(0.0, 0.0, a);
    let e = k.node(h + run + 70.0, rise, a);
    let (n0, n1) = (k.sn(s0), k.sn(s1));
    k.walk(n0, c);
    k.link(c, e, if rise != 0.0 && !rise.is_nan() { "stair" } else { "walk" }, 0.0, 0.0, None);
    k.walk(e, n1);
    let w1 = windows_in(a + h, &[0.0], &[]);
    k.wall(-h, 0.0, -h, a + h, lo, y1, &w1, "w");
    let w2 = windows_in(xe + h, &[rise.max(0.0)], &[]);
    k.wall(-h, a + h, xe, a + h, lo, y1, &w2, "w");
    k.wall(h, 0.0, h, a - h, lo, y1, &[], "w");
    k.wall(h, a - h, xe, a - h, lo, y1, &[], "w");
    let hl = doors_in(k, used, -h, 0.0, h, 0.0, 180.0);
    k.wall(-h, 0.0, h, 0.0, lo, y1, &hl, "w");
    let hl = doors_in(k, used, xe, a - h, xe, a + h, 90.0);
    k.wall(xe, a - h, xe, a + h, lo, y1, &hl, "w");
    k.light(0.0, 250.0, half(a));
    k.light(h + half(run), 250.0 + rise.max(0.0), a);
}

fn build_switchback(k: &mut K, p: &[f64], used: &[usize]) {
    let (len, rise) = (pv(p, 0), pv(p, 1));
    let cw = 400.0;
    let h = half(cw);
    let r1 = half(rise);
    let land = 450.0;
    let foot = 300.0;
    let run = len - foot - land;
    let x2 = h + cw;
    let y1 = rise + EG_ROOM_HEAD_CM;
    k.floor(0.0, -h, 0.0, h, foot, "-x+x", 0.0);
    k.ramp(-h, foot, h, foot + run, 0.0, r1, "+z");
    k.floor(r1, -h, foot + run, x2, len, "-x+z+x", 0.0);
    k.ramp(h, foot + run, x2, foot, r1, rise, "-z");
    k.floor(rise, h, 0.0, x2, foot, "+x-x", 0.0);
    k.roof(y1, -h, 0.0, x2, len);
    let s0 = k.sock(0.0, 0.0, 0.0, 180.0, cw - 50.0, DOOR_H);
    let s1 = k.sock(h + half(cw), rise, 0.0, 180.0, cw - 50.0, DOOR_H);
    let a = k.node(0.0, 0.0, foot - 60.0);
    let b = k.node(0.0, r1, foot + run + half(land));
    let c = k.node(h + half(cw), r1, foot + run + half(land));
    let d = k.node(h + half(cw), rise, foot - 60.0);
    let (n0, n1) = (k.sn(s0), k.sn(s1));
    k.walk(n0, a);
    k.link(a, b, "stair", 0.0, 0.0, None);
    k.walk(b, c);
    k.link(c, d, "stair", 0.0, 0.0, None);
    k.walk(d, n1);
    let w = windows_in(len, &[r1], &[]);
    k.wall(-h, 0.0, -h, len, 0.0, y1, &w, "w");
    k.wall(x2, 0.0, x2, len, 0.0, y1, &w, "w");
    k.wall(x2, len, -h, len, 0.0, y1, &[], "w");
    let hl = doors_in(k, used, -h, 0.0, x2, 0.0, 180.0);
    k.wall(-h, 0.0, x2, 0.0, 0.0, y1, &hl, "w");
    k.wall(h, 0.0, h, foot + run, 0.0, y1, &[], "w");
    k.light(0.0, 250.0, half(len));
    k.light(h + half(cw), r1 + 250.0, half(len));
}

fn build_scarp(k: &mut K, p: &[f64], used: &[usize]) {
    let (w, rise) = (pv(p, 0), pv(p, 1));
    let hw = half(w);
    let terr = 700.0 + ROUND_TOP;
    let f0 = eg_stair_run(rise);
    let ff = ROUND_LAND + f0 + ROUND_MID + 200.0;
    let two = rise > EG_CLIMB_PITCH_CM;
    k.floor(0.0, -hw, 0.0, hw, ff, "-x+x", 0.0);
    let ps: Vec<f64> = if two { vec![half(rise), rise - half(rise)] } else { vec![rise] };
    let t = k.climb(-hw, ff, hw, ff, 0.0, -1.0, 0.0, &ps, 0.0);
    k.floor(rise, -hw, t.az, hw, t.az + terr, "", 0.0);
    let rd = k.round(1.0, hw, ff, t.az, 0.0, rise, f0);
    let zt = t.az + ROUND_TOP + half(terr - ROUND_TOP);
    let s0 = k.sock(0.0, 0.0, 0.0, 180.0, DOOR_W, DOOR_H);
    let s1 = k.sock(0.0, rise, t.az + terr, 0.0, DOOR_W, DOOR_H);
    let s2 = k.sock(-hw, rise, zt, 270.0, 400.0, DOOR_H);
    let s3 = k.sock(hw, rise, zt, 90.0, 400.0, DOOR_H);
    let f = k.node(-200.0, 0.0, ff - 60.0);
    let tp = k.node(-200.0, rise, t.az + 100.0);
    let m = k.node(0.0, rise, zt);
    let n0 = k.sn(s0);
    k.walk(n0, f);
    k.link(f, tp, "climb", 0.0, 1.0, Some(t.c));
    k.link(n0, rd.lo, "walk", 1.0, 0.0, None);
    k.link(rd.hi, tp, "walk", 1.0, 0.0, None);
    k.walk(tp, m);
    for so in [s1, s2, s3] {
        let nn = k.sn(so);
        k.walk(m, nn);
    }
    let ztop = t.az + terr;
    let hl = doors_in(k, used, -hw, ztop, -hw, 0.0, 270.0);
    k.wall(-hw, ztop, -hw, 0.0, 0.0, rise + EG_ROOM_RAIL_CM, &hl, "w");
    let mut hl = doors_in(k, used, hw, 0.0, hw, ztop, 90.0);
    hl.extend(rd.holes.iter().copied());
    k.wall(hw, 0.0, hw, ztop, 0.0, rise + EG_ROOM_RAIL_CM, &hl, "w");
    let hl = doors_in(k, used, hw, ztop, -hw, ztop, 0.0);
    k.wall(hw, ztop, -hw, ztop, rise, rise + EG_ROOM_RAIL_CM, &hl, "w");
    let hl = doors_in(k, used, -hw, 0.0, hw, 0.0, 180.0);
    k.wall(-hw, 0.0, hw, 0.0, 0.0, EG_ROOM_RAIL_CM, &hl, "w");
    k.light(0.0, rise + 300.0, zt);
}

fn thresholds(k: &mut K) {
    for qi in 0..k.sockets.len() {
        let u = k.sockets[qi].n;
        let [ix, iz] = [[0.0, -1.0], [-1.0, 0.0], [0.0, 1.0], [1.0, 0.0]][eg_heading_of(k.sockets[qi].yaw)];
        let at = k.nodes[u];
        k.nodes.push([at[0] + ix * EG_ROOM_THRESHOLD_CM, at[1], at[2] + iz * EG_ROOM_THRESHOLD_CM]);
        let ni = k.nodes.len() - 1;
        let mut road: f64 = 2.0;
        for l in &mut k.links {
            if l.a == u {
                l.a = ni;
                road = road.min(l.road);
            }
            if l.b == u {
                l.b = ni;
                road = road.min(l.road);
            }
        }
        k.links.push(Link { a: u, b: ni, kind: "walk", road, one: 0.0, climb: None });
        k.sockets[qi].ni = ni;
    }
}

/// `egRoomBuild(k, p, used, band, kit)`: archetype `k` built from its numbers, its `used` sockets' doors cut.
pub fn eg_room_build(k: &'static str, p: &[f64], used: &[usize], band: f64, kit: &str) -> Room {
    let last = p.last().copied().unwrap_or(0.0);
    let mirror = if last != 0.0 && !last.is_nan() { -1.0 } else { 1.0 };
    let mut b = K::new(mirror);
    match k {
        "stair" => build_stair(&mut b, p, used),
        "tower" => build_tower(&mut b, p, used),
        "gallery" => build_gallery(&mut b, p, used),
        "cloister" => build_cloister(&mut b, p, used),
        "broken" => build_broken(&mut b, p, used),
        "undercroft" => build_undercroft(&mut b, p, used),
        "crossing" => build_crossing(&mut b, p, used),
        "corridor" => build_corridor(&mut b, p, used),
        "switchback" => build_switchback(&mut b, p, used),
        "scarp" => build_scarp(&mut b, p, used),
        _ => {}
    }
    thresholds(&mut b);
    let p0 = pv(p, 0);
    let alcoves = b
        .alcove_at
        .iter()
        .enumerate()
        .map(|(i, &(x, y, z, sd, seal))| Alcove {
            x: b.x(x),
            y,
            z,
            side: sd * mirror,
            sz: f64::NAN,
            holds: ALCOVE_HOLDS[((p0 + i as f64) % 3.0) as usize % 3],
            seal,
        })
        .collect();
    Room {
        k,
        p: p.to_vec(),
        kit: kit.to_string(),
        band,
        cls: if k == "corridor" || k == "switchback" || k == "tower" { "passage" } else { "chamber" },
        floors: b.floors,
        ramps: b.ramps,
        ceil: b.ceil,
        walls: b.walls,
        sockets: b.sockets,
        nodes: b.nodes,
        links: b.links,
        climbs: b.climbs,
        wells: b.wells,
        alcoves,
        lights: b.lights,
        vantage: b.vantage,
        t: f64::NAN,
        in_i: 0,
    }
}

/// `egTurn(t, x, z)`: a plan point turned `t` quarter turns.
pub fn eg_turn(t: f64, x: f64, z: f64) -> [f64; 2] {
    let q = ((t % 4.0) + 4.0) % 4.0;
    if q == 0.0 {
        [x, z]
    } else if q == 1.0 {
        [z, -x]
    } else if q == 2.0 {
        [-x, -z]
    } else {
        [-z, x]
    }
}

/// `egTurnYaw(t, yaw)`.
pub fn eg_turn_yaw(t: f64, yaw: f64) -> f64 {
    (((yaw + 90.0 * t) % 360.0) + 360.0) % 360.0
}

/// `egHeadingOf(yaw)`: 0 +z, 1 +x, 2 -z, 3 -x.
pub fn eg_heading_of(yaw: f64) -> usize {
    let h = ((round(yaw / 90.0) % 4.0) + 4.0) % 4.0;
    if h.is_nan() {
        0
    } else {
        h as usize
    }
}

/// `egTurnFor(yaw, h)`: the quarter turns that stand bearing `yaw` facing back along heading `h`.
pub fn eg_turn_for(yaw: f64, h: f64) -> f64 {
    ((((90.0 * h + 180.0 - yaw) / 90.0) % 4.0) + 4.0) % 4.0
}

/// `egRoomTurned(R, inI, t)`: the room turned `t` quarter turns, its socket `in_i` at the origin.
pub fn eg_room_turned(r: &Room, in_i: usize, t: f64) -> Room {
    let s = &r.sockets[in_i.min(r.sockets.len().saturating_sub(1))];
    let [ox, oz] = eg_turn(t, s.x, s.z);
    let oy = s.y;
    let pp = |x: f64, z: f64| {
        let [a, b] = eg_turn(t, x, z);
        [a - ox, b - oz]
    };
    let poly = |ps: &[[f64; 2]]| ps.iter().map(|q| pp(q[0], q[1])).collect::<Vec<_>>();
    Room {
        k: r.k,
        p: r.p.clone(),
        kit: r.kit.clone(),
        band: r.band,
        cls: r.cls,
        t,
        in_i,
        floors: r
            .floors
            .iter()
            .map(|f| Floor { y: f.y - oy, poly: poly(&f.poly), fight: f.fight, open: f.open.clone() })
            .collect(),
        ramps: r
            .ramps
            .iter()
            .map(|q| Ramp {
                poly: q
                    .poly
                    .iter()
                    .map(|c| {
                        let [x, z] = pp(c[0], c[2]);
                        [x, c[1] - oy, z]
                    })
                    .collect(),
                y0: q.y0 - oy,
                y1: q.y1 - oy,
            })
            .collect(),
        ceil: r.ceil.iter().map(|c| Ceil { y: c.y - oy, poly: poly(&c.poly) }).collect(),
        walls: r
            .walls
            .iter()
            .map(|w| {
                let [ax, az] = pp(w.s[0], w.s[1]);
                let [bx, bz] = pp(w.s[2], w.s[3]);
                Wall { s: [ax, az, bx, bz], y0: w.y0 - oy, y1: w.y1 - oy, k: w.k }
            })
            .collect(),
        sockets: r
            .sockets
            .iter()
            .map(|q| {
                let [x, z] = pp(q.x, q.z);
                Sock { x, z, y: q.y - oy, yaw: eg_turn_yaw(t, q.yaw), ..q.clone() }
            })
            .collect(),
        nodes: r
            .nodes
            .iter()
            .map(|n| {
                let [x, z] = pp(n[0], n[2]);
                [x, n[1] - oy, z]
            })
            .collect(),
        links: r.links.clone(),
        climbs: r
            .climbs
            .iter()
            .map(|c| {
                let [x0, z0] = pp(c.x0, c.z0);
                let [x1, z1] = pp(c.x1, c.z1);
                let face = eg_turn(t, c.face[0], c.face[1]);
                Climb {
                    x0,
                    z0,
                    x1,
                    z1,
                    y0: c.y0 - oy,
                    y1: c.y1 - oy,
                    ledges: c.ledges.iter().map(|y| y - oy).collect(),
                    face,
                    ..c.clone()
                }
            })
            .collect(),
        wells: r.wells.iter().map(|w| Well { poly: poly(&w.poly), y0: w.y0 - oy, y1: w.y1 - oy }).collect(),
        alcoves: r
            .alcoves
            .iter()
            .map(|a| {
                let [x, z] = pp(a.x, a.z);
                let [sx, sz] = eg_turn(t, a.side, 0.0);
                Alcove { x, z, y: a.y - oy, side: sx, sz, ..a.clone() }
            })
            .collect(),
        lights: r
            .lights
            .iter()
            .map(|(l, kd)| {
                let [x, z] = pp(l[0], l[2]);
                ([x, l[1] - oy, z], *kd)
            })
            .collect(),
        vantage: r
            .vantage
            .iter()
            .map(|v| {
                let [x, z] = pp(v[0], v[2]);
                [x, v[1] - oy, z]
            })
            .collect(),
    }
}

/// `egRoomBox(R)`: a placed room's box (cm, about its way in) and a hand round it.
pub fn eg_room_box(r: &Room) -> [f64; 6] {
    let mut b = [f64::INFINITY, f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY];
    let mut take = |x: f64, y: f64, z: f64| {
        b[0] = b[0].min(x);
        b[1] = b[1].min(y);
        b[2] = b[2].min(z);
        b[3] = b[3].max(x);
        b[4] = b[4].max(y);
        b[5] = b[5].max(z);
    };
    for f in &r.floors {
        for p in &f.poly {
            take(p[0], f.y, p[1]);
        }
    }
    for q in &r.ramps {
        for c in &q.poly {
            take(c[0], c[1], c[2]);
        }
    }
    for c in &r.ceil {
        for p in &c.poly {
            take(p[0], c.y, p[1]);
        }
    }
    for w in &r.walls {
        take(w.s[0], w.y0, w.s[1]);
        take(w.s[2], w.y1, w.s[3]);
    }
    for q in &r.sockets {
        take(q.x, q.y + q.h, q.z);
    }
    for (l, _) in &r.lights {
        take(l[0], l[1], l[2]);
    }
    [b[0] - 50.0, b[1] - 50.0, b[2] - 50.0, b[3] + 50.0, b[4] + 50.0, b[5] + 50.0]
}

fn poly2(ps: &[[f64; 2]]) -> Value {
    Value::Array(ps.iter().map(|p| json!([p[0], p[1]])).collect())
}

/// `egRoomHero(R, outI, sides, id)`: the placed room as a hero record (JSON, centimetres).
pub fn eg_room_hero(r: &Room, out_i: usize, sides: &[usize], id: &str) -> Value {
    let f = frag_of(&r.kit);
    let mut outs = vec![out_i];
    outs.extend_from_slice(sides);
    let so = |q: &Sock| json!({ "x": q.x, "y": q.y, "z": q.z, "yaw": q.yaw, "w": q.w, "h": q.h });
    let sock = |i: usize| r.sockets.get(i).map_or(Value::Null, so);
    let mut open = vec![];
    for (i, fl) in r.floors.iter().enumerate() {
        for e in &fl.open {
            open.push(json!([i, e]));
        }
    }
    let lights: Vec<Value> = r.lights.iter().map(|(l, k)| json!([l[0], l[1], l[2], k])).collect();
    let mut u = vec![json!(r.in_i)];
    u.extend(outs.iter().map(|&o| json!(o)));
    json!({
        "v": 1, "id": id, "kit": r.kit, "band": r.band, "class": r.cls, "variant": r.k, "play": [],
        "sockets": { "in": sock(r.in_i), "out": outs.iter().map(|&i| sock(i)).collect::<Vec<_>>() },
        "floors": r.floors.iter().map(|fl| json!({ "y": fl.y, "poly": poly2(&fl.poly), "fight": 0 })).collect::<Vec<_>>(),
        "ramps": r.ramps.iter().map(|q| json!({ "poly": q.poly.iter().map(|c| json!([c[0], c[1], c[2]])).collect::<Vec<_>>(), "y0": q.y0, "y1": q.y1 })).collect::<Vec<_>>(),
        "open": open,
        "ceil": if r.ceil.is_empty() { Value::Null } else { Value::Array(r.ceil.iter().map(|c| json!({ "y": c.y, "poly": poly2(&c.poly) })).collect()) },
        "graph": { "nodes": [], "edges": [] },
        "anchors": { "rift": [], "caster": [], "lurker": [], "niche": [], "engine": [], "hazard": [] },
        "hazards": [], "course": [],
        "alcoves": r.alcoves.iter().filter(|a| a.sz == 0.0 && a.side != 0.0)
            .map(|a| json!({ "x": a.x, "y": a.y, "z": a.z, "seal": a.seal, "side": a.side, "holds": a.holds })).collect::<Vec<_>>(),
        "proof": { "crossFast": 0, "crossSlow": 0, "moves": 0 },
        "cost": {
            "tris": 400.0 + 12.0 * r.walls.len() as f64,
            "collider": 2 * r.walls.len() + 2 * r.floors.len() + 2 * r.ramps.len() + 2 * r.ceil.len(),
            "lights": r.lights.len(), "draws": 4,
        },
        "reverb": f.2, "lights": lights, "box": eg_room_box(r).to_vec(),
        "room": { "k": r.k, "p": r.p, "u": u, "t": r.t },
    })
}
