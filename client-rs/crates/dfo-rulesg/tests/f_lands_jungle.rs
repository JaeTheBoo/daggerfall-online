//! tamrielLands.js and jungleNature.js's rule half against the JS (conformance/rulesg/f_lands_jungle.mjs).
mod common;

use std::collections::HashMap;

use common::{check, f, num};
use serde_json::{json, Value};

use dfo_rulesg::jungle_nature::{
    canopy_site, canopy_species, eco_origin, jungle_stand_noise, jungle_tiles, jungle_whole, GladeField, JungleIn,
    JungleTiles, GLADE_LATTICE, JUNGLE, JUNGLE_COVER, JUNGLE_PALMS, TERRAIN_SIZE,
};
use dfo_rulesg::lands::{
    forest_quantile, land_ground_set, land_key_at, lands_nine, Frame, GroundSet, Land, LandFlora, LandGround, LandMat,
    LandProp, PropWhere, DEAD_TREES, LANDS,
};

/// cases.mjs mulberry32.
fn mulberry32(seed: u32) -> impl FnMut() -> f64 {
    let mut a = seed;
    move || {
        a = a.wrapping_add(0x6d2b79f5);
        let mut t = a;
        t = (t ^ (t >> 15)).wrapping_mul(t | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        f64::from(t ^ (t >> 14)) / 4294967296.0
    }
}

/// FNV-1a 32 over bytes, as the fixture hashes a typed array.
fn fnv(b: &[u8]) -> u32 {
    b.iter().fold(0x811c9dc5u32, |h, &c| (h ^ u32::from(c)).wrapping_mul(0x01000193))
}
fn fnv_f32(a: &[f32]) -> u32 {
    fnv(&a.iter().flat_map(|v| v.to_le_bytes()).collect::<Vec<u8>>())
}

fn n(x: f64) -> Value {
    num(x)
}

fn mat_json(m: &LandMat) -> Value {
    let mut o = json!({ "ramp": m.ramp });
    if let Some(fl) = m.fleck {
        o["fleck"] = json!({ "colors": fl.colors, "share": n(fl.share) });
    }
    o
}
fn ground_json(g: &LandGround) -> Value {
    let mut o = serde_json::Map::new();
    for (k, m) in [("grass", &g.grass), ("dirt", &g.dirt), ("stone", &g.stone)] {
        if let Some(m) = m {
            o.insert(k.into(), mat_json(m));
        }
    }
    if let Some(b) = g.base {
        o.insert("base".into(), json!(b));
    }
    Value::Object(o)
}
fn picks(ps: &[(u32, u32, f64)]) -> Value {
    Value::Array(ps.iter().map(|&(a, r, w)| json!([a, r, n(w)])).collect())
}
fn flora_json(fl: &LandFlora) -> Value {
    json!({ "woods": n(fl.woods), "treeRate": n(fl.tree_rate), "coverRate": n(fl.cover_rate),
            "trees": picks(fl.trees), "cover": picks(fl.cover) })
}
fn prop_json(p: &LandProp) -> Value {
    let at = match p.at {
        PropWhere::Woods => "woods",
        PropWhere::Plains => "plains",
        PropWhere::Wet => "wet",
        PropWhere::Any => "any",
    };
    let mut o = json!({ "kind": p.kind, "looks": p.looks, "rate": n(p.rate), "where": at });
    if let Some(pa) = p.patch {
        o["patch"] = n(pa);
    }
    o
}
fn land_json(l: &Land) -> Value {
    json!({
        "ground": l.ground.as_ref().map_or(Value::Null, ground_json),
        "blades": l.blades,
        "flora": l.flora.as_ref().map_or(Value::Null, flora_json),
        "props": l.props.iter().map(prop_json).collect::<Vec<_>>(),
        "lore": l.lore,
    })
}

/// The fixture's zone keys of the pixels a case reads, as a ZoneAt.
fn zones(v: &Value) -> HashMap<(i32, i32), Option<String>> {
    v.as_object()
        .unwrap()
        .iter()
        .map(|(k, z)| {
            let (x, y) = k.split_once(',').unwrap();
            ((x.parse().unwrap(), y.parse().unwrap()), z.as_str().map(String::from))
        })
        .collect()
}

fn nine_of(v: &Value) -> [f64; 9] {
    let a = v.as_array().unwrap();
    std::array::from_fn(|i| f(&a[i]))
}

fn tiles_json(t: &JungleTiles) -> Value {
    json!({
        "whole": t.whole, "share": fnv_f32(&t.share), "mine": fnv(&t.mine), "ground": fnv_f32(&t.ground),
        "g2": fnv_f32(&t.g2), "light": fnv_f32(&t.light), "glade": fnv_f32(&t.glade), "open": fnv_f32(&t.open),
        "foot": fnv(&t.foot),
    })
}

/// The fixture's heightmap, tilemap and paths from a seed (f_lands_jungle.mjs `ground`).
fn ground_of(seed: u32, rough: f64, tilt: f64) -> (Vec<f32>, Vec<u8>, Vec<u8>) {
    let (t, h) = (128usize, 129usize);
    let mut r = mulberry32(seed);
    let mut hm = vec![0f32; h * h];
    for i in 0..h {
        for j in 0..h {
            hm[i * h + j] = (0.03 + tilt * i as f64 + rough * r()) as f32;
        }
    }
    let mut tm = vec![0u8; t * t];
    for v in tm.iter_mut() {
        let u = r();
        let rec = if u < 0.02 {
            0
        } else if u < 0.08 {
            10 + (r() * 3.0).floor() as u8
        } else if u < 0.1 {
            4
        } else {
            1 + (r() * 3.0).floor() as u8
        };
        *v = rec | (((r() * 4.0).floor() as u8) << 6);
    }
    let paths = (0..t * t).map(|_| u8::from(r() < 0.05)).collect();
    (hm, tm, paths)
}

/// The tile pass, then the real graht-oaks over it as grahtHost's stand is made (dfo-scene graht_sites).
fn tile_case(a: &[Value]) -> Value {
    let (px, py) = (f(&a[0]) as i32, f(&a[1]) as i32);
    let nine = nine_of(&a[2]);
    let (seed, rough, tilt) = (f(&a[3]) as u32, f(&a[4]), f(&a[5]));
    let (canopy, with_paths, with_beach) = (a[6] == true, a[7] == true, a[8] == true);
    let (hm, tm, paths) = ground_of(seed, rough, tilt);
    let beach: Vec<f32> = hm.iter().enumerate().map(|(i, &v)| if i % 3 != 0 { v } else { 0.01 }).collect();
    let share_at = |x: f64, z: f64| {
        dfo_terrain::jungle::region::jungle_share(dfo_terrain::jungle::region::jungle_depth_at(px, py, &nine, x, z))
    };
    let tiles = jungle_tiles(&JungleIn {
        px,
        py,
        nine: &nine,
        canopy,
        heightmap: &hm,
        tilemap: &tm,
        beach: with_beach.then_some(&beach[..]),
        paths: with_paths.then_some(&paths[..]),
        share_at: &share_at,
        forest_cover: &dfo_terrain::floracover::forest_cover,
        cleared: &|_, _| false,
        pull: &|_, _| 0.0,
    });
    let graht: Vec<f32> = match (&tiles, canopy) {
        (Some(t), true) => {
            let trails = t.whole || dfo_terrain::jungle::trails::trails_reach(&nine);
            let canopy_at = |mx: f64, mz: f64| {
                dfo_scene::jungle::canopy::canopy_share(dfo_terrain::jungle::region::jungle_depth_at(
                    px, py, &nine, mx, mz,
                ))
            };
            dfo_scene::jungle::graht::graht_sites(&dfo_scene::jungle::graht::GrahtSites {
                ox: f64::from(px) * 128.0,
                oz: -f64::from(py) * 128.0,
                tiles: 128,
                tile_m: TERRAIN_SIZE / 128.0,
                share: &canopy_at,
                grows_on: &|ti| t.grows_on(ti),
                steep_at: &|ti| t.steep_at(ti),
                ground: &|mx, mz| dfo_terrain::nature::walk_ground_at(&hm, mx, mz),
                trail_ok: &|mx, mz, reach| !trails || dfo_terrain::jungle::trails::trail_clear(px, py, mx, mz, reach),
                draw: &|wx, wz, k| dfo_terrain::nature::tile_draw(wx as i32, wz as i32, k as i32),
            })
        }
        _ => Vec::new(),
    };
    json!({ "tiles": tiles.as_ref().map_or(Value::Null, tiles_json), "graht": fnv_f32(&graht), "trees": graht.len() })
}

#[test]
fn lands_and_jungle_match_the_js() {
    check("f_lands_jungle.json", 1400, |name, a| match name {
        "lands" => {
            Value::Object(LANDS.iter().map(|l| (l.key.to_string(), land_json(l))).collect::<serde_json::Map<_, _>>())
        }
        "deadTrees" => json!(DEAD_TREES),
        "forestQuantile" => n(forest_quantile(f(&a[0]))),
        "landKeyAt" | "landsNine" | "landGroundSet" => {
            let (x, y) = (f(&a[0]) as i32, f(&a[1]) as i32);
            let z = zones(&a[2]);
            let zone_at = |x: i32, y: i32| z.get(&(x, y)).and_then(|k| k.as_deref());
            match name {
                "landKeyAt" => json!(land_key_at(&zone_at, x, y)),
                "landsNine" => {
                    let fr = &a[3];
                    let frame = Frame { x0: f(&fr["x0"]), y0: f(&fr["y0"]), w: f(&fr["w"]), h: f(&fr["h"]) };
                    json!(lands_nine(&zone_at, &frame, x, y).map(|c| c.map(|c| c.key)))
                }
                _ => {
                    let snow = a[4] == true;
                    match land_ground_set(&zone_at, x, y, f(&a[3]) as u32, &|_| snow) {
                        GroundSet::Own => json!(f(&a[3])),
                        GroundSet::Lands { zone, archive } => json!(format!("lands:{zone}:{archive}")),
                    }
                }
            }
        }
        "jungle" => json!({
            "JUNGLE": {
                "cell": JUNGLE.cell, "canopy": n(JUNGLE.canopy),
                "glade": { "off": JUNGLE.glade_off, "edge": JUNGLE.glade_edge },
                "emergent": n(JUNGLE.emergent), "emergentScale": JUNGLE.emergent_scale,
                "canopyScale": JUNGLE.canopy_scale, "under": n(JUNGLE.under), "gapUnder": n(JUNGLE.gap_under),
                "underScale": JUNGLE.under_scale, "underClear": n(JUNGLE.under_clear), "crown": n(JUNGLE.crown),
                "palm": n(JUNGLE.palm), "cover": n(JUNGLE.cover), "gladeCover": n(JUNGLE.glade_cover),
                "coverClear": n(JUNGLE.cover_clear),
                "ground": { "1": n(JUNGLE.ground[0]), "2": n(JUNGLE.ground[1]), "3": n(JUNGLE.ground[2]) },
                "maxSteep": n(JUNGLE.max_steep), "floorSteep": n(JUNGLE.floor_steep),
                "stands": {
                    "octaves": JUNGLE.stands.iter().map(|o| json!({ "cell": n(o.cell), "weight": n(o.weight) })).collect::<Vec<_>>(),
                    "stretch": n(JUNGLE.stands_stretch), "salt": JUNGLE.stands_salt,
                },
                "inset": JUNGLE.inset, "underInset": JUNGLE.under_inset, "tileInset": JUNGLE.tile_inset,
                "base": JUNGLE.base,
                "grove": { "cell": n(JUNGLE.grove_cell), "floor": n(JUNGLE.grove_floor), "gain": n(JUNGLE.grove_gain), "salt": JUNGLE.grove_salt },
                "low": n(JUNGLE.low), "high": n(JUNGLE.high), "lowland": JUNGLE.lowland, "upland": JUNGLE.upland,
                "light": n(JUNGLE.light),
                "emergents": JUNGLE.emergents.iter().map(|&(s, w)| json!([s, n(w)])).collect::<Vec<_>>(),
                "young": JUNGLE.young.iter().map(|&(s, w)| json!([s, n(w)])).collect::<Vec<_>>(),
            },
            "palms": JUNGLE_PALMS, "cover": JUNGLE_COVER, "lattice": GLADE_LATTICE,
        }),
        "canopySite" => json!(canopy_site(f(&a[0]), f(&a[1]))),
        "jungleStandNoise" => n(jungle_stand_noise(eco_origin(f(&a[0]) as i32, f(&a[1]) as i32), f(&a[2]), f(&a[3]))),
        "canopySpecies" => json!(canopy_species(
            eco_origin(f(&a[0]) as i32, f(&a[1]) as i32),
            f(&a[2]),
            f(&a[3]),
            f(&a[4]),
            f(&a[5]),
            f(&a[6])
        )),
        "jungleWhole" => json!(jungle_whole(&nine_of(&a[0]))),
        "gladeField" => {
            let g = GladeField::new(f(&a[0]) as i32, f(&a[1]) as i32, &dfo_terrain::floracover::forest_cover);
            Value::Array(a[2].as_array().unwrap().iter().map(|p| n(g.at(f(&p[0]), f(&p[1])))).collect())
        }
        "jungleTiles" => tile_case(a),
        _ => panic!("unknown case {name}"),
    });
}
