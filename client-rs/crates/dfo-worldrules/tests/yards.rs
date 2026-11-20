//! world/merchantYards/merchantYardSites.js against the JS: conformance/fixtures/wrules/yards.json.

mod common;

use common::{check, f, num};
use dfo_worldrules::yards::{self as y, SiteLaw, YardGround, YardMeasures, YardSite};
use serde_json::{json, Value};

fn bits(v: &Value) -> Option<Vec<u8>> {
    v.as_str().map(|s| s.bytes().map(|b| u8::from(b == b'1')).collect())
}

fn bit_text(a: &[u8]) -> String {
    a.iter().map(|&v| if v != 0 { '1' } else { '0' }).collect()
}

fn digest<T: Copy + Into<i64>>(a: &[T]) -> u32 {
    a.iter().fold(0u32, |h, &v| h.wrapping_mul(31).wrapping_add(v.into() as i32 as u32))
}

fn boxes(v: &Value) -> Vec<Vec<f64>> {
    v.as_array().map_or(Vec::new(), |a| {
        a.iter().map(|b| b.as_array().unwrap().iter().map(|x| x.as_f64().unwrap_or(f64::NAN)).collect()).collect()
    })
}

fn site_json(s: &YardSite) -> Value {
    json!({ "kind": s.kind, "turn": s.turn, "yaw": s.yaw, "x": s.x, "z": s.z, "gx": s.gx, "gy": s.gy, "nx": s.nx, "nz": s.nz })
}

fn sites_json(list: &[YardSite]) -> Value {
    Value::Array(list.iter().map(site_json).collect())
}

fn site_of(v: &Value) -> YardSite {
    let i = |k: &str| f(&v[k]) as i64;
    YardSite {
        kind: v["kind"].as_str().unwrap_or("").into(),
        turn: v.get("turn").map_or(0, |t| f(t) as usize),
        yaw: v.get("yaw").map_or(0.0, f),
        x: v.get("x").map_or(0.0, f),
        z: v.get("z").map_or(0.0, f),
        gx: i("gx"),
        gy: i("gy"),
        nx: i("nx"),
        nz: i("nz"),
    }
}

fn law(i: usize, kind: &str) -> SiteLaw {
    let d = SiteLaw::of(kind);
    match i {
        1 => SiteLaw { edge: true, by_exit: true, ..d },
        2 => SiteLaw { edge: true, garden: true, square: true, ..d },
        _ => d,
    }
}

fn town(t: &Value) -> Value {
    let (w, h) = (f(&t["W"]) as usize, f(&t["H"]) as usize);
    let weights: Vec<f64> = t["weights"]
        .as_str()
        .unwrap()
        .bytes()
        .map(|b| match b {
            b'r' => 15.0,
            b'0' => 0.0,
            b'n' => -1.0,
            _ => 1.0,
        })
        .collect();
    let m = &t["measures"];
    let measures = YardMeasures {
        buildings: boxes(&m["buildings"]),
        props: boxes(&m["props"]),
        flats: boxes(&m["flats"]),
        closed_blocks: boxes(&m["closedBlocks"]).iter().map(|b| [b[0], b[1]]).collect(),
        keep: boxes(&m["keep"]),
    };
    let g = y::yard_ground(w, h, &|x, yy| weights[yy * w + x], &measures);
    let l = &t["layers"];
    let make = || YardGround {
        shut: bits(&l["shut"]),
        street: bits(&l["street"]),
        town: bits(&l["town"]),
        edge_land: bits(&l["edgeLand"]),
        garden: bits(&l["garden"]),
        square: bits(&l["square"]),
        ..g.clone()
    };
    let mut out = serde_json::Map::new();
    out.insert("ground".into(), json!({ "blocked": bit_text(&g.blocked), "road": bit_text(&g.road) }));
    let mut site = Vec::new();
    for kind in ["stable", "transport", "carpenter"] {
        for i in 0..3 {
            site.push(y::yard_site(&mut make(), kind, law(i, kind)).map_or(Value::Null, |s| site_json(&s)));
        }
    }
    out.insert("site".into(), Value::Array(site));
    out.insert("exit".into(), json!(digest(y::exit_field(&mut make()))));
    let mut g1 = make();
    let both = y::yard_sites_on(&mut g1);
    let crafts = y::craft_yard_sites_on(&mut g1);
    out.insert(
        "on".into(),
        json!({ "both": sites_json(&both), "crafts": sites_json(&crafts), "blocked": digest(&g1.blocked) }),
    );
    let mut g2 = make();
    let wall = f(&t["wall"]) as usize;
    for yy in 0..h {
        for x in 0..wall.min(w) {
            g2.blocked[yy * w + x] = 1;
        }
    }
    let gained: Option<Vec<u8>> =
        t["gained"].as_bool().unwrap().then(|| (0..w * h).map(|i| u8::from(i % w < 2)).collect());
    let ports: Vec<YardSite> = t["ports"].as_array().unwrap().iter().map(site_of).collect();
    let all: Vec<YardSite> = both.iter().chain(&crafts).cloned().collect();
    out.insert("fits".into(), json!(all.iter().map(|s| y::site_fits(&g2, s, gained.as_deref())).collect::<Vec<_>>()));
    let kept = y::kept_sites(&mut g2, &all, &ports, gained.as_deref());
    out.insert("kept".into(), json!({ "sites": sites_json(&kept), "blocked": digest(&g2.blocked) }));
    let fixed: Vec<YardSite> = t["fixed"].as_array().unwrap().iter().map(site_of).collect();
    out.insert("fixed".into(), sites_json(&y::yard_sites_on(&mut YardGround { fixed: Some(fixed), ..make() })));
    let mut grid: Vec<u8> = (0..w * h).map(|i| u8::from(i % 7 != 0)).collect();
    let mut carve = both.clone();
    carve.push(site_of(&t["extra"]));
    let n = y::carve_yards(&mut grid, w, h, &carve);
    out.insert("carve".into(), json!({ "n": n, "grid": digest(&grid) }));
    Value::Object(out)
}

#[test]
fn yards_match_js() {
    check("yards.json", 30, |name, a| match name {
        "yardSpans" => json!(y::yard_spans(a[0].as_str().unwrap(), f(&a[1]) as usize)),
        "frontStrip" => {
            json!(y::front_strip(f(&a[0]) as i64, f(&a[1]) as i64, f(&a[2]) as i64, f(&a[3]) as i64, f(&a[4]) as usize))
        }
        "fieldRect" => {
            let s = &a[0];
            let n = s.get("noise").map_or(f64::NAN, f);
            let at = [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 10.0, 2.0, -30.0, 1.0];
            json!(y::field_rect(f(&s["rangeX"]), f(&s["rangeZ"]), n, &at).map(num))
        }
        "town" => town(&a[0]),
        _ => panic!("unknown case {name}"),
    });
}
