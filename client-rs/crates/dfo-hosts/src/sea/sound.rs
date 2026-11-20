//! The sea's and the shore's sound, the host half (src/scenes/soundscapeHost.js and src/scenes/csaAudio.js). The soundscape
//! reads the world once a frame, keeps what is dear to ask (the shore's edge, the land near, the doors near) on clocks
//! of its own, and hands dfo-audio's drivers their frame: the deck's air (`scape::SeaAir`) aboard, the land's air
//! (`scape::WorldAir`) ashore, and the sea's songs (`scores::SeaScore`). The Come Sail Away boats' two loops (slow and
//! fast way) are heard at their nodes with Unity's logarithmic rolloff.

use dfo_audio::scape::{SeaFrame, WorldFrame};
use dfo_audio::scores::SeaCtx;

use crate::clock::is_night;

/// The gulls' land: a map pixel within this ring of mine that is not the sea.
pub const GULL_RING: i32 = 2;
/// The shore's edge is sought on SHORE_BEARINGS bearings at each of these radii (metres), nearest first.
pub const SHORE_RADII: [f64; 7] = [6.0, 14.0, 28.0, 50.0, 85.0, 130.0, 200.0];
pub const SHORE_BEARINGS: u32 = 12;
/// The sea deeper than this from the land is the sea.
pub const SHORE_DEPTH: f64 = 0.3;
/// Without the sea's depth, a coast is heard as a far surf off a map pixel the sea is beside.
pub const SHORE_FAR_M: f64 = 150.0;
/// How often the dear questions are asked again (seconds), and how far the ear may walk before they are asked at once.
pub const ASK_EVERY_S: f64 = 0.5;
pub const ASK_MOVED_M: f64 = 15.0;
/// The smithies' and taverns' doors heard within this of the ear, each this far out from its doorway (metres).
pub const DOORS_REACH_M: f64 = 70.0;
pub const DOOR_OUT_M: f64 = 1.2;
/// A boat I ride and do not steer: her way eased over this, a step faster than WAY_JUMP_MPS ignored (a recentre).
pub const WAY_TAU_S: f64 = 0.6;
pub const WAY_JUMP_MPS: f64 = 40.0;

/// src/world/buildingNames.js BUILDING_TYPES: the smithies (Armorer, WeaponSmith) and the tavern.
pub const SMITHY_TYPES: [i32; 2] = [2, 13];
pub const TAVERN_TYPE: i32 = 15;

/// src/formats/mapsTables.js CLIMATES with no winter: Desert, Desert2, Rainforest, Subtropical.
const NO_WINTER: [i32; 4] = [224, 225, 227, 229];

/// The shore's edge near the ear: metres to where the water changes, its bearing `[x, z]` and the edge as a point at
/// the sea's surface (`shoreEdge`). None with no edge within the last ring. `column_at` is the sea's column at a point:
/// `(depth, ocean_y)`, either unknown as NaN, or None off the sea.
pub fn shore_edge(
    ear: [f64; 3],
    column_at: impl Fn(f64, f64) -> Option<(f64, f64)>,
) -> Option<(f64, [f64; 2], [f64; 3])> {
    let surface = std::cell::Cell::new(f64::NAN);
    let deep = |x: f64, z: f64| {
        let c = column_at(x, z);
        if let Some((_, y)) = c.filter(|c| c.1.is_finite()) {
            surface.set(y);
        }
        c.is_some_and(|(d, _)| d.is_finite() && d > SHORE_DEPTH)
    };
    let here = deep(ear[0], ear[2]);
    let mut inner = 0.0;
    for r in SHORE_RADII {
        let mut best: Option<(f64, [f64; 2])> = None;
        for b in 0..SHORE_BEARINGS {
            let a = (2.0 * std::f64::consts::PI * b as f64) / SHORE_BEARINGS as f64;
            let dir = [a.sin(), a.cos()];
            if deep(ear[0] + dir[0] * r, ear[2] + dir[1] * r) == here {
                continue;
            }
            let (mut lo, mut hi) = (inner, r);
            for _ in 0..5 {
                let m = (lo + hi) / 2.0;
                if deep(ear[0] + dir[0] * m, ear[2] + dir[1] * m) == here {
                    lo = m;
                } else {
                    hi = m;
                }
            }
            if best.is_none_or(|b| hi < b.0) {
                best = Some((hi, dir));
            }
        }
        if let Some((dist, dir)) = best {
            let y = if surface.get().is_finite() { surface.get() } else { ear[1] - 1.0 };
            return Some((dist, dir, [ear[0] + dir[0] * dist, y, ear[2] + dir[1] * dist]));
        }
        inner = r;
    }
    None
}

/// Whether land is near a map pixel: one within [`GULL_RING`] that is not the sea (`landNear`).
pub fn land_near(px: i32, py: i32, is_sea: impl Fn(i32, i32) -> bool) -> bool {
    (-GULL_RING..=GULL_RING).any(|dy| (-GULL_RING..=GULL_RING).any(|dx| !is_sea(px + dx, py + dy)))
}

/// Whether the sea is beside a map pixel: its own or one of the eight about it (`seaBeside`).
pub fn sea_beside(px: i32, py: i32, is_sea: impl Fn(i32, i32) -> bool) -> bool {
    (-1..=1).any(|dy| (-1..=1).any(|dx| is_sea(px + dx, py + dy)))
}

/// The climate's word for the seasons: a winter there, or none (`winterIn`).
pub fn winter_in(climate: i32, winter: bool) -> bool {
    winter && !NO_WINTER.contains(&climate)
}

/// Where a door's sound stands (`ask`): its doorway (src/characters/foeSpacing.js doorSpotsNear: the door's centre and normal through
/// its matrix), [`DOOR_OUT_M`] out along its face. None past [`DOORS_REACH_M`] of the ear.
pub fn door_sound_at(m: &[f64; 16], centre: [f64; 3], normal: [f64; 3], ear: [f64; 3]) -> Option<[f64; 3]> {
    let x = m[0] * centre[0] + m[4] * centre[1] + m[8] * centre[2] + m[12];
    let y = m[1] * centre[0] + m[5] * centre[1] + m[9] * centre[2] + m[13];
    let z = m[2] * centre[0] + m[6] * centre[1] + m[10] * centre[2] + m[14];
    if (x - ear[0]).hypot(z - ear[2]) > DOORS_REACH_M {
        return None;
    }
    let nx = m[0] * normal[0] + m[4] * normal[1] + m[8] * normal[2];
    let nz = m[2] * normal[0] + m[6] * normal[1] + m[10] * normal[2];
    let l = nx.hypot(nz);
    let l = if l == 0.0 || l.is_nan() { 1.0 } else { l };
    Some([x + nx / l * DOOR_OUT_M, y, z + nz / l * DOOR_OUT_M])
}

/// src/scenes/csaAudio.js: Unity's AudioRolloffMode.Logarithmic (src/systems/audio.js `logarithmicRolloff`).
pub fn logarithmic_rolloff(d: f64, min: f64, max: f64) -> f64 {
    if d <= min {
        1.0
    } else {
        min / d.min(max)
    }
}

/// A plain Unity AudioSource on the one bus (src/systems/audio.js `plainSourceGain`): its volume with SoundVolume divided out.
pub fn plain_source_gain(v: f64, sound_volume: f64) -> f64 {
    if sound_volume > 0.0 {
        v / sound_volume
    } else {
        0.0
    }
}

/// A boat loop's gain at the ear (`csaAudioFrame`): its source's volume rolled off between its min and max distance.
pub fn boat_loop_gain(volume: f64, pos: [f64; 3], ear: [f64; 3], min: f64, max: f64, sound_volume: f64) -> f64 {
    let d = ((pos[0] - ear[0]).powi(2) + (pos[1] - ear[1]).powi(2) + (pos[2] - ear[2]).powi(2)).sqrt();
    plain_source_gain(volume * logarithmic_rolloff(d, min, max), sound_volume)
}

/// What the soundscape is told of the world this frame (the host's doors, asked by the caller).
pub struct ScapeIn<'a> {
    pub ear: [f64; 3],
    pub fwd: [f64; 3],
    /// The frame's wind: `Some((strength01, gust))` while the wind drive runs.
    pub wind: Option<(f64, f64)>,
    pub weather: &'a str,
    pub minute: f64,
    pub climate: i32,
    pub winter: bool,
    pub paused: bool,
    /// The boat at my helm, or one I ride: her root's place; `helm_way` Some at my own helm (the panel's way).
    pub boat: Option<[f64; 3]>,
    pub helm_way: Option<f64>,
    pub bow: Option<[f64; 3]>,
    /// Aboard a ship without her helm (the sea's deck).
    pub aboard: bool,
    pub fight: bool,
    pub in_town: bool,
}

/// The shore's nearest edge as dfo-audio's WorldFrame takes it: its distance, its bearing `[x, z]`, its place.
pub type Shore = (f64, Option<[f64; 2]>, Option<[f64; 3]>);

/// What the dear questions found (the caller asks them when [`Soundscape::due`] says so).
#[derive(Clone, Debug, Default)]
pub struct Asked {
    pub land: bool,
    pub port: bool,
    pub town_blocks: f64,
    pub shore: Option<Shore>,
    pub smithies: Vec<[f64; 3]>,
    pub taverns: Vec<[f64; 3]>,
}

/// The frame to hand dfo-audio's drivers.
#[derive(Clone, Debug)]
pub enum ScapeFrame {
    /// Aboard: the deck's air; the land's air stops.
    Sea(SeaFrame),
    /// Ashore: the land's air; the deck's air stops.
    World(WorldFrame),
}

/// The soundscape's host state (`createSoundscapeHost`).
#[derive(Clone, Debug)]
pub struct Soundscape {
    ask_in: f64,
    asked_at: Option<[f64; 3]>,
    rode_at: Option<[f64; 3]>,
    rode_way: f64,
    sailing: Option<SeaCtx>,
}

impl Default for Soundscape {
    fn default() -> Self {
        Soundscape { ask_in: 0.0, asked_at: None, rode_at: None, rode_way: 0.0, sailing: None }
    }
}

impl Soundscape {
    /// Whether the dear questions are due this frame: every [`ASK_EVERY_S`], or at once past [`ASK_MOVED_M`].
    pub fn due(&mut self, dt: f64, ear: [f64; 3]) -> bool {
        self.ask_in -= dt.max(0.0);
        let moved = self.asked_at.is_none_or(|a| (ear[0] - a[0]).hypot(ear[2] - a[2]) > ASK_MOVED_M);
        if self.ask_in <= 0.0 || moved {
            self.ask_in = ASK_EVERY_S;
            self.asked_at = Some(ear);
            return true;
        }
        false
    }

    /// A ridden boat's way: her root's own going, eased; None stands her nowhere.
    fn way_of(&mut self, at: Option<[f64; 3]>, dt: f64, fresh: bool) -> f64 {
        match (at, self.rode_at) {
            (Some(p), Some(r)) if !fresh && dt > 0.0 => {
                let v = (p[0] - r[0]).hypot(p[2] - r[2]) / dt;
                if v <= WAY_JUMP_MPS {
                    self.rode_way += (v - self.rode_way) * (dt / WAY_TAU_S).min(1.0);
                }
            }
            _ => self.rode_way = 0.0,
        }
        self.rode_at = at;
        self.rode_way
    }

    /// The frame (`frame`): the driver's frame, from `f` and what was last asked. `new_boat` true the frame I take a
    /// different boat (her way starts over). The sea's songs read [`Soundscape::score_ctx`] after.
    pub fn frame(&mut self, dt: f64, f: &ScapeIn, asked: &Asked, new_boat: bool) -> ScapeFrame {
        let night = is_night(f.minute);
        let (wind, gust) = f.wind.unwrap_or((0.35, 0.7));
        if f.boat.is_some() || f.aboard {
            let way = match f.helm_way {
                Some(w) => w,
                None if f.boat.is_some() && !f.paused => self.way_of(f.boat, dt, new_boat),
                None if f.boat.is_some() => self.rode_way,
                None => 0.0,
            };
            self.sailing = Some(SeaCtx {
                sailing: f.helm_way.is_some(),
                aboard: true,
                fight: f.fight,
                weather: f.weather.into(),
                night,
                near_port: asked.port,
                way,
            });
            return ScapeFrame::Sea(SeaFrame {
                ear: f.ear,
                fwd: f.fwd,
                bow: f.bow,
                way,
                wind,
                gust,
                weather: f.weather.into(),
                night,
                near_land: asked.land,
                minute: Some(f.minute),
                paused: f.paused,
            });
        }
        self.sailing = None;
        ScapeFrame::World(WorldFrame {
            ear: f.ear,
            climate: f.climate,
            night,
            hour: f.minute / 60.0,
            weather: f.weather.into(),
            wind,
            winter: winter_in(f.climate, f.winter),
            in_town: f.in_town,
            town_blocks: asked.town_blocks,
            shore: asked.shore,
            smithies: asked.smithies.clone(),
            taverns: asked.taverns.clone(),
            paused: f.paused,
        })
    }

    /// The sea's word for the music as the last frame left it (None: on no deck; the score hears NOT_SAILING).
    pub fn score_ctx(&self) -> Option<&SeaCtx> {
        self.sailing.as_ref()
    }

    /// Every modal frame (a building, a dungeon, a cabin): the port's own sounds fall silent.
    pub fn stop(&mut self) {
        self.sailing = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shore_is_found_where_the_water_changes() {
        // deep water east of x = 20, land west of it, the sea's top at 0.5
        let col = |x: f64, _z: f64| if x > 20.0 { Some((5.0, 0.5)) } else { None };
        let (dist, dir, at) = shore_edge([0.0, 3.0, 0.0], col).unwrap();
        assert_eq!(dir, [1.0, 6.123233995736766e-17]);
        // shoreEdge([0, 3, 0], ...) from Node: 20.125 m, the edge at the sea's top
        assert_eq!(dist, 20.125);
        assert_eq!(at, [20.125, 0.5, 1.2323008416420242e-15]);
        assert_eq!(shore_edge([0.0, 0.0, 0.0], |_, _| None), None);
    }

    #[test]
    fn rings_and_seasons() {
        let sea = |x: i32, _y: i32| x > 2;
        assert!(land_near(4, 0, sea));
        assert!(!land_near(5, 0, sea));
        assert!(sea_beside(2, 0, sea));
        assert!(!sea_beside(1, 0, sea));
        assert!(winter_in(231, true));
        assert!(!winter_in(224, true));
        assert!(!winter_in(231, false));
    }

    #[test]
    fn boat_loops_roll_off() {
        assert_eq!(logarithmic_rolloff(1.0, 2.0, 50.0), 1.0);
        assert_eq!(logarithmic_rolloff(8.0, 2.0, 50.0), 0.25);
        assert_eq!(logarithmic_rolloff(500.0, 2.0, 50.0), 0.04);
        assert_eq!(boat_loop_gain(0.5, [8.0, 0.0, 0.0], [0.0; 3], 2.0, 50.0, 0.5), 0.25);
        assert_eq!(plain_source_gain(0.5, 0.0), 0.0);
    }

    #[test]
    fn doors_sound_out_of_their_doorway() {
        let id = [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 10.0, 0.0, 0.0, 1.0];
        assert_eq!(door_sound_at(&id, [0.0, 1.0, 0.0], [0.0, 0.0, 2.0], [0.0; 3]), Some([10.0, 1.0, 1.2]));
        assert_eq!(door_sound_at(&id, [0.0, 1.0, 0.0], [0.0, 0.0, 2.0], [100.0, 0.0, 0.0]), None);
    }

    #[test]
    fn aboard_the_deck_ashore_the_land() {
        let mut s = Soundscape::default();
        let mut f = ScapeIn {
            ear: [0.0; 3],
            fwd: [0.0, 0.0, 1.0],
            wind: None,
            weather: "sunny",
            minute: 120.0,
            climate: 231,
            winter: true,
            paused: false,
            boat: Some([0.0; 3]),
            helm_way: Some(6.0),
            bow: None,
            aboard: false,
            fight: false,
            in_town: false,
        };
        let a = Asked::default();
        match s.frame(0.1, &f, &a, true) {
            ScapeFrame::Sea(sf) => assert!(sf.night && sf.way == 6.0 && sf.wind == 0.35),
            _ => panic!("aboard"),
        }
        assert!(s.score_ctx().unwrap().sailing);
        f.boat = None;
        f.helm_way = None;
        match s.frame(0.1, &f, &a, false) {
            ScapeFrame::World(w) => assert!(w.winter && w.hour == 2.0),
            _ => panic!("ashore"),
        }
        assert!(s.score_ctx().is_none());
        assert!(s.due(0.0, [0.0; 3]));
        assert!(!s.due(0.1, [1.0, 0.0, 0.0]));
        assert!(s.due(0.1, [20.0, 0.0, 0.0]));
    }

    #[test]
    fn a_ridden_boat_eases_her_way() {
        let mut s = Soundscape::default();
        assert_eq!(s.way_of(Some([0.0; 3]), 0.1, true), 0.0);
        let w = s.way_of(Some([1.0, 0.0, 0.0]), 0.1, false);
        assert!((w - 10.0 / 6.0).abs() < 1e-12);
        // a recentre's jump is no way
        assert_eq!(s.way_of(Some([100.0, 0.0, 0.0]), 0.1, false), w);
    }
}
