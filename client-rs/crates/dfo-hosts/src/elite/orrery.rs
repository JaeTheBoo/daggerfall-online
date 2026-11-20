//! An Athenaeum's stones stood (`src/scenes/eliteGates/egOrrery.js`): each of the Hour's six stones carried by a
//! translation from the Hour's place onto its spot in the hall, its two levers the activation boxes (the right turns
//! it forward, the left back), its solids in the collider, and its hand going the short way to the hour the room last
//! said at the Hour's pace. The hours themselves (the relay's start, the room's word, the true hours) are the law's.

use dfo_scene::mesh::ModelMesh;
use dfo_scene::sd::hall::{
    build_bezel_model, build_crown_gear_model, build_hand_model, build_stone_model, crown_gear_matrix, gear,
    hand_matrix, handle_foot, stone_solids,
};
use dfo_scene::sd::{realm_to_dungeon, stone_pos, SD_STONE_COUNT};

/// How high a stone stands over its floor, to the top of its crown gear's teeth (m).
pub const EG_STONE_TOP_M: f64 = gear::Y + gear::TIP;
/// sdHall.js SD_HAND_RATE: a hand's pace (hours a second).
pub const SD_HAND_RATE: f64 = 3.0;
/// sdHall.js SD_HANDLE.reach: a lever's activation box, this far about its knob.
const HANDLE_REACH: f64 = 0.25;
/// src/player/activate.js RAY_DISTANCE and DEFAULT_ACTIVATION_DISTANCE: a lever's ray and reach.
pub const RAY_DISTANCE: f64 = 3072.0 * dfo_scene::GLOBAL_SCALE;
pub const DEFAULT_ACTIVATION_DISTANCE: f64 = 128.0 * dfo_scene::GLOBAL_SCALE;

/// src/net/superDungeon/sdBrain.js sdHour.
pub fn sd_hour(h: f64) -> f64 {
    ((h % 12.0) + 12.0) % 12.0
}

/// sdHandWay: the short way from hour `from` to hour `to` (-6 to 6).
pub fn sd_hand_way(from: f64, to: f64) -> f64 {
    ((((to - from) % 12.0) + 18.0) % 12.0) - 6.0
}

/// egStoneShift: the shift carrying the Hour's stone `j` onto spot `q` (`[x, y cm or NaN, z]`) of a hall at `x0`.
pub fn eg_stone_shift(x0: f64, q: [f64; 3], j: usize) -> [f64; 3] {
    let p = stone_pos()[j];
    [x0 + q[0] - p[0], if q[1].is_finite() { q[1] / 100.0 } else { 0.0 }, q[2] - p[1]]
}

/// An axis box (the activation ray's target).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aabb {
    pub min: [f64; 3],
    pub max: [f64; 3],
}

/// sdHall.js handleBox: stone `j`'s lever on `side` (1 forward, -1 back), the dungeon's frame.
pub fn handle_box(j: usize, side: f64) -> Aabb {
    let f = handle_foot(j, side);
    let c = realm_to_dungeon(f[0], f[1] + 0.11, f[2]);
    let r = HANDLE_REACH;
    Aabb { min: [c[0] - r, c[1] - r, c[2] - r], max: [c[0] + r, c[1] + r, c[2] + r] }
}

/// egStoneHandleBox: the lever's box carried by `d`.
pub fn eg_stone_handle_box(d: [f64; 3], j: usize, side: f64) -> Aabb {
    let b = handle_box(j, side);
    Aabb {
        min: [b.min[0] + d[0], b.min[1] + d[1], b.min[2] + d[2]],
        max: [b.max[0] + d[0], b.max[1] + d[1], b.max[2] + d[2]],
    }
}

/// egStoneSolidTris: stone `j`'s solids (its slab, its cap, its levers) carried by `d`, as triangles into `out`.
pub fn eg_stone_solid_tris(d: [f64; 3], j: usize, out: &mut Vec<f32>) {
    for (_, quads) in stone_solids(j) {
        for q in quads {
            for k in [0, 1, 2, 0, 2, 3] {
                out.extend([(q[k][0] + d[0]) as f32, (q[k][1] + d[1]) as f32, (q[k][2] + d[2]) as f32]);
            }
        }
    }
}

/// carry: a part's matrix with its move shifted by `d`.
fn carry(mut m: [f32; 16], d: [f64; 3]) -> [f32; 16] {
    for k in 0..3 {
        m[12 + k] = (m[12 + k] as f64 + d[k]) as f32;
    }
    m
}

/// One stone as it stands: its hall, its number, its shift, the hour its hand shows, its parts' matrices.
#[derive(Clone, Debug, PartialEq)]
pub struct Stone {
    pub h: i64,
    pub j: usize,
    pub d: [f64; 3],
    pub body: [f32; 16],
    pub hand: [f32; 16],
    pub gear: [f32; 16],
}

/// An activation target: its key, its box, its ray and reach.
#[derive(Clone, Debug, PartialEq)]
pub struct Target {
    pub key: String,
    pub aabb: Aabb,
    pub distance: f64,
    pub reach: f64,
}

/// An Athenaeum the orrery stands: its hall number, its stones' shifts, the hours its hands show and go to, and its
/// relay's start and truth (the law's, read here).
#[derive(Clone, Debug)]
pub struct Hall {
    pub h: i64,
    pub d: Vec<[f64; 3]>,
    pub shown: Vec<f64>,
    pub want: Vec<f64>,
    pub start: Option<Vec<f64>>,
    pub truth: Option<Vec<f64>>,
    pub heard: bool,
}

/// An Athenaeum as the orrery reads it: its hall, its `x0`, its stone spots (`[x, y cm or NaN, z]`), the relay's start
/// and truth hours.
pub type HallSpec = (i64, f64, Vec<[f64; 3]>, Option<Vec<f64>>, Option<Vec<f64>>);

/// createEgOrrery: the Athenaeums' stones of a circle.
#[derive(Clone, Debug, Default)]
pub struct Orrery {
    pub halls: Vec<Hall>,
    targets: Vec<Target>,
    stood: bool,
}

impl Orrery {
    /// Each Athenaeum (`h`, its `x0`, its stone spots, the relay's start and truth hours); a hall with no spot is none.
    pub fn new(specs: &[HallSpec]) -> Self {
        let halls = specs
            .iter()
            .filter(|s| !s.2.is_empty())
            .map(|(h, x0, spots, start, truth)| {
                let spots = &spots[..spots.len().min(SD_STONE_COUNT)];
                let st: Vec<f64> =
                    (0..spots.len()).map(|j| start.as_ref().and_then(|s| s.get(j).copied()).unwrap_or(0.0)).collect();
                Hall {
                    h: *h,
                    d: spots.iter().enumerate().map(|(j, q)| eg_stone_shift(*x0, *q, j)).collect(),
                    shown: st.clone(),
                    want: st,
                    start: start.clone(),
                    truth: truth.clone(),
                    heard: false,
                }
            })
            .collect();
        Orrery { halls, ..Default::default() }
    }

    /// The four models a stone wears (the body and bezel per stone, the hand and gear shared).
    pub fn models(j: usize) -> [ModelMesh; 4] {
        [build_stone_model(j), build_bezel_model(j), build_hand_model(), build_crown_gear_model()]
    }

    /// Stand every stone once: its solids as one collider bucket a hall (`eg:orrery:<h>`, triangles), and two levers a
    /// stone as activation targets. Answers the targets.
    pub fn stand(&mut self) -> (Vec<Target>, Vec<(String, Vec<f32>)>) {
        if self.stood {
            return (self.targets.clone(), Vec::new());
        }
        self.stood = true;
        let mut list = Vec::new();
        let mut buckets = Vec::new();
        for hall in &self.halls {
            let mut tris = Vec::new();
            for (j, &d) in hall.d.iter().enumerate() {
                eg_stone_solid_tris(d, j, &mut tris);
                for side in [1.0, -1.0] {
                    list.push(Target {
                        key: format!("egstone:{}:{}:{}", hall.h, j, if side > 0.0 { 'f' } else { 'b' }),
                        aabb: eg_stone_handle_box(d, j, side),
                        distance: RAY_DISTANCE,
                        reach: DEFAULT_ACTIVATION_DISTANCE,
                    });
                }
            }
            buckets.push((format!("eg:orrery:{}", hall.h), tris));
        }
        self.targets = list.clone();
        (list, buckets)
    }

    /// The hours hall `k`'s hands go to: the room's word in its trial (`orr` when the company's hall `objs_h` is its
    /// own), the true hours once it is behind the company, the relay's start before it.
    fn want_of(hall: &mut Hall, objs_h: i64, orr: Option<&[f64]>) -> Vec<f64> {
        if objs_h == hall.h {
            if let Some(o) = orr {
                hall.heard = true;
                return o.to_vec();
            }
        }
        if objs_h > hall.h {
            if let Some(t) = &hall.truth {
                return t.clone();
            }
        }
        if hall.heard {
            hall.want.clone()
        } else {
            hall.start.clone().unwrap_or_else(|| hall.want.clone())
        }
    }

    /// One frame: each hand toward its hour the short way at SD_HAND_RATE. `objs_h` the company's hall, `orr` the
    /// room's hours in it.
    pub fn frame(&mut self, dt: f64, objs_h: i64, orr: Option<&[f64]>) {
        if !self.stood {
            return;
        }
        let step = dt.max(0.0) * SD_HAND_RATE;
        for hall in &mut self.halls {
            let want = Self::want_of(hall, objs_h, orr);
            for j in 0..hall.d.len() {
                if let Some(&w) = want.get(j).filter(|w| w.is_finite()) {
                    hall.want[j] = w;
                }
                let w = sd_hand_way(hall.shown[j], hall.want[j]);
                if w == 0.0 {
                    continue;
                }
                hall.shown[j] = if w.abs() <= step { hall.want[j] } else { sd_hour(hall.shown[j] + w.signum() * step) };
            }
        }
    }

    /// The levers, in the activation ray.
    pub fn targets(&self) -> &[Target] {
        &self.targets
    }

    /// Every stone as it stands, its parts' matrices posed at the hour its hand shows.
    pub fn stones(&self) -> Vec<Stone> {
        let mut id = [0f32; 16];
        id[0] = 1.0;
        id[5] = 1.0;
        id[10] = 1.0;
        id[15] = 1.0;
        self.halls
            .iter()
            .flat_map(|hall| {
                hall.d.iter().enumerate().map(move |(j, &d)| Stone {
                    h: hall.h,
                    j,
                    d,
                    body: carry(id, d),
                    hand: carry(hand_matrix(j, hall.shown[j]), d),
                    gear: carry(crown_gear_matrix(j, hall.shown[j]), d),
                })
            })
            .collect()
    }

    /// Gone with the level.
    pub fn clear(&mut self) {
        for hall in &mut self.halls {
            hall.heard = false;
        }
        self.targets.clear();
        self.stood = false;
    }
}
