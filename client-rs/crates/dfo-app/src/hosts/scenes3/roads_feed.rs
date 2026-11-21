//! What the roads past the Bay are laid from, and one region's lay (src/scenes/tamrielRoadsHost.js `start` and
//! src/world/tamrielRoadsWorker.js `steps`): the ground (the Bay's WOODS.WLD with the continent round it, as
//! tamrielGround.js groundWoods composes it), the carved waters, the lattice over the continent's frame, the Arena
//! places that stand as towns and the pixels they hold, the capitals' spans, the crossings off the Bay's own network,
//! Cyrodiil's named roads and the Ghostfence's blocks. A region is laid by dfo-rulesr's `build_tamriel_region` (the
//! JS's tamrielRegionSteps drained) over the places the countryside rolls in its grid.
//!
//! The countryside's roll is the places bake's (dfo-scene `PlacesBake`), as every host past the Bay reads it.

use std::path::Path;

use dfo_assets::woods::WoodsFile;
use dfo_hosts::land::sweeps::Grid;
use dfo_rulesc::systems::travel::land_pieces::LandRuns;
use dfo_rulesr::road_network::{Px, MAP_H, MAP_W, ROAD_DIALS};
use dfo_rulesr::tamriel_roads::{
    build_tamriel_region, region_lattice, region_of, region_wanted, regions_by_nearness, Frame, Gate, Lattice, Place,
    RegionIn, WATER_BYTE,
};
use dfo_scene::places::{PlacesBake, CAPITALS};
use dfo_terrain::arena_roads::{arena_joins, join_layer, join_run_pixels, ArenaLayer, Join};
use dfo_terrain::continent::{Continent, GroundWoods};
use dfo_terrain::cyrodiil_roads::{cyrodiil_trunk_spec, plan_trunk_legs, Ring, TrunkGround};
use dfo_terrain::in_bay;
use dfo_terrain::tamriel_land::{Fit, PICTURE_H, PICTURE_W};
use dfo_terrain::tamriel_waters::Waters;

/// mapsFile.js LOCATION_TYPES.TownCity: a gate's and a crossing's node.
const TOWN_CITY: u32 = 0;
/// tamrielRoadsHost.js CYRODIIL_CAPITAL.
const CYRODIIL_CAPITAL: &str = "imperial-city";

/// A build's inputs, made once (the JS host's `start`), read by every region's lay on the worker's thread.
pub struct RoadsWorld {
    pub ground: GroundWoods<'static>,
    pub waters: Option<Waters<'static>>,
    pub lattice: Lattice,
    /// The countryside's rolled places, every pixel (the bake's).
    pub country: Vec<Place>,
    pub nodes: Vec<Place>,
    pub obstacles: Vec<Px>,
    pub gates: Vec<Gate>,
    pub held: Vec<Px>,
    pub trunks: Vec<[Px; 2]>,
    pub ghostfence: Vec<Px>,
    /// The crossings off the Bay's own network: their joins' layer comes first, the build's layer reset to it.
    pub joins: Vec<Join>,
}

/// What [`prepare`] answers: the world, the lattice's north-west pixel and the regions to lay, nearest `from` first.
pub struct Prepared {
    pub world: RoadsWorld,
    pub origin: [i32; 2],
    pub regions: Vec<[i32; 2]>,
}

/// tamrielFrame.js tamrielFrameInBay on the continent's fit.
pub fn frame_in_bay(fit: &Fit) -> Frame {
    Frame { x0: -fit.ox, y0: -fit.oy, w: PICTURE_W as f64 * fit.ppu, h: PICTURE_H as f64 * fit.ppu }
}

/// tamrielCapitals.js capitalSpanPixels over every standing capital.
pub fn capital_span_pixels(bake: &PlacesBake) -> Vec<Px> {
    let mut out = Vec::new();
    for (k, pin) in bake.capitals.iter().enumerate() {
        let (Some(pin), Some(cap)) = (pin, CAPITALS.get(k)) else { continue };
        let d = &cap.dims;
        for sy in 0..d.h {
            for sx in 0..d.w {
                out.push([pin.px + sx - d.mx, pin.py + sy - d.my]);
            }
        }
    }
    out
}

/// The inputs a build is laid from, read off the game's data, the continent's bake and the places bake (seconds: the
/// host asks it off the main thread). `from` the player's pixel (the Bay's middle when none).
pub fn prepare(arena2: &Path, from: Option<(i32, i32)>) -> Result<Prepared, String> {
    let bake = crate::places::places_bake().ok_or("no places bake")?;
    // shortcut: the ground lives as long as the client (it is made once, as the JS worker's `init` is); leaked so the
    // worker's thread reads it without a lifetime to carry.
    let continent: &'static Continent = Box::leak(Box::new(Continent::load_default()?));
    let bytes: &'static [u8] = Box::leak(dfo_scene::build::read_arena2(arena2, "WOODS.WLD")?.into_boxed_slice());
    let woods: &'static WoodsFile<'static> =
        Box::leak(Box::new(WoodsFile::new(bytes).map_err(|e| format!("WOODS.WLD: {e}"))?));
    let ground = GroundWoods { bay: woods, continent };
    let (ox, oy, ppu) = continent.fit;
    let fit = Fit { ox, oy, ppu };
    let height_at = |x: i32, y: i32| f64::from(ground.height_map_value(x, y));
    let templates = crate::places::place_templates(arena2);
    // the Arena places that stand: each with its template, a capital's pinned one under the capital
    let stood: Vec<_> = bake.arena.iter().filter(|p| templates.is_none_or(|t| t.arena_template(p).is_some())).collect();
    let towns = stood.iter().filter(|p| bake.capital_on(p.bx, p.by).is_none()).map(|p| (p.kind.as_str(), p.bx, p.by));
    let towns: Vec<(&str, f64, f64)> = towns.map(|(k, x, y)| (k, f64::from(x), f64::from(y))).collect();
    let towns = dfo_ruleso::arena_places::arena_road_towns(&towns).unwrap_or_default();
    let mut held: Vec<Px> = stood.iter().map(|p| [p.bx, p.by]).collect();
    let obstacles = capital_span_pixels(bake);
    // shortcut: the joins' land on the Bay is the ground's byte over the beach line (the JS asks the Bay's pixels
    // isWaterPixel by their climate); read MAPS.BSA's climate here when the crossings move off a shore.
    let joins = dfo_terrain::roads::RoadNet::load(&dfo_terrain::roads::default_dir())
        .map(|net| arena_joins(&net.roads, |x, y| height_at(x, y) > WATER_BYTE))
        .unwrap_or_default();
    held.extend(join_run_pixels(&joins).into_iter().map(|(x, y)| [x, y]));
    // Seam: the capitals' gates (tamrielCapitals.js capitalGates) read the capitals' gate sides and plan anchors,
    // which dfo-scene's CAPITALS table does not carry: no gate stands, so no road is routed to a capital's gate.
    let gates: Vec<Gate> = Vec::new();
    let mut nodes: Vec<Place> =
        towns.iter().map(|&(x, y, t)| Place { x: x as i32, y: y as i32, ty: t as u32 }).collect();
    nodes.extend(gates.iter().map(|g| Place { x: g.x, y: g.y, ty: TOWN_CITY }));
    nodes.extend(joins.iter().map(|j| Place { x: j.gate.0, y: j.gate.1, ty: TOWN_CITY }));
    let trunks = trunk_legs(bake, &stood, &obstacles, &fit, &height_at);
    let ghostfence = crate::hosts::exterior2::ghostfence::fence_of_bake()
        .map(|f| f.road_blocks().into_iter().map(|(x, y)| [x as i32, y as i32]).collect())
        .unwrap_or_default();
    let country = bake.country.iter().map(|(&(x, y), c)| Place { x, y, ty: c.kind }).collect();
    let lattice = region_lattice(&frame_in_bay(&fit));
    let (fx, fy) = from.unwrap_or((500, 250));
    let regions = regions_by_nearness(&lattice, &|r| region_wanted(r, &height_at), [f64::from(fx), f64::from(fy)]);
    let world = RoadsWorld {
        waters: Some(Waters::compile(fit, continent)),
        ground,
        lattice,
        country,
        nodes,
        obstacles,
        gates,
        held,
        trunks,
        ghostfence,
        joins,
    };
    Ok(Prepared { origin: [lattice.x0, lattice.y0], regions: regions.iter().map(|r| [r.i, r.j]).collect(), world })
}

/// tamrielRoadsHost.js cyrodiilTrunksFor, then the worker's planTrunkLegs on the build's ground: Cyrodiil's named
/// roads, each city by the pixel its place stands on, the Imperial City by its centre pixel and its span's half.
fn trunk_legs(
    bake: &PlacesBake,
    stood: &[&dfo_scene::places::ArenaPlace],
    obstacles: &[Px],
    fit: &Fit,
    height_at: &dyn Fn(i32, i32) -> f64,
) -> Vec<[Px; 2]> {
    let k = CAPITALS.iter().position(|c| c.key == CYRODIIL_CAPITAL);
    let ring = k.and_then(|k| bake.capitals[k].as_ref().map(|pin| (k, pin))).map(|(k, pin)| Ring {
        centre: [pin.px, pin.py],
        half: (CAPITALS[k].dims.w + 1) >> 1,
        // Seam: capitalGates (see `prepare`).
        gates: Vec::new(),
    });
    let city_at = |name: &str| stood.iter().find(|p| p.name == name).map(|p| [p.bx, p.by]);
    let picture_at = |x: f64, y: f64| {
        let (bx, by) = fit.picture_to_bay(x, y);
        [bx, by]
    };
    let spec = cyrodiil_trunk_spec(city_at, picture_at, ring.as_ref());
    let held: std::collections::HashSet<Px> = obstacles.iter().copied().collect();
    let wet = |x: i32, y: i32| !in_bay(x, y) && height_at(x, y) <= WATER_BYTE;
    let walkable = |x: i32, y: i32| !in_bay(x, y) && height_at(x, y) > WATER_BYTE && !held.contains(&[x, y]);
    plan_trunk_legs(spec.as_ref(), &TrunkGround { height_at, walkable: &walkable, wet: &wet })
}

/// One region laid (the worker's `steps`): its grid's places rolled, the build drained, its roads and tracks as a
/// layer (packArenaRoads with no join) and its core's land (EXACT-PIECES).
pub fn lay_region(w: &RoadsWorld, g: Grid) -> Result<(ArenaLayer, Option<LandRuns>), String> {
    let region = region_of(&w.lattice, g.region[0], g.region[1]);
    let (x1, y1) = (region.gx + MAP_W as i32, region.gy + MAP_H as i32);
    let places: Vec<Place> =
        w.country.iter().filter(|p| p.x >= region.gx && p.x < x1 && p.y >= region.gy && p.y < y1).copied().collect();
    let height_at = |x: i32, y: i32| f64::from(w.ground.height_map_value(x, y));
    let out = build_tamriel_region(&RegionIn {
        region,
        places: &places,
        nodes: &w.nodes,
        obstacles: &w.obstacles,
        gates: &w.gates,
        held: &w.held,
        height_at: &height_at,
        dials: ROAD_DIALS,
        trunks: &w.trunks,
        waters: w.waters.as_ref(),
        ghostfence: &w.ghostfence,
    });
    let mut layer = ArenaLayer::default();
    out.roads.iter().for_each(|(&k, &v)| layer.roads.set(k, v));
    out.tracks.iter().for_each(|(&k, &v)| layer.tracks.set(k, v));
    Ok((layer, Some(out.land)))
}

/// The crossings' layer a build starts from (tamrielRoadsHost.js `start`: joinLayer, the layer reset).
pub fn joins_layer(w: &RoadsWorld) -> ArenaLayer {
    join_layer(&w.joins)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_frame_and_the_spans_follow_the_fit_and_the_pins() {
        let f = frame_in_bay(&Fit { ox: 862.4, oy: 975.2, ppu: 18.0 });
        assert_eq!((f.x0, f.y0, f.w, f.h), (-862.4, -975.2, 5760.0, 3600.0));
        let l = region_lattice(&f);
        assert_eq!((l.x0, l.y0), (-863, -976));
        let bake = PlacesBake::from_json(
            r#"{"version":1,"capitals":[{"key":"imperial-city","px":2069,"py":658,"slices":[]}],"arena":[],"country":[]}"#,
        )
        .unwrap();
        let span = capital_span_pixels(&bake);
        assert_eq!(span.len(), 25 * 25);
        assert_eq!(span[0], [2069 - 12, 658 - 12], "past the Bay, the Imperial City's north-west slice");
    }

    /// The game's data, the continent's bake and the places bake on this machine: a region in Cyrodiil laid whole.
    #[test]
    fn a_region_past_the_bay_lays_its_roads() {
        let Some(arena2) = std::env::var_os("ARENA2_PATH").map(std::path::PathBuf::from) else {
            return eprintln!("skipped: no ARENA2_PATH");
        };
        let p = match prepare(&arena2, Some((2069, 700))) {
            Ok(p) => p,
            Err(e) => return eprintln!("skipped: {e}"),
        };
        assert!(p.world.nodes.len() > 50, "Arena's towns stand as nodes: {}", p.world.nodes.len());
        assert!(!p.world.obstacles.is_empty(), "the capitals' spans are routed round");
        let here = dfo_hosts::land::sweeps::region_at(p.origin, 2069, 700);
        assert_eq!(p.regions.first(), Some(&here), "the player's region first");
        let g = dfo_hosts::land::sweeps::region_grid(p.origin, here[0], here[1]);
        let (layer, land) = lay_region(&p.world, g).unwrap();
        assert!(land.is_some_and(|l| l.count > 0), "its core's land");
        let past = |b: &dfo_terrain::arena_roads::Bits| {
            b.keys.iter().map(|&k| dfo_terrain::arena_roads::beyond_pixel(k)).filter(|&(x, y)| !in_bay(x, y)).count()
        };
        assert!(past(&layer.roads) > 100, "roads past the Bay: {}", past(&layer.roads));
        assert!(layer.roads.keys.iter().all(|&k| {
            let (x, y) = dfo_terrain::arena_roads::beyond_pixel(k);
            x >= g.x0 && x < g.x1 && y >= g.y0 && y < g.y1
        }));
    }
}
