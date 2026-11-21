//! tamrielRoads.js and roadNetwork.js against the JS (conformance/dfo-rulesr/a_roads.mjs).
mod common;

use common::{check, f, num};
use serde_json::{json, Map, Value};

use dfo_rulesc::systems::travel::land_pieces::LandRuns;
use dfo_rulesr::road_network::{build_road_network, NetIn, NetLoc, NetStats, PairEnd, ROAD_DIALS};
use dfo_rulesr::tamriel_roads::{
    build_tamriel_region, region_at, region_has_land, region_land, region_lattice, region_of, region_wanted,
    regions_by_nearness, Frame, Gate, Lattice, Place, Region, RegionIn,
};

/// cases.mjs fnvInts.
fn fnv(list: impl IntoIterator<Item = i64>) -> u32 {
    list.into_iter().fold(2166136261u32, |h, v| (h ^ (v as u32)).wrapping_mul(16777619))
}
/// cases.mjs groundOf.
fn ground_of(seed: u32) -> impl Fn(i32, i32) -> f64 {
    let hash = move |ix: i64, iy: i64| {
        let mut h = (ix as i32 as u32).wrapping_mul(0x27d4eb2d) ^ (iy as i32 as u32).wrapping_mul(0x165667b1) ^ seed;
        h = (h ^ (h >> 15)).wrapping_mul(0x2c1b3c6d);
        h = (h ^ (h >> 12)).wrapping_mul(0x297a2d39);
        f64::from(h ^ (h >> 15)) / 4294967296.0
    };
    let field = move |x: f64, y: f64, cell: f64| {
        let (fx, fy) = (x / cell, y / cell);
        let (ix, iy) = (fx.floor(), fy.floor());
        let (tx, ty) = (fx - ix, fy - iy);
        let (sx, sy) = (tx * tx * (3.0 - 2.0 * tx), ty * ty * (3.0 - 2.0 * ty));
        let (ix, iy) = (ix as i64, iy as i64);
        let (a, b, c, d) = (hash(ix, iy), hash(ix + 1, iy), hash(ix, iy + 1), hash(ix + 1, iy + 1));
        a + (b - a) * sx + (c - a) * sy + (a - b - c + d) * sx * sy
    };
    move |x, y| {
        let (x, y) = (f64::from(x), f64::from(y));
        (-40.0 + 160.0 * field(x, y, 40.0) + 50.0 * field(x, y, 9.0)).floor().clamp(0.0, 255.0)
    }
}

const FRAME: Frame = Frame { x0: -862.4, y0: -975.2, w: 6000.5, h: 3750.25 };

fn region_json(r: &Region) -> Value {
    json!({ "i": r.i, "j": r.j, "core": { "x0": r.core[0], "y0": r.core[1], "x1": r.core[2], "y1": r.core[3] },
        "gx": r.gx, "gy": r.gy })
}
fn land_json(l: &LandRuns) -> Value {
    json!({ "w": l.w, "h": l.h, "count": l.count,
        "rows": fnv(l.row_start.iter().map(|&v| i64::from(v))), "len": fnv(l.run_len.iter().map(|&v| i64::from(v))),
        "label": fnv(l.run_label.iter().map(|&v| i64::from(v))), "ring": fnv(l.ring.iter().map(|&v| i64::from(v))) })
}
fn end_json(e: &PairEnd) -> Value {
    let mut o = Map::new();
    o.insert("x".into(), json!(e.x));
    o.insert("y".into(), json!(e.y));
    if let Some(r) = e.region {
        o.insert("region".into(), num(r));
    }
    o.insert("name".into(), e.name.as_ref().map_or(Value::Null, |n| json!(n)));
    Value::Object(o)
}
fn stats_json(s: &NetStats, extra: &[(&str, Value)]) -> Value {
    let mut o = json!({
        "roadNodes": s.road_nodes, "trackNodes": s.track_nodes, "roadEdges": s.road_edges, "trackEdges": s.track_edges,
        "unrouted": s.unrouted,
        "unroutedPairs": s.unrouted_pairs.iter().map(|p| json!([end_json(&p[0]), end_json(&p[1])])).collect::<Vec<_>>(),
        "islands": s.islands, "trackLinks": s.track_links,
    });
    if let Some(n) = s.trunk_legs {
        o["trunkLegs"] = json!(n);
    }
    if let Some(p) = &s.trunk_path {
        o["trunkPath"] = json!(p);
    }
    for (k, v) in extra {
        o[*k] = v.clone();
    }
    o
}
fn px(v: &Value) -> [i32; 2] {
    if let Some(a) = v.as_array() {
        [f(&a[0]) as i32, f(&a[1]) as i32]
    } else {
        [f(&v["x"]) as i32, f(&v["y"]) as i32]
    }
}
fn places(v: &Value) -> Vec<Place> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|p| Place { x: f(&p["x"]) as i32, y: f(&p["y"]) as i32, ty: f(&p["type"]) as u32 })
        .collect()
}
fn pxs(v: &Value) -> Vec<[i32; 2]> {
    v.as_array().unwrap().iter().map(px).collect()
}

fn region_case(a: &[Value], lat: &Lattice) -> Value {
    let (seed, i, j) = (f(&a[0]) as u32, f(&a[1]) as i32, f(&a[2]) as i32);
    let o = &a[3];
    let g = ground_of(seed);
    let gates: Vec<Gate> = o["gates"]
        .as_array()
        .unwrap()
        .iter()
        .map(|q| Gate { x: f(&q["x"]) as i32, y: f(&q["y"]) as i32, into: px(&q["into"]) })
        .collect();
    let trunks: Vec<[[i32; 2]; 2]> = o["trunks"].as_array().unwrap().iter().map(|l| [px(&l[0]), px(&l[1])]).collect();
    let out = build_tamriel_region(&RegionIn {
        region: region_of(lat, i, j),
        places: &places(&o["places"]),
        nodes: &places(&o["nodes"]),
        obstacles: &pxs(&o["obstacles"]),
        gates: &gates,
        held: &pxs(&o["held"]),
        height_at: &g,
        dials: ROAD_DIALS,
        trunks: &trunks,
        waters: None,
        ghostfence: &pxs(&o["gf"]),
    });
    let ent = |m: &indexmap::IndexMap<i64, u8>| json!({ "n": m.len(), "h": fnv(m.iter().flat_map(|(&k, &v)| [k, i64::from(v)])) });
    json!({
        "roads": ent(&out.roads), "tracks": ent(&out.tracks), "land": land_json(&out.land),
        "places": { "n": out.places.len(), "h": fnv(out.places.iter().flat_map(|p| [p.x as i64, p.y as i64, p.ty as i64])) },
        "stats": stats_json(&out.stats, &[("places", json!(out.places_laid)), ("obstacles", json!(out.obstacles)),
            ("gated", json!(out.gated)), ("linked", json!(out.linked))]),
    })
}

fn bay_case(a: &[Value]) -> Value {
    let g = ground_of(f(&a[0]) as u32);
    let locations: Vec<NetLoc> = a[1]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| NetLoc {
            x: f(&l["x"]) as i32,
            y: f(&l["y"]) as i32,
            ty: f(&l["type"]) as u32,
            region: Some(f(&l["region"])),
            name: l["name"].as_str().map(str::to_string),
        })
        .collect();
    let sea = |x: i32, y: i32| g(x, y) <= 5.0;
    let net = build_road_network(&NetIn {
        locations: &locations,
        height_at: &g,
        is_water: &sea,
        dials: ROAD_DIALS,
        owns: None,
        obstacles: &[[10, 10]],
        terrain: None,
        trunks: None,
    });
    json!({
        "roads": fnv(net.roads.iter().map(|&v| i64::from(v))), "tracks": fnv(net.tracks.iter().map(|&v| i64::from(v))),
        "roadN": net.roads.iter().filter(|&&b| b != 0).count(), "stats": stats_json(&net.stats, &[]),
    })
}

#[test]
fn roads_match_the_js() {
    let lat = region_lattice(&FRAME);
    check("a_roads.json", 220, |name, a| match name {
        "regionLattice" => json!({ "x0": lat.x0, "y0": lat.y0, "cols": lat.cols, "rows": lat.rows }),
        "regionOf" => region_json(&region_of(&lat, f(&a[0]) as i32, f(&a[1]) as i32)),
        "regionAt" => json!(region_at(&lat, f(&a[0]), f(&a[1]))),
        "regionHas" => {
            let g = ground_of(f(&a[0]) as u32);
            let r = region_of(&lat, f(&a[1]) as i32, f(&a[2]) as i32);
            json!({ "has": region_has_land(&r, &g), "wanted": region_wanted(&r, &g) })
        }
        "regionsByNearness" => {
            let g = ground_of(f(&a[0]) as u32);
            let rs = regions_by_nearness(&lat, &|r| region_has_land(r, &g), [f(&a[1]), f(&a[2])]);
            json!(rs.iter().map(|r| [r.i, r.j]).collect::<Vec<_>>())
        }
        "regionLand" => {
            land_json(&region_land(&region_of(&lat, f(&a[1]) as i32, f(&a[2]) as i32), &ground_of(f(&a[0]) as u32)))
        }
        "region" => region_case(a, &lat),
        "bay" => bay_case(a),
        _ => panic!("unknown case {name}"),
    });
}
