//! THE ROOMS' LAW, the torn academy's rooms as code-built hero records, ported from
//! `src/net/eliteGates/egRoomLaw.js`: each archetype's draw and build (centimetres, its natural frame), the doorways'
//! thresholds, a room turned and placed at its way in, its box, and the room as a hero record.
//!
//! A client that holds only a hall's spec builds each room's walls, floors, stairs and ways from its words
//! (`room: { k, p, u, t }`) with [`eg_room_build`] and [`eg_room_turned`]. The law is integer-exact; numbers are f64
//! as in the JS, and signed zeros are kept (a mirror turns 0 into -0 where the JS does).

use serde_json::{json, Value};

use super::route_proof::{EG_CLIMB_HANG_M, EG_CLIMB_LEDGE_MIN_M, EG_CLIMB_MPS, EG_GRIP_S};
use crate::js::{jsmath, round};

/// `EG_ROOM_V`: the room record's version.
pub const EG_ROOM_V: f64 = 1.0;
/// `EG_ROOMS`: THE ARCHETYPES.
pub const EG_ROOMS: [&str; 7] = ["stair", "tower", "gallery", "cloister", "broken", "undercroft", "crossing"];
/// `EG_ROOM_WAYS`: the ways that turn and climb between them.
pub const EG_ROOM_WAYS: [&str; 3] = ["corridor", "switchback", "scarp"];
/// `EG_ROOM_KINDS`: both.
pub const EG_ROOM_KINDS: [&str; 10] =
    ["stair", "tower", "gallery", "cloister", "broken", "undercroft", "crossing", "corridor", "switchback", "scarp"];

/// `EG_ROOM_NAMES`: each archetype's name.
pub fn eg_room_name(k: &str) -> Option<&'static str> {
    Some(match k {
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
        _ => return None,
    })
}

/// `EG_CLIMB_HANG_CM`: a climb's last stretch, the hang's reach (cm).
pub const EG_CLIMB_HANG_CM: f64 = 184.0;
/// `EG_CLIMB_GRIP_MS`: a hold at Climbing 0 with its fatigue spent (ms).
pub const EG_CLIMB_GRIP_MS: f64 = 2100.0;
/// `EG_CLIMB_MMPS`: THE SPAN BUILD's free climb at Climbing 0 (mm/s, floored).
pub const EG_CLIMB_MMPS: f64 = 738.0;
/// `EG_CLIMB_GRIP_QUARTERS`: the share of the hold a pitch on the way may spend, in quarters.
pub const EG_CLIMB_GRIP_QUARTERS: f64 = 3.0;
/// `EG_CLIMB_PITCH_MIN_CM`: a pitch on the way, at least.
pub const EG_CLIMB_PITCH_MIN_CM: f64 = 250.0;
/// `EG_CLIMB_PITCH_CM`: ... at most.
pub const EG_CLIMB_PITCH_CM: f64 = 290.0;
/// `EG_CLIMB_PITCHES`: at most this many pitches in a row on the way.
pub const EG_CLIMB_PITCHES: f64 = 2.0;
/// `EG_CLIMB_LEDGE_CM`: a rest ledge's depth (cm).
pub const EG_CLIMB_LEDGE_CM: f64 = 120.0;
/// `EG_CLIMB_WAY_MAX_CM`: never a climb on the way longer than this (cm).
pub const EG_CLIMB_WAY_MAX_CM: f64 = 900.0;
/// `EG_CLIMB_SIDE_CM`: a climb off the way, least and most (cm).
pub const EG_CLIMB_SIDE_CM: [f64; 2] = [600.0, 1400.0];
/// `EG_CLIMB_SIDE_PITCH_CM`: a pitch off the way, most (cm).
pub const EG_CLIMB_SIDE_PITCH_CM: f64 = 600.0;
/// `EG_STAIR_FIFTHS`: a stair's steepest, its rise over its run in fifths.
pub const EG_STAIR_FIFTHS: f64 = 3.0;
/// `EG_ROUND`: THE LONG WAY ROUND's strips' width and its landings' depths (cm).
pub const EG_ROUND: Round = Round { sw: 300.0, land: 400.0, mid: 300.0, top: 400.0 };
/// `EG_ROOM_DOOR`: a room's door, width and height (cm).
pub const EG_ROOM_DOOR: [f64; 2] = [500.0, 400.0];
/// `EG_ROOM_HEAD_CM`: a room's roof over its highest floor.
pub const EG_ROOM_HEAD_CM: f64 = 450.0;
/// `EG_ROOM_RAIL_CM`: a balustrade's height.
pub const EG_ROOM_RAIL_CM: f64 = 110.0;
/// `EG_ROOM_THRESHOLD_CM`: a doorway's depth into its room.
pub const EG_ROOM_THRESHOLD_CM: f64 = 150.0;
/// `EG_ROOM_WINDOW`: a window's sill, head, width and the pier between two (cm).
pub const EG_ROOM_WINDOW: Window = Window { sill: 110.0, head: 300.0, w: 200.0, pier: 300.0 };
/// `EG_ALCOVE_HOLDS` (`src/net/eliteGates/egFragLaw.js`): what an alcove holds.
pub const EG_ALCOVE_HOLDS: [&str; 3] = ["lumen", "shard", "page"];
/// `EG_FRAG_V` (`src/net/eliteGates/egFragLaw.js`): the hero record's version.
pub const EG_FRAG_V: f64 = 1.0;

/// THE LONG WAY ROUND's measures.
#[derive(Debug, Clone, Copy)]
pub struct Round {
    /// Strip width.
    pub sw: f64,
    /// Bottom landing depth.
    pub land: f64,
    /// Middle landing depth.
    pub mid: f64,
    /// Top landing depth.
    pub top: f64,
}
/// A window's measures.
#[derive(Debug, Clone, Copy)]
pub struct Window {
    /// Sill over the floor.
    pub sill: f64,
    /// Head over the floor.
    pub head: f64,
    /// Width.
    pub w: f64,
    /// The wall between two.
    pub pier: f64,
}

/// The climbing constants above as the JS derives them from THE PROOFS' motor numbers (hang cm, grip ms, climb mm/s,
/// ledge cm): the conformance test pins the restated ones to these.
pub fn eg_climb_derived() -> [f64; 4] {
    [
        round(EG_CLIMB_HANG_M * 100.0),
        round(EG_GRIP_S * 1000.0),
        (EG_CLIMB_MPS * 1000.0).floor(),
        jsmath::max(120.0, round(EG_CLIMB_LEDGE_MIN_M * 100.0)),
    ]
}

fn mn(a: f64, b: f64) -> f64 {
    jsmath::min(a, b)
}
fn mx(a: f64, b: f64) -> f64 {
    jsmath::max(a, b)
}
fn half(v: f64) -> f64 {
    (v / 2.0).trunc()
}
fn between(r: &mut dyn FnMut() -> f64, lo: f64, hi: f64) -> f64 {
    lo + (r() * (hi - lo + 1.0)).floor()
}

/// `egIsqrt(n)`: the integer square root (Newton's).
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

/// `egStairRun(rise)`: a stair's least run (cm) for a rise.
pub fn eg_stair_run(rise: f64) -> f64 {
    ((rise.abs() * 5.0) / EG_STAIR_FIFTHS).ceil()
}

/// `egRect(xa, za, xb, zb)`: a rectangle's outline, counter-clockwise, from two corners in any order.
pub fn eg_rect(xa: f64, za: f64, xb: f64, zb: f64) -> Vec<[f64; 2]> {
    let (x0, x1, z0, z1) = (mn(xa, xb), mx(xa, xb), mn(za, zb), mx(za, zb));
    vec![[x0, z0], [x1, z0], [x1, z1], [x0, z1]]
}

/// `egTurn(t, x, z)`: a plan point turned `t` quarter turns (+z to +x).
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
/// `egTurnYaw(t, yaw)`: a bearing turned `t` quarter turns.
pub fn eg_turn_yaw(t: f64, yaw: f64) -> f64 {
    (((yaw + 90.0 * t) % 360.0) + 360.0) % 360.0
}
/// `egHeadingOf(yaw)`: the heading (0 +z, 1 +x, 2 -z, 3 -x) a socket of bearing `yaw` leads out along.
pub fn eg_heading_of(yaw: f64) -> f64 {
    ((round(yaw / 90.0) % 4.0) + 4.0) % 4.0
}
/// `egTurnFor(yaw, h)`: the quarter turns that stand bearing `yaw` facing back along heading `h`.
pub fn eg_turn_for(yaw: f64, h: f64) -> f64 {
    ((((90.0 * h + 180.0 - yaw) / 90.0) % 4.0) + 4.0) % 4.0
}

/// A floor: its height, its outline, whether the fight could stand on it, its open edges.
#[derive(Debug, Clone, PartialEq)]
pub struct Floor {
    /// Height (cm).
    pub y: f64,
    /// Outline `[x, z]`, counter-clockwise.
    pub poly: Vec<[f64; 2]>,
    /// 1 for a floor the fight could stand on.
    pub fight: f64,
    /// Its open edges by index.
    pub open: Vec<f64>,
}
/// A stair: its four corners each at its height, from `y0` to `y1`.
#[derive(Debug, Clone, PartialEq)]
pub struct Ramp {
    /// Corners `[x, y, z]`.
    pub poly: Vec<[f64; 3]>,
    /// Foot height.
    pub y0: f64,
    /// Head height.
    pub y1: f64,
}
/// A wall: a plan segment `[ax, az, bx, bz]`, its heights, its kind (`w` wall, `r` balustrade, `c` climb face).
#[derive(Debug, Clone, PartialEq)]
pub struct Wall {
    /// The segment.
    pub s: [f64; 4],
    /// Foot.
    pub y0: f64,
    /// Head.
    pub y1: f64,
    /// Kind.
    pub k: &'static str,
}
/// A ceiling over a rectangle.
#[derive(Debug, Clone, PartialEq)]
pub struct Ceil {
    /// Height.
    pub y: f64,
    /// Outline.
    pub poly: Vec<[f64; 2]>,
}
/// A socket: its opening's middle at its foot, its bearing out, its size, whether it is a side way's, its node and its
/// threshold's node.
#[derive(Debug, Clone, PartialEq)]
pub struct Socket {
    /// x.
    pub x: f64,
    /// y.
    pub y: f64,
    /// z.
    pub z: f64,
    /// Bearing out.
    pub yaw: f64,
    /// Width.
    pub w: f64,
    /// Height.
    pub h: f64,
    /// 1 for a side way's.
    pub side: f64,
    /// Its node on the wall's line.
    pub n: usize,
    /// Its node a threshold inside.
    pub ni: Option<usize>,
}
/// A link of the room's ways.
#[derive(Debug, Clone, PartialEq)]
pub struct RoomLink {
    /// From node.
    pub a: usize,
    /// To node.
    pub b: usize,
    /// Kind.
    pub kind: &'static str,
    /// Road.
    pub road: f64,
    /// 1 for a way taken only from a to b.
    pub one: f64,
    /// A climb link's climb, its number among the room's.
    pub climb: Option<usize>,
}
/// A climb: its face, its foot and lip, its rest ledges, the way it looks out, a ledge's depth, its road.
#[derive(Debug, Clone, PartialEq)]
pub struct Climb {
    /// Face start x.
    pub x0: f64,
    /// Face start z.
    pub z0: f64,
    /// Face end x.
    pub x1: f64,
    /// Face end z.
    pub z1: f64,
    /// Foot.
    pub y0: f64,
    /// Lip.
    pub y1: f64,
    /// Rest ledges' heights.
    pub ledges: Vec<f64>,
    /// The way it looks out `[x, z]`.
    pub face: [f64; 2],
    /// A ledge's depth.
    pub d: f64,
    /// Road.
    pub road: f64,
}
/// A well: where a fall inside a room lands ahead of its own stair.
#[derive(Debug, Clone, PartialEq)]
pub struct Well {
    /// Outline.
    pub poly: Vec<[f64; 2]>,
    /// Bottom.
    pub y0: f64,
    /// Top.
    pub y1: f64,
}
/// An alcove: its point, the way out of the room it opens, what it holds, its seal (`sz` once turned).
#[derive(Debug, Clone, PartialEq)]
pub struct Alcove {
    /// x.
    pub x: f64,
    /// y.
    pub y: f64,
    /// z.
    pub z: f64,
    /// Side along x.
    pub side: f64,
    /// What it holds.
    pub holds: &'static str,
    /// Its seal.
    pub seal: &'static str,
    /// Side along z, once turned.
    pub sz: Option<f64>,
}
/// A light `[x, y, z]` and its kind.
#[derive(Debug, Clone, PartialEq)]
pub struct Light {
    /// Point.
    pub at: [f64; 3],
    /// Kind (`band`).
    pub kind: &'static str,
}

/// A room built (`egRoomBuild`), and once turned (`egRoomTurned`) its turn and its way in.
#[derive(Debug, Clone, PartialEq)]
pub struct Room {
    /// Archetype.
    pub k: String,
    /// Its whole numbers (the last its mirror).
    pub p: Vec<f64>,
    /// Its band's kit.
    pub kit: String,
    /// Its band.
    pub band: f64,
    /// `passage` or `chamber`.
    pub cls: &'static str,
    /// Floors.
    pub floors: Vec<Floor>,
    /// Stairs.
    pub ramps: Vec<Ramp>,
    /// Ceilings.
    pub ceil: Vec<Ceil>,
    /// Walls.
    pub walls: Vec<Wall>,
    /// Sockets.
    pub sockets: Vec<Socket>,
    /// Its ways' nodes.
    pub nodes: Vec<[f64; 3]>,
    /// Its ways' links.
    pub links: Vec<RoomLink>,
    /// Climbs.
    pub climbs: Vec<Climb>,
    /// Wells.
    pub wells: Vec<Well>,
    /// Alcoves.
    pub alcoves: Vec<Alcove>,
    /// Lights.
    pub lights: Vec<Light>,
    /// Vantages.
    pub vantage: Vec<[f64; 3]>,
    /// Its quarter turns, once turned.
    pub t: Option<f64>,
    /// Its way in, once turned.
    pub in_i: Option<usize>,
}

const SIDES: [&str; 4] = ["-z", "+x", "+z", "-x"];

/// A ROOM'S BUILDER (`builder(s)`): `s` mirrors it across x.
struct K {
    s: f64,
    floors: Vec<Floor>,
    ramps: Vec<Ramp>,
    walls: Vec<Wall>,
    ceil: Vec<Ceil>,
    sockets: Vec<Socket>,
    nodes: Vec<[f64; 3]>,
    links: Vec<RoomLink>,
    climbs: Vec<Climb>,
    wells: Vec<Well>,
    lights: Vec<Light>,
    vantage: Vec<[f64; 3]>,
    alcove_at: Vec<(f64, f64, f64, f64, Option<&'static str>)>,
}

/// A climb's top (`K.climb`'s answer): the top face's line, the climb's top and its number.
struct Top {
    ax: f64,
    az: f64,
    y: f64,
    c: usize,
}

/// THE LONG WAY ROUND's answer: its way's ends inside the room and the doors' holes.
struct RoundWay {
    lo: usize,
    hi: usize,
    holes: Vec<[f64; 4]>,
}

impl K {
    fn new(s: f64) -> K {
        K {
            s,
            floors: Vec::new(),
            ramps: Vec::new(),
            walls: Vec::new(),
            ceil: Vec::new(),
            sockets: Vec::new(),
            nodes: Vec::new(),
            links: Vec::new(),
            climbs: Vec::new(),
            wells: Vec::new(),
            lights: Vec::new(),
            vantage: Vec::new(),
            alcove_at: Vec::new(),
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
        let sh: Vec<&str> =
            shut.as_bytes().chunks(2).filter_map(|c| std::str::from_utf8(c).ok()).map(|n| self.side(n)).collect();
        let open = (0..4).filter(|e| !sh.contains(&SIDES[*e])).map(|e| e as f64).collect();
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
        let poly3 = poly.iter().map(|p| [p[0], if high(p) { y1 } else { y0 }, p[1]]).collect();
        self.ramps.push(Ramp { poly: poly3, y0, y1 });
    }
    fn wall(&mut self, ax: f64, az: f64, bx: f64, bz: f64, y0: f64, y1: f64, holes: &[[f64; 4]], k: &'static str) {
        let l = (bx - ax).abs() + (bz - az).abs();
        if !(l > 0.0) || !(y1 > y0) {
            return;
        }
        let mut cuts = vec![0.0, l];
        for h in holes {
            cuts.push(mx(0.0, mn(l, h[0])));
            cuts.push(mx(0.0, mn(l, h[1])));
        }
        let mut uniq: Vec<f64> = Vec::new();
        for c in cuts {
            if !uniq.contains(&c) {
                uniq.push(c);
            }
        }
        dfo_js::sort_by(&mut uniq, |a, b| a - b);
        for i in 0..uniq.len().saturating_sub(1) {
            let (t0, t1) = (uniq[i], uniq[i + 1]);
            let tm = (t0 + t1) / 2.0;
            let mut solid = vec![[y0, y1]];
            for h in holes {
                if h[0] <= tm && tm <= h[1] {
                    solid = solid
                        .iter()
                        .flat_map(|&[a, b]| [[a, mn(b, h[2])], [mx(a, h[3]), b]])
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
        self.sockets.push(Socket { x: self.x(x), y, z, yaw: yw, w, h, side: 0.0, n, ni: None });
        self.sockets.len() - 1
    }
    fn sock_d(&mut self, x: f64, y: f64, z: f64, yaw: f64) -> usize {
        self.sock(x, y, z, yaw, EG_ROOM_DOOR[0], EG_ROOM_DOOR[1])
    }
    fn sock_w(&mut self, x: f64, y: f64, z: f64, yaw: f64, w: f64) -> usize {
        self.sock(x, y, z, yaw, w, EG_ROOM_DOOR[1])
    }
    fn node(&mut self, x: f64, y: f64, z: f64) -> usize {
        self.nodes.push([self.x(x), y, z]);
        self.nodes.len() - 1
    }
    fn sn(&self, so: usize) -> usize {
        self.sockets[so].n
    }
    fn link(&mut self, a: usize, b: usize, kind: &'static str, road: f64) {
        self.links.push(RoomLink { a, b, kind, road, one: 0.0, climb: None });
    }
    fn link1(&mut self, a: usize, b: usize, kind: &'static str, road: f64, climb: Option<usize>) {
        self.links.push(RoomLink { a, b, kind, road, one: 1.0, climb });
    }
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
    ) -> Top {
        let (mut y, mut off) = (y0, 0.0);
        let mut ledges = Vec::new();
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
        let c = Climb {
            x0: self.x(ax),
            z0: az,
            x1: self.x(bx),
            z1: bz,
            y0,
            y1: y,
            ledges,
            face: [self.x(nx), nz],
            d: EG_CLIMB_LEDGE_CM,
            road,
        };
        self.climbs.push(c);
        Top { ax: ax + fx, az: az + fz, y, c: self.climbs.len() - 1 }
    }
    fn round(&mut self, dir: f64, xw: f64, zd: f64, zt: f64, y0: f64, y1: f64, f: f64) -> RoundWay {
        let Round { sw, land, mid, top } = EG_ROUND;
        let (xi, xo) = (xw + dir * sw, xw + 2.0 * dir * sw);
        let (ci, co) = (xw + dir * half(sw), xw + dir * (sw + half(sw)));
        let (za, ze) = (zd - land - f - mid, zt + top);
        let (ins, outs) = if dir > 0.0 { ("-x", "+x") } else { ("+x", "-x") };
        let head = y1 + EG_ROOM_HEAD_CM;
        self.floor(y0, xw, zd - land, xi, zd, &format!("{outs}+z"), 0.0);
        self.ramp(xw, za + mid, xi, zd - land, y0, y1, "-z");
        self.floor(y1, xw, za, xo, za + mid, &format!("-z{ins}{outs}"), 0.0);
        self.floor(y1, xi, za + mid, xo, zd, &format!("{ins}{outs}"), 0.0);
        self.floor(y1, xw, zd, xo, ze, &format!("{outs}+z"), 0.0);
        self.wall(xo, za, xo, ze, y0, head, &[], "w");
        self.wall(xw, za, xo, za, y0, head, &[], "w");
        self.wall(xw, ze, xo, ze, y0, head, &[], "w");
        self.wall(xi, za + mid, xi, zd, y0, y1 + EG_ROOM_RAIL_CM, &[], "w");
        self.wall(xw, zd, xi, zd, y0, y1 + EG_ROOM_RAIL_CM, &[], "w");
        let (zb, zh, sh) = (zd - half(land), zt + half(top), za + half(mid));
        let lo = self.node(xw - dir * 100.0, y0, zb);
        let b = self.node(ci, y0, zb);
        let h = self.node(ci, y1, sh);
        let m = self.node(co, y1, sh);
        let t2 = self.node(co, y1, zh);
        let t1 = self.node(ci, y1, zh);
        let hi = self.node(xw - dir * 100.0, y1, zh);
        self.link(lo, b, "walk", 1.0);
        self.link(b, h, "stair", 1.0);
        self.link(h, m, "walk", 1.0);
        self.link(m, t2, "walk", 1.0);
        self.link(t2, t1, "walk", 1.0);
        self.link(t1, hi, "walk", 1.0);
        RoundWay {
            lo,
            hi,
            holes: vec![
                [zd - land + 50.0, zd - 50.0, y0, y0 + EG_ROOM_DOOR[1]],
                [zt + 50.0, ze - 50.0, y1, y1 + EG_ROOM_DOOR[1]],
            ],
        }
    }
    fn well(&mut self, xa: f64, za: f64, xb: f64, zb: f64, y0: f64, y1: f64) {
        let poly = eg_rect(self.x(xa), za, self.x(xb), zb);
        self.wells.push(Well { poly, y0, y1 });
    }
    fn light(&mut self, x: f64, y: f64, z: f64) {
        self.lights.push(Light { at: [self.x(x), y, z], kind: "band" });
    }
    fn look(&mut self, x: f64, y: f64, z: f64) {
        self.vantage.push([self.x(x), y, z]);
    }
    /// `yawOf(K, q)`: the unmirrored bearing of a socket.
    fn yaw_of(&self, q: &Socket) -> f64 {
        if self.x(1.0) < 0.0 {
            (360.0 - q.yaw) % 360.0
        } else {
            q.yaw
        }
    }
    /// `doorsIn`: a door cut for every used socket that opens in the wall facing `yaw`.
    fn doors_in(&self, used: &[usize], ax: f64, az: f64, bx: f64, bz: f64, yaw: f64) -> Vec<[f64; 4]> {
        let mut holes = Vec::new();
        for &so in used {
            let Some(q) = self.sockets.get(so) else { continue };
            let ux = self.x(q.x);
            if self.yaw_of(q) != yaw {
                continue;
            }
            let along = if az == bz {
                q.z == az && mn(ax, bx) <= ux && ux <= mx(ax, bx)
            } else {
                ux == ax && mn(az, bz) <= q.z && q.z <= mx(az, bz)
            };
            if !along {
                continue;
            }
            let t = if az == bz { (ux - ax).abs() } else { (q.z - az).abs() };
            holes.push([t - half(q.w), t + half(q.w), q.y, q.y + q.h]);
        }
        holes
    }
    /// `walls4`: a rectangular room's four walls, doors and windows cut, the `more` holes on its x walls.
    fn walls4(
        &mut self,
        used: &[usize],
        x0: f64,
        x1: f64,
        l: f64,
        foot: f64,
        top: f64,
        ys: &[f64],
        more270: &[[f64; 4]],
    ) {
        for [ax, az, bx, bz, yaw] in
            [[x0, 0.0, x1, 0.0, 180.0], [x1, 0.0, x1, l, 90.0], [x1, l, x0, l, 0.0], [x0, l, x0, 0.0, 270.0]]
        {
            let extra: Vec<[f64; 4]> = if yaw == 270.0 {
                more270.iter().map(|&[z0, z1, h0, h1]| [l - z1, l - z0, h0, h1]).collect()
            } else {
                Vec::new()
            };
            let mut holes = self.doors_in(used, ax, az, bx, bz, yaw);
            holes.extend(extra);
            let l0 = (bx - ax).abs() + (bz - az).abs();
            let win = windows_in(l0, ys, &holes);
            holes.extend(win);
            self.wall(ax, az, bx, bz, foot, top, &holes, "w");
        }
    }
    /// `rail`: a balustrade level at `ya`, or climbing with a stair from `ya` to `yb`, in four lengths.
    fn rail(&mut self, ax: f64, az: f64, bx: f64, bz: f64, ya: f64, yb: f64) {
        if ya == yb {
            self.wall(ax, az, bx, bz, ya, ya + EG_ROOM_RAIL_CM, &[], "r");
            return;
        }
        let l = (bx - ax).abs() + (bz - az).abs();
        let n = 4.0;
        let at = |t: f64| [ax + ((bx - ax) * t / l).trunc(), az + ((bz - az) * t / l).trunc()];
        let y_at = |t: f64| ya + ((yb - ya) * t / l).trunc();
        for k in 0..4 {
            let k = f64::from(k);
            let (a, b) = ((l * k / n).trunc(), (l * (k + 1.0) / n).trunc());
            let ([px, pz], [qx, qz]) = (at(a), at(b));
            self.wall(px, pz, qx, qz, mn(y_at(a), y_at(b)), mx(y_at(a), y_at(b)) + EG_ROOM_RAIL_CM, &[], "r");
        }
    }
}

/// `windowsIn(L0, ys, holes)`: windows to the void along a wall at each storey (none within a metre of a door).
fn windows_in(l0: f64, ys: &[f64], holes: &[[f64; 4]]) -> Vec<[f64; 4]> {
    let w = EG_ROOM_WINDOW;
    let mut out = Vec::new();
    for &y in ys {
        let mut t = 400.0;
        while t + w.w <= l0 - 300.0 {
            let near =
                holes.iter().any(|h| h[0] < t + w.w + 100.0 && h[1] > t - 100.0 && h[2] < y + w.head && h[3] > y);
            if !near {
                out.push([t, t + w.w, y + w.sill, y + w.head]);
            }
            t += w.w + w.pier;
        }
    }
    out
}

/// `egRoomDraw(k, r)`: archetype `k`'s whole numbers off the hall's die `r`; None for no such archetype.
pub fn eg_room_draw(k: &str, r: &mut dyn FnMut() -> f64) -> Option<Vec<f64>> {
    let b = |r: &mut dyn FnMut() -> f64, lo: f64, hi: f64| between(r, lo, hi);
    Some(match k {
        "stair" => {
            let g = b(r, 10.0, 16.0) * 50.0;
            let climb = if (2.0 * EG_CLIMB_PITCH_MIN_CM..=2.0 * EG_CLIMB_PITCH_CM).contains(&g) && r() < 0.7 {
                1.0
            } else {
                0.0
            };
            let w = b(r, 18.0, 22.0) * 100.0;
            vec![w, g, climb, b(r, 0.0, 1.0)]
        }
        "tower" => {
            let turns = b(r, 2.0, 3.0);
            let q = if turns == 2.0 { b(r, 22.0, 37.0) } else { b(r, 21.0, 25.0) } * 5.0;
            let t = b(r, 9.0, 11.0) * 100.0;
            vec![t, turns, q, b(r, 0.0, 1.0)]
        }
        "gallery" => {
            let w = b(r, 15.0, 18.0) * 100.0;
            let l = b(r, 24.0, 30.0) * 100.0;
            let g = b(r, 9.0, 11.0) * 50.0;
            vec![w, l, g, b(r, 0.0, 1.0)]
        }
        "cloister" => {
            let c = b(r, 14.0, 20.0) * 100.0;
            let s = b(r, 4.0, 5.0) * 30.0;
            vec![c, s, b(r, 0.0, 1.0)]
        }
        "broken" => {
            let w = b(r, 13.0, 16.0) * 100.0;
            let l = b(r, 24.0, 30.0) * 100.0;
            let d = b(r, 40.0, 45.0) * 10.0;
            let p = b(r, (2.0 * EG_CLIMB_PITCH_MIN_CM) / 10.0, (2.0 * EG_CLIMB_PITCH_CM) / 10.0) * 10.0;
            let h = b(r, 7.0, 10.0) * 100.0;
            vec![w, l, d, p, h, b(r, 0.0, 1.0)]
        }
        "undercroft" => {
            let w = b(r, 12.0, 15.0) * 100.0;
            let l = b(r, 20.0, 26.0) * 100.0;
            let u = b(r, 10.0, 12.0) * 50.0;
            vec![w, l, u, b(r, 0.0, 1.0)]
        }
        "crossing" => {
            let s = b(r, 20.0, 24.0) * 100.0;
            let bb = b(r, 11.0, 13.0) * 50.0;
            vec![s, bb, b(r, 0.0, 1.0)]
        }
        "corridor" => {
            let a = b(r, 12.0, 22.0) * 100.0;
            let bb = b(r, 12.0, 22.0) * 100.0;
            let rise = if r() < 0.4 { 0.0 } else { b(r, -3.0, 4.0) * 50.0 };
            vec![a, bb, rise, b(r, 0.0, 1.0)]
        }
        "switchback" => {
            let l = b(r, 16.0, 24.0) * 100.0;
            let rise = b(r, 9.0, 16.0) * 50.0;
            vec![l, rise, b(r, 0.0, 1.0)]
        }
        "scarp" => {
            let two = r() < 0.6;
            let w = b(r, 14.0, 18.0) * 100.0;
            let rise = if two {
                b(r, (2.0 * EG_CLIMB_PITCH_MIN_CM) / 10.0, (2.0 * EG_CLIMB_PITCH_CM) / 10.0)
            } else {
                b(r, EG_CLIMB_PITCH_MIN_CM / 10.0, EG_CLIMB_PITCH_CM / 10.0)
            } * 10.0;
            vec![w, rise, b(r, 0.0, 1.0)]
        }
        _ => return None,
    })
}

/// `egRoomPairs(k)`: the sockets an archetype may be entered by and left by, `[in, out]`.
pub fn eg_room_pairs(k: &str) -> &'static [[usize; 2]] {
    match k {
        "stair" => &[[0, 3], [0, 4], [0, 5], [0, 1], [0, 2], [3, 0], [4, 0], [5, 0], [4, 1], [5, 2], [3, 1]],
        "tower" | "cloister" => &[[0, 1], [0, 2], [1, 0], [2, 0]],
        "gallery" => &[[0, 1], [0, 2], [0, 3], [0, 4], [2, 0], [3, 0], [4, 0], [4, 1], [2, 1], [3, 1]],
        "broken" => &[[0, 1], [0, 2]],
        "undercroft" => &[[0, 1], [0, 2], [0, 3], [1, 0], [2, 0], [3, 0], [2, 1], [1, 2]],
        "crossing" => &[[0, 2], [0, 3], [0, 1], [2, 0], [3, 0], [2, 3], [3, 2], [2, 1], [3, 1]],
        "corridor" | "switchback" => &[[0, 1], [1, 0]],
        "scarp" => &[[0, 1], [0, 2], [0, 3]],
        _ => &[],
    }
}

fn p_at(p: &[f64], i: usize) -> f64 {
    p.get(i).copied().unwrap_or(f64::NAN)
}

fn build_stair(k: &mut K, p: &[f64], used: &[usize]) {
    let (w, g, drawn) = (p_at(p, 0), p_at(p, 1), p_at(p, 2));
    let climb = drawn != 0.0 && !drawn.is_nan() && used.first() == Some(&0) && matches!(used.get(1), Some(3) | Some(4));
    let l = w;
    let (sw, gw) = (300.0, 350.0);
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
    let s0 = k.sock_d(0.0, 0.0, 0.0, 180.0);
    let s1 = k.sock(xb, 0.0, l, 0.0, dw, mn(EG_ROOM_DOOR[1], under));
    let s2 = k.sock_d(hw, 0.0, zs, 90.0);
    let s3 = k.sock_d(hw, g, zs, 90.0);
    let s4 = k.sock_w(hw - half(gw), g, 0.0, 180.0, gw - 50.0);
    let s5 = k.sock_w(hw - half(gw), g, l, 0.0, gw - 50.0);
    let c = k.node(0.0, 0.0, half(l));
    let a0 = k.node(-hw + half(sw), 0.0, 200.0);
    let a1 = k.node(-hw + half(sw), half(g), l - half(sw));
    let g1 = k.node(hw - half(gw), g, l - half(sw));
    let g0 = k.node(hw - half(gw), g, zs);
    let g4 = k.node(hw - half(gw), g, 250.0);
    for so in [s0, s1, s2] {
        let n = k.sn(so);
        k.link(n, c, "walk", 0.0);
    }
    let cr = if climb { 1.0 } else { 0.0 };
    k.link(c, a0, "walk", cr);
    k.link(a0, a1, "stair", cr);
    k.link(a1, g1, "stair", cr);
    k.link(g1, g0, "walk", 0.0);
    k.link(g0, g4, "walk", 0.0);
    let (n3, n4, n5) = (k.sn(s3), k.sn(s4), k.sn(s5));
    k.link(n3, g0, "walk", 0.0);
    k.link(n4, g4, "walk", 0.0);
    k.link(n5, g1, "walk", 0.0);
    let (mut z0, mut z1) = (l, l);
    if climb {
        z0 = zs + 400.0;
        z1 = l - sw - 150.0;
        let p1 = half(g);
        let x = hw - gw - EG_CLIMB_LEDGE_CM;
        let t = k.climb(x, z1, x, z0, -1.0, 0.0, 0.0, &[p1, g - p1], 0.0);
        let f = k.node(hw - gw - EG_CLIMB_LEDGE_CM - 60.0, 0.0, half(z0 + z1));
        let lp = k.node(hw - gw + 50.0, g, half(z0 + z1));
        k.link(c, f, "walk", 0.0);
        k.link1(f, lp, "climb", 0.0, Some(t.c));
        k.link(lp, g1, "walk", 0.0);
        k.link(lp, g0, "walk", 0.0);
        for z in [z0, z1] {
            k.wall(t.ax, z, hw, z, 0.0, g, &[], "w");
            k.wall(hw - gw - EG_CLIMB_LEDGE_CM, z, hw - gw, z, 0.0, p1, &[], "w");
        }
    }
    k.walls4(used, -hw, hw, l, 0.0, top, &[g], &[]);
    k.rail(hw - gw, 0.0, hw - gw, mn(z0, l - sw), g, g);
    if climb {
        k.rail(hw - gw, z1, hw - gw, l - sw, g, g);
    }
    let r0 = 500.0;
    let y0 = ((half(g) * (r0 - 300.0)) / (l - sw - 300.0)).trunc();
    k.rail(-hw + sw, r0, -hw + sw, l - sw, y0, half(g));
    k.rail(-hw + sw, l - sw, hw - gw, l - sw, half(g), g);
    k.light(-hw + 200.0, g + 250.0, half(l));
    k.light(hw - 200.0, g + 250.0, 300.0);
    k.light(0.0, g + 300.0, l - 300.0);
    let wx = hw - gw - if climb { EG_CLIMB_LEDGE_CM + 50.0 } else { 50.0 };
    k.well(-hw + sw + 50.0, 50.0, wx, l - sw - 50.0, 300.0, g - 50.0);
    k.alcove_at = vec![(-hw - 120.0, 0.0, half(l), -1.0, None)];
}

fn build_tower(k: &mut K, p: &[f64], used: &[usize]) {
    let (t_, turns, q) = (p_at(p, 0), p_at(p, 1), p_at(p, 2));
    let ht = half(t_);
    let sw = 250.0;
    let n = (4.0 * turns).max(0.0) as usize;
    let h_t = n as f64 * q;
    let top = h_t + EG_ROOM_HEAD_CM;
    k.floor(0.0, -ht, 0.0, ht, t_, "+x+z-x", 0.0);
    k.roof(top, -ht, 0.0, ht, t_);
    let corners =
        [[ht - sw, t_ - sw, ht, t_], [-ht, t_ - sw, -ht + sw, t_], [-ht, 0.0, -ht + sw, sw], [ht - sw, 0.0, ht, sw]];
    let runs: [([f64; 4], &str); 4] = [
        ([ht - sw, sw, ht, t_ - sw], "+z"),
        ([-ht + sw, t_ - sw, ht - sw, t_], "-x"),
        ([-ht, sw, -ht + sw, t_ - sw], "-z"),
        ([-ht + sw, 0.0, ht - sw, sw], "+x"),
    ];
    let inner = [
        [ht - sw, sw, ht - sw, t_ - sw],
        [ht - sw, t_ - sw, -ht + sw, t_ - sw],
        [-ht + sw, t_ - sw, -ht + sw, sw],
        [-ht + sw, sw, ht - sw, sw],
    ];
    let shuts = ["+x+z", "-x+z", "-x-z", "+x-z"];
    let s0 = k.sock_w(ht - 240.0, 0.0, 0.0, 180.0, 480.0);
    let mut prev = k.node(ht - half(sw), 0.0, sw - 50.0);
    let n0 = k.sn(s0);
    k.link(n0, prev, "walk", 0.0);
    let mut landings: Vec<(usize, f64)> = Vec::new();
    for kk in 0..n {
        let w = kk % 4;
        let kf = kk as f64;
        let ([xa, za, xb, zb], dir) = runs[w];
        let [cx0, cz0, cx1, cz1] = corners[w];
        k.ramp(xa, za, xb, zb, kf * q, (kf + 1.0) * q, dir);
        k.floor((kf + 1.0) * q, cx0, cz0, cx1, cz1, shuts[w], 0.0);
        let nd = k.node(half(cx0 + cx1), (kf + 1.0) * q, half(cz0 + cz1));
        k.link(prev, nd, "stair", 0.0);
        prev = nd;
        landings.push((w, (kf + 1.0) * q));
        let [ia, ib, ic, id] = inner[w];
        k.wall(ia, ib, ic, id, kf * q, (kf + 1.0) * q + EG_ROOM_RAIL_CM, &[], "r");
    }
    let Some(&(w, _)) = landings.last() else { return };
    let [cx0, cz0, cx1, cz1] = corners[w];
    let (mxx, mzz) = (half(cx0 + cx1), half(cz0 + cz1));
    let outs = [
        [[ht, mzz, 90.0], [mxx, t_, 0.0]],
        [[mxx, t_, 0.0], [-ht, mzz, 270.0]],
        [[-ht, mzz, 270.0], [mxx, 0.0, 180.0]],
        [[mxx, 0.0, 180.0], [ht, mzz, 90.0]],
    ][w];
    for [x, z, yaw] in outs {
        let so = k.sock_w(x, h_t, z, yaw, sw - 10.0);
        let n = k.sn(so);
        k.link(n, prev, "walk", 0.0);
    }
    for [ax, az, bx, bz, yaw] in
        [[-ht, 0.0, ht, 0.0, 180.0], [ht, 0.0, ht, t_, 90.0], [ht, t_, -ht, t_, 0.0], [-ht, t_, -ht, 0.0, 270.0]]
    {
        let mut holes = k.doors_in(used, ax, az, bx, bz, yaw);
        for &(lw, y) in &landings {
            let [a0, b0, a1, b1] = corners[lw];
            let on = if yaw == 180.0 {
                b0 == 0.0
            } else if yaw == 0.0 {
                b1 == t_
            } else if yaw == 90.0 {
                a1 == ht
            } else {
                a0 == -ht
            };
            if !on {
                continue;
            }
            let t = if yaw == 180.0 || yaw == 0.0 { (half(a0 + a1) - ax).abs() } else { (half(b0 + b1) - az).abs() };
            let wn = EG_ROOM_WINDOW;
            if holes.iter().any(|h| h[0] < t + 150.0 && h[1] > t - 150.0 && h[2] < y + wn.head && h[3] > y) {
                continue;
            }
            holes.push([t - 70.0, t + 70.0, y + wn.sill, y + wn.head]);
        }
        k.wall(ax, az, bx, bz, 0.0, top, &holes, "w");
    }
    let mid = landings[n.saturating_sub(5)];
    let [m0, n0_, m1, n1] = corners[mid.0];
    k.look(half(m0 + m1), mid.1, half(n0_ + n1));
    k.light(0.0, half(h_t), half(t_));
    k.light(0.0, h_t + 200.0, half(t_));
    k.well(-ht + sw + 30.0, sw + 30.0, ht - sw - 30.0, t_ - sw - 30.0, 300.0, h_t - 50.0);
}

fn build_gallery(k: &mut K, p: &[f64], used: &[usize]) {
    let (w, l, g) = (p_at(p, 0), p_at(p, 1), p_at(p, 2));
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
        k.rail(sd * (hw - gw), z0, sd * (hw - gw), zs, 0.0, g);
        k.rail(sd * (hw - gw), zs, sd * (hw - gw), l - gw, g, g);
    }
    k.floor(g, -hw, l - gw, hw, l, "+z", 0.0);
    k.rail(-hw + gw, l - gw, hw - gw, l - gw, g, g);
    k.roof(top, -hw, 0.0, hw, l);
    let zm = half(zs + l - gw);
    let s0 = k.sock_d(0.0, 0.0, 0.0, 180.0);
    let s1 = k.sock(0.0, 0.0, l, 0.0, EG_ROOM_DOOR[0], mn(EG_ROOM_DOOR[1], g - 50.0));
    let s2 = k.sock_w(hw, g, zm, 90.0, gw - 40.0);
    let s3 = k.sock_w(-hw, g, zm, 270.0, gw - 40.0);
    let s4 = k.sock_w(hw - 900.0, g, l, 0.0, EG_ROOM_DOOR[0] - 100.0);
    let c = k.node(0.0, 0.0, half(l));
    let (n0, n1) = (k.sn(s0), k.sn(s1));
    k.link(n0, c, "walk", 0.0);
    k.link(c, n1, "walk", 0.0);
    for sd in [-1.0, 1.0] {
        let f = k.node(sd * (hw - half(gw)), 0.0, z0 - 60.0);
        let t = k.node(sd * (hw - half(gw)), g, zs + 60.0);
        let gn = k.node(sd * (hw - half(gw)), g, zm);
        let b = k.node(sd * (hw - half(gw)), g, l - half(gw));
        k.link(n0, f, "walk", 0.0);
        k.link(f, t, "stair", 0.0);
        k.link(t, gn, "walk", 0.0);
        k.link(gn, b, "walk", 0.0);
        let ns = k.sn(if sd < 0.0 { s3 } else { s2 });
        k.link(gn, ns, "walk", 0.0);
        if sd > 0.0 {
            let e = k.node(hw - 900.0, g, l - half(gw));
            k.link(b, e, "walk", 0.0);
            let n4 = k.sn(s4);
            k.link(e, n4, "walk", 0.0);
        }
    }
    k.walls4(used, -hw, hw, l, 0.0, top, &[g], &[]);
    k.light(0.0, g + 300.0, half(l));
    k.light(hw - 150.0, g + 250.0, l - 200.0);
    k.light(-hw + 150.0, g + 250.0, l - 200.0);
    k.alcove_at = vec![(hw + 120.0, 0.0, half(l) - 300.0, 1.0, None), (-hw - 120.0, 0.0, half(l) + 300.0, -1.0, None)];
    k.well(-hw + gw + 50.0, zs + 50.0, hw - gw - 50.0, l - gw - 50.0, 300.0, g - 50.0);
}

fn build_cloister(k: &mut K, p: &[f64], used: &[usize]) {
    let (c_, sink) = (p_at(p, 0), p_at(p, 1));
    let w = 350.0;
    let s = c_ + 2.0 * w;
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
    let s0 = k.sock_w(0.0, 0.0, 0.0, 180.0, w - 40.0);
    let s1 = k.sock_w(x1 - half(w), 0.0, 0.0, 180.0, w - 40.0);
    let s2 = k.sock_w(x1, 0.0, w + 150.0, 90.0, 300.0);
    let a = k.node(0.0, 0.0, s - half(w));
    let b = k.node(x1 - half(w), 0.0, s - half(w));
    let (n0, n1, n2) = (k.sn(s0), k.sn(s1), k.sn(s2));
    k.link(n0, a, "walk", 0.0);
    k.link(a, b, "walk", 0.0);
    k.link(b, n1, "walk", 0.0);
    k.link(b, n2, "walk", 0.0);
    let ml = k.node(x0 + half(w), 0.0, zm);
    let mr = k.node(x1 - half(w), 0.0, zm);
    let m = k.node(cx, -sink, zm);
    k.link(n0, ml, "walk", 2.0);
    k.link(ml, m, "stair", 2.0);
    k.link(m, mr, "stair", 2.0);
    k.link(mr, n1, "walk", 2.0);
    let h = roof_y + sink;
    let ps = if h > EG_CLIMB_SIDE_PITCH_CM { vec![half(h), h - half(h)] } else { vec![h] };
    let zc = s - w - (ps.len() as f64 - 1.0) * EG_CLIMB_LEDGE_CM;
    let cl = k.climb(x1 - w - 500.0, zc, x1 - w - 200.0, zc, 0.0, -1.0, -sink, &ps, 2.0);
    k.floor(roof_y, x0 + w, s - w, x1 - w, s, "+z", 0.0);
    let f = k.node(x1 - w - 350.0, -sink, zc - 80.0);
    let lip = k.node(x1 - w - 350.0, roof_y, s - w + 60.0);
    let v = k.node(cx, roof_y, s - half(w));
    k.link(m, f, "walk", 2.0);
    k.link1(f, lip, "climb", 2.0, Some(cl.c));
    k.link(lip, v, "walk", 2.0);
    k.look(cx, roof_y, s - half(w));
    for [ax, az, bx, bz, yaw] in [[x0, s, x0, 0.0, 270.0], [x0, s, x1, s, 0.0], [x1, s, x1, 0.0, 90.0]] {
        let holes = k.doors_in(used, ax, az, bx, bz, yaw);
        k.wall(ax, az, bx, bz, -sink, if yaw == 0.0 { roof_y + EG_ROOM_RAIL_CM } else { top }, &holes, "w");
    }
    let h0 = k.doors_in(used, x0, 0.0, x0 + w, 0.0, 180.0);
    k.wall(x0, 0.0, x0 + w, 0.0, 0.0, top, &h0, "w");
    let h1 = k.doors_in(used, x1 - w, 0.0, x1, 0.0, 180.0);
    k.wall(x1 - w, 0.0, x1, 0.0, 0.0, top, &h1, "w");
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
    k.rail(x0 + w, s - w, x1 - w - 600.0, s - w, roof_y, roof_y);
    k.light(cx, 300.0, s - half(w));
    k.light(x0 + half(w), 300.0, zm);
    k.light(x1 - half(w), 300.0, zm);
    k.alcove_at = vec![(x1 + 120.0, 0.0, s - w - 300.0, 1.0, None)];
}

fn build_broken(k: &mut K, p: &[f64], used: &[usize]) {
    let (w, l, d, pp, h) = (p_at(p, 0), p_at(p, 1), p_at(p, 2), p_at(p, 3), p_at(p, 4));
    let hw = half(w);
    let (near, far) = (400.0, 500.0);
    let p1 = half(pp);
    let zf = l - far - EG_CLIMB_LEDGE_CM;
    let e = pp - d;
    k.floor(0.0, -hw, 0.0, hw, near, "-x+x", 0.0);
    k.floor(-d, -hw, near, hw, zf, "-x+x", 1.0);
    let t = k.climb(-hw, zf, hw, zf, 0.0, -1.0, -d, &[p1, pp - p1], 0.0);
    k.floor(e, -hw, t.az, hw, l, "-x+x", 0.0);
    let rd = k.round(-1.0, -hw, zf, t.az, -d, e, eg_stair_run(pp));
    let s0 = k.sock_d(0.0, 0.0, 0.0, 180.0);
    let s1 = k.sock_d(0.0, e, l, 0.0);
    let s2 = k.sock_w(hw, e, l - half(l - t.az), 90.0, 400.0);
    let en = k.node(0.0, 0.0, near - 60.0);
    let u = k.node(0.0, -d, near + 200.0);
    let f = k.node(0.0, -d, zf - 60.0);
    let tp = k.node(0.0, e, t.az + 100.0);
    let (n0, n1, n2) = (k.sn(s0), k.sn(s1), k.sn(s2));
    k.link(n0, en, "walk", 0.0);
    k.link1(en, u, "drop", 0.0, None);
    k.link(u, f, "walk", 0.0);
    k.link1(f, tp, "climb", 0.0, Some(t.c));
    k.link(u, rd.lo, "walk", 1.0);
    k.link(rd.hi, tp, "walk", 1.0);
    k.link(tp, n1, "walk", 0.0);
    k.link(tp, n2, "walk", 0.0);
    let zc = half(near + zf) - 100.0;
    let ps = if h > EG_CLIMB_SIDE_PITCH_CM { vec![half(h), h - half(h)] } else { vec![h] };
    let c = k.climb(hw - 300.0, zc + 250.0, hw - 300.0, zc - 250.0, -1.0, 0.0, -d, &ps, 2.0);
    k.floor(c.y, c.ax, zc - 250.0, hw, zc + 250.0, "+x", 0.0);
    let cf = k.node(hw - 380.0, -d, zc);
    let cv = k.node(hw - 100.0, c.y, zc);
    k.link(u, cf, "walk", 2.0);
    k.link1(cf, cv, "climb", 2.0, Some(c.c));
    k.look(hw - 100.0, c.y, zc);
    k.wall(c.ax, zc - 250.0, hw, zc - 250.0, -d, c.y, &[], "w");
    k.wall(c.ax, zc + 250.0, hw, zc + 250.0, -d, c.y, &[], "w");
    for kk in 1..ps.len() {
        let sum: f64 = ps[..kk].iter().fold(0.0, |a, b| a + b);
        k.wall(hw - 300.0, zc - 250.0, hw - 300.0 + EG_CLIMB_LEDGE_CM * kk as f64, zc - 250.0, -d, -d + sum, &[], "w");
    }
    k.walls4(used, -hw, hw, l, -d, mx(500.0 + e, c.y + 250.0), &[], &rd.holes);
    k.wall(-hw, near, hw, near, -d, 0.0, &[], "w");
    k.rail(-hw, near, -250.0, near, 0.0, 0.0);
    k.rail(250.0, near, hw, near, 0.0, 0.0);
    k.light(0.0, 300.0, near + 300.0);
    k.light(0.0, 250.0 + e, l - 300.0);
    k.light(hw - 150.0, c.y + 250.0, zc);
    k.alcove_at = vec![(hw + 120.0, c.y, zc, 1.0, Some("jump"))];
}

fn build_undercroft(k: &mut K, p: &[f64], used: &[usize]) {
    let (w, l, u) = (p_at(p, 0), p_at(p, 1), p_at(p, 2));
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
    let s0 = k.sock_d(0.0, 0.0, 0.0, 180.0);
    let s1 = k.sock_d(0.0, 0.0, l, 0.0);
    let s2 = k.sock_w(hw + half(bay), u, l, 0.0, bay - 40.0);
    let s3 = k.sock_w(xb, u, l - 150.0, 90.0, 260.0);
    let c = k.node(0.0, 0.0, half(l));
    let f = k.node(hw + half(bay), 0.0, zb0 - 200.0);
    let h = k.node(hw + half(bay), u, zb0 + run + 60.0);
    let (n0, n1, n2, n3) = (k.sn(s0), k.sn(s1), k.sn(s2), k.sn(s3));
    k.link(n0, c, "walk", 0.0);
    k.link(c, n1, "walk", 0.0);
    k.link(c, f, "walk", 0.0);
    k.link(f, h, "stair", 0.0);
    k.link(h, n2, "walk", 0.0);
    k.link(h, n3, "walk", 0.0);
    let d0 = k.doors_in(used, -hw, 0.0, hw, 0.0, 180.0);
    k.wall(-hw, 0.0, hw, 0.0, 0.0, top, &d0, "w");
    k.wall(hw, 0.0, xb, 0.0, 0.0, u + top, &[], "w");
    let d1 = k.doors_in(used, hw, l, -hw, l, 0.0);
    k.wall(hw, l, -hw, l, 0.0, top, &d1, "w");
    let d2 = k.doors_in(used, xb, l, hw, l, 0.0);
    k.wall(xb, l, hw, l, 0.0, u + top, &d2, "w");
    k.wall(-hw, l, -hw, 0.0, 0.0, top, &[], "w");
    let d3 = k.doors_in(used, xb, 0.0, xb, l, 90.0);
    k.wall(xb, 0.0, xb, l, 0.0, u + top, &d3, "w");
    k.wall(hw, 0.0, hw, l, top, u + top, &[], "w");
    k.wall(hw, zb0, hw, zb0 + run, 0.0, top, &[], "r");
    k.light(0.0, 300.0, half(l));
    k.light(hw + half(bay), u + 250.0, l - 150.0);
    k.alcove_at = vec![(-hw - 120.0, 0.0, half(l), -1.0, None)];
}

fn build_crossing(k: &mut K, p: &[f64], used: &[usize]) {
    let (s, b) = (p_at(p, 0), p_at(p, 1));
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
    let s0 = k.sock_d(0.0, 0.0, 0.0, 180.0);
    let s1 = k.sock_d(0.0, 0.0, s, 0.0);
    let s2 = k.sock_w(-hs, b, zb, 270.0, bw - 40.0);
    let s3 = k.sock_w(hs, b, zb, 90.0, bw - 40.0);
    let c = k.node(0.0, 0.0, zb + half(bw) + 300.0);
    let f = k.node(hs - half(sw), 0.0, 40.0);
    let t = k.node(hs - half(sw), b, zb);
    let m = k.node(0.0, b, zb);
    let (n0, n1, n2, n3) = (k.sn(s0), k.sn(s1), k.sn(s2), k.sn(s3));
    k.link(n0, c, "walk", 0.0);
    k.link(c, n1, "walk", 0.0);
    k.link(n0, f, "walk", 0.0);
    k.link(f, t, "stair", 0.0);
    k.link(t, n3, "walk", 0.0);
    k.link(t, m, "bridge", 0.0);
    k.link(m, n2, "bridge", 0.0);
    k.walls4(used, -hs, hs, s, 0.0, top, &[b], &[]);
    k.rail(-hs, zb - half(bw), hs - sw, zb - half(bw), b, b);
    k.rail(-hs, zb + half(bw), hs, zb + half(bw), b, b);
    k.rail(hs - sw, 100.0, hs - sw, zb - half(bw), 0.0, b);
    k.light(0.0, b + 250.0, zb);
    k.light(0.0, 300.0, zb + half(bw) + 400.0);
    k.alcove_at = vec![(-hs - 120.0, 0.0, zb + half(bw) + 400.0, -1.0, None)];
    k.well(-hs + 50.0, zb + half(bw) + 100.0, hs - 50.0, s - 50.0, 300.0, b - 50.0);
    k.well(-hs + 50.0, 50.0, hs - sw - 50.0, zb - half(bw) - 100.0, 300.0, b - 50.0);
}

fn build_corridor(k: &mut K, p: &[f64], used: &[usize]) {
    let (a, b, rise) = (p_at(p, 0), p_at(p, 1), p_at(p, 2));
    let cw = 450.0;
    let h = half(cw);
    let run = b - h;
    let xe = h + run + 150.0;
    let y1 = EG_ROOM_HEAD_CM + mx(0.0, rise);
    let lo = mn(0.0, rise);
    let rising = rise != 0.0 && !rise.is_nan();
    k.floor(0.0, -h, 0.0, h, a + h, "-x+z", 0.0);
    if rising {
        k.ramp(h, a - h, h + run, a + h, lo, mx(0.0, rise), if rise > 0.0 { "+x" } else { "-x" });
        k.floor(rise, h + run, a - h, xe, a + h, "-z+z", 0.0);
    } else {
        k.floor(0.0, h, a - h, xe, a + h, "-z+z", 0.0);
    }
    k.roof(y1, -h, 0.0, h, a + h);
    k.roof(y1, h, a - h, xe, a + h);
    let s0 = k.sock_w(0.0, 0.0, 0.0, 180.0, cw - 50.0);
    let s1 = k.sock_w(xe, rise, a, 90.0, cw - 50.0);
    let c = k.node(0.0, 0.0, a);
    let e = k.node(h + run + 70.0, rise, a);
    let (n0, n1) = (k.sn(s0), k.sn(s1));
    k.link(n0, c, "walk", 0.0);
    k.link(c, e, if rising { "stair" } else { "walk" }, 0.0);
    k.link(e, n1, "walk", 0.0);
    let w0 = windows_in(a + h, &[0.0], &[]);
    k.wall(-h, 0.0, -h, a + h, lo, y1, &w0, "w");
    let w1 = windows_in(xe + h, &[mx(0.0, rise)], &[]);
    k.wall(-h, a + h, xe, a + h, lo, y1, &w1, "w");
    k.wall(h, 0.0, h, a - h, lo, y1, &[], "w");
    k.wall(h, a - h, xe, a - h, lo, y1, &[], "w");
    let d0 = k.doors_in(used, -h, 0.0, h, 0.0, 180.0);
    k.wall(-h, 0.0, h, 0.0, lo, y1, &d0, "w");
    let d1 = k.doors_in(used, xe, a - h, xe, a + h, 90.0);
    k.wall(xe, a - h, xe, a + h, lo, y1, &d1, "w");
    k.light(0.0, 250.0, half(a));
    k.light(h + half(run), 250.0 + mx(0.0, rise), a);
}

fn build_switchback(k: &mut K, p: &[f64], used: &[usize]) {
    let (len, rise) = (p_at(p, 0), p_at(p, 1));
    let cw = 400.0;
    let h = half(cw);
    let r1 = half(rise);
    let (land, foot) = (450.0, 300.0);
    let run = len - foot - land;
    let x2 = h + cw;
    let y1 = rise + EG_ROOM_HEAD_CM;
    k.floor(0.0, -h, 0.0, h, foot, "-x+x", 0.0);
    k.ramp(-h, foot, h, foot + run, 0.0, r1, "+z");
    k.floor(r1, -h, foot + run, x2, len, "-x+z+x", 0.0);
    k.ramp(h, foot + run, x2, foot, r1, rise, "-z");
    k.floor(rise, h, 0.0, x2, foot, "+x-x", 0.0);
    k.roof(y1, -h, 0.0, x2, len);
    let s0 = k.sock_w(0.0, 0.0, 0.0, 180.0, cw - 50.0);
    let s1 = k.sock_w(h + half(cw), rise, 0.0, 180.0, cw - 50.0);
    let a = k.node(0.0, 0.0, foot - 60.0);
    let b = k.node(0.0, r1, foot + run + half(land));
    let c = k.node(h + half(cw), r1, foot + run + half(land));
    let d = k.node(h + half(cw), rise, foot - 60.0);
    let (n0, n1) = (k.sn(s0), k.sn(s1));
    k.link(n0, a, "walk", 0.0);
    k.link(a, b, "stair", 0.0);
    k.link(b, c, "walk", 0.0);
    k.link(c, d, "stair", 0.0);
    k.link(d, n1, "walk", 0.0);
    let w0 = windows_in(len, &[r1], &[]);
    k.wall(-h, 0.0, -h, len, 0.0, y1, &w0, "w");
    k.wall(x2, 0.0, x2, len, 0.0, y1, &w0, "w");
    k.wall(x2, len, -h, len, 0.0, y1, &[], "w");
    let d0 = k.doors_in(used, -h, 0.0, x2, 0.0, 180.0);
    k.wall(-h, 0.0, x2, 0.0, 0.0, y1, &d0, "w");
    k.wall(h, 0.0, h, foot + run, 0.0, y1, &[], "w");
    k.light(0.0, 250.0, half(len));
    k.light(h + half(cw), r1 + 250.0, half(len));
}

fn build_scarp(k: &mut K, p: &[f64], used: &[usize]) {
    let (w, rise) = (p_at(p, 0), p_at(p, 1));
    let hw = half(w);
    let terr = 700.0 + EG_ROUND.top;
    let f0 = eg_stair_run(rise);
    let f = EG_ROUND.land + f0 + EG_ROUND.mid + 200.0;
    let two = rise > EG_CLIMB_PITCH_CM;
    k.floor(0.0, -hw, 0.0, hw, f, "-x+x", 0.0);
    let ps = if two { vec![half(rise), rise - half(rise)] } else { vec![rise] };
    let t = k.climb(-hw, f, hw, f, 0.0, -1.0, 0.0, &ps, 0.0);
    k.floor(rise, -hw, t.az, hw, t.az + terr, "", 0.0);
    let rd = k.round(1.0, hw, f, t.az, 0.0, rise, f0);
    let zt = t.az + EG_ROUND.top + half(terr - EG_ROUND.top);
    let s0 = k.sock_d(0.0, 0.0, 0.0, 180.0);
    let s1 = k.sock_d(0.0, rise, t.az + terr, 0.0);
    let s2 = k.sock_w(-hw, rise, zt, 270.0, 400.0);
    let s3 = k.sock_w(hw, rise, zt, 90.0, 400.0);
    let fnode = k.node(-200.0, 0.0, f - 60.0);
    let tp = k.node(-200.0, rise, t.az + 100.0);
    let m = k.node(0.0, rise, zt);
    let n0 = k.sn(s0);
    k.link(n0, fnode, "walk", 0.0);
    k.link1(fnode, tp, "climb", 0.0, Some(t.c));
    k.link(n0, rd.lo, "walk", 1.0);
    k.link(rd.hi, tp, "walk", 1.0);
    k.link(tp, m, "walk", 0.0);
    for so in [s1, s2, s3] {
        let n = k.sn(so);
        k.link(m, n, "walk", 0.0);
    }
    let ztop = t.az + terr;
    let d0 = k.doors_in(used, -hw, ztop, -hw, 0.0, 270.0);
    k.wall(-hw, ztop, -hw, 0.0, 0.0, rise + EG_ROOM_RAIL_CM, &d0, "w");
    let mut d1 = k.doors_in(used, hw, 0.0, hw, ztop, 90.0);
    d1.extend(rd.holes);
    k.wall(hw, 0.0, hw, ztop, 0.0, rise + EG_ROOM_RAIL_CM, &d1, "w");
    let d2 = k.doors_in(used, hw, ztop, -hw, ztop, 0.0);
    k.wall(hw, ztop, -hw, ztop, rise, rise + EG_ROOM_RAIL_CM, &d2, "w");
    let d3 = k.doors_in(used, -hw, 0.0, hw, 0.0, 180.0);
    k.wall(-hw, 0.0, hw, 0.0, 0.0, EG_ROOM_RAIL_CM, &d3, "w");
    k.light(0.0, rise + 300.0, zt);
}

/// `thresholds(K)`: every socket's way crosses its doorway square, a node a threshold inside it.
fn thresholds(k: &mut K) {
    for si in 0..k.sockets.len() {
        let u = k.sockets[si].n;
        let [ix, iz] = [[0.0, -1.0], [-1.0, 0.0], [0.0, 1.0], [1.0, 0.0]][eg_heading_of(k.sockets[si].yaw) as usize];
        let at = k.nodes[u];
        k.nodes.push([at[0] + ix * EG_ROOM_THRESHOLD_CM, at[1], at[2] + iz * EG_ROOM_THRESHOLD_CM]);
        let ni = k.nodes.len() - 1;
        let mut road = 2.0;
        for l in &mut k.links {
            if l.a == u {
                l.a = ni;
                road = mn(road, l.road);
            }
            if l.b == u {
                l.b = ni;
                road = mn(road, l.road);
            }
        }
        k.links.push(RoomLink { a: u, b: ni, kind: "walk", road, one: 0.0, climb: None });
        k.sockets[si].ni = Some(ni);
    }
}

fn truthy(x: f64) -> bool {
    x != 0.0 && !x.is_nan()
}

/// `egRoomBuild(k, p, used, band, kit)`: a room built from its whole numbers and its used sockets (only these are cut
/// through its walls). None for no such archetype or no numbers.
pub fn eg_room_build(kind: &str, p: &[f64], used: &[usize], band: f64, kit: &str) -> Option<Room> {
    let last = *p.last()?;
    // Numbers this large run the JS's loops out of memory; a tower of no whole flight throws in the JS.
    if p.iter().any(|x| x.abs() > 1e7) {
        return None;
    }
    if kind == "tower" && !(4.0 * p_at(p, 1) >= 1.0 && (4.0 * p_at(p, 1)).fract() == 0.0) {
        return None;
    }
    let mirror = if truthy(last) { -1.0 } else { 1.0 };
    let mut k = K::new(mirror);
    match kind {
        "stair" => build_stair(&mut k, p, used),
        "tower" => build_tower(&mut k, p, used),
        "gallery" => build_gallery(&mut k, p, used),
        "cloister" => build_cloister(&mut k, p, used),
        "broken" => build_broken(&mut k, p, used),
        "undercroft" => build_undercroft(&mut k, p, used),
        "crossing" => build_crossing(&mut k, p, used),
        "corridor" => build_corridor(&mut k, p, used),
        "switchback" => build_switchback(&mut k, p, used),
        "scarp" => build_scarp(&mut k, p, used),
        _ => return None,
    }
    thresholds(&mut k);
    let alcoves = k
        .alcove_at
        .iter()
        .enumerate()
        .map(|(i, &(x, y, z, sd, seal))| Alcove {
            x: k.x(x),
            y,
            z,
            side: sd * mirror,
            holds: EG_ALCOVE_HOLDS[((p[0] + i as f64) % 3.0).max(0.0) as usize % 3],
            seal: seal.unwrap_or("seam"),
            sz: None,
        })
        .collect();
    let cls = if matches!(kind, "corridor" | "switchback" | "tower") { "passage" } else { "chamber" };
    Some(Room {
        k: kind.to_string(),
        p: p.to_vec(),
        kit: kit.to_string(),
        band,
        cls,
        floors: k.floors,
        ramps: k.ramps,
        ceil: k.ceil,
        walls: k.walls,
        sockets: k.sockets,
        nodes: k.nodes,
        links: k.links,
        climbs: k.climbs,
        wells: k.wells,
        alcoves,
        lights: k.lights,
        vantage: k.vantage,
        t: None,
        in_i: None,
    })
}

/// `egRoomTurned(R, inI, t)`: a built room turned `t` quarter turns and moved so its socket `in_i` stands at the origin.
/// None for no such socket.
pub fn eg_room_turned(r: &Room, in_i: usize, t: f64) -> Option<Room> {
    let s = r.sockets.get(in_i)?;
    let [ox, oz] = eg_turn(t, s.x, s.z);
    let oy = s.y;
    let pt = |x: f64, z: f64| {
        let [a, b] = eg_turn(t, x, z);
        [a - ox, b - oz]
    };
    let poly = |ps: &[[f64; 2]]| ps.iter().map(|q| pt(q[0], q[1])).collect::<Vec<_>>();
    let p3 = |n: &[f64; 3]| {
        let [x, z] = pt(n[0], n[2]);
        [x, n[1] - oy, z]
    };
    Some(Room {
        t: Some(t),
        in_i: Some(in_i),
        floors: r
            .floors
            .iter()
            .map(|f| Floor { y: f.y - oy, poly: poly(&f.poly), fight: f.fight, open: f.open.clone() })
            .collect(),
        ramps: r
            .ramps
            .iter()
            .map(|q| Ramp { poly: q.poly.iter().map(p3).collect(), y0: q.y0 - oy, y1: q.y1 - oy })
            .collect(),
        ceil: r.ceil.iter().map(|c| Ceil { y: c.y - oy, poly: poly(&c.poly) }).collect(),
        walls: r
            .walls
            .iter()
            .map(|w| {
                let ([ax, az], [bx, bz]) = (pt(w.s[0], w.s[1]), pt(w.s[2], w.s[3]));
                Wall { s: [ax, az, bx, bz], y0: w.y0 - oy, y1: w.y1 - oy, k: w.k }
            })
            .collect(),
        sockets: r
            .sockets
            .iter()
            .map(|q| {
                let [x, z] = pt(q.x, q.z);
                Socket { x, z, y: q.y - oy, yaw: eg_turn_yaw(t, q.yaw), ..q.clone() }
            })
            .collect(),
        nodes: r.nodes.iter().map(p3).collect(),
        climbs: r
            .climbs
            .iter()
            .map(|c| {
                let ([x0, z0], [x1, z1]) = (pt(c.x0, c.z0), pt(c.x1, c.z1));
                Climb {
                    x0,
                    z0,
                    x1,
                    z1,
                    y0: c.y0 - oy,
                    y1: c.y1 - oy,
                    ledges: c.ledges.iter().map(|y| y - oy).collect(),
                    face: eg_turn(t, c.face[0], c.face[1]),
                    ..c.clone()
                }
            })
            .collect(),
        wells: r.wells.iter().map(|w| Well { poly: poly(&w.poly), y0: w.y0 - oy, y1: w.y1 - oy }).collect(),
        alcoves: r
            .alcoves
            .iter()
            .map(|a| {
                let [x, z] = pt(a.x, a.z);
                let [sx, sz] = eg_turn(t, a.side, 0.0);
                Alcove { x, z, y: a.y - oy, side: sx, sz: Some(sz), ..a.clone() }
            })
            .collect(),
        lights: r.lights.iter().map(|l| Light { at: p3(&l.at), kind: l.kind }).collect(),
        vantage: r.vantage.iter().map(p3).collect(),
        ..r.clone()
    })
}

/// `egRoomBox(R)`: a placed room's box (cm, about its way in) and a hand round it.
pub fn eg_room_box(r: &Room) -> [f64; 6] {
    let mut b = [f64::INFINITY, f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY];
    let mut take = |x: f64, y: f64, z: f64| {
        b[0] = mn(b[0], x);
        b[1] = mn(b[1], y);
        b[2] = mn(b[2], z);
        b[3] = mx(b[3], x);
        b[4] = mx(b[4], y);
        b[5] = mx(b[5], z);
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
    for l in &r.lights {
        take(l.at[0], l.at[1], l.at[2]);
    }
    [b[0] - 50.0, b[1] - 50.0, b[2] - 50.0, b[3] + 50.0, b[4] + 50.0, b[5] + 50.0]
}

fn p2v(ps: &[[f64; 2]]) -> Value {
    json!(ps)
}

impl Room {
    /// The room as the JS writes it (`egRoomBuild`'s or `egRoomTurned`'s object).
    pub fn to_json(&self) -> Value {
        let mut o = json!({
            "k": self.k, "p": self.p, "kit": self.kit, "band": self.band, "cls": self.cls,
            "floors": self.floors.iter().map(|f| json!({"y": f.y, "poly": p2v(&f.poly), "fight": f.fight, "open": f.open})).collect::<Vec<_>>(),
            "ramps": self.ramps.iter().map(|q| json!({"poly": q.poly, "y0": q.y0, "y1": q.y1})).collect::<Vec<_>>(),
            "ceil": self.ceil_json(),
            "walls": self.walls.iter().map(|w| json!({"s": w.s, "y0": w.y0, "y1": w.y1, "k": w.k})).collect::<Vec<_>>(),
            "sockets": self.sockets.iter().map(|q| {
                let mut s = json!({"x": q.x, "y": q.y, "z": q.z, "yaw": q.yaw, "w": q.w, "h": q.h, "side": q.side, "n": q.n});
                if let Some(ni) = q.ni { s["ni"] = json!(ni); }
                s
            }).collect::<Vec<_>>(),
            "way": {"nodes": self.nodes, "links": self.links.iter().map(|l| {
                let mut o = json!({"a": l.a, "b": l.b, "kind": l.kind, "road": l.road, "one": l.one});
                if let Some(c) = l.climb { o["climb"] = json!(c); }
                o
            }).collect::<Vec<_>>()},
            "climbs": self.climbs.iter().map(|c| json!({"x0": c.x0, "z0": c.z0, "x1": c.x1, "z1": c.z1, "y0": c.y0, "y1": c.y1, "ledges": c.ledges, "face": c.face, "d": c.d, "road": c.road})).collect::<Vec<_>>(),
            "wells": self.wells.iter().map(|w| json!({"poly": p2v(&w.poly), "y0": w.y0, "y1": w.y1})).collect::<Vec<_>>(),
            "alcoves": self.alcoves.iter().map(|a| {
                let mut o = json!({"x": a.x, "y": a.y, "z": a.z, "side": a.side, "holds": a.holds, "seal": a.seal});
                if let Some(sz) = a.sz { o["sz"] = json!(sz); }
                o
            }).collect::<Vec<_>>(),
            "lights": self.lights.iter().map(|l| json!([l.at[0], l.at[1], l.at[2], l.kind])).collect::<Vec<_>>(),
            "vantage": self.vantage,
        });
        if let (Some(t), Some(i)) = (self.t, self.in_i) {
            o["t"] = json!(t);
            o["inI"] = json!(i);
        }
        o
    }

    fn ceil_json(&self) -> Value {
        json!(self.ceil.iter().map(|c| json!({"y": c.y, "poly": p2v(&c.poly)})).collect::<Vec<_>>())
    }
}

/// `egRoomHero(R, outI, sides, id)`: a placed room as a hero record for the hall law to lay, its reverb its kit's
/// (`reverb`, from `dfo_events::elite::frag::eg_frag`). None for a room not placed, or a socket it lacks.
pub fn eg_room_hero(r: &Room, out_i: usize, sides: &[usize], id: &str) -> Option<Value> {
    let (in_i, t) = (r.in_i?, r.t?);
    let reverb =
        dfo_events::elite::frag::eg_frag(&r.kit).or_else(|| dfo_events::elite::frag::eg_frag("caverns"))?.reverb;
    let mut outs = vec![out_i];
    outs.extend_from_slice(sides);
    let so =
        |i: usize| r.sockets.get(i).map(|q| json!({"x": q.x, "y": q.y, "z": q.z, "yaw": q.yaw, "w": q.w, "h": q.h}));
    let out: Vec<Value> = outs.iter().map(|&i| so(i)).collect::<Option<_>>()?;
    let mut u = vec![in_i];
    u.extend(&outs);
    let walls = r.walls.len() as f64;
    Some(json!({
        "v": EG_FRAG_V, "id": id, "kit": r.kit, "band": r.band, "class": r.cls, "variant": r.k, "play": [],
        "sockets": {"in": so(in_i)?, "out": out},
        "floors": r.floors.iter().map(|f| json!({"y": f.y, "poly": p2v(&f.poly), "fight": 0})).collect::<Vec<_>>(),
        "ramps": r.ramps.iter().map(|q| json!({"poly": q.poly, "y0": q.y0, "y1": q.y1})).collect::<Vec<_>>(),
        "open": r.floors.iter().enumerate().flat_map(|(i, f)| f.open.iter().map(move |e| json!([i, e]))).collect::<Vec<_>>(),
        "ceil": if r.ceil.is_empty() { Value::Null } else { r.ceil_json() },
        "graph": {"nodes": [], "edges": []},
        "anchors": {"rift": [], "caster": [], "lurker": [], "niche": [], "engine": [], "hazard": []},
        "hazards": [], "course": [],
        "alcoves": r.alcoves.iter().filter(|a| a.sz == Some(0.0) && a.side != 0.0)
            .map(|a| json!({"x": a.x, "y": a.y, "z": a.z, "seal": a.seal, "side": a.side, "holds": a.holds})).collect::<Vec<_>>(),
        "proof": {"crossFast": 0, "crossSlow": 0, "moves": 0},
        "cost": {
            "tris": 400.0 + 12.0 * walls,
            "collider": 2.0 * walls + 2.0 * r.floors.len() as f64 + 2.0 * r.ramps.len() as f64 + 2.0 * r.ceil.len() as f64,
            "lights": r.lights.len(), "draws": 4,
        },
        "reverb": reverb,
        "lights": r.lights.iter().map(|l| json!([l.at[0], l.at[1], l.at[2], l.kind])).collect::<Vec<_>>(),
        "box": eg_room_box(r),
        "room": {"k": r.k, "p": r.p, "u": u, "t": t},
    }))
}

/// `egFragArea2(poly)` (`src/net/eliteGates/egFragLaw.js`): twice a polygon's signed area.
pub fn eg_frag_area2(poly: &[[f64; 2]]) -> f64 {
    let mut a = 0.0;
    for i in 0..poly.len() {
        let (p, q) = (poly[i], poly[(i + 1) % poly.len()]);
        a += p[0] * q[1] - q[0] * p[1];
    }
    a
}

/// `egFragInPoly(poly, x, z)` (`src/net/eliteGates/egFragLaw.js`): does a polygon hold (x, z), its edges and corners its own?
pub fn eg_frag_in_poly(poly: &[[f64; 2]], x: f64, z: f64) -> bool {
    let mut inside = false;
    let n = poly.len();
    if n == 0 {
        return false;
    }
    let mut j = n - 1;
    for i in 0..n {
        let (ax, az, bx, bz) = (poly[j][0], poly[j][1], poly[i][0], poly[i][1]);
        if (bx - ax) * (z - az) - (bz - az) * (x - ax) == 0.0
            && x >= mn(ax, bx)
            && x <= mx(ax, bx)
            && z >= mn(az, bz)
            && z <= mx(az, bz)
        {
            return true;
        }
        if (az > z) != (bz > z) && x < ax + ((bx - ax) * (z - az)) / (bz - az) {
            inside = !inside;
        }
        j = i;
    }
    inside
}

/// `egNearPoly(poly, x, z, pad)`: is (x, z) within `pad` of a polygon (inside it, or by an edge)?
pub fn eg_near_poly(poly: &[[f64; 2]], x: f64, z: f64, pad: f64) -> bool {
    if eg_frag_in_poly(poly, x, z) {
        return true;
    }
    for i in 0..poly.len() {
        let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
        let (ex, ez) = (b[0] - a[0], b[1] - a[1]);
        let l2 = ex * ex + ez * ez;
        let t = if l2 > 0.0 { mx(0.0, mn(1.0, ((x - a[0]) * ex + (z - a[1]) * ez) / l2)) } else { 0.0 };
        let (dx, dz) = (x - (a[0] + ex * t), z - (a[1] + ez * t));
        if dx * dx + dz * dz <= pad * pad {
            return true;
        }
    }
    false
}
