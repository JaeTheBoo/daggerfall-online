//! tamrielBiomes.js against the JS (conformance/rulesg/g_biomes.mjs): the table, the wander, the stood seeds, the
//! hearts, biomeAtPicture, the stamp and the cache, and tamrielBiomeAt over the whole map, on the authored land and on
//! a trace made from the authored rings with the shipped relief laid on it.
mod common;

use std::cell::RefCell;
use std::collections::HashMap;
use std::path::PathBuf;

use common::{check, f, num};
use serde_json::{json, Value};

use dfo_rulesg::biomes::{
    ash_country, authored_province_at, hearts_anchor, wander_point, AuthoredLand, Biome, BiomeLand, Biomes, Fit, Peaks,
    BIOMES, BIOMES_VERSION, BIOME_CACHE_MAX, BIOME_WANDER, CITY_GROUND, PEAKS_LIFT, PEAKS_SEEK, RED_MOUNTAIN,
    SEED_SNAP,
};
use dfo_terrain::tamriel_land::{LandLaw, Trace, PROVINCE_OF_ID};
use dfo_terrain::tamriel_relief::{peaks_line, Relief};

/// The made trace of g_biomes.mjs, read through dfo-terrain's smooth law and relief (the canal is none: the fixture
/// says so).
struct TraceLand {
    law: LandLaw,
    relief: Relief,
    fit: Fit,
    lines: HashMap<&'static str, u32>,
    summits: RefCell<HashMap<String, Option<[f64; 2]>>>,
}

impl TraceLand {
    fn new(fit: Fit) -> TraceLand {
        let (w, h) = (320usize, 200usize);
        let (mut land, mut province) = (vec![0u8; w * h], vec![0u8; w * h]);
        for y in 0..h {
            for x in 0..w {
                if let Some(p) = authored_province_at(x as f64 + 0.5, y as f64 + 0.5) {
                    land[y * w + x] = 1;
                    province[y * w + x] = PROVINCE_OF_ID.iter().position(|k| *k == p).unwrap() as u8;
                }
            }
        }
        let trace = Trace { w, h, land, province };
        let data = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../src/world/tamriel/tamrielReliefData.js");
        let data = std::fs::read_to_string(data).unwrap();
        let cells = data.split("cells: '").nth(1).unwrap().split('\'').next().unwrap();
        let relief = Relief::load(&trace, 640, 400, 2, cells).expect("the relief lays on the made trace");
        let law = LandLaw::new(&trace);
        let tfit = dfo_terrain::tamriel_land::Fit { ox: fit.ox, oy: fit.oy, ppu: fit.ppu };
        let lines = relief.peaks_lines(&tfit, |x, y| law.province_key_at(x, y));
        TraceLand { law, relief, fit, lines, summits: RefCell::new(HashMap::new()) }
    }
}

impl BiomeLand for TraceLand {
    fn version(&self) -> u64 {
        1
    }
    fn fit(&self) -> Fit {
        self.fit
    }
    fn province_key_at(&self, px: f64, py: f64) -> Option<&'static str> {
        self.law.province_key_at(px, py)
    }
    fn relief_stands(&self) -> bool {
        true
    }
    fn relief_at(&self, px: f64, py: f64) -> f64 {
        self.relief.at(px, py)
    }
    fn peaks_line(&self, province: &str) -> u32 {
        peaks_line(&self.lines, province)
    }
    fn named_summit(&self, province: &str, name: &str, pts: &[[f64; 2]]) -> Option<[f64; 2]> {
        let key = format!("{province}|{name}");
        if let Some(s) = self.summits.borrow().get(&key) {
            return *s;
        }
        let pts: Vec<(f64, f64)> = pts.iter().map(|p| (p[0], p[1])).collect();
        let s = self.relief.named_summit(province, &pts, |x, y| self.law.province_key_at(x, y)).map(|(x, y)| [x, y]);
        self.summits.borrow_mut().insert(key, s);
        s
    }
}

fn idx(b: Option<&Biome>) -> Value {
    json!(b.map_or(-1, |b| BIOMES.iter().position(|c| c.key == b.key).unwrap() as i64))
}
fn pair(x: f64, y: f64) -> Value {
    json!([num(x), num(y)])
}

/// g_biomes.mjs walk: a grid [x0, x1, dx, y0, y1, dy], rows of y, by repeated adds.
fn walk(g: &[Value]) -> Vec<(f64, f64)> {
    let g: Vec<f64> = g.iter().map(f).collect();
    let mut out = Vec::new();
    let mut y = g[3];
    while y <= g[4] {
        let mut x = g[0];
        while x <= g[1] {
            out.push((x, y));
            x += g[2];
        }
        y += g[5];
    }
    out
}
fn points(v: &Value) -> Vec<(f64, f64)> {
    v.as_array().unwrap().iter().map(|p| (f(&p[0]), f(&p[1]))).collect()
}

fn biome_json(b: &Biome) -> Value {
    let mut o = json!({
        "key": b.key, "province": b.province, "name": b.name, "climate": b.climate, "lore": b.lore,
        "seeds": b.seeds, "places": b.places,
    });
    match b.peaks {
        Peaks::None => {}
        Peaks::All => o["peaks"] = json!(true),
        Peaks::Named(n) => o["peaks"] = json!(n),
    }
    if b.jungle {
        o["jungle"] = json!(true);
    }
    if b.canopy {
        o["canopy"] = json!(true);
    }
    if let Some(a) = b.air {
        o["air"] = json!(a);
    }
    if let Some(a) = b.ash {
        o["ash"] = json!(a);
    }
    if let Some(h) = b.hearts {
        o["hearts"] = json!({ "range": h.range, "at": h.at });
    }
    o
}

fn land_case<L: BiomeLand>(z: &Biomes<L>, what: &str, args: &[Value]) -> Value {
    match what {
        "standSeeds" => {
            let mut o = serde_json::Map::new();
            for (p, list) in z.stand_seeds().iter() {
                let l: Vec<Value> =
                    list.iter().map(|s| json!([idx(Some(s.biome)), num(s.x), num(s.y), s.city])).collect();
                o.insert((*p).into(), json!(l));
            }
            Value::Object(o)
        }
        "heartsAnchor" => {
            let mut out = Vec::new();
            for b in BIOMES {
                if let Some(h) = b.hearts {
                    for p in &PROVINCE_OF_ID[1..] {
                        let a = hearts_anchor(z.land(), p, h.range).unwrap();
                        out.push(json!([p, h.range, pair(a[0], a[1])]));
                    }
                }
            }
            json!(out)
        }
        "tamrielBiomeAt" => {
            let all = walk(args[0].as_array().unwrap()).into_iter().chain(points(&args[1]));
            json!(all.map(|(x, y)| idx(z.tamriel_biome_at(x, y))).collect::<Vec<_>>())
        }
        "seedPixels" => {
            json!(points(&args[0]).into_iter().map(|(x, y)| idx(z.tamriel_biome_at(x, y))).collect::<Vec<_>>())
        }
        "cacheSize" => json!(z.cache_size()),
        "biomeAtPicture" => {
            let p = args[0].as_str().unwrap();
            let all = walk(args[1].as_array().unwrap());
            json!(all.into_iter().map(|(x, y)| idx(z.biome_at_picture(p, x, y))).collect::<Vec<_>>())
        }
        _ => panic!("no land case {what}"),
    }
}

#[test]
fn the_biomes_match_the_js() {
    let mut authored = Biomes::new(AuthoredLand::default());
    let trace_fit = Fit { ox: 46.0 * 18.9, oy: 52.0 * 18.9, ppu: 18.9 };
    let traced = Biomes::new(TraceLand::new(trace_fit));
    check("g_biomes.json", 38, |name, args| match name {
        "biomes" => json!(BIOMES.iter().map(biome_json).collect::<Vec<_>>()),
        "ashCountry" => json!(ash_country().iter().map(|&(c, a)| json!([c, a])).collect::<Vec<_>>()),
        "consts" => json!({
            "PEAKS_LIFT": PEAKS_LIFT,
            "BIOME_WANDER": BIOME_WANDER.iter().map(|&(cell, amp)| json!({ "cell": cell, "amp": amp })).collect::<Vec<_>>(),
            "SEED_SNAP": SEED_SNAP, "CITY_GROUND": CITY_GROUND, "PEAKS_SEEK": PEAKS_SEEK,
            "BIOME_CACHE_MAX": BIOME_CACHE_MAX, "BIOMES_VERSION": BIOMES_VERSION, "RED_MOUNTAIN": RED_MOUNTAIN,
        }),
        "wanderPoint" => {
            let all = walk(args[0].as_array().unwrap()).into_iter().chain(points(&args[1]));
            json!(all
                .map(|(x, y)| {
                    let (a, b) = wander_point(x, y);
                    pair(a, b)
                })
                .collect::<Vec<_>>())
        }
        "authored:stamp" => {
            let s0 = authored.stamp();
            authored.land_mut().fit = authored.land().fit;
            let s1 = authored.stamp();
            let kept = authored.cache_size();
            authored.drop_cache();
            json!([s0, s1, kept, authored.cache_size()])
        }
        "trace:fit" => json!({ "ox": num(trace_fit.ox), "oy": num(trace_fit.oy), "ppu": num(trace_fit.ppu) }),
        "trace:stamp" => json!(traced.stamp()),
        "trace:canal" => Value::Null,
        _ => match name.split_once(':') {
            Some(("authored", what)) => land_case(&authored, what, args),
            Some(("trace", what)) => land_case(&traced, what, args),
            _ => panic!("no case {name}"),
        },
    });
}

#[test]
fn a_fit_that_moves_drops_the_cache() {
    let mut z = Biomes::new(AuthoredLand::default());
    let s = z.stamp();
    z.zone_key(1500, 300);
    assert_eq!(z.cache_size(), 1);
    z.land_mut().fit.ppu = 19.0;
    assert_eq!(z.stamp(), s + 1);
    assert_eq!(z.cache_size(), 0);
}

#[test]
fn the_zone_key_feeds_the_lands_lookups() {
    let z = Biomes::new(AuthoredLand::default());
    let zone_at = |x, y| z.zone_key(x, y);
    // a pixel past the Bay, on the lands table or not, answers as the zone does
    for (x, y) in [(2000, 600), (3000, 1800), (500, 250), (-300, 200)] {
        let want = z.zone_key(x, y).and_then(dfo_rulesg::lands::land_of).map(|l| l.key);
        assert_eq!(dfo_rulesg::lands::land_key_at(&zone_at, x, y), want);
    }
}
