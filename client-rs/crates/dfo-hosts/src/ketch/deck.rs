//! The Sky-Ketch's made level on the dungeon host (src/scenes/ketch/ketchDeckHost.js), its display side: where each
//! moving part stands at a moment (the hammers, the lift's cage and its gates, the hatches' leaves, the cabin's doors,
//! the bridge's sections and their resonators, the cells, the forks, the arcs, the bosun's line, the lodestone), the
//! clouds' and the steam's billboards, the lit things' lights and halos, the lamps nearest the eye, and the frame's
//! light by the hour and the zone at the eye. The voyage's state comes in as the page holds it; nothing here decides.
//!
//! Matrices are column-major, as the renderer takes them (src/world/mat4.js). The collider's buckets are given as translations;
//! the collider itself is dfo-app's.

use dfo_events::ketch::deck::{
    deck_to_dungeon, deck_zone_at, hammer_phase, section_at, KT_ANCHOR, KT_ARCS, KT_ARCS_Z, KT_BRIDGE,
    KT_BRIDGE_CRADLES, KT_CONSOLE, KT_CRADLES, KT_ENGINE, KT_GALLERY, KT_HAMMER, KT_HAMMER_LANES, KT_HAMMER_ROWS,
    KT_HATCH, KT_HOLD, KT_HOLD_HATCH, KT_LIFT, KT_QUARTER_WALL, KT_RESONATORS, KT_SECTIONS, KT_SOCKETS, KT_STEAM,
    KT_STEAM_Z, KT_WAIST,
};
use dfo_events::ketch::deck::{lift_y_at, Hatch, HazardKind};
use dfo_events::ketch::warden::KW_SECTION_WARN_MS;
use dfo_motor::jsmath::hypot3;
use dfo_scene::ketch::atmos::{ketch_hour_light, Clock, KetchLight, Zone, KT_TRI_BOUNCE};
use dfo_scene::ketch::model::{
    KT_CAGE_H, KT_GROUND_HALF, KT_GROUND_Y, KT_LAMP_BELOW, KT_LAMP_COLOR, KT_LID_Y, KT_LODESTONE_SPIN,
};
use dfo_scene::ketch::pose::{
    hammer_head_y, hazard_state, hazard_strike, section_pose, Cycle, HammerPose, Hazard, HazardState,
};
use dfo_scene::makers::js::{cos, sin};

pub type M4 = [f64; 16];

/// The voyage's stages (src/net/ketch/ketchLaw.js KT_STAGE).
pub mod stage {
    pub const WATCH: i64 = 0;
    pub const GALLERY: i64 = 1;
    pub const ENGINE: i64 = 2;
    pub const SAILWALK: i64 = 3;
    pub const BRIDGE: i64 = 4;
    pub const VAULT: i64 = 5;
}

/// The world clock (src/world/worldClock.js) as the ketch's hour light reads it.
pub struct WorldClock;
impl Clock for WorldClock {
    fn day_fraction(&self, minute: f64) -> f64 {
        crate::clock::day_fraction(minute)
    }
    fn daylight_scale(&self, minute: f64) -> f64 {
        crate::clock::daylight_scale(minute)
    }
}

/// The collider's bucket keys (KT_BUCKET); a section's is `kt:sec:<k>`.
pub const KT_BUCKET_SHIP: &str = "kt:ship";
pub const KT_BUCKET_CAGE: &str = "kt:cage";
pub const KT_BUCKET_GATE_HOLD: &str = "kt:gate:hold";
pub const KT_BUCKET_GATE_TOP: &str = "kt:gate:top";
pub const KT_BUCKET_GRATE_W: &str = "kt:grate:watch";
pub const KT_BUCKET_GRATE_H: &str = "kt:grate:hold";
pub const KT_BUCKET_DOORS: &str = "kt:doors";
pub fn section_bucket(k: usize) -> String {
    format!("kt:sec:{k}")
}

/// Where a part out of reach is moved (deck y).
pub const KT_GONE_Y: f64 = -400.0;
/// How many loose cells and carried ones the deck draws at once.
pub const KT_LOOSE_MAX: usize = 16;
pub const KT_CARRIED_MAX: usize = 8;
/// The forks the song raises at most.
pub const KT_FORKS_MAX: usize = 7;

/// KT_CLOUDS: how many, the box they drift in about the ship, their size and the wind's drift (m/s along +x).
pub const KT_CLOUDS_N: usize = 34;
pub const KT_CLOUDS_HALF: f64 = 900.0;
pub const KT_CLOUDS_BELOW: [f64; 2] = [-200.0, -60.0];
pub const KT_CLOUDS_ABOVE: [f64; 2] = [70.0, 160.0];
pub const KT_CLOUDS_SIZE: [f64; 2] = [60.0, 130.0];
pub const KT_CLOUDS_DRIFT: f64 = 2.4;
pub const KT_CLOUDS_SEED: u32 = 0x6b40;
/// KT_STEAM_PUFFS: puffs a lane while it bursts, their size, how fast they rise.
pub const KT_STEAM_PUFFS_N: usize = 7;
pub const KT_STEAM_PUFFS_SIZE: f64 = 1.7;
pub const KT_STEAM_PUFFS_RISE: f64 = 1.6;

/// A lit thing's light: its colour and reach.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Glow {
    pub color: [f64; 3],
    pub range: f64,
}
/// KT_GLOWS.
pub const GLOW_CELL: Glow = Glow { color: [0.5, 0.85, 1.0], range: 4.0 };
pub const GLOW_RES_TRUE: Glow = Glow { color: [0.55, 0.9, 1.0], range: 9.0 };
pub const GLOW_RES_FALSE: Glow = Glow { color: [1.0, 0.4, 0.15], range: 9.0 };
pub const GLOW_ARC: Glow = Glow { color: [0.6, 0.9, 1.0], range: 12.0 };
pub const GLOW_ENGINE: Glow = Glow { color: [0.5, 0.85, 1.0], range: 14.0 };
pub const GLOW_FORK: Glow = Glow { color: [0.55, 0.9, 1.0], range: 6.0 };

/// KT_HALO: a lamp's halo at its glass, and a lit thing's across a share of its reach, clamped.
pub const HALO_LAMP_SIZE: f64 = 0.9;
pub const HALO_LAMP_K: f64 = 0.35;
pub const HALO_GLOW_SIZE: f64 = 0.09;
pub const HALO_GLOW_MIN: f64 = 0.4;
pub const HALO_GLOW_MAX: f64 = 1.4;
pub const HALO_GLOW_K: f64 = 0.45;

/// How far the cabin's doors slide, the shaft's gates rise (m), the grates' leaves turn (rad).
pub const KT_DOOR_SLIDE: f64 = 1.8;
pub const KT_SHAFT_DOOR_H: f64 = 3.4;
pub const KT_LEAF_TURN: f64 = 1.62;
/// The ground's far corner (the frame's far plane) and the cage's walls' height.
pub fn kt_far_m() -> f64 {
    dfo_motor::jsmath::hypot2(KT_GROUND_HALF, -KT_GROUND_Y)
}
pub const KT_CAGE_WALLS_H: f64 = KT_CAGE_H;

/// A light the deck hands on: a lit thing's (`carried`) or a lamp's (its `zone`, "deck" or "below").
#[derive(Clone, Debug, PartialEq)]
pub struct Light {
    pub at: [f64; 3],
    pub range: f64,
    pub color: [f64; 3],
    pub carried: bool,
    pub zone: Option<&'static str>,
}

/// A halo: where, how wide, its colour.
#[derive(Clone, Debug, PartialEq)]
pub struct Halo {
    pub at: [f64; 3],
    pub size: f64,
    pub color: [f64; 3],
}

/// ketchHalosInto: the halos of `lights` (the lit things and the lamps, nearest first). A lamp's halo dims with its
/// zone's gain, never past its own glass.
pub fn ketch_halos(lights: &[Light]) -> Vec<Halo> {
    lights
        .iter()
        .map(|l| {
            let glow = l.carried;
            let k = if glow { HALO_GLOW_K } else { HALO_LAMP_K };
            let size =
                if glow { HALO_GLOW_MAX.min(HALO_GLOW_MIN.max(HALO_GLOW_SIZE * l.range)) } else { HALO_LAMP_SIZE };
            let cap = match (glow, l.zone) {
                (false, Some("deck")) => Some(KT_LAMP_COLOR),
                (false, Some(_)) => Some(KT_LAMP_BELOW),
                _ => None,
            };
            let color = std::array::from_fn(|j| cap.map_or(l.color[j], |c| l.color[j].min(c[j])) * k);
            Halo { at: l.at, size, color }
        })
        .collect()
}

/// A matrix that moves by (x, y, z).
pub fn translate(x: f64, y: f64, z: f64) -> M4 {
    let mut o = [0.0; 16];
    o[0] = 1.0;
    o[5] = 1.0;
    o[10] = 1.0;
    o[15] = 1.0;
    o[12] = x;
    o[13] = y;
    o[14] = z;
    o
}
/// A matrix turned `yw` about +y and moved by (x, y, z).
pub fn yaw_about(yw: f64, x: f64, y: f64, z: f64) -> M4 {
    let (c, s) = (cos(yw), sin(yw));
    let mut o = translate(x, y, z);
    o[0] = c;
    o[2] = -s;
    o[8] = s;
    o[10] = c;
    o
}
/// A grate's leaf: turned by `a` about the z axis through (hx, hy) and moved by (ox, oy, oz).
pub fn hinge_z(a: f64, hx: f64, hy: f64, ox: f64, oy: f64, oz: f64) -> M4 {
    let (c, s) = (cos(a), sin(a));
    let mut o = [0.0; 16];
    o[0] = c;
    o[1] = s;
    o[4] = -s;
    o[5] = c;
    o[10] = 1.0;
    o[15] = 1.0;
    o[12] = ox + hx - (c * hx - s * hy);
    o[13] = oy + hy - (s * hx + c * hy);
    o[14] = oz;
    o
}

/// ketchShaftGates: the hold's gate is open with the cage at its foot, the top's with it at the top, and neither
/// while the lift is dead.
pub fn ketch_shaft_gates(cage_y: f64, runs: bool) -> (bool, bool) {
    (runs && cage_y <= KT_LIFT.y0 + 0.05, runs && cage_y >= KT_LIFT.y1 - 0.05)
}

/// A cloud's seed: its place in the box (-1..1), its height and size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CloudSeed {
    pub x: f64,
    pub z: f64,
    pub y: f64,
    pub s: f64,
}
/// The clouds' seeds (mulberry32 from KT_CLOUDS.seed); every third rides above the deck.
pub fn cloud_seeds() -> Vec<CloudSeed> {
    let mut s = KT_CLOUDS_SEED;
    let mut r = move || {
        s = s.wrapping_add(0x6d2b79f5);
        let mut t = s;
        t = (t ^ (t >> 15)).wrapping_mul(t | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        f64::from(t ^ (t >> 14)) / 4294967296.0
    };
    (0..KT_CLOUDS_N)
        .map(|k| {
            let x = r() * 2.0 - 1.0;
            let z = r() * 2.0 - 1.0;
            let (lo, hi) = if k % 3 == 0 {
                (KT_CLOUDS_ABOVE[0], KT_CLOUDS_ABOVE[1])
            } else {
                (KT_CLOUDS_BELOW[0], KT_CLOUDS_BELOW[1])
            };
            let y = lo + r() * (hi - lo);
            let s = KT_CLOUDS_SIZE[0] + r() * (KT_CLOUDS_SIZE[1] - KT_CLOUDS_SIZE[0]);
            CloudSeed { x, z, y, s }
        })
        .collect()
}

/// The cells as the page holds them (src/net/ketch/ketchLink.js state `cl`): the hold's cradles charged, the bridge's, the sockets
/// fed (1 each), the cells lying loose `[id, x, y, z]`, the cells banked and needed.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Cells {
    pub cr: Vec<i64>,
    pub br: Vec<i64>,
    pub sk: Vec<i64>,
    pub lo: Vec<[f64; 4]>,
    pub bk: f64,
    pub nd: f64,
}
/// The Warden's fight as the page holds it (`ws`): its phase, the sections' drops `[k, at, back]`, the resonators'
/// truth (1 true), the ward up, the forks risen `[x, z, standing]` (a wire fork without `standing` stands: 1).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WardenView {
    pub ph: i64,
    pub sec: Vec<[f64; 3]>,
    pub rs: Vec<i64>,
    pub ward: bool,
    pub fk: Option<Vec<[f64; 3]>>,
}
/// The voyage as this page holds it (null: the Watch, nothing taken).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DeckState {
    pub sg: i64,
    pub cl: Option<Cells>,
    pub ws: Option<WardenView>,
}

/// A part's draw at a pose: its matrix, or None (hidden).
pub type Part = Option<M4>;

/// The deck posed at a moment: every part's draw, the buckets' translations, the billboards' centres, the lit things.
#[derive(Clone, Debug, PartialEq)]
pub struct DeckPose {
    /// Row-major over KT_HAMMER rows then lanes.
    pub hammers: Vec<M4>,
    pub cage_y: f64,
    /// The cage's dy since the last pose: a body standing on the cage is carried by it.
    pub cage_dy: f64,
    pub cage: M4,
    pub gate_hold: M4,
    pub gate_top: M4,
    pub grate_w: [M4; 2],
    pub grate_h: [M4; 2],
    pub doors: [M4; 2],
    pub sections: Vec<Part>,
    /// A section casts a shadow only whole and still.
    pub section_shadows: Vec<bool>,
    /// Per resonator: the true one's draw and the false one's (one of them at most).
    pub res_true: Vec<Part>,
    pub res_false: Vec<Part>,
    pub cradles: Vec<Part>,
    pub bridge_cradles: Vec<Part>,
    pub sockets: Vec<Part>,
    pub loose: Vec<Part>,
    pub carried: Vec<Part>,
    pub forks: Vec<Part>,
    /// Per arc: its frame (the strike's index, wrapped by the frames there are) and its draw while live.
    pub arcs: Vec<Option<(usize, M4)>>,
    pub line: Part,
    pub lodestone: M4,
    pub clouds: Vec<[f64; 3]>,
    pub steam: Vec<[f64; 3]>,
    pub glows: Vec<Light>,
    /// The moving buckets' translations (the dungeon's frame).
    pub bucket_cage: [f64; 3],
    pub bucket_gate_hold: [f64; 3],
    pub bucket_gate_top: [f64; 3],
    pub bucket_grate_w: [f64; 3],
    pub bucket_grate_h: [f64; 3],
    pub bucket_doors: [f64; 3],
    pub bucket_sections: Vec<[f64; 3]>,
}

fn cyc(h: HazardKind) -> Cycle {
    Cycle { cycle: h.cycle, wu: h.wu, sp: h.sp }
}
fn hz(kind: Hazard, j: usize, t: f64) -> HazardState {
    let h = if kind == Hazard::Arc { KT_ARCS } else { KT_STEAM };
    hazard_state(kind, cyc(h), j as u32, t)
}

/// The deck's set, posed frame by frame (createKetchDeck's `pose`). It holds the cage's last height.
pub struct KetchDeck {
    o: [f64; 3],
    cage_y: f64,
    seeds: Vec<CloudSeed>,
    res_of: Vec<i64>,
    arc_frames: usize,
}

impl KetchDeck {
    /// `arc_frames`: how many frames the arcs' meshes hold (src/world/ketch/ketchModel.js buildKetchParts `arc`).
    pub fn new(arc_frames: usize) -> Self {
        let res_of = (0..KT_SECTIONS as usize)
            .map(|k| KT_RESONATORS.iter().position(|r| section_at(r[0], r[1]) == k as f64).map_or(-1, |i| i as i64))
            .collect();
        KetchDeck { o: deck_to_dungeon(0.0, 0.0, 0.0), cage_y: KT_LIFT.y0, seeds: cloud_seeds(), res_of, arc_frames }
    }
    fn at(&self, x: f64, y: f64, z: f64) -> M4 {
        translate(self.o[0] + x, self.o[1] + y, self.o[2] + z)
    }
    fn moved(&self, dy: f64) -> [f64; 3] {
        [self.o[0], self.o[1] + dy, self.o[2]]
    }
    fn leaves(&self, h: &Hatch, open: bool) -> [M4; 2] {
        let o = self.o;
        if !open {
            return [self.at(0.0, 0.0, 0.0), self.at(0.0, 0.0, 0.0)];
        }
        [
            hinge_z(KT_LEAF_TURN, h.x0 - 0.05, h.y0, o[0], o[1], o[2]),
            hinge_z(-KT_LEAF_TURN, h.x1 + 0.05, h.y0, o[0], o[1], o[2]),
        ]
    }

    /// One frame: `v` the voyage (None: the Watch), `t` the shared clock's seconds, `now` the relay's ms, `carried`
    /// where each carried cell is drawn (the dungeon's frame).
    pub fn pose(&mut self, v: Option<&DeckState>, t: f64, now: f64, carried: &[[f64; 3]]) -> DeckPose {
        let o = self.o;
        let sg = v.map_or(stage::WATCH, |v| v.sg);
        let cl = v.and_then(|v| v.cl.as_ref());
        let ws = v.and_then(|v| v.ws.as_ref());
        let hp = HammerPose::over(KT_GALLERY.y);
        let mut hammers = Vec::with_capacity(KT_HAMMER_ROWS.len() * KT_HAMMER_LANES.len());
        for (ri, &row) in KT_HAMMER_ROWS.iter().enumerate() {
            for (li, &lane) in KT_HAMMER_LANES.iter().enumerate() {
                let y = hammer_head_y(cyc(KT_HAMMER), hp, hammer_phase(ri as f64, li as f64), t);
                hammers.push(self.at(lane, y, row));
            }
        }
        let was = self.cage_y;
        let runs = sg >= stage::SAILWALK;
        self.cage_y = lift_y_at(t, runs);
        let cage_y = self.cage_y;
        let (at_foot, at_top) = ketch_shaft_gates(cage_y, runs);
        let (open_w, open_h, open_c) = (sg >= stage::GALLERY, sg >= stage::ENGINE, sg >= stage::VAULT);
        let slide = if open_c { KT_DOOR_SLIDE } else { 0.0 };

        let mut sections = Vec::new();
        let mut section_shadows = Vec::new();
        let mut bucket_sections = Vec::new();
        let n_res = KT_RESONATORS.len();
        let (mut res_true, mut res_false) = (vec![None; n_res], vec![None; n_res]);
        let no_sec: &[[f64; 3]] = &[];
        let sec = ws.map_or(no_sec, |w| &w.sec);
        for k in 0..KT_SECTIONS as usize {
            let p = section_pose(k as f64, sec, now, KW_SECTION_WARN_MS);
            bucket_sections.push([0.0, if p.solid { 0.0 } else { KT_GONE_Y }, 0.0]);
            sections.push(if p.hidden { None } else { Some(translate(p.shake, p.dy, p.shake * 0.7)) });
            section_shadows.push(p.solid && p.dy == 0.0 && p.shake == 0.0);
            let ri = self.res_of[k];
            if ri >= 0 {
                let ri = ri as usize;
                let [x, z] = KT_RESONATORS[ri];
                let ok = ws.is_none_or(|w| w.ph != 2 || w.rs.get(ri) == Some(&1));
                let spin = t * if ok { 0.8 } else { 2.4 };
                let m = (!p.hidden).then(|| {
                    yaw_about(
                        spin,
                        o[0] + x + p.shake,
                        o[1] + KT_BRIDGE.y + 4.6 + p.dy + 0.15 * sin(t * 1.7 + ri as f64),
                        o[2] + z,
                    )
                });
                if ok {
                    res_true[ri] = m;
                } else {
                    res_false[ri] = m;
                }
            }
        }
        let flag = |a: Option<&Vec<i64>>, j: usize| a.and_then(|a| a.get(j)) == Some(&1);
        let cradles = (0..KT_CRADLES.len())
            .map(|j| {
                (sg == stage::ENGINE && flag(cl.map(|c| &c.cr), j))
                    .then(|| self.at(KT_CRADLES[j][0], KT_HOLD.y + 0.75, KT_CRADLES[j][1]))
            })
            .collect::<Vec<_>>();
        let bridge_cradles = (0..KT_BRIDGE_CRADLES.len())
            .map(|j| {
                (ws.is_some_and(|w| w.ph == 2 && w.ward) && flag(cl.map(|c| &c.br), j))
                    .then(|| self.at(KT_BRIDGE_CRADLES[j][0], KT_BRIDGE.y + 0.75, KT_BRIDGE_CRADLES[j][1]))
            })
            .collect();
        let sockets = (0..KT_SOCKETS.len())
            .map(|j| {
                (flag(cl.map(|c| &c.sk), j) || sg > stage::ENGINE)
                    .then(|| self.at(KT_SOCKETS[j][0], KT_HOLD.y + 1.0, KT_SOCKETS[j][1]))
            })
            .collect();
        let no_lo: &[[f64; 4]] = &[];
        let lo = cl.map_or(no_lo, |c| &c.lo);
        let loose = (0..KT_LOOSE_MAX)
            .map(|j| lo.get(j).map(|l| yaw_about(l[0] * 1.3, o[0] + l[1], o[1] + l[2] + 0.02, o[2] + l[3])))
            .collect();
        let carried =
            (0..KT_CARRIED_MAX).map(|j| carried.get(j).map(|p| translate(p[0], p[1], p[2]))).collect::<Vec<_>>();
        let fk = ws.and_then(|w| w.fk.as_ref());
        let forks = (0..KT_FORKS_MAX)
            .map(|j| fk.and_then(|f| f.get(j)).filter(|q| q[2] > 0.0).map(|q| self.at(q[0], KT_BRIDGE.y, q[1])))
            .collect::<Vec<_>>();
        let arcs = (0..KT_ARCS_Z.len())
            .map(|j| {
                if !hz(Hazard::Arc, j, t).live {
                    return None;
                }
                let n = self.arc_frames.max(1) as f64;
                let k = hazard_strike(Hazard::Arc, cyc(KT_ARCS), j as u32, t) + j as f64;
                Some(((((k % n) + n) % n) as usize, self.at(0.0, KT_HOLD.y + 4.4, KT_ARCS_Z[j])))
            })
            .collect();
        let (lx, ly, lz) =
            ((KT_CONSOLE.0 + KT_CONSOLE.1) / 2.0, KT_BRIDGE.y + KT_CONSOLE.4, (KT_CONSOLE.2 + KT_CONSOLE.3) / 2.0);
        let lodestone = yaw_about(t * KT_LODESTONE_SPIN, o[0] + lx, o[1] + ly, o[2] + lz);

        let h = KT_CLOUDS_HALF;
        let clouds = self
            .seeds
            .iter()
            .map(|c| {
                let x = (((c.x * h + t * KT_CLOUDS_DRIFT) % (2.0 * h)) + 3.0 * h) % (2.0 * h) - h;
                [o[0] + x, o[1] + c.y, o[2] + 110.0 + c.z * h]
            })
            .collect();
        let mut steam = Vec::with_capacity(KT_STEAM_Z.len() * KT_STEAM_PUFFS_N);
        for (j, &sz) in KT_STEAM_Z.iter().enumerate() {
            let s = hz(Hazard::Steam, j, t);
            for k in 0..KT_STEAM_PUFFS_N {
                if !s.live && !(s.warn && k < 2) {
                    steam.push([o[0], o[1] + KT_GONE_Y, o[2]]);
                    continue;
                }
                let kf = k as f64;
                let ph = (t * 1.3 + kf * 0.37) % 1.0;
                let x = KT_GALLERY.x0
                    + 0.6
                    + ((kf + 0.5) / KT_STEAM_PUFFS_N as f64) * (KT_GALLERY.x1 - KT_GALLERY.x0 - 1.2);
                steam.push([
                    o[0] + x + 0.4 * sin(kf * 3.1 + t),
                    o[1] + KT_GALLERY.y + 0.2 + ph * KT_STEAM_PUFFS_RISE * if s.live { 2.0 } else { 0.6 },
                    o[2] + sz + 0.5 * sin(kf * 1.7 + t * 2.0),
                ]);
            }
        }

        let mut glows = Vec::new();
        let mut glow = |x: f64, y: f64, z: f64, g: Glow, k: f64| {
            glows.push(Light {
                at: [o[0] + x, o[1] + y, o[2] + z],
                range: g.range,
                color: [g.color[0] * k, g.color[1] * k, g.color[2] * k],
                carried: true,
                zone: None,
            })
        };
        if sg >= stage::ENGINE {
            let k = if sg > stage::ENGINE {
                1.0
            } else {
                let (bk, nd) = cl.map_or((0.0, 1.0), |c| (c.bk, c.nd));
                0.25 + 0.75 * (bk / nd.max(1.0))
            };
            glow(KT_ENGINE.0, KT_HOLD.y + KT_ENGINE.3 + 0.6, KT_ENGINE.1, GLOW_ENGINE, k);
        }
        for (j, &z) in KT_ARCS_Z.iter().enumerate() {
            let s = hz(Hazard::Arc, j, t);
            if s.live || s.warn {
                glow(0.0, KT_HOLD.y + 4.4, z, GLOW_ARC, if s.live { 1.0 } else { 0.3 * s.k });
            }
        }
        for (j, c) in cradles.iter().enumerate() {
            if c.is_some() {
                glow(KT_CRADLES[j][0], KT_HOLD.y + 1.2, KT_CRADLES[j][1], GLOW_CELL, 1.0);
            }
        }
        for j in 0..n_res {
            let g = if res_true[j].is_some() {
                GLOW_RES_TRUE
            } else if res_false[j].is_some() {
                GLOW_RES_FALSE
            } else {
                continue;
            };
            glow(KT_RESONATORS[j][0], KT_BRIDGE.y + 4.6, KT_RESONATORS[j][1], g, 1.0);
        }
        for (j, f) in forks.iter().enumerate() {
            if f.is_some() {
                let q = fk.unwrap()[j];
                glow(q[0], KT_BRIDGE.y + 2.2, q[1], GLOW_FORK, 1.0);
            }
        }

        DeckPose {
            hammers,
            cage_y,
            cage_dy: cage_y - was,
            cage: self.at(KT_LIFT.x, cage_y, KT_LIFT.z),
            gate_hold: self.at(0.0, if at_foot { KT_SHAFT_DOOR_H } else { 0.0 }, 0.0),
            gate_top: self.at(0.0, if at_top { -1.4 } else { 0.0 }, 0.0),
            grate_w: self.leaves(&KT_HATCH, open_w),
            grate_h: self.leaves(&KT_HOLD_HATCH, open_h),
            doors: [self.at(-slide, 0.0, 0.0), self.at(slide, 0.0, 0.0)],
            sections,
            section_shadows,
            res_true,
            res_false,
            cradles,
            bridge_cradles,
            sockets,
            loose,
            carried,
            forks,
            arcs,
            line: (sg >= stage::BRIDGE).then(|| translate(0.0, 0.0, 0.0)),
            lodestone,
            clouds,
            steam,
            glows,
            bucket_cage: [o[0] + KT_LIFT.x, o[1] + cage_y, o[2] + KT_LIFT.z],
            bucket_gate_hold: self.moved(if at_foot { KT_GONE_Y } else { 0.0 }),
            bucket_gate_top: self.moved(if at_top { KT_GONE_Y } else { 0.0 }),
            bucket_grate_w: self.moved(if open_w { KT_GONE_Y } else { 0.0 }),
            bucket_grate_h: self.moved(if open_h { KT_GONE_Y } else { 0.0 }),
            bucket_doors: self.moved(if open_c { KT_GONE_Y } else { 0.0 }),
            bucket_sections,
        }
    }
}

/// lightsNear: the lit things then the lamps, the nearest `cap` to `eye` first (by distance less reach; a stable
/// insertion sort, as the JS's).
pub fn lights_near(glows: &[Light], lamps: &[Light], eye: Option<[f64; 3]>, cap: usize) -> Vec<Light> {
    let mut all: Vec<(f64, &Light)> = glows.iter().chain(lamps).map(|l| (0.0, l)).collect();
    if let Some(e) = eye {
        for p in all.iter_mut() {
            p.0 = hypot3(p.1.at[0] - e[0], p.1.at[1] - e[1], p.1.at[2] - e[2]) - p.1.range;
        }
        dfo_js::sort_by(&mut all, |a, b| a.0 - b.0);
    }
    all.into_iter().take(cap).map(|p| p.1.clone()).collect()
}

/// lampGain: a lamp's colour in `zone` at gain `g`.
pub fn lamp_color(zone: &str, g: f64) -> [f64; 3] {
    let c = if zone == "deck" { KT_LAMP_COLOR } else { KT_LAMP_BELOW };
    [c[0] * g, c[1] * g, c[2] * g]
}

/// The world's moon term (src/render/enhancedSky.js moonlightTerm): the key's bearing and share.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Moon {
    pub dir: [f64; 3],
    pub scale: f64,
}
/// MOONLIGHT.masser: a full Masser's key scale.
pub const MOONLIGHT_MASSER: f64 = 0.25;

/// The frame's look: the light by the hour and the zone, the clear colour, below decks or not, and the zone.
#[derive(Clone, Debug, PartialEq)]
pub struct FrameLook {
    pub light: KetchLight,
    pub clear: [f64; 4],
    pub below: bool,
    pub zone: Zone,
    /// The night key's bearing: the moon's while it lights (None: the record's own).
    pub key_dir: Option<[f64; 3]>,
}

/// ketchSkyFoot: the open decks' fog colour at the hour.
pub fn ketch_sky_foot(minute: f64) -> [f64; 3] {
    ketch_hour_light(&WorldClock, minute, Zone::Deck).fog_color
}

/// ketchFrameLook: the light at the eye (the dungeon's frame; None stands it on the deck) and the world's minute.
/// `lane` the enhanced set (the classic set's light carries its own scale); `moon` the world's moon by night.
pub fn ketch_frame_look(eye: Option<[f64; 3]>, minute: f64, lane: bool, moon: Option<Moon>) -> FrameLook {
    let o = deck_to_dungeon(0.0, 0.0, 0.0);
    let p = eye.map_or([0.0, 2.0, 0.0], |e| [e[0] - o[0], e[1] - o[1], e[2] - o[2]]);
    let at = deck_zone_at(p[0], p[1] - 1.6, p[2]);
    let feet_y = p[1] - 1.6;
    let in_hull = p[0].abs() <= KT_HOLD.x1 && p[2] >= KT_HOLD.z0 - 2.0 && p[2] <= KT_HOLD.z1 + 2.0;
    let below = matches!(at, Some("gallery" | "landing" | "hold"))
        || (at == Some("lift") && p[1] < -1.0)
        || (in_hull && feet_y < -0.3);
    let zone = if below {
        Zone::Below
    } else if at == Some("cabin") {
        Zone::Cabin
    } else {
        Zone::Deck
    };
    let mut l = ketch_hour_light(&WorldClock, minute, zone);
    if !lane {
        let k = l.classic[0];
        for i in 0..3 {
            l.ambient[i] *= k;
            l.tri_sky[i] *= k;
            l.tri_equator[i] *= k;
            l.tri_ground[i] *= k;
        }
        l.sun_scale *= k;
        l.key_scale *= k;
        l.lamps *= l.classic[1];
    }
    let m = moon.filter(|m| m.scale > 0.0).map_or(0.0, |m| (m.scale / MOONLIGHT_MASSER).min(1.0));
    let k0 = l.key_scale;
    l.key_scale *= m;
    for i in 0..3 {
        l.tri_ground[i] = (l.tri_ground[i] - l.key_color[i] * k0 * (1.0 - m) * KT_TRI_BOUNCE).max(0.0);
    }
    let key_dir = if m > 0.0 { moon.map(|m| m.dir) } else { None };
    let clear = [l.fog_color[0], l.fog_color[1], l.fog_color[2], 1.0];
    FrameLook { light: l, clear, below, zone, key_dir }
}

/// ketchOnLid: a body (deck metres) standing on the waist's unseen lid, off the lift's shaft.
pub fn ketch_on_lid(x: f64, y: f64, z: f64) -> bool {
    if !(y > KT_LID_Y - 0.3 && y < KT_LID_Y + 0.6) {
        return false;
    }
    if (x - KT_LIFT.x).abs() <= KT_LIFT.half + 0.5 && (z - KT_LIFT.z).abs() <= KT_LIFT.half + 0.5 {
        return false;
    }
    let (w, a) = (KT_WAIST, KT_ANCHOR);
    (x >= w.x0 && x <= w.x1 && z >= w.z0 && z <= w.z1) || (x >= a.x0 && x <= a.x1 && z >= a.z0 && z <= a.z1)
}

/// ketchOnRoof: a body (deck metres) standing on the engine house's roof.
pub fn ketch_on_roof(x: f64, y: f64, z: f64) -> bool {
    // KT_HOUSE (src/world/ketch/ketchModel.js): x 11, z from the quarter wall's + 0.6 to 170, eave 8, ridge 12.5.
    let (hx, z0, z1, eave, ridge) = (11.0, KT_QUARTER_WALL.0 + 0.6, 170.0, 8.0, 12.5);
    x.abs() <= hx + 0.4 && z >= z0 - 0.4 && z <= z1 + 0.4 && y >= eave - 0.3 && y <= ridge + 0.6
}
