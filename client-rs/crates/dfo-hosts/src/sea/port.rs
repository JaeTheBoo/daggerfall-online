//! A port town's shipyard and lighthouse as they are shown (src/scenes/portHost.js): who stands in them, the press's
//! rows and words, the lighthouse lamp's light, glow and sweeping beams, and each place's Overworld mark. The
//! meshes are dfo-scene's (`port::shipyard`, `port::lighthouse`); the host draws them under each place's matrix.
//! Nothing here is saved or sent: where a place stands is the town's layout, who keeps it its map id.

use super::{fnv_utf16, js_cos, js_sin, V3};
use dfo_scene::port::lighthouse::{dims as lh, GALLERY_Y, LAMP, LANTERN_H};
use dfo_scene::port::shipyard::dims as sy;
use dfo_scene::port::{LIGHTHOUSE_FOOT, SHIPYARD_FOOT};

/// The ground under a place is read again every this many frames.
pub const PORT_GROUND_EVERY: u32 = 30;
/// The press reaches the port's people and boards as it reaches a static NPC (StaticNPCActivationDistance).
pub const PORT_REACH: f64 = 6.4;
/// How far over each place's ground its Overworld mark stands: shipyard, lighthouse.
pub const PORT_MARK_LIFT: [f64; 2] = [8.5, 24.5];
/// A place's collider is held back while the feet stand on its ground below this height over it: shipyard, lighthouse.
pub const HOLD_BACK_UP: [f64; 2] = [4.5, GALLERY_Y - 0.5];
/// The gallery's guard stands once a body (1.8 m) stands under its lid by this much.
pub const GUARD_HEADROOM: f64 = 1.95;
/// The lamp's scene light's reach (m), and the office lantern's.
pub const LAMP_RANGE: f64 = 28.0;
pub const OFFICE_LAMP_RANGE: f64 = 9.0;
/// The beams: a round every BEAM_PERIOD_S, each BEAM_LEN_M long in BEAM_PUFFS puffs growing from BEAM_SIZE0 to
/// BEAM_SIZE1 across and fading from BEAM_ALPHA; drawn while the eye is within BEAM_SEEN_M of the lamp.
pub const BEAM_PERIOD_S: f64 = 14.0;
pub const BEAM_LEN_M: f64 = 150.0;
pub const BEAM_PUFFS: usize = 18;
pub const BEAM_SIZE0: f64 = 1.6;
pub const BEAM_SIZE1: f64 = 28.0;
pub const BEAM_ALPHA: f64 = 0.42;
pub const BEAM_DIP: f64 = 0.035;
pub const BEAM_SEEN_M: f64 = 2600.0;
/// The lamp's own glow: GLOW_NEAR_M across, never under GLOW_ANGLE of its distance.
pub const GLOW_NEAR_M: f64 = 4.0;
pub const GLOW_ANGLE: f64 = 0.012;
/// A puff fades as the eye comes within this many of its own size of its middle.
pub const BEAM_NEAR_FADE: f64 = 1.5;
/// The lamp's light, in added light and in the scene's.
pub const LIGHTHOUSE_LAMP_COLOR: [f64; 3] = [1.0, 0.85, 0.55];

/// A press row: its id (the request's verb) and label.
pub type PortRow = (&'static str, &'static str);
pub const SHIPYARD_ROWS: [PortRow; 4] =
    [("ships", "Ships for sale"), ("fleet", "Your fleet"), ("yard", "Shipwright"), ("refits", "Refits")];
pub const CREW_ROWS: [PortRow; 1] = [("crew", "Sign on hands")];
pub const CLIMB_ROWS: [PortRow; 1] = [("climb", "Climb the tower")];
pub const DOWN_ROWS: [PortRow; 1] = [("down", "Climb down")];

/// What the port's places say.
pub mod text {
    pub const STEAL: &str = "The shipmaster never takes an eye off his yard.";
    pub const LIGHT_STEAL: &str = "The lightkeeper keeps the beacon's oil under lock.";
    pub const SHUT: &str = "The shipmaster's window will not open here.";
    pub const NO_SAIL: &str = "Turn on Come Sail Away in the mod settings and reload to buy a ship here.";
    pub const SAILOR: &str = "Looking for a berth. Ask the crewmaster to sign hands on.";
    pub const WORKER: &str = "At work on the hull on the stocks.";
    pub const LAMP_LIT: &str = "The beacon burns from dusk to dawn. It is lit.";
    pub const LAMP_DARK: &str = "The beacon burns from dusk to dawn.";
    pub const HATCH: &str = "Down the tower's stair.";
    pub const STAIR: &str = "The stair up to the beacon.";
    pub const SHUT_STAIR: &str = "The lightkeeper keeps the stair shut just now.";
    pub const RIDING: &str = "No horse climbs a lighthouse stair. Go up on foot.";
    pub const FOES: &str = "The lightkeeper bars the door while enemies are about.";
}

/// src/systems/portPlaces.js PORT_PLACES: a place's title, keeper and trade.
pub struct PortPlace {
    pub title: &'static str,
    pub keeper: &'static str,
    pub trade: &'static str,
}
pub const SHIPYARD_PLACE: PortPlace =
    PortPlace { title: "Shipyard", keeper: "Shipmaster", trade: "Ships sold, bought back, mended and refitted" };
pub const CREWHALL_PLACE: PortPlace =
    PortPlace { title: "Crew Hall", keeper: "Crewmaster", trade: "Hands signed on for any ship" };
pub const LIGHTHOUSE_PLACE: PortPlace =
    PortPlace { title: "Lighthouse", keeper: "Lightkeeper", trade: "The harbor's light" };

/// A place's kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PortKind {
    Shipyard,
    Lighthouse,
}

impl PortKind {
    fn i(self) -> usize {
        self as usize
    }
    pub fn place(self) -> &'static PortPlace {
        match self {
            PortKind::Shipyard => &SHIPYARD_PLACE,
            PortKind::Lighthouse => &LIGHTHOUSE_PLACE,
        }
    }
}

/// The stair's refusal words, or None: never off the street; up on foot alone, never sailing, never with a foe about;
/// down always.
pub fn stair_refusal(up: bool, walking: bool, on_foot: bool, sailing: bool, foes: bool) -> Option<&'static str> {
    if !walking {
        return Some(text::SHUT_STAIR);
    }
    if !up {
        return None;
    }
    if !on_foot {
        return Some(text::RIDING);
    }
    if sailing {
        return Some(text::SHUT_STAIR);
    }
    foes.then_some(text::FOES)
}

/// Where the stair stands the feet (y): down, on the drawn ground at the door where it stands higher.
pub fn stair_feet_y(down: bool, feet_y: f64, ground: f64) -> f64 {
    if down && ground.is_finite() {
        feet_y.max(ground + 0.02)
    } else {
        feet_y
    }
}

/// A person a place stands: their role, index, place in its frame, sex and outfit.
#[derive(Debug, Clone, PartialEq)]
pub struct PortPerson {
    pub role: &'static str,
    pub i: usize,
    pub at: V3,
    pub female: bool,
    pub variant: u32,
}

/// A sailor or a shipwright drawn off the place's key: whether female, and the outfit.
pub fn folk_of(key: &str, role: &str, i: usize) -> (bool, u32) {
    let h = fnv_utf16(&format!("{key}|{role}|{i}"));
    let female_share = if role == "recruit" { 0.35 } else { 0.15 };
    (((h >> 4) & 0xff) as f64 / 256.0 < female_share, (h >> 13) & 3)
}

/// Everyone a place stands. `keeper` and `crewmaster` are their draws' (female, outfit).
pub fn people_of(kind: PortKind, key: &str, keeper: (bool, u32), crewmaster: (bool, u32)) -> Vec<PortPerson> {
    let person = |role, i, at, (female, variant): (bool, u32)| PortPerson { role, i, at, female, variant };
    if kind == PortKind::Lighthouse {
        let k = dfo_scene::port::lighthouse::KEEPER;
        return vec![person("keeper", 0, [k[0], 0.0, k[2]], keeper)];
    }
    let mut out = vec![
        person("keeper", 0, [sy::KEEPER[0], 0.0, sy::KEEPER[1]], keeper),
        person("crewmaster", 0, [sy::CREWMASTER[0], 0.0, sy::CREWMASTER[1]], crewmaster),
    ];
    for (i, p) in sy::RECRUITS.iter().enumerate() {
        out.push(person("recruit", i, [p[0], 0.0, p[1]], folk_of(key, "recruit", i)));
    }
    for (i, p) in sy::WORKERS.iter().enumerate() {
        out.push(person("worker", i, [p[0], p[2], p[1]], folk_of(key, "worker", i)));
    }
    out
}

/// src/scenes/merchantYardsHost.js yardToScene: a point of a place's frame in the scene.
pub fn yard_to_scene(at: V3, yaw: f64, x: f64, y: f64, z: f64) -> V3 {
    let a = (yaw * std::f64::consts::PI) / 180.0;
    let (c, s) = (js_cos(a), js_sin(a));
    [at[0] + x * c + z * s, at[1] + y, at[2] - x * s + z * c]
}

fn feet_in_frame(yaw: f64, at: V3, f: V3) -> V3 {
    let a = (-yaw * std::f64::consts::PI) / 180.0;
    let (c, s) = (js_cos(a), js_sin(a));
    let (dx, dz) = (f[0] - at[0], f[2] - at[2]);
    [dx * c + dz * s, f[1] - at[1], -dx * s + dz * c]
}
fn axis_r(q: V3) -> f64 {
    let (x, z) = (q[0] - lh::TX, q[2] - lh::TZ);
    (x * x + z * z).sqrt()
}

/// Whether feet `f` stand on a place's ground at its foot (its collider is held back while they do), or inside a
/// lighthouse's lantern below its roof's point.
pub fn feet_in_port(kind: PortKind, yaw: f64, at: V3, f: V3) -> bool {
    let q = feet_in_frame(yaw, at, f);
    let foot = if kind == PortKind::Shipyard { SHIPYARD_FOOT } else { LIGHTHOUSE_FOOT };
    if q[0].abs() > foot[0] || q[2].abs() > foot[1] || q[1] + 1.8 <= -0.5 {
        return false;
    }
    if q[1] < HOLD_BACK_UP[kind.i()] {
        return true;
    }
    kind == PortKind::Lighthouse && axis_r(q) < lh::L_R && q[1] < GALLERY_Y + LANTERN_H
}

/// Whether a lighthouse's gallery guard stands for feet `f`, `on` whether it stands now.
pub fn guard_for(yaw: f64, at: V3, f: V3, on: bool) -> bool {
    let q = feet_in_frame(yaw, at, f);
    let (r, y) = (axis_r(q), q[1]);
    if on {
        y > GALLERY_Y - 0.5 && y < GALLERY_Y + lh::GUARD_H && r < lh::PARAPET_R + 0.5
    } else {
        y > GALLERY_Y - 0.1 && y < GALLERY_Y + lh::GUARD_H - GUARD_HEADROOM && r > lh::L_R && r < lh::PARAPET_R - 0.08
    }
}

/// An added-light puff: where, how big, how bright.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Puff {
    pub pos: V3,
    pub size: f64,
    pub alpha: f64,
}

fn puff(lamp: V3, dx: f64, dz: f64, k: usize) -> Puff {
    let t = k as f64 / BEAM_PUFFS as f64;
    let d = BEAM_LEN_M * t * t;
    Puff {
        pos: [lamp[0] + dx * d, lamp[1] - BEAM_DIP * d, lamp[2] + dz * d],
        size: BEAM_SIZE0 + (BEAM_SIZE1 - BEAM_SIZE0) * t,
        alpha: BEAM_ALPHA * (1.0 - t).powf(1.3),
    }
}

/// How much of a puff of `size` with its middle `e` from the eye is drawn.
pub fn near_fade(e: f64, size: f64) -> f64 {
    ((e / size - 0.5) / (BEAM_NEAR_FADE - 0.5)).clamp(0.0, 1.0)
}

/// A beam's puffs from `lamp` along the bearing `theta` (forward [sin, 0, cos]), nearest first.
pub fn beam_puffs(lamp: V3, theta: f64) -> Vec<Puff> {
    let (dx, dz) = (js_sin(theta), js_cos(theta));
    (1..=BEAM_PUFFS).map(|k| puff(lamp, dx, dz, k)).collect()
}

fn dist3(a: V3, b: V3) -> f64 {
    let (x, y, z) = (a[0] - b[0], a[1] - b[1], a[2] - b[2]);
    (x * x + y * y + z * z).sqrt()
}

/// A lighthouse's beams' phase off its key (radians).
pub fn beam_phase(key: &str) -> f64 {
    f64::from(fnv_utf16(key) % 6283) / 1000.0
}

/// The lamp's place in the scene for a lighthouse at `at` turned `yaw`.
pub fn lamp_of(at: V3, yaw: f64) -> V3 {
    yard_to_scene(at, yaw, LAMP[0], LAMP[1], LAMP[2])
}

/// The lamp's glow and its two beams in the lanterns' hours, as added puffs (the lamp's colour,
/// LIGHTHOUSE_LAMP_COLOR): none while the eye is past BEAM_SEEN_M. `t` the wall clock's seconds.
pub fn lighthouse_glows(lamp: V3, phase: f64, eye: V3, t: f64) -> Vec<Puff> {
    let d = dist3(lamp, eye);
    if d > BEAM_SEEN_M {
        return Vec::new();
    }
    let mut out = vec![Puff { pos: lamp, size: GLOW_NEAR_M.max(d * GLOW_ANGLE), alpha: 0.85 }];
    let theta = phase + (2.0 * std::f64::consts::PI * (t % BEAM_PERIOD_S)) / BEAM_PERIOD_S;
    for b in 0..2 {
        let th = theta + b as f64 * std::f64::consts::PI;
        for mut p in beam_puffs(lamp, th) {
            p.alpha *= near_fade(dist3(p.pos, eye), p.size);
            out.push(p);
        }
    }
    out
}

/// A scene light: where and its reach.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PortLight {
    pub at: V3,
    pub range: f64,
}

/// A place's light in the lanterns' hours: the lighthouse's lamp, or the shipyard office's lantern. `reach` the
/// street lights' share.
pub fn port_light(kind: PortKind, at: V3, yaw: f64, reach: f64) -> PortLight {
    match kind {
        PortKind::Lighthouse => PortLight { at: lamp_of(at, yaw), range: LAMP_RANGE * reach },
        PortKind::Shipyard => {
            let o = sy::LANTERN;
            PortLight { at: yard_to_scene(at, yaw, o[0], o[1], o[2]), range: OFFICE_LAMP_RANGE * reach }
        }
    }
}

/// A place's Overworld mark: its key, where it stands, its label and its look's kind.
pub fn overworld_mark(kind: PortKind, key: &str, at: V3, name: &str) -> (String, V3, String, &'static str) {
    let look = if kind == PortKind::Shipyard { "yard shipyard" } else { "yard lighthouse" };
    (format!("port:{key}"), [at[0], at[1] + PORT_MARK_LIFT[kind.i()], at[2]], name.to_string(), look)
}

/// The hover plate over a part: its title, its lines and the press's rows.
#[derive(Debug, Clone, PartialEq)]
pub struct Hover {
    pub title: String,
    pub subs: Vec<String>,
    pub actions: Vec<PortRow>,
}

/// WORLD-HOVER: a part (`what`: keeper, crewmaster, crewsign, notices, recruit, worker, sign, hull; door, hatch,
/// lamp) by its name and its keeper's, and its rows. `name` the place's, `keeper`/`crew_name`/`crew_keeper` its people's.
pub fn hover_name(
    kind: PortKind,
    what: &str,
    name: &str,
    keeper: &str,
    crew_name: Option<&str>,
    crew_keeper: &str,
    lit: bool,
) -> Hover {
    let h = |title: &str, subs: Vec<String>, actions: &[PortRow]| Hover {
        title: title.to_string(),
        subs,
        actions: actions.to_vec(),
    };
    let lamp = if lit { text::LAMP_LIT } else { text::LAMP_DARK };
    if kind == PortKind::Lighthouse {
        return match what {
            "hatch" => h("The hatch", vec![text::HATCH.into()], &DOWN_ROWS),
            "lamp" => h("The beacon", vec![name.into(), lamp.into()], &[]),
            _ => h(
                name,
                vec![
                    format!("{}: {keeper}", LIGHTHOUSE_PLACE.keeper),
                    (if what == "door" { text::STAIR } else { lamp }).into(),
                ],
                &CLIMB_ROWS,
            ),
        };
    }
    match what {
        "crewmaster" | "crewsign" | "notices" => h(
            crew_name.unwrap_or(CREWHALL_PLACE.title),
            vec![format!("{}: {crew_keeper}", CREWHALL_PLACE.keeper), CREWHALL_PLACE.trade.into()],
            &CREW_ROWS,
        ),
        "recruit" => h("Sailor", vec![text::SAILOR.into()], &CREW_ROWS),
        "worker" => h("Shipwright", vec![text::WORKER.into(), name.into()], &[]),
        _ => h(name, vec![format!("{}: {keeper}", SHIPYARD_PLACE.keeper), SHIPYARD_PLACE.trade.into()], &SHIPYARD_ROWS),
    }
}

/// The shipmaster's window page a press opens: the crew's parts open the Crew Hall, else the lit row's page (the
/// first where none is lit).
pub fn shipyard_page(what: &str, verb: Option<&str>) -> &'static str {
    if matches!(what, "crewmaster" | "crewsign" | "notices" | "recruit") {
        return "crew";
    }
    verb.and_then(|v| SHIPYARD_ROWS.iter().find(|r| r.0 == v)).map_or("ships", |r| r.0)
}
