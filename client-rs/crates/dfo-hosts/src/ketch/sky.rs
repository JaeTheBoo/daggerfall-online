//! The Sky-Ketch in the world's sky (src/scenes/ketch/ketchSky.js): where the shared clock has her (sighted, docked,
//! departing), her matrix, the anchor-lift and its chain let down to the fields, and the lift's ride as input: a body
//! that stands in the lowered lift long enough asks to board. Every screen sees one ship in one place from the clock
//! alone. The boarding is a request; the room decides it.

use dfo_events::ketch::deck::{deck_to_dungeon, KT_ANCHOR_LIFT};
use dfo_events::ketch::law::{ketch_voyage_at, Voyage, KT_SIGHT_MS};
use dfo_intent::{Intent, UiAsk};
use dfo_motor::jsmath::hypot2;
use dfo_scene::ketch::model::{KT_GROUND_Y, KT_LIFT_CROWN, KT_SKY_CHAIN, KT_STATION};
use dfo_scene::makers::js::{cos, sin, PI};

/// KT_SKY: the deck z she turns about, how far east and how high she is first seen, the sighting's share she turns
/// through, the lift's time down and up (ms), her turn west (ms), how she gains way (m/s/s) and height (m/s), her bob
/// and its period, how far she is drawn at all.
pub const SKY_CENTRE: f64 = 118.0;
pub const SKY_APPROACH: f64 = 6000.0;
pub const SKY_HIGH: f64 = 90.0;
pub const SKY_TURN_FROM: f64 = 0.955;
pub const SKY_LOWER: f64 = 40_000.0;
pub const SKY_TURN_WEST: f64 = 60_000.0;
pub const SKY_ACCEL: f64 = 0.012;
pub const SKY_CLIMB: f64 = 0.05;
pub const SKY_BOB: f64 = 0.6;
pub const SKY_BOB_MS: f64 = 9000.0;
pub const SKY_FAR: f64 = 6500.0;
/// How long a body stands in the lowered lift before it rises; how near the lift its prompt is said.
pub const KT_BOARD_HOLD_MS: f64 = 2500.0;
pub const KT_LIFT_NEAR_M: f64 = 14.0;
/// Her collider's bucket while she keeps station: the Bay's, or a station's own.
pub fn ketch_sky_bucket(theatre: u32) -> String {
    if theatre == 0 {
        "kt:sky".into()
    } else {
        format!("kt:sky:{theatre}")
    }
}

/// The words (ketch.sky.*).
pub const TEXT_NEAR: &str = "Stand in the anchor-lift to ride it up.";
pub const TEXT_UP: &str = "The anchor-lift is drawn up.";
pub fn text_rising(s: f64) -> String {
    format!("The anchor-lift rises in {s}...")
}

fn smooth(k: f64) -> f64 {
    let u = k.clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// Where she is: her middle's offset from her station's (east, up, north), her turn (0 bow south, PI/2 bow west),
/// her lift let down (0 up, 1 on the fields), whether she moves, and the voyage.
#[derive(Clone, Debug, PartialEq)]
pub struct SkyPose {
    pub v: Voyage,
    pub phase: &'static str,
    pub dx: f64,
    pub dy: f64,
    pub dz: f64,
    pub yaw: f64,
    pub lift: f64,
    pub moving: bool,
}

/// ketchSkyPose: where she is at `now` (relay ms) on station `theatre`, or None (no Ketch in the sky).
pub fn ketch_sky_pose(now: f64, theatre: f64) -> Option<SkyPose> {
    let v = ketch_voyage_at(now, theatre);
    let phase = v.phase.unwrap_or("away");
    match phase {
        "away" => None,
        "sighted" => {
            let u = ((now - v.sight_at) / KT_SIGHT_MS).clamp(0.0, 1.0);
            let s = (1.0 - u) * (1.0 - u);
            let bob = SKY_BOB * sin((2.0 * PI * now) / SKY_BOB_MS);
            let yaw = (PI / 2.0) * (1.0 - smooth((u - SKY_TURN_FROM) / (1.0 - SKY_TURN_FROM)));
            Some(SkyPose {
                v,
                phase,
                dx: SKY_APPROACH * s,
                dy: SKY_HIGH * s + bob,
                dz: 0.0,
                yaw,
                lift: 0.0,
                moving: true,
            })
        }
        "docked" => {
            let lift = smooth((now - v.at) / SKY_LOWER);
            Some(SkyPose { v, phase, dx: 0.0, dy: 0.0, dz: 0.0, yaw: 0.0, lift, moving: false })
        }
        _ => {
            let e = now - v.depart_at;
            let go = (e - SKY_LOWER - SKY_TURN_WEST).max(0.0) / 1000.0;
            let dx = -0.5 * SKY_ACCEL * go * go;
            if -dx > SKY_FAR {
                return None;
            }
            Some(SkyPose {
                v,
                phase,
                dx,
                dy: SKY_CLIMB * go,
                dz: 0.0,
                yaw: (PI / 2.0) * smooth((e - SKY_LOWER) / SKY_TURN_WEST),
                lift: 1.0 - smooth(e / SKY_LOWER),
                moving: e >= SKY_LOWER,
            })
        }
    }
}

/// Her station's middle and her anchor-lift from the city's centre (scene metres east, north).
pub const KT_STATION_MID: [f64; 2] = [KT_STATION[0], KT_STATION[1] + SKY_CENTRE];
pub const KT_LIFT_AT: [f64; 2] = [KT_STATION[0] + KT_ANCHOR_LIFT.x, KT_STATION[1] + KT_ANCHOR_LIFT.z];

/// ketchSkyMatrix: her matrix (column-major) about `mid` (her middle's scene place, its y her deck's) for `pose`.
pub fn ketch_sky_matrix(mid: [f64; 3], pose: &SkyPose) -> [f64; 16] {
    let o = deck_to_dungeon(0.0, 0.0, 0.0);
    let (c, s) = (cos(pose.yaw), sin(pose.yaw));
    let (ox, oy, oz) = (o[0], o[1], o[2] + SKY_CENTRE);
    let mut m = [0.0; 16];
    m[0] = c;
    m[2] = -s;
    m[5] = 1.0;
    m[8] = s;
    m[10] = c;
    m[15] = 1.0;
    m[12] = mid[0] + pose.dx - (c * ox + s * oz);
    m[13] = mid[1] + pose.dy - oy;
    m[14] = mid[2] + pose.dz - (-s * ox + c * oz);
    m
}

/// Where she stands this frame: her pose, the fields' height, her deck's, the lift's cage, the chain let out, and
/// whether she is still (her collider stands while still and docked).
#[derive(Clone, Debug, PartialEq)]
pub struct SkyPlace {
    pub pose: SkyPose,
    pub ground: f64,
    pub deck: f64,
    pub lift: [f64; 3],
    pub let_out: f64,
    pub still: bool,
}

/// One frame's answer: her place, her, the cage's and the chain's matrices (the lift drawn while let down), the
/// lines to say, the collider wanted, and the board request.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SkyFrame {
    pub place: Option<SkyPlace>,
    pub ship: [f64; 16],
    pub cage: Option<[f64; 16]>,
    pub chain: Option<[f64; 16]>,
    pub say: Vec<String>,
    pub collider: bool,
    pub board: Option<Intent>,
}

/// The sky's set (createKetchSky), its frame state: the fields under the lift found once, the ride's count.
#[derive(Clone, Debug)]
pub struct KetchSky {
    pub theatre: f64,
    ground_local: Option<f64>,
    stand_at: f64,
    near_said: bool,
    last_count: f64,
    need_out: bool,
}

impl KetchSky {
    pub fn new(theatre: f64) -> Self {
        KetchSky { theatre, ground_local: None, stand_at: -1.0, near_said: false, last_count: -1.0, need_out: false }
    }
    /// A body set down in the lift: it rises again only once stepped out and back in.
    pub fn hold(&mut self) {
        self.need_out = true;
        self.stand_at = -1.0;
    }
    /// One frame: `now` relay ms, `city` the station's city's centre in the scene (east, north), `ground_at` the
    /// terrain under the lift (NaN where none streams), `frame_y` the scene's vertical shift, `feet` mine outside,
    /// `may_board` whether a ride may be asked.
    pub fn frame(
        &mut self,
        now: f64,
        city: Option<[f64; 2]>,
        ground_at: impl Fn(f64, f64) -> f64,
        frame_y: f64,
        feet: Option<[f64; 3]>,
        may_board: bool,
    ) -> SkyFrame {
        let mut out = SkyFrame::default();
        let (Some(pose), Some(c)) = (ketch_sky_pose(now, self.theatre), city) else {
            self.stand_at = -1.0;
            return out;
        };
        let (ax, az) = (c[0] + KT_LIFT_AT[0], c[1] + KT_LIFT_AT[1]);
        if self.ground_local.is_none() {
            let g = ground_at(ax, az);
            if g.is_finite() {
                self.ground_local = Some(g - frame_y);
            }
        }
        let ground = self.ground_local.unwrap_or(0.0) + frame_y;
        let deck = ground - KT_GROUND_Y;
        out.ship = ketch_sky_matrix([c[0] + KT_STATION_MID[0], deck, c[1] + KT_STATION_MID[1]], &pose);
        let cage_y = ground + (1.0 - pose.lift) * KT_SKY_CHAIN;
        let let_out = (deck - (cage_y + KT_LIFT_CROWN)).max(0.0);
        if pose.lift > 0.01 {
            let mut cage = [0.0; 16];
            cage[0] = 1.0;
            cage[5] = 1.0;
            cage[10] = 1.0;
            cage[15] = 1.0;
            cage[12] = ax;
            cage[13] = cage_y;
            cage[14] = az;
            let mut chain = cage;
            chain[5] = let_out;
            chain[13] = deck;
            out.cage = Some(cage);
            out.chain = Some(chain);
        }
        let still = !pose.moving && self.ground_local.is_some();
        out.collider = still && pose.phase == "docked";
        let lowered = pose.phase == "docked" && pose.lift >= 0.999 && self.ground_local.is_some();
        let flat = feet.map(|f| hypot2(f[0] - ax, f[2] - az));
        let in_lift = lowered
            && feet.is_some_and(|f| (f[1] - cage_y).abs() <= 1.6)
            && flat.is_some_and(|d| d <= KT_ANCHOR_LIFT.r - 0.2);
        let near = flat.is_some_and(|d| d <= KT_LIFT_NEAR_M);
        if near && !self.near_said {
            self.near_said = true;
            out.say.push(if lowered { TEXT_NEAR } else { TEXT_UP }.into());
        }
        if !near {
            self.near_said = false;
        }
        if self.need_out && !in_lift {
            self.need_out = false;
        }
        if in_lift && !self.need_out && may_board {
            if self.stand_at < 0.0 {
                self.stand_at = now;
                self.last_count = -1.0;
            }
            let left = ((KT_BOARD_HOLD_MS - (now - self.stand_at)) / 1000.0).ceil();
            if left > 0.0 && left != self.last_count {
                self.last_count = left;
                out.say.push(text_rising(left));
            }
            if now - self.stand_at >= KT_BOARD_HOLD_MS {
                self.stand_at = -1.0;
                self.need_out = true;
                out.board = Some(Intent::Ui(UiAsk {
                    screen: "ketch".into(),
                    verb: "board".into(),
                    args: vec![format!("{}", self.theatre)],
                }));
            }
        } else {
            self.stand_at = -1.0;
        }
        out.place = Some(SkyPlace { pose, ground, deck, lift: [ax, cage_y, az], let_out, still });
        out
    }
}
