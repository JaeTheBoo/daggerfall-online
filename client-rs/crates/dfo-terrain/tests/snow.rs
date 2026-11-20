//! Dynamic Snow against the JS (conformance/assets/snow.mjs): the laws' answers and masks, and SnowfallRuntime's
//! trace over the same stub world, in the Bay and past it. Passes empty when the fixture has not been written.

use std::cell::Cell;
use std::rc::Rc;

use dfo_terrain::snow::ground::{snow_global_of, snow_ground_height, snow_ground_normal, SnowGround};
use dfo_terrain::snow::law::*;
use dfo_terrain::snow::runtime::*;
use dfo_terrain::snow::ToGlobal;
use serde_json::Value;

const SIZE: f64 = 819.2;

fn fnv(bytes: &[u8]) -> String {
    let mut h: u32 = 0x811c9dc5;
    for &b in bytes {
        h = (h ^ b as u32).wrapping_mul(0x01000193);
    }
    format!("{h:08x}")
}
fn f32s(v: &[f32]) -> String {
    fnv(&v.iter().flat_map(|f| f.to_le_bytes()).collect::<Vec<_>>())
}
fn f64s(v: &[f64]) -> String {
    fnv(&v.iter().flat_map(|f| f.to_le_bytes()).collect::<Vec<_>>())
}
fn f(x: f64) -> f64 {
    x as f32 as f64
}

fn fixture() -> Option<Value> {
    let p = concat!(env!("CARGO_MANIFEST_DIR"), "/../../conformance/fixtures/assets/snow.json");
    let text = std::fs::read_to_string(p).ok()?;
    Some(serde_json::from_str(&text).unwrap())
}

fn made_masks() -> Vec<Vec<u8>> {
    (0..3i64)
        .map(|a| {
            (0..SNOW_MASK_BYTES as i64)
                .map(|i| {
                    let r = i >> 12;
                    if r % 5 == a {
                        255
                    } else {
                        (((i * 37 + r * 101 + a * 59) ^ ((i >> 6) * 13)) & 255) as u8
                    }
                })
                .collect()
        })
        .collect()
}

fn reader(pairs: &Value) -> impl Fn(&str) -> SettingValue + '_ {
    move |k| {
        let hit = pairs.as_array().unwrap().iter().find(|p| p[0].as_str() == Some(k));
        match hit.map(|p| &p[1]) {
            Some(Value::Bool(b)) => SettingValue::Bool(*b),
            Some(Value::Number(n)) => SettingValue::Num(n.as_f64().unwrap()),
            Some(Value::String(s)) => SettingValue::Str(s.clone()),
            _ => SettingValue::Missing,
        }
    }
}

fn settings_row(s: &SnowSettings) -> Vec<f64> {
    let b = |v: bool| v as i32 as f64;
    vec![
        b(s.enabled),
        s.activation_override as f64,
        s.debug_snow_depth_override,
        s.settlement_minimum_depth,
        s.settlement_maximum_depth,
        s.wilderness_minimum_depth,
        s.wilderness_maximum_depth,
        s.snowfall_depth_step,
        s.snowfall_depth_hours,
        s.melt_depth_step,
        s.melt_depth_hours,
        s.settlement_boundary_feather,
        b(s.location_loader_integration),
        s.location_loader_maximum_depth,
        s.location_loader_boundary_feather,
        b(s.basic_roads_integration),
        s.path_maximum_depth,
        s.path_boundary_feather,
        b(s.road_berms_enabled),
        s.road_berm_rise,
        s.road_berm_width,
        s.snow_radius,
        s.mesh_resolution as f64,
        s.mask_resolution as f64,
        s.recenter_distance,
        s.max_snow_slope,
        s.texture_world_size,
        s.compression_darkening,
        s.track_impression_strength,
        s.impression_shoulder_width,
        s.player_track_width,
        s.player_remaining_snow,
        s.player_stamp_spacing,
        b(s.npc_tracks_enabled),
        s.npc_track_width,
        s.npc_remaining_snow,
        s.npc_stamp_spacing,
        s.passive_refill_hours,
        s.snowfall_refill_hours,
        b(s.streamed_blanket_prototype),
        b(s.distant_tracks_enabled),
    ]
}

// ---- the stub world (snow.mjs stubWorld) ----

struct Made {
    tiles: Vec<u8>,
    roads: i32,
    rc: i32,
    paths: i32,
    pc: i32,
    rect: TileRect,
}

fn made_tile_map(mx: i32, my: i32) -> Made {
    let rect = TileRect { x_min: 40, x_max: 56, y_min: 40, y_max: 56 };
    let roads = 0x11 | ((mx + my) & 0x44);
    let paths = 0x28;
    let (rc, pc) = (road_corners(roads, roads), road_corners(paths, paths));
    let mut tiles = vec![0u8; 16384];
    for y in 0..128 {
        for x in 0..128 {
            let v = x * 31 + y * 17 + mx * 7 + my * 11;
            let mut tile = ((v % 46) << 2) | ((v >> 3) & 3);
            let r = predict_road_tile(x, y, roads, rc, 2, true, &rect);
            let p = predict_road_tile(x, y, paths, pc, 3, false, &rect);
            if r >= 0 {
                tile = r & 255;
            } else if p >= 0 {
                tile = p & 255;
            }
            tiles[(y * 128 + x) as usize] = tile as u8;
        }
    }
    Made { tiles, roads, rc, paths, pc, rect }
}

fn height_at(mx: i32, lx: f64, lz: f64) -> f64 {
    20.0 + (mx & 7) as f64 + 0.02 * lx + 0.015 * lz + 0.00001 * lx * lz - 0.00002 * lx * lx
}

struct StubTile {
    mx: i32,
    my: i32,
    mx0: i32,
    my0: i32,
    tiles: Vec<u8>,
    roads: Option<Rc<BasicRoadsTerrain>>,
}

impl SnowTile for StubTile {
    fn map_x(&self) -> i32 {
        self.mx
    }
    fn map_y(&self) -> i32 {
        self.my
    }
    fn size(&self) -> f64 {
        SIZE
    }
    fn tile_map(&self) -> &[u8] {
        &self.tiles
    }
    fn winter_archive(&self) -> i32 {
        [103, 303, 403][(self.mx + self.my).rem_euclid(3) as usize]
    }
    fn origin(&self) -> [f64; 3] {
        [(self.mx - self.mx0) as f64 * SIZE, 0.0, (self.my0 - self.my) as f64 * SIZE]
    }
    fn height(&self, lx: f64, lz: f64) -> f64 {
        height_at(self.mx, lx, lz)
    }
    fn normal(&self, lx: f64, lz: f64) -> [f64; 3] {
        let dx = 0.02 + 0.00001 * lz - 0.00004 * lx;
        let dz = 0.015 + 0.00001 * lx;
        let l = (dx * dx + 1.0 + dz * dz).sqrt();
        [-dx / l, 1.0 / l, -dz / l]
    }
    fn roads(&self) -> Option<Rc<BasicRoadsTerrain>> {
        self.roads.clone()
    }
}

struct StubWorld {
    mx0: i32,
    my0: i32,
    order: Vec<Tile>,
    town: Rect,
}

fn stub_world(mx0: i32, my0: i32, beyond: bool) -> StubWorld {
    let mut grid = Vec::new();
    for dy in -1..=1 {
        for dx in -1..=1 {
            let (mx, my) = (mx0 + dx, my0 + dy);
            let made = made_tile_map(mx, my);
            let mut roads = None;
            if dx == 0 || dy == 0 {
                let mut authored = vec![0u8; 16384];
                for z in 44..52 {
                    for x in 44..52 {
                        authored[z * 128 + x] = 1;
                    }
                }
                let kind_at: Option<RoadKindAt> = if beyond {
                    Some(Box::new(|x, z, tile| if tile >> 2 == 46 || (x + z) % 3 == 0 { 1 } else { 2 }))
                } else {
                    None
                };
                let net = RoadNet {
                    roads: made.roads,
                    road_corners: made.rc,
                    paths: made.paths,
                    path_corners: made.pc,
                    kind_at,
                };
                roads =
                    Some(Rc::new(BasicRoadsTerrain::new(mx, my, &made.tiles, &authored, &net, &made.rect).unwrap()));
            }
            let t: Tile = Rc::new(StubTile { mx, my, mx0, my0, tiles: made.tiles, roads });
            grid.push(((dx, dy), t));
        }
    }
    let at = |dx: i32, dy: i32| grid.iter().find(|(k, _)| *k == (dx, dy)).unwrap().1.clone();
    let mut order = vec![at(0, 0)];
    for dy in -1..=1 {
        for dx in -1..=1 {
            if dx != 0 || dy != 0 {
                order.push(at(dx, dy));
            }
        }
    }
    let town = Rect {
        min_x: mx0 as f64 * SIZE + 300.0,
        min_z: (499 - my0) as f64 * SIZE + 380.0,
        max_x: mx0 as f64 * SIZE + 520.0,
        max_z: (499 - my0) as f64 * SIZE + 600.0,
    };
    StubWorld { mx0, my0, order, town }
}

impl StubWorld {
    fn tile_at(&self, px: i32, py: i32) -> Option<Tile> {
        self.order.iter().find(|t| t.map_x() == px && t.map_y() == py).cloned()
    }
}
impl ToGlobal for StubWorld {
    fn to_global(&self, x: f64, z: f64) -> [f64; 2] {
        snow_global_of(self.mx0, self.my0, 0.0, 0.0, SIZE, x, z)
    }
}
impl SnowWorld for StubWorld {
    fn terrain_at(&self, x: f64, z: f64) -> Option<Tile> {
        self.tile_at(self.mx0 + (x / SIZE).floor() as i32, self.my0 - (z / SIZE).floor() as i32)
    }
    fn terrains_near(&self, _ring: i32) -> Vec<Tile> {
        self.order.clone()
    }
    fn terrains_in(&self, min_x: f64, min_z: f64, max_x: f64, max_z: f64) -> Vec<Tile> {
        let mut out = Vec::new();
        let (y0, y1) = (499 - (max_z / SIZE).floor() as i32, 499 - (min_z / SIZE).floor() as i32);
        for py in y0..=y1 {
            for px in (min_x / SIZE).floor() as i32..=(max_x / SIZE).floor() as i32 {
                out.extend(self.tile_at(px, py));
            }
        }
        out
    }
    fn settlements(&self, min_x: f64, min_z: f64, max_x: f64, max_z: f64) -> Vec<Rect> {
        let t = self.town;
        if t.max_x < min_x || t.min_x > max_x || t.max_z < min_z || t.min_z > max_z {
            vec![]
        } else {
            vec![t]
        }
    }
}

// ---- the runtime's trace ----

fn frame_of(i: usize, mx0: i32, corpse: &CorpseRef) -> SnowFrameIn {
    let fi = i as f64;
    let (x, z) = (409.6 + 0.25 * fi, 300.0 + 0.1 * fi);
    let levitating = (100..110).contains(&i);
    let player = SnowPlayer { x, y: height_at(mx0, x, z), z, grounded: !levitating, swimming: false, levitating };
    SnowFrameIn {
        now: fi * 0.05,
        inside: (200..205).contains(&i),
        player: Some(player),
        raw_player: Some(player),
        winter: true,
        desert: false,
        snowing: (150..250).contains(&i),
        game_seconds: 1e8 + fi * 30.0,
        npcs: vec![
            SnowNpc {
                id: 7,
                x: x + 5.0,
                z: z - 3.0 + 0.05 * fi,
                active: true,
                grounded: true,
                radius: 0.5,
                citizen: false,
            },
            SnowNpc {
                id: 9,
                x: x - 8.0 + 0.1 * fi,
                z: z + 6.0,
                active: i < 260,
                grounded: false,
                radius: 0.0,
                citizen: true,
            },
        ],
        corpses: vec![corpse.clone()],
    }
}

fn uniforms_of(u: &SnowUniforms, out: &mut Vec<f64>) {
    out.extend(u.origin);
    for a in [u.depths, u.limits, u.dyn_map, u.dyn_texel, u.stat_map, u.far_map.unwrap_or([-1.0; 4])] {
        out.extend(a);
    }
    for a in [u.flags, u.radius, u.inner, u.outer] {
        out.extend(a);
    }
    out.extend([u.boundary_fade, u.darkening]);
}

fn settings_on(fx: &Value) -> Rc<SnowSettings> {
    Rc::new(snowfall_settings(&reader(&fx["laws"]["settingsOn"])))
}

fn check_trace(fx: &Value, key: &str, mx0: i32, my0: i32, beyond: bool) {
    let want = &fx[key];
    let world = Rc::new(stub_world(mx0, my0, beyond));
    let coverage = Rc::new(SnowCoverage::new(&made_masks()).unwrap());
    let settings = settings_on(fx);
    let mut rt = SnowfallRuntime::with_budget(
        world.clone(),
        coverage.clone(),
        settings.clone(),
        f64::INFINITY,
        Box::new(|| 0.0),
    );
    let [gx, gz] = world.to_global(420.0, 310.0);
    let alive = Rc::new(Cell::new(true));
    let corpse = CorpseRef { id: Some(3), x: gx, z: gz, alive: alive.clone() };
    let snaps = want["snaps"].as_array().unwrap();
    let mut s = 0;
    for i in 0..300 {
        let f = frame_of(i, mx0, &corpse);
        if i == 120 {
            let p = f.player.unwrap();
            let [hx, hz] = world.to_global(p.x + 2.0, p.z + 1.0);
            rt.enemy_died(&CorpseRef { id: Some(11), x: hx, z: hz, alive: Rc::new(Cell::new(true)) });
        }
        if i == 180 {
            alive.set(false);
        }
        let v = rt.frame(&f);
        if i % 25 != 24 {
            continue;
        }
        let w = &snaps[s];
        s += 1;
        let at = format!("{key} frame {i}");
        let vis: Vec<u64> = [v.local, v.mid, v.blanket, v.far].iter().map(|&b| b as u64).collect();
        assert_eq!(
            vis,
            w["visible"].as_array().unwrap().iter().map(|x| x.as_u64().unwrap()).collect::<Vec<_>>(),
            "{at}"
        );
        let l = &rt.local;
        let local: String = [f32s(&l.pos), f32s(&l.nrm), fnv(&l.dynamic), fnv(&l.statics), fnv(&l.context)].concat();
        assert_eq!(local, w["local"].as_str().unwrap(), "{at} local");
        let ls = [
            l.center[0],
            l.center[1],
            l.dyn_center[0],
            l.dyn_center[1],
            l.stat_center[0],
            l.stat_center[1],
            l.base_y,
            l.mesh_cursor as f64,
            l.stat_cursor as f64,
            l.pending.len() as f64,
        ];
        assert_eq!(f64s(&ls), w["localState"].as_str().unwrap(), "{at} localState");
        let m = &rt.mid;
        let mid: String = [
            f32s(&m.pos),
            f32s(&m.nrm),
            f32s(&m.ctx_a),
            f32s(&m.ctx_b),
            f32s(&m.ctx_c),
            f32s(&m.heights),
            f32s(&m.bnrm),
            fnv(&m.statics),
            fnv(&m.context),
            fnv(&m.history),
        ]
        .concat();
        assert_eq!(mid, w["mid"].as_str().unwrap(), "{at} mid");
        let ms = [
            m.center[0],
            m.center[1],
            m.local_center[0],
            m.local_center[1],
            m.base_y,
            m.mesh_cursor as f64,
            m.static_cursor as f64,
            m.completed as f64,
            m.cancelled as f64,
        ];
        assert_eq!(f64s(&ms), w["midState"].as_str().unwrap(), "{at} midState");
        let fm = &rt.far;
        assert_eq!(fnv(&fm.pixels), w["far"].as_str().unwrap(), "{at} far");
        let fs = [fm.center[0], fm.center[1], fm.rebuilds as f64, fm.last_changed as f64];
        assert_eq!(f64s(&fs), w["farState"].as_str().unwrap(), "{at} farState");
        let overlays: Vec<String> = rt
            .blanket
            .overlays
            .iter()
            .filter_map(|(t, o)| {
                let o = o.borrow();
                o.ready.then(|| {
                    format!(
                        "{},{}:{}{}{}{}{}",
                        t.map_x(),
                        t.map_y(),
                        f32s(&o.pos),
                        f32s(&o.nrm),
                        f32s(&o.ctx),
                        fnv(&o.statics),
                        f64s(&[o.min_y as f64, o.max_y as f64])
                    )
                })
            })
            .collect();
        let want_ov: Vec<&str> = w["overlays"].as_array().unwrap().iter().map(|x| x.as_str().unwrap()).collect();
        assert_eq!(overlays, want_ov, "{at} overlays");
        assert_eq!(rt.tracks.count() as u64, w["tracks"].as_u64().unwrap(), "{at} tracks");
        let mut u = Vec::new();
        let mut d = SnowUniforms::default();
        rt.depth_uniforms(&mut d);
        uniforms_of(&d, &mut u);
        let mut lu = SnowUniforms::default();
        rt.local_uniforms(&mut lu);
        uniforms_of(&lu, &mut u);
        let mut mu = SnowUniforms::default();
        rt.mid_uniforms(&mut mu);
        uniforms_of(&mu, &mut u);
        u.push(rt.blanket_rise());
        assert_eq!(f64s(&u), w["uniforms"].as_str().unwrap(), "{at} uniforms");
        let extra = StatusExtra {
            terrain: Some(status_terrain_line(226, w["season"].as_i64().unwrap() as i32)),
            ambient: [0.25, 0.5, 0.125],
            surface: true,
            uploads: i as u64,
            roads: None,
        };
        assert_eq!(rt.status(Some(&f), &extra), w["status"].as_str().unwrap(), "{at} status");
    }
    assert_eq!(s, snaps.len());

    // the save: the cells counted as the JS's, and the JS's own packed record read back
    let save = &want["save"];
    let mut data = SnowSaveData::default();
    rt.write_save_data(&mut data);
    assert_eq!(data.tracks.cell_count, save["cellCount"].as_f64(), "{key} cellCount");
    let p = &data.snowpack;
    let pack = [
        p.snowpack_format_version.unwrap(),
        p.settlement_depth.unwrap(),
        p.wilderness_depth.unwrap(),
        p.phase_progress_seconds.unwrap(),
        p.phase_was_snowing.unwrap() as i32 as f64,
    ];
    assert_eq!(f64s(&pack), save["snowpack"].as_str().unwrap(), "{key} snowpack record");
    let js = SnowSaveData {
        tracks: TrackRecord {
            format_version: save["formatVersion"].as_f64(),
            cell_count: save["cellCount"].as_f64(),
            packed_cells: save["packedCells"].as_str().map(String::from),
        },
        snowpack: data.snowpack.clone(),
    };
    let mut rt2 = SnowfallRuntime::with_budget(world, coverage, settings, f64::INFINITY, Box::new(|| 0.0));
    assert_eq!(rt2.restore_save_data(Some(&js), 1e8), save["ok"].as_bool().unwrap(), "{key} restore");
    assert_eq!(rt2.tracks.count() as u64, save["count"].as_u64().unwrap(), "{key} restored count");
    assert_eq!(rt2.tracks.raw_cells(), rt.tracks.raw_cells(), "{key} restored cells");
}

#[test]
fn runtime_in_the_bay() {
    let Some(fx) = fixture() else { return };
    check_trace(&fx, "bay", 100, 200, false);
}

#[test]
fn runtime_past_the_bay() {
    let Some(fx) = fixture() else { return };
    check_trace(&fx, "beyond", 1300, -40, true);
}

// ---- the laws on their own ----

struct Shift;
impl ToGlobal for Shift {
    fn to_global(&self, x: f64, z: f64) -> [f64; 2] {
        [x + 100000.25, z + 350000.5]
    }
}

#[test]
fn laws_match_the_js() {
    let Some(fx) = fixture() else { return };
    let w = &fx["laws"];
    let masks = made_masks();
    let want_masks: Vec<&str> = fx["masks"].as_array().unwrap().iter().map(|x| x.as_str().unwrap()).collect();
    assert_eq!(masks.iter().map(|m| fnv(m)).collect::<Vec<_>>(), want_masks);

    let none = Value::Array(vec![]);
    for (k, pairs) in [&none, &w["settingsOn"], &w["settingsOdd"]].into_iter().enumerate() {
        let s = snowfall_settings(&reader(pairs));
        assert_eq!(f64s(&settings_row(&s)), w["settings"][k].as_str().unwrap(), "settings {k}");
    }
    let s = snowfall_settings(&reader(&w["settingsOn"]));

    let mut sp = SnowpackState::default();
    sp.configure(&s, false);
    sp.reset_clock(0.0);
    let mut pack = Vec::new();
    for i in 0..400 {
        let changed = sp.advance(i as f64 * 900.0, i % 150 < 120, i % 97 == 0, i % 40 < 18);
        pack.extend([changed as i32 as f64, sp.settlement_depth, sp.wilderness_depth, sp.phase_progress_seconds]);
    }
    assert_eq!(f64s(&pack), w["snowpack"].as_str().unwrap(), "snowpack");
    let mut rec = SnowpackRecord::default();
    sp.write(&mut rec);
    let r = [
        rec.snowpack_format_version.unwrap(),
        rec.settlement_depth.unwrap(),
        rec.wilderness_depth.unwrap(),
        rec.phase_progress_seconds.unwrap(),
        rec.phase_was_snowing.unwrap() as i32 as f64,
    ];
    assert_eq!(f64s(&r), w["snowpackRecord"].as_str().unwrap(), "snowpack record");

    let mut depths = Vec::new();
    for r in (0..256).step_by(15) {
        for g in (0..256).step_by(51) {
            for b in (0..256).step_by(85) {
                for a in (0..256).step_by(85) {
                    let c = context_of(r as u8, g as u8, b as u8, a as u8);
                    depths.push(resolve_snow_depth(&c, f(0.6), f(0.3), f(0.15), &s));
                }
            }
        }
    }
    assert_eq!(f64s(&depths), w["depths"].as_str().unwrap(), "depths");

    let cov = SnowCoverage::new(&masks).unwrap();
    let (mut samples, mut roads) = (Vec::new(), Vec::new());
    for archive in [103, 303, 403, 302] {
        for tile in (0..256).step_by(3) {
            for k in 0..9 {
                let (u, v) = (f(k as f64 * 0.117 + 0.01), f(1.0 - k as f64 * 0.093));
                samples.push(cov.sample(archive, tile as u8, u, v).unwrap_or(-1.0));
                roads.push(cov.road_distance(archive, tile as u8, u, v));
            }
        }
    }
    assert_eq!(f64s(&samples), w["coverage"].as_str().unwrap(), "coverage");
    assert_eq!(f64s(&roads), w["roadDistance"].as_str().unwrap(), "road distance");
    for (k, a) in [103, 303, 403].into_iter().enumerate() {
        assert_eq!(fnv(cov.full_by_tile(a).unwrap()), w["full"][k].as_str().unwrap(), "full {a}");
    }

    let (mut stat, mut mult) = (vec![0u8; 800], Vec::new());
    for i in 0..200 {
        let m = static_snow_multiplier(f(i as f64 / 199.0), i as f64 * 0.45, 55.0);
        mult.push(m);
        encode_static_snow(m, f(((i * 7) % 200) as f64 / 199.0), &mut stat[i * 4..i * 4 + 4]);
    }
    assert_eq!(fnv(&stat), w["statics"].as_str().unwrap(), "statics");
    assert_eq!(f64s(&mult), w["multipliers"].as_str().unwrap(), "multipliers");
    let snaps = [snap_to_grid(13.37, -7.21, 0.5, 0.1, -0.2), snap_to_grid(-1000.26, 2000.74, 10.0, 3.0, 4.0)].concat();
    assert_eq!(f64s(&snaps), w["snaps"].as_str().unwrap(), "snaps");

    let res = 128;
    let mut m = full_snow_mask(res);
    let mut tr = Vec::new();
    for k in 0..40i32 {
        let (sx, sz) = (((k * 7) % 21 - 10) as f64, ((k * 11) % 21 - 10) as f64);
        let (ex, ez) = (15.0 - k as f64 * 0.6, -12.0 + k as f64 * 0.5);
        let rem = f(0.18 + k as f64 * 0.01);
        tr.push(rasterize_track(&mut m, res, -32.0, -32.0, 0.5, 0.35, (sx, sz), (ex, ez), f(0.7), rem, None) as u64);
    }
    let want_tr: Vec<u64> = w["trackChanged"].as_array().unwrap().iter().map(|x| x.as_u64().unwrap()).collect();
    assert_eq!(tr, want_tr, "track changes");
    assert_eq!(fnv(&m), w["trackMask"].as_str().unwrap(), "track mask");
    let mut scratch = full_snow_mask(res);
    let scrolled = scroll_mask(&m, &mut scratch, res, 7, -5).then(|| fnv(&scratch));
    assert_eq!(scrolled.as_deref(), w["scrolled"].as_str(), "scroll");
    let mut ramp = m.clone();
    snow_contact_ramp(&mut ramp, res, res, 2.5);
    assert_eq!(fnv(&ramp), w["ramp"].as_str().unwrap(), "contact ramp");
    let mut cm = full_snow_mask(res);
    let hollows =
        [rasterize_corpse(&mut cm, res, 3.3, -4.1, 1.5, 0.4), rasterize_corpse(&mut cm, res, 3.3, -4.1, 1.5, 0.9)];
    let want_h: Vec<bool> = w["corpse"].as_array().unwrap().iter().map(|x| x.as_bool().unwrap()).collect();
    assert_eq!(hollows.to_vec(), want_h, "corpse");
    assert_eq!(fnv(&cm), w["corpseMask"].as_str().unwrap(), "corpse mask");

    let mut field = PersistentTrackField::default();
    for k in 0..300i32 {
        let x = ((k * 13) % 40) as f64 * 0.37 - 7.0;
        let z = ((k * 17) % 50) as f64 * 0.29 - 7.0;
        let e = (x + 0.9 - (k % 3) as f64 * 0.6, z + 0.4);
        field.stamp_segment(&Shift, (x, z), e, f(0.7), f(0.2 + (k % 5) as f64 * 0.1));
    }
    let mut fm = full_snow_mask(256);
    assert_eq!(field.count() as u64, w["fieldCount"].as_u64().unwrap(), "field count");
    let applied = field.apply_to_mask(&Shift, &mut fm, 256, (1.5, -2.25), 128.0, [0, -1, 0, -1]);
    assert_eq!(applied as u64, w["fieldApplied"].as_u64().unwrap(), "field applied");
    assert_eq!(fnv(&fm), w["fieldMask"].as_str().unwrap(), "field mask");
    field.refill(9);
    assert_eq!(field.count() as u64, w["fieldAfterRefill"].as_u64().unwrap(), "field refill");
    let jr = &w["fieldRecord"];
    let mut ours = TrackRecord::default();
    field.write_save_data(&mut ours);
    assert_eq!(ours.cell_count, jr["CellCount"].as_f64(), "field record count");
    let js = TrackRecord {
        format_version: jr["FormatVersion"].as_f64(),
        cell_count: jr["CellCount"].as_f64(),
        packed_cells: jr["PackedCells"].as_str().map(String::from),
    };
    for rec in [&js, &ours] {
        let mut back = PersistentTrackField::default();
        assert_eq!(back.restore_save_data(Some(rec)), w["fieldRestored"].as_bool().unwrap(), "field restore");
        let mut fm2 = full_snow_mask(256);
        back.apply_to_mask(&Shift, &mut fm2, 256, (1.5, -2.25), 128.0, [0, -1, 0, -1]);
        assert_eq!(fnv(&fm2), w["fieldRestoredMask"].as_str().unwrap(), "field restored mask");
        assert_eq!(back.raw_cells(), field.raw_cells(), "field restored cells");
    }

    let mut wts = Vec::new();
    for k in -20..60 {
        wts.extend([outside_weight(k as f64 * 0.25, 8.0), outside_weight(k as f64 * 0.25, 0.0)]);
    }
    let rects = [
        Rect { min_x: 0.0, min_z: 0.0, max_x: 10.0, max_z: 20.0 },
        Rect { min_x: 15.0, min_z: -5.0, max_x: 25.0, max_z: 5.0 },
    ];
    let mut x = -12.0;
    while x < 40.0 {
        let mut z = -12.0;
        while z < 30.0 {
            wts.push(rect_weight(&rects, x, z, 6.0));
            z += 1.5;
        }
        x += 1.5;
    }
    assert_eq!(fnv(&wts), w["weights"].as_str().unwrap(), "weights");
    let mut pe = Vec::new();
    for tile in (0..256).step_by(5) {
        for k in 0..11 {
            pe.push(path_edge_distance(tile as u8, f(k as f64 / 10.0), f(1.0 - k as f64 / 13.0)));
        }
    }
    assert_eq!(f64s(&pe), w["pathEdge"].as_str().unwrap(), "path edge");
    let rect = TileRect { x_min: 50, x_max: 70, y_min: 60, y_max: 80 };
    for (k, (flags, ground, road)) in
        [(0xff, 2, true), (0x55, 3, false), (0x0a, 0, true), (0xa0, 1, false)].into_iter().enumerate()
    {
        let corners = road_corners(flags, flags ^ 0x41);
        let mut p = Vec::with_capacity(16384 * 4);
        for y in 0..128 {
            for x in 0..128 {
                p.extend(predict_road_tile(x, y, flags, corners, ground, road, &rect).to_le_bytes());
            }
        }
        assert_eq!(fnv(&p), w["predict"][k].as_str().unwrap(), "predict {k}");
    }
    for (key, mx, my, beyond) in [("roadsBay", 100, 200, false), ("roadsBeyond", 1300, -40, true)] {
        let world = stub_world(mx, my, beyond);
        let r = world.terrain_at(10.0, 10.0).unwrap().roads().unwrap();
        let mut sp2 = Vec::new();
        for k in 0..400 {
            let x = 20.0 + k as f64 * 0.23;
            let z = 30.0 + ((k * 37) % 70) as f64 * 0.9;
            sp2.extend([r.sample_path(x, z, 6.4, 1.0), r.sample_berm(x, z, 6.4, 2.0, 303, &cov)]);
        }
        let wr = &w[key];
        assert_eq!(fnv(&r.kinds), wr["kinds"].as_str().unwrap(), "{key} kinds");
        assert_eq!(r.road_tiles as u64, wr["roads"].as_u64().unwrap(), "{key} road tiles");
        assert_eq!(r.path_tiles as u64, wr["paths"].as_u64().unwrap(), "{key} path tiles");
        assert_eq!(fnv(&sp2), wr["samples"].as_str().unwrap(), "{key} samples");
    }

    let mut samples129 = vec![0f32; 129 * 129];
    for x in 0..129 {
        for z in 0..129 {
            let (xf, zf) = (x as f64, z as f64);
            samples129[x * 129 + z] = (0.1 + 0.001 * xf + 0.0005 * zf + 0.00001 * xf * zf) as f32;
        }
    }
    let mut normals = vec![0f32; 129 * 129 * 3];
    for i in 0..129 * 129 {
        normals[i * 3] = (0.1 + (i % 7) as f64 * 0.01) as f32;
        normals[i * 3 + 1] = 0.9;
        normals[i * 3 + 2] = (-0.05 + (i % 11) as f64 * 0.005) as f32;
    }
    let mut g = Vec::new();
    for stride in [1usize, 2, 4] {
        let n = (128 / stride + 1).pow(2);
        let bed: Vec<f32> = (0..n).map(|i| ((i % 13) as f64 * 0.07) as f32).collect();
        let p = SnowGround {
            samples: samples129.clone(),
            stride,
            ground_normals: Some(normals.clone()),
            bed_depths: (stride == 2).then_some(bed),
            deep_waters: None,
        };
        for k in 0..60 {
            let (lx, lz) = (k as f64 * 13.7 - 5.0, 819.0 - k as f64 * 11.3);
            g.push(snow_ground_height(&p, true, lx, lz));
            g.extend(snow_ground_normal(&p, lx, lz));
        }
    }
    assert_eq!(f64s(&g), w["ground"].as_str().unwrap(), "ground");
}
