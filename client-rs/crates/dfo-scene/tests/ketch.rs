//! The skyship ketch's drawing against the JS (conformance/assets/ketch.mjs): every picture with its palette indices,
//! each recoloured from a made-up palette, the palette ramps, and every kit builder packed with its collider's soup.
//! Skips without the fixture.

use dfo_scene::ketch::art::{self, KetchArt, KT_ARCHIVE};
use dfo_scene::ketch::kit::{self, BoxOpts, CylOpts, Kit, PrismOpts, RailOpts, SectorOpts, StairOpts};
use dfo_scene::ketch::look::{meaning, pal, Ramp};
use dfo_scene::makers::meshkit::Model;
use serde_json::{json, Value};
use std::path::PathBuf;

fn fnv(bytes: &[u8]) -> String {
    let mut h: u32 = 0x811c9dc5;
    for &b in bytes {
        h = (h ^ b as u32).wrapping_mul(0x01000193);
    }
    format!("{h:08x}")
}
fn f32s(v: &[f32]) -> String {
    fnv(&v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>())
}
fn row(m: &Model) -> Value {
    json!({
        "positions": f32s(&m.positions),
        "normals": f32s(&m.normals),
        "uvs": f32s(&m.uvs),
        "indices": fnv(&m.indices.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>()),
        "subMeshes": m.sub_meshes.iter().map(|s| json!([s.tex[0], s.tex[1], s.start_index, s.primitive_count])).collect::<Vec<_>>(),
    })
}
fn fixture() -> Option<Value> {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/ketch.json");
    Some(serde_json::from_str(&std::fs::read_to_string(p).ok()?).expect("fixture is JSON"))
}
fn same(fx: &Value, path: &str, got: Value) {
    let want = fx.pointer(path).unwrap_or_else(|| panic!("fixture has no {path}"));
    assert_eq!(&got, want, "{path}");
}

/// ketch.mjs madePalette.
fn made_palette() -> Vec<u8> {
    (0..768).map(|j: usize| ((j / 3) * [7, 13, 29][j % 3] % 256) as u8).collect()
}

#[test]
fn the_palette_and_every_picture_are_the_js_ones() {
    let Some(fx) = fixture() else { return eprintln!("ketch: no fixture, skipped") };
    same(&fx, "/archive", json!(KT_ARCHIVE));
    let ramp = |r: Ramp| {
        let fallback: Vec<[u32; 3]> = r.fallback.iter().map(|c| c.map(|v| v as u32)).collect();
        json!({ "idx": r.idx, "fallback": fallback })
    };
    let ramps = [
        ("dwarven", pal::DWARVEN),
        ("rubbed", pal::RUBBED),
        ("glint", pal::GLINT),
        ("burnished", pal::BURNISHED),
        ("rust", pal::RUST),
        ("copper", pal::COPPER),
        ("verdigris", pal::VERDIGRIS),
        ("steel", pal::STEEL),
        ("stone", pal::STONE),
        ("aether", pal::AETHER),
        ("ember", pal::EMBER),
        ("lamp", pal::LAMP),
        ("gilt", pal::GILT),
        ("cloud", pal::CLOUD),
        ("cloudBlue", pal::CLOUD_BLUE),
        ("field", pal::FIELD),
        ("meadow", pal::MEADOW),
        ("soil", pal::SOIL),
        ("water", pal::WATER),
    ];
    let pals: serde_json::Map<String, Value> = ramps.into_iter().map(|(k, r)| (k.to_string(), ramp(r))).collect();
    same(&fx, "/pal", Value::Object(pals));
    let as_f64 = |v: &Value| -> Vec<Vec<f64>> {
        ["lamp", "lampBelow", "aether", "aetherTrue", "ember", "red", "beat"]
            .iter()
            .map(|k| v[k].as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect())
            .collect()
    };
    assert_eq!(
        as_f64(&fx["meaning"]),
        as_f64(&json!({ "lamp": meaning::LAMP, "lampBelow": meaning::LAMP_BELOW, "aether": meaning::AETHER,
            "aetherTrue": meaning::AETHER_TRUE, "ember": meaning::EMBER, "red": meaning::RED, "beat": meaning::BEAT })),
        "/meaning"
    );
    let all = art::ketch_art();
    let got: Vec<Value> = all
        .iter()
        .map(|(rec, a): &(u32, KetchArt)| {
            json!([rec, fnv(&a.albedo.rgba), fnv(&a.emission.rgba), fnv(&a.index), a.albedo.width, a.albedo.height])
        })
        .collect();
    same(&fx, "/art", json!(got));
    let palette = made_palette();
    let resolved: Vec<Value> = all
        .iter()
        .map(|(rec, a)| {
            let r = art::resolve_ketch_art(a, Some(&palette));
            json!([rec, fnv(&r.albedo.rgba), fnv(&r.emission.rgba)])
        })
        .collect();
    same(&fx, "/resolved", json!(resolved));
}

/// ketch.mjs kitSampler.
fn kit_sampler() -> Kit {
    let mut k = Kit::new(true);
    let (z, x1, y1) = ([0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
    let (u0, u1, u2) = ([0.0, 0.0], [1.0, 0.0], [0.0, 1.0]);
    k.tri(Some(1), z, x1, y1, u0, u1, u2, None, false);
    k.tri(Some(1), z, x1, y1, u0, u1, u2, Some([0.0, 0.0, 1.0]), true);
    k.tri(Some(1), z, x1, y1, u0, u1, u2, Some([0.0, 0.0, -1.0]), true);
    k.tri(None, [2.0, 0.0, 0.0], [3.0, 0.0, 0.0], [2.0, 1.0, 0.0], u0, u1, u2, None, true);
    k.quad(Some(2), z, [2.0, 0.0, 0.0], [2.0, 0.0, 3.0], [0.0, 0.0, 3.0], Some([0.0, 1.0, 0.0]), None, false);
    k.quad(Some(2), z, [0.0, 2.0, 0.0], [0.0, 2.0, 3.0], [0.0, 0.0, 3.0], None, None, true);
    let uv = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
    let (a, b, c, d) = ([5.0, 0.0, 1.0], [6.0, 0.0, 2.0], [6.0, 3.0, 2.0], [5.0, 3.0, 1.0]);
    k.quad(Some(2), a, b, c, d, Some([1.0, 0.0, -1.0]), Some(uv), true);
    let (a, b, c, d) = ([0.0, 1.0, 0.0], [1.0, 1.0, 0.0], [1.0, 2.0, 0.0], [0.0, 2.0, 0.0]);
    k.quad2(Some(3), a, b, c, d, [0.0, 0.0, 1.0], None, true);
    k.cuboid(Some(4), -1.0, 1.0, 0.0, 2.0, -0.5, 0.5, BoxOpts::default());
    let o =
        BoxOpts { skip: &["top", "nz"], inside: true, solid: true, recs: &[("px", 5), ("bottom", 6)], hit_skip: false };
    k.cuboid(Some(4), 3.0, 4.0, -1.0, 0.0, 2.0, 5.0, o);
    k.cuboid(
        Some(4),
        7.0,
        8.0,
        0.0,
        1.0,
        0.0,
        1.0,
        BoxOpts { skip: &["top"], solid: true, hit_skip: true, ..BoxOpts::default() },
    );
    k.prism(Some(7), &[[0.0, 0.0], [3.0, 0.5], [2.5, 2.0], [-0.5, 1.5]], -1.0, 2.0, PrismOpts::default());
    let o = PrismOpts { top: false, bottom: true, solid: true, top_rec: Some(8) };
    k.prism(Some(7), &[[5.0, 5.0], [5.0, 7.0], [8.0, 6.0]], 0.0, 2.0, o);
    k.prism(
        Some(7),
        &[[9.0, 9.0], [10.0, 9.0], [10.0, 10.0]],
        1.0,
        3.0,
        PrismOpts { top_rec: Some(8), ..PrismOpts::default() },
    );
    k.fan(Some(9), &[[0.0, 0.0], [1.0, 0.0], [1.5, 1.0], [0.5, 2.0], [-0.5, 1.0]], 4.0, [0.0, -1.0, 0.0], true);
    k.cyl(Some(10), 2.0, 3.0, 1.5, 0.0, 4.0, 16, CylOpts::default());
    let o = CylOpts { top: false, bottom: true, solid: true, cap_rec: Some(11), wrap: true, inside: true };
    k.cyl(Some(10), -2.0, 1.0, 0.7, -1.0, 1.0, 9, o);
    k.disc(Some(12), 0.0, 0.0, 2.0, 1.0, 24, SectorOpts::default());
    k.disc(
        Some(12),
        4.0,
        4.0,
        1.0,
        -1.0,
        7,
        SectorOpts { up: false, face_uv: true, solid: true, ..SectorOpts::default() },
    );
    k.sector(Some(13), 0.0, 0.0, 1.0, 3.0, 0.2, 2.1, 0.5, 12, SectorOpts::default());
    let o = SectorOpts { rim: 0.4, rim_rec: Some(14), ends: true, solid: true, ..SectorOpts::default() };
    k.sector(Some(13), 1.0, 2.0, 0.0, 2.0, -1.0, 1.0, 0.0, 5, o);
    let o = SectorOpts { rim: 0.3, inner: true, up: false, face_uv: true, ..SectorOpts::default() };
    k.sector(Some(13), 0.0, 0.0, 2.0, 4.0, 1.0, 4.0, 2.0, 6, o);
    k.pipe(Some(15), z, [3.0, 1.0, 2.0], 0.2, 8, false, false);
    k.pipe(Some(15), z, [0.0, 5.0, 0.0], 0.3, 6, true, true);
    k.cone(Some(16), [1.0, 0.0, 1.0], [1.0, 3.0, 1.5], 0.6, 8);
    k.cone(Some(16), [0.0, 2.0, 0.0], [4.0, 2.0, 0.0], 0.4, 5);
    let o = RailOpts { post_rec: Some(17), bar_rec: Some(18), ..RailOpts::default() };
    k.rail(&[[0.0, 0.0], [6.0, 0.0], [6.0, 5.5], [2.0, 8.0]], 1.0, o);
    let o = RailOpts {
        h: 1.4,
        pitch: 1.3,
        post: 0.1,
        solid: false,
        net: 3.5,
        net_rec: Some(19),
        post_rec: Some(17),
        bar_rec: Some(18),
    };
    k.rail(&[[10.0, 0.0], [13.0, 4.0]], 0.0, o);
    let holes = [[-1.0, 1.0, -1.0, 2.0], [2.0, 6.0, 0.0, 3.0], [-6.0, -4.0, 4.0, 7.0], [0.0, 0.5, 1.0, 1.5]];
    k.slab_with_holes(Some(20), -5.0, 5.0, -4.0, 6.0, 0.0, &holes, [0.0, 1.0, 0.0], false);
    k.slab_with_holes(Some(20), 0.0, 2.0, 0.0, 2.0, -3.0, &[], [0.0, -1.0, 0.0], true);
    k.stairs(Some(21), -1.0, 1.0, 0.0, 4.0, 0.0, 2.0, 5, StairOpts::default());
    let o = StairOpts { solid: true, riser_rec: Some(22), soffit_rec: Some(23) };
    k.stairs(Some(21), 2.0, 3.0, 4.0, 0.0, 1.0, -1.0, 3, o);
    k.stairs(
        Some(21),
        4.0,
        5.0,
        0.0,
        2.0,
        1.0,
        1.0,
        2,
        StairOpts { solid: false, riser_rec: Some(22), soffit_rec: None },
    );
    k
}

#[test]
fn every_kit_builder_is_the_js_builder() {
    let Some(fx) = fixture() else { return eprintln!("ketch: no fixture, skipped") };
    let k = kit_sampler();
    same(&fx, "/kit", row(&kit::pack_ketch(&k.f)));
    same(&fx, "/kit38", row(&kit::pack_ketch_faces(&k.f, 38)));
    same(&fx, "/hit", json!(f32s(&kit::pack_ketch_hit(k.hit.as_deref().unwrap()))));
}

/// The JS clock's answers at the recorded minutes.
struct Recorded(Vec<[f64; 3]>);
impl dfo_scene::ketch::atmos::Clock for Recorded {
    fn day_fraction(&self, minute: f64) -> f64 {
        self.0.iter().find(|r| r[0] == minute).expect("a recorded minute")[1]
    }
    fn daylight_scale(&self, minute: f64) -> f64 {
        self.0.iter().find(|r| r[0] == minute).expect("a recorded minute")[2]
    }
}

#[test]
fn the_light_by_the_hour_is_the_js_light() {
    use dfo_scene::ketch::atmos::{ketch_hour_light, Zone};
    let Some(fx) = fixture() else { return eprintln!("ketch: no fixture, skipped") };
    let clock = Recorded(serde_json::from_value(fx["atmos"]["clock"].clone()).unwrap());
    let mut all: Vec<f64> = Vec::new();
    for &[m, _, _] in &clock.0 {
        for zone in [Zone::Deck, Zone::Below, Zone::Cabin] {
            let l = ketch_hour_light(&clock, m, zone);
            let g = l.grade;
            all.extend(
                l.ambient.iter().chain(&l.tri_sky).chain(&l.tri_equator).chain(&l.tri_ground).chain(&l.sun_color),
            );
            all.push(l.sun_scale);
            all.extend(l.sun_dir);
            all.push(l.key_scale);
            all.extend(l.key_color);
            all.push(l.fog_density);
            all.extend(l.fog_color);
            all.push(l.lamps);
            all.extend([g.adapt_key, g.adapt_max, g.bloom, g.vignette, g.contrast, l.classic[0], l.classic[1]]);
        }
    }
    same(&fx, "/atmos/lights", json!(fnv(&all.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>())));
}

#[test]
fn the_moving_things_stand_as_the_js_has_them() {
    use dfo_scene::ketch::pose::*;
    let Some(fx) = fixture() else { return eprintln!("ketch: no fixture, skipped") };
    let p = &fx["pose"];
    let cyc = |k: &str| Cycle {
        cycle: p[k]["cycle"].as_f64().unwrap(),
        wu: p[k]["wu"].as_f64().unwrap(),
        sp: p[k]["sp"].as_f64().unwrap(),
    };
    let (hammer, steam, arcs) = (cyc("hammer"), cyc("steam"), cyc("arcs"));
    let pose = HammerPose::over(p["galleryY"].as_f64().unwrap());
    let phases: Vec<Vec<f64>> = serde_json::from_value(p["phases"].clone()).unwrap();
    let times: Vec<f64> = serde_json::from_value(p["times"].clone()).unwrap();
    let f64s = |v: &[f64]| fnv(&v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>());
    let heads: Vec<f64> = phases
        .iter()
        .flatten()
        .flat_map(|&ph| times.iter().map(move |&t| hammer_head_y(hammer, pose, ph, t)))
        .collect();
    same(&fx, "/pose/heads", json!(f64s(&heads)));
    let mut hz = Vec::new();
    for (kind, h) in [(Hazard::Steam, steam), (Hazard::Arc, arcs)] {
        for j in 0..3 {
            for &t in &times {
                let s = hazard_state(kind, h, j, t);
                hz.extend([s.live as u8 as f64, s.warn as u8 as f64, s.k, hazard_strike(kind, h, j, t)]);
            }
        }
    }
    same(&fx, "/pose/hazards", json!(f64s(&hz)));
    let sec: Vec<[f64; 3]> = serde_json::from_value(p["sec"].clone()).unwrap();
    let mut secs = Vec::new();
    let mut now = 0.0;
    while now <= 16000.0 {
        for k in [2.0, 3.0, 4.0] {
            let s = section_pose(k, &sec, now, 2500.0);
            secs.extend([s.solid as u8 as f64, s.dy, s.shake, s.hidden as u8 as f64]);
        }
        now += 125.0;
    }
    same(&fx, "/pose/sections", json!(f64s(&secs)));
}
