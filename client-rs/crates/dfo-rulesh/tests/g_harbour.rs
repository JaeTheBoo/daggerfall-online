//! shipLife.js findHarbour, createWaterGrid and offsetHarbour, and harbourBook.js createHarbourBook and builtGround,
//! against the JS (conformance/dfo-rulesh/g_harbour.mjs).
mod common;

use std::cell::{Cell, RefCell};
use std::collections::HashMap;

use common::{check, f, num};
use dfo_motor::jsmath::hypot2;
use dfo_rulesd::systems::naval::harbour_book::Rect;
use dfo_rulesh::harbour_book::{
    built_ground, BookDeps, BuiltPixel, DryPixels, GroundWord, HarbourBook, Near, WorldFrame,
};
use dfo_rulesh::harbour_find::{find_harbour, offset_harbour, Harbour, HarbourAsk};
use dfo_rulesh::water_grid::{Tile, WaterGrid};
use dfo_terrain::HeightSource;
use serde_json::{json, Value};

const MARGIN: [f64; 5] = [0.0, 1.2, 2.5, 3.1, 4.4];

/// The fixture's made-up sea.
#[derive(Clone)]
struct World {
    coast: f64,
    tilt: f64,
    bays: Vec<[f64; 3]>,
    isles: Vec<[f64; 3]>,
    hole: Option<[f64; 4]>,
}

fn circles(v: &Value) -> Vec<[f64; 3]> {
    v.as_array().unwrap().iter().map(|c| [f(&c[0]), f(&c[1]), f(&c[2])]).collect()
}

fn quad(v: &Value) -> [f64; 4] {
    [f(&v[0]), f(&v[1]), f(&v[2]), f(&v[3])]
}

fn world(v: &Value) -> World {
    World {
        coast: f(&v["coast"]),
        tilt: f(&v["tilt"]),
        bays: circles(&v["bays"]),
        isles: circles(&v["isles"]),
        hole: if v["hole"].is_null() { None } else { Some(quad(&v["hole"])) },
    }
}

impl World {
    fn water(&self, hole: bool, x: f64, z: f64, h: i64) -> Option<bool> {
        if let (true, Some(b)) = (hole, self.hole) {
            if x >= b[0] && x < b[2] && z >= b[1] && z < b[3] {
                return None;
            }
        }
        let m = usize::try_from(h).ok().and_then(|h| MARGIN.get(h)).copied().unwrap_or(0.0);
        let mut wet = x > self.coast + m + self.tilt * z;
        for [cx, cz, r] in &self.bays {
            if hypot2(x - cx, z - cz) < r - m {
                wet = true;
            }
        }
        for [cx, cz, r] in &self.isles {
            if hypot2(x - cx, z - cz) < r + m {
                wet = false;
            }
        }
        Some(wet)
    }

    fn ground(&self, x: f64, z: f64) -> f64 {
        (self.coast + self.tilt * z - x) * 0.05
    }
}

fn rect(v: &Value) -> Rect {
    Rect { min_x: f(&v["minX"]), max_x: f(&v["maxX"]), min_z: f(&v["minZ"]), max_z: f(&v["maxZ"]) }
}

fn pt(p: [f64; 2]) -> Value {
    json!([num(p[0]), num(p[1])])
}

fn pair(v: &Value) -> [f64; 2] {
    [f(&v[0]), f(&v[1])]
}

fn harbour_out(h: Option<&Harbour>) -> Value {
    h.map_or(Value::Null, |h| {
        json!({
            "berths": h.berths.iter().map(|b| json!([pt(b.pos), num(b.yaw), pt(b.normal), pt(b.approach)])).collect::<Vec<_>>(),
            "mouth": pt(h.mouth),
            "hull": h.hull,
        })
    })
}

fn word(w: GroundWord) -> Value {
    match w {
        GroundWord::Null => Value::Null,
        GroundWord::Undefined => "#undef".into(),
        GroundWord::Num(x) => num(x),
    }
}

fn grid_case(a: &[Value], want: &Value) -> Value {
    let w = world(&a[0]);
    let tile = if a[1].is_null() {
        None
    } else {
        Some(Tile { size: f(&a[1]["size"]), x0: f(&a[1]["x0"]), z0: f(&a[1]["z0"]) })
    };
    let hull = f(&a[2]) as i64;
    let water = |x: f64, z: f64, h: i64| w.water(true, x, z, h);
    let tile_of = || tile;
    let mut grid = WaterGrid::with(
        &water,
        tile.map(|_| &tile_of as &dyn Fn() -> Option<Tile>),
        hull,
        dfo_sysb::naval::ship_life::WATER_CELL,
        f(&a[3]),
    );
    // the asks' points ride in the answer: read them back from the JS's own list
    Value::Array(
        want.as_array()
            .unwrap()
            .iter()
            .map(|q| {
                let (from, to, bearing, far) = (pair(&q[0]), pair(&q[1]), f(&q[2]), f(&q[3]));
                let way = grid.path(from, to);
                let ex = grid.expansions();
                let (ci, ck) = ((from[0] / grid.cell).floor() as i64, (from[1] / grid.cell).floor() as i64);
                json!([
                    q[0],
                    q[1],
                    q[2],
                    q[3],
                    [
                        way.map_or(Value::Null, |w| Value::Array(w.into_iter().map(pt).collect())),
                        num(ex),
                        grid.clear(from, to),
                        num(grid.run(from, bearing, far)),
                        grid.room(to),
                        grid.open(ci, ck)
                    ]
                ])
            })
            .collect(),
    )
}

fn harbour_case(a: &[Value]) -> Value {
    let w = world(&a[0]);
    let r = rect(&a[1]);
    let o = &a[2];
    let water = |x: f64, z: f64, h: i64| w.water(true, x, z, h) == Some(true);
    let pad = if o["keepPad"].is_null() { None } else { Some(f(&o["keepPad"])) };
    let keep = |x: f64, z: f64| {
        let p = pad.unwrap();
        x >= r.min_x - p && x <= r.max_x + p && z >= r.min_z - p && z <= r.max_z + p
    };
    let ground = |x: f64, z: f64| w.ground(x, z);
    let mut ask = HarbourAsk::new(r, &water);
    ask.hull = f(&o["hull"]) as i64;
    if o.get("deep").is_some() {
        ask.deep = f(&o["deep"]) as i64;
    }
    if o.get("max").is_some() {
        ask.max = f(&o["max"]);
    }
    if o.get("reach").is_some() {
        ask.reach = f(&o["reach"]);
    }
    ask.square = o["square"].as_bool().unwrap();
    ask.keep = pad.map(|_| &keep as &dyn Fn(f64, f64) -> bool);
    ask.ground = if o["ground"].as_bool().unwrap() { Some(&ground) } else { None };
    let h = find_harbour(&ask);
    let mut moved = h.clone();
    offset_harbour(moved.as_mut(), [f(&a[3][0]), f(&a[3][1]), f(&a[3][2])]);
    json!([harbour_out(h.as_ref()), harbour_out(moved.as_ref())])
}

fn built_case(a: &[Value], ids: &RefCell<HashMap<(i64, i64), f64>>) -> Value {
    let frame = frame(&a[0]);
    let seen = RefCell::new(Vec::new());
    // the JS names each pixel object (one per place over the whole part) by the order `groundIdOf` first sees it
    let built = |x: f64, z: f64| {
        seen.borrow_mut().push(json!([num(x), num(z)]));
        let (i, k) = ((x / 819.2).floor(), (z / 819.2).floor());
        let cls = (i * 3.0 + k * 5.0) % 4.0;
        if cls == 0.0 {
            return None;
        }
        let mut ids = ids.borrow_mut();
        let next = ids.len() as f64 + 1.0;
        let id = *ids.entry((i as i64, k as i64)).or_insert(next);
        Some(BuiltPixel {
            id: GroundWord::Num(id),
            tilemap: if cls == 1.0 { GroundWord::Null } else { GroundWord::Num(cls * 10.0) },
            samples: GroundWord::Num(cls * 100.0),
            stride: if cls == 3.0 { GroundWord::Undefined } else { GroundWord::Num(-0.0) },
            deep: if cls == 2.0 { GroundWord::Num(7.0) } else { GroundWord::Undefined },
        })
    };
    let out = built_ground(&frame, &built, &quad(&a[1]));
    json!([Value::Array(seen.into_inner()), Value::Array(out.into_iter().map(word).collect())])
}

fn page_read(r: &dfo_rulesh::harbour_book::GroundRead) -> Value {
    json!([
        r.bbox.iter().map(|x| num(*x)).collect::<Vec<_>>(),
        num(r.reach),
        r.ground.iter().map(|w| word(*w)).collect::<Vec<_>>(),
        r.keep,
        r.asked.as_ref().map_or(Value::Null, |v| num(v.len() as f64)),
        r.asked.as_ref().map_or(Value::Null, |v| {
            num(v.iter().fold(0.0, |s, &(x, z, a)| s + x + z * 2.0 + f64::from(u8::from(a)) * 3.0))
        }),
    ])
}

fn book_case(a: &[Value], want: &Value) -> Value {
    let w = world(&a[0]);
    let (hole_off, ver_at) = (f(&a[1]), f(&a[2]));
    let ports = a[3].as_array().unwrap();
    let single = a[4].as_bool().unwrap();
    let with_ground = a[5].as_bool().unwrap();
    let clock = Cell::new(0.0);
    let hole = Cell::new(true);
    let ver = Cell::new(0.0);
    struct Port {
        key: String,
        name: Option<String>,
        rect: Rect,
        reach: Option<f64>,
        ready_at: f64,
        far_at: f64,
        pad: Option<f64>,
        over: bool,
        ready: bool,
    }
    let ps: Vec<Port> = ports
        .iter()
        .map(|p| Port {
            key: p["key"].as_str().unwrap().into(),
            name: p["name"].as_str().map(Into::into),
            rect: rect(&p["rect"]),
            reach: p.get("reach").map(f),
            ready_at: f(&p["readyAt"]),
            far_at: f(&p["farAt"]),
            pad: if p["keepPad"].is_null() { None } else { Some(f(&p["keepPad"])) },
            over: p["hasOver"].as_bool().unwrap(),
            ready: p["hasReady"].as_bool().unwrap(),
        })
        .collect();
    let readies: Vec<Box<dyn Fn(Option<f64>) -> bool + '_>> = ps
        .iter()
        .map(|p| {
            let c = &clock;
            Box::new(move |r: Option<f64>| c.get() >= if r.is_none() { p.ready_at } else { p.far_at })
                as Box<dyn Fn(Option<f64>) -> bool>
        })
        .collect();
    let keeps: Vec<Box<dyn Fn(f64, f64) -> bool + '_>> = ps
        .iter()
        .map(|p| {
            Box::new(move |x: f64, z: f64| {
                let (q, r) = (p.pad.unwrap_or(0.0), p.rect);
                x >= r.min_x - q && x <= r.max_x + q && z >= r.min_z - q && z <= r.max_z + q
            }) as Box<dyn Fn(f64, f64) -> bool>
        })
        .collect();
    let over = |b: &[f64; 4]| {
        vec![
            GroundWord::Num(ver.get()),
            GroundWord::Num((b[0] / 819.2).floor()),
            GroundWord::Num((b[3] / 819.2).floor()),
            GroundWord::Null,
            GroundWord::Num(-0.0),
        ]
    };
    let nears: Vec<Near> = ps
        .iter()
        .enumerate()
        .map(|(n, p)| Near {
            key: p.key.clone(),
            name: p.name.clone(),
            rect: p.rect,
            ready: if p.ready { Some(&*readies[n]) } else { None },
            reach: p.reach,
            keep: p.pad.map(|_| &*keeps[n]),
            ground_over: if p.over { Some(&over as &dyn Fn(&[f64; 4]) -> Vec<GroundWord>) } else { None },
        })
        .collect();
    let water = |x: f64, z: f64, h: i64| w.water(hole.get(), x, z, h) == Some(true);
    let ground = |x: f64, z: f64| w.ground(x, z);
    let deps = BookDeps { is_water: &water, ground: if with_ground { Some(&ground) } else { None } };
    let mut book = HarbourBook::new();
    let mut steps = Vec::new();
    for (s, step) in want.as_array().unwrap().iter().enumerate() {
        let now = s as f64 * 5.0;
        clock.set(now);
        if now >= hole_off {
            hole.set(false);
        }
        if now >= ver_at {
            ver.set(1.0);
        }
        book.step(now, if single { &nears[..1] } else { &nears }, &deps);
        if !step[1].is_null() {
            book.offset_all([f(&step[1][0]), f(&step[1][1]), f(&step[1][2])]);
        }
        if step[2].as_bool().unwrap() {
            book.clear();
        }
        let pages: Vec<Value> = book
            .values()
            .map(|p| {
                json!([
                    p.key,
                    p.name,
                    harbour_out(p.harbour.as_ref()),
                    num(p.at),
                    p.far,
                    p.read.as_ref().map_or(Value::Null, page_read)
                ])
            })
            .collect();
        let list: Vec<&str> = book.list().into_iter().map(|l| l.0).collect();
        steps.push(json!([num(now), step[1], step[2], pages, list]));
    }
    Value::Array(steps)
}

/// The fixture's made-up height map.
struct Woods;

fn modn(a: i64, n: i64) -> i64 {
    a.rem_euclid(n)
}

impl HeightSource for Woods {
    fn small_window(&self, x: i32, y: i32, dim: usize) -> Vec<u8> {
        let (x, y) = (i64::from(x), i64::from(y));
        (0..(dim * dim) as i64).map(|i| (3 + modn(x * 31 + y * 17 + i * 7, 2 + modn(x + y, 5))) as u8).collect()
    }
    fn large_window(&self, x: i32, y: i32, dim: usize) -> Vec<u8> {
        let (x, y) = (i64::from(x), i64::from(y));
        (0..(dim * 3 * dim * 3) as i64).map(|i| modn(x * 5 + y * 3 + i, 6) as u8).collect()
    }
}

fn frame(s: &Value) -> WorldFrame {
    WorldFrame {
        compensation: [f(&s["compensation"][0]), f(&s["compensation"][1]), f(&s["compensation"][2])],
        map_origin: [f(&s["mapOrigin"]["x"]), f(&s["mapOrigin"]["y"])],
    }
}

#[test]
fn harbour() {
    let mut dry = DryPixels::new();
    let none: Option<&Woods> = None;
    let all = common::cases("g_harbour.json");
    let wants: Vec<Value> = all.iter().map(|c| c[2].clone()).collect();
    let ids = RefCell::new(HashMap::new());
    let mut at = 0;
    check("g_harbour.json", 259, |name, args| {
        at += 1;
        match name {
            "grid" => grid_case(args, &wants[at - 1]),
            "harbour" => harbour_case(args),
            "built" => built_case(args, &ids),
            "book" => book_case(args, &wants[at - 1]),
            "dry" => {
                let (px, py) = (f(&args[0]), f(&args[1]));
                json!([
                    dry.dry_pixel(Some(&Woods), px, py),
                    dry.dry_pixel(Some(&Woods), px, py),
                    DryPixels::new().dry_pixel(none, px, py)
                ])
            }
            "known" => {
                let b = args[3].as_bool().unwrap();
                json!(dry.harbour_known(&|_, _| b, &frame(&args[0]), Some(&Woods), f(&args[1]), f(&args[2])))
            }
            _ => panic!("unknown case {name}"),
        }
    });
}
