//! The offline viewer's world scenes (`--scene <name>`): a place, and what the world frame's hosts show in it, for a
//! still picture of each kind of world frame without a server.

use std::path::Path;

use dfo_hosts::events::eg_look_draw::eg_to_dungeon;
use dfo_hosts::events::starfall::{SkyPhase, StarInSky};
use dfo_hosts::windfall_model::DebugMode;
use dfo_intent::{Place, Pose};
use dfo_render::TexKey;
use dfo_scene::build::{load_models, EYE_HEIGHT};
use dfo_scene::elite::atmos::eg_atmos_of;
use dfo_scene::elite::band_archive;
use dfo_scene::elite::band_art::eg_band_art;
use dfo_scene::elite::floors::{eg_floor_models, FloorSpec};
use dfo_scene::elite::ground::HallSpec;
use dfo_scene::elite::ruin::hall::{build_ruin_part, HallIn};
use dfo_scene::elite::ruin::spec::Spec;
use dfo_scene::rdb::Light;
use dfo_travel::clock::{date_to_classic_minutes, GameDate};
use serde_json::{json, Value};

use super::frame::{EliteCircle, FoeTells, Rocket, WorldScene};
use super::sections;
use super::telegraph::GateFloor;
use super::wind::WindDay;
use crate::places::{Kind, Loaded};
use crate::world::TextureData;

/// The names `--scene` takes.
pub const NAMES: [&str; 7] = ["town", "dungeon", "abyss", "sea", "elite", "wilds", "hour"];

/// A world pixel of open water in the Iliac Bay, and one of wild land past the towns.
// BAY-OWN: both pixels are the Bay's own sample spots for the offline viewer, not a bound on the world.
const SEA_PIXEL: (i32, i32) = (360, 310);
const WILDS_PIXEL: (i32, i32) = (300, 150);

/// The sea scene's boat: the mod's hull number (0 the dinghy).
const HULL: i64 = 2;

/// The place a scene stands in (None: the staged Elite Gate hall, which no place of the world names) and whether an
/// exterior stands on its pixel's ground.
pub fn place(name: &str) -> Option<(Option<Place>, bool)> {
    let exterior = |(px, py): (i32, i32)| Place::Exterior { px, py, region: String::new(), location: String::new() };
    let named = |r: &str, l: &str| (r.to_owned(), l.to_owned());
    Some(match name {
        "town" => {
            let (region, location) = named("Daggerfall", "Daggerfall");
            (
                Some(Place::Exterior {
                    px: dfo_intent::WORLD_PIXEL_SPAN,
                    py: dfo_intent::WORLD_PIXEL_SPAN,
                    region,
                    location,
                }),
                false,
            )
        }
        // the Abyss Dungeon's sample stands its end in the same dungeon (world/dungeon's sample word)
        "dungeon" | "abyss" => {
            let (region, location) = named("Daggerfall", "Privateer's Hold");
            let span = dfo_intent::WORLD_PIXEL_SPAN;
            (Some(Place::Dungeon { px: span, py: span, kind: 0, region, location }), false)
        }
        "sea" => (Some(exterior(SEA_PIXEL)), true),
        "wilds" => (Some(exterior(WILDS_PIXEL)), true),
        // the Shattered Hour, staged as the Elite hall is (hosts/dungeon/hour.rs)
        "elite" | "hour" => (None, false),
        _ => return None,
    })
}

/// What the scene's hosts show, `now_ms` the clock the frame starts at: a fallen star over the town, the Rocket and a
/// storm's test strike in the wilds, a strike over the sea, the Spire's circle in the hall, a foe's blow in the
/// dungeon.
pub fn stage(name: &str, eye: [f64; 3], now_ms: f64) -> WorldScene {
    let mut s = WorldScene::default();
    match name {
        "town" => {
            s.stars.push(StarInSky {
                phase: SkyPhase::Fallen,
                heart: [eye[0], eye[1] - EYE_HEIGHT, eye[2] + 18.0],
                omen_at: now_ms - 30_000.0,
                streak_at: now_ms - 20_000.0,
                fall_at: now_ms - 4000.0,
                bearing: 0.0,
                known: true,
                fade: 1.0,
                held: false,
            });
            s.gate = Some(sample_gate([eye[0], eye[1] - EYE_HEIGHT, eye[2] + 8.0]));
            sections::stage_town(&mut s.sections, eye);
        }
        "wilds" => {
            // the show's first frenzy, 80 s into its cycle
            s.rocket = Some(Rocket { at_ms: now_ms - 80_000.0, anchor: [eye[0], eye[2]] });
            s.bolt_test = 120.0;
            // an autumn day in the temperate woods, the mod's test mode set windy (`windfall windy`) and a gust asked
            // (`windfall gust`): the leaves blow
            let fall = GameDate { year: 405.0, month: 9.0, day: 12.0, hour: 14.0, minute: 0.0, second: 0.0 };
            s.wind = Some(WindDay {
                climate: 227,
                nature_archive: 302,
                map_pixel: WILDS_PIXEL,
                minutes: date_to_classic_minutes(&fall),
                mode: DebugMode::Windy,
                gust_test: true,
                heading: None,
            });
            sections::stage_wilds(&mut s.sections, eye);
        }
        "sea" => {
            s.bolt_test = 200.0;
            // The offline sample's foes (offline.rs: 1 the rat, 2 the orc, 3 the skeleton): the rat struck (its
            // health drops at `strike`), the orc an elite, the skeleton winding up a fire blow.
            let foe = |id| FoeTells { id, ..FoeTells::default() };
            s.foes = vec![
                FoeTells { health: Some(10.0), ..foe(1) },
                FoeTells { elite: true, ..foe(2) },
                FoeTells { glint: Some([1.0, 0.4, 0.1, 0.8]), ..foe(3) },
            ];
            // one of the mod's hulls, broadside on, 70 m ahead and right of the foes, at the feet's height, her deck
            // burning
            let at = [eye[0] - 20.0, eye[1] - EYE_HEIGHT, eye[2] + 70.0];
            sections::stage_sea(&mut s.sections, eye, at);
            s.boats = vec![super::boats::SeaBoat { hull: HULL, variant: 0, at, yaw: std::f64::consts::FRAC_PI_2 }];
        }
        "dungeon" => {
            // a foe's iron sweep on the floor five metres ahead, two-thirds wound up (foeTelegraph.js's mark)
            let made = dfo_actors::ai::foe_blows::make_blow(
                "sweep",
                [eye[0], eye[1] - EYE_HEIGHT, eye[2] + 5.0],
                0.0,
                0.0,
                None,
                "iron",
                None,
            );
            let held = dfo_actors::ai::foe_blows::Phase { t: 0.66, ..Default::default() };
            s.blows = made.map(|blow| super::telegraph::SceneBlow { blow, held: Some(held) }).into_iter().collect();
            // and the player's Volley falling on a disc four metres across, to the left
            let point = [eye[0] - 4.0, eye[1] - EYE_HEIGHT, eye[2] + 6.0];
            s.tech_act = Some(super::telegraph::TechAct::Rain { point, radius: 2.0, t: 1.0, until: 2.0 });
        }
        "elite" => s.elite = Some(sample_circle()),
        _ => {}
    }
    s
}

/// The Gate's first court with its frame at `centre` (the town has no arena: the frame stands before the eye), a
/// fire blow's disc wound up on it, three metres across its middle.
fn sample_gate(centre: [f64; 3]) -> GateFloor {
    use dfo_hosts::events::gate_telegraph::{pool, TelegraphShape};
    let disc = TelegraphShape {
        kind: dfo_render::gate_telegraph::kind::DISC,
        origin: [0.0, 0.0],
        yaw: 0.0,
        r: 3.0,
        half_arc: 0.0,
        body: 1.0,
        end: [0.0, 0.0],
        half_w: 0.0,
        r0: 0.0,
        r1: 0.0,
        points: vec![],
        n: 0.0,
        t: 0.7,
        flash: 0.0,
        alpha: 1.0,
        color: [1.0, 0.4, 0.1],
        edge: [1.0, 0.85, 0.5],
        run_s: 0.0,
        pool: pool::BLOW,
        court: 0,
        style: 1,
        since: 1.0,
        span: 1.0,
        after: -1.0,
    };
    GateFloor { centre, ..GateFloor::arena(vec![disc]) }
}

/// A blow lands on every staged foe with a health (the relay's next health row): its hit flash starts.
pub fn strike(s: &mut WorldScene) {
    for f in &mut s.foes {
        if let Some(h) = &mut f.health {
            *h -= 1.0;
        }
    }
}

/// Whether the scene presses the follow key once staged: in the wilds, off a path, it puts the junction map up.
pub fn presses_follow(name: &str) -> bool {
    name == "wilds"
}

/// One Court hall of the Spire's first band: a disc, its walk, an isle, a mist cave, a rail and a Gust's run.
fn sample_hall() -> Value {
    json!({
        "h": 3, "x0": 0, "seed": 7, "kind": "court",
        "discs": [{ "x": 0, "z": 0, "y": 0, "r": 14, "role": "court" }, { "x": 0, "z": 34, "r": 4, "y": 0, "role": "isle" }],
        "bands": [{ "x": 0, "z0": 14, "z1": 26, "y": 0, "halfW": 2.5, "role": "walk" }],
        "lanes": [{ "ax": 0, "az": 26, "bx": 0, "bz": 30, "hw": 1 }],
        "steps": [{ "kind": "rail", "x": 6, "y": 1, "z": 6, "w": 2, "d": 2, "amp": 3 },
                  { "kind": "gust", "x": 0, "y": 0, "z": 20, "w": 2, "d": 2, "span": 1 }],
        "hazards": [{ "kind": "mist", "z": 4, "y": -1, "phase": 0 }],
    })
}

/// The circle `--scene elite` stands in.
pub fn sample_circle() -> EliteCircle {
    let specs = vec![sample_hall()];
    let lamps = super::eg_lamps::eg_circle_lights(&specs);
    EliteCircle { seed: 7, c: 1.0, geo: 0, specs, lamps }
}

/// Where `--scene elite` starts: on the disc's near side, looking in along the walk.
pub fn elite_entry() -> Pose {
    let eye = eg_to_dungeon(&sample_hall(), 0.0, EYE_HEIGHT, -10.0).map(|v| v as f32);
    Pose { eye, yaw: 0.0, pitch: 0.0 }
}

/// The hall of `--scene elite`: the circle's ruin (dfo-scene's), lit by its band's air, the eye on the disc's near
/// side looking in.
pub fn elite_hall(arena2: &Path) -> Result<Loaded, String> {
    let circle = sample_circle();
    let mut models = Vec::new();
    for v in &circle.specs {
        let spec: Spec = serde_json::from_value(v.clone()).map_err(|e| format!("the sample hall: {e}"))?;
        models
            .push(build_ruin_part(&HallIn { spec: &spec, niches: vec![], along: None, route_len: None }, false).model);
        let ground: HallSpec =
            serde_json::from_value(v.clone()).map_err(|e| format!("the sample hall's ground: {e}"))?;
        let floors: FloorSpec =
            serde_json::from_value(v.clone()).map_err(|e| format!("the sample hall's floors: {e}"))?;
        models.extend(eg_floor_models(&ground, &floors, 0));
    }
    let atmos = eg_atmos_of(0);
    // The circle's lamps are the hall's own lights (src/world/eliteGates/egHall.js egLightsWith), EG_LAMP's range.
    let lights =
        (circle.lamps.iter()).map(|l| Light { pos: l.at, range: 14.0, color: l.color.map(|c| c as f32) }).collect();
    let built = load_models(arena2, models, elite_entry().eye, 0.0, lights, atmos.tri_equator.map(|v| v as f32))?;
    let mut loaded = Loaded::from_built(built, Kind::Dungeon);
    // The band's dress (src/world/eliteGates/egBandArt.js) under its own archive, each picture with its own light.
    let archive = band_archive(0) as u16;
    for (rec, art) in eg_band_art(0) {
        let key = TexKey::new(archive, rec as u16, 0);
        loaded.textures.retain(|t| t.key != key);
        let (width, height) = (art.albedo.width as u32, art.albedo.height as u32);
        let mut t = TextureData::plain(key, width, height, art.albedo.colors);
        t.glow = Some(art.emission.colors);
        loaded.textures.push(t);
    }
    Ok(loaded)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_scene_names_a_place_and_its_hosts() {
        for n in NAMES {
            let (p, _) = place(n).unwrap();
            assert_eq!(p.is_none(), n == "elite" || n == "hour");
        }
        assert!(place("moon").is_none());
        let eye = [0.0, 1.7, 0.0];
        assert_eq!(stage("town", eye, 1e6).stars.len(), 1);
        assert!(stage("wilds", eye, 1e6).rocket.is_some());
        assert!(stage("elite", eye, 1e6).elite.is_some());
        let d = stage("dungeon", eye, 1e6);
        assert_eq!((d.blows.len(), d.tech_act.is_some()), (1, true), "a foe's blow and the player's Volley");
        assert_eq!(WorldScene { blows: vec![], tech_act: None, ..d }, WorldScene::default());
    }

    #[test]
    fn the_sample_hall_is_a_spec_the_ruin_reads() {
        let s: Spec = serde_json::from_value(sample_hall()).unwrap();
        let part = build_ruin_part(&HallIn { spec: &s, niches: vec![], along: None, route_len: None }, false);
        assert!(!part.model.indices.is_empty(), "the ruin stands");
    }
}
