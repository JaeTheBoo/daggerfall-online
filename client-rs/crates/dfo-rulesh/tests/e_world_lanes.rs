//! worldLanes.js's lane rules, seaLanes.js holdsLine/straighten and worldWide/worldLanes.js against the JS
//! (conformance/dfo-rulesh/e_world_lanes.mjs).
mod common;

use common::{cases, check, f, num};
use dfo_rulesh::world_lanes::*;
use dfo_sysb::naval::sea_lanes::LanePort;
use dfo_terrain::tamriel_land::{Fit, Trace};
use serde_json::{json, Value};

fn i(v: &Value) -> i64 {
    f(v) as i64
}

fn bytes(v: &Value) -> Vec<u8> {
    v.as_array().unwrap().iter().map(|x| f(x) as u8).collect()
}

fn pair(v: &Value) -> (i64, i64) {
    (i(&v[0]), i(&v[1]))
}

fn natives(v: &Value) -> Vec<Native> {
    v.as_array().unwrap().iter().map(|p| (f(&p[0]), f(&p[1]))).collect()
}

fn pts_out(pts: &[Native]) -> Value {
    Value::Array(pts.iter().map(|p| json!([num(p.0), num(p.1)])).collect())
}

fn way_out(w: Option<Way>) -> Value {
    w.map_or(Value::Null, |w| json!([pts_out(&w.pts), num(w.len)]))
}

fn port(v: &Value) -> LanePort {
    LanePort {
        id: f(&v[0]),
        name: format!("p{}", f(&v[0])),
        px: i(&v[1]),
        py: i(&v[2]),
        region: None,
        reach: None,
        neighbours: None,
        road: None,
    }
}

#[test]
fn world_lanes() {
    let all = cases("e_world_lanes.json");
    let t = &all[0][1];
    let (w, h) = (f(&t[0]) as usize, f(&t[1]) as usize);
    let trace = Trace { w, h, land: bytes(&t[2]), province: bytes(&t[3]) };
    let fit = Fit { ox: f(&t[4]["ox"]), oy: f(&t[4]["oy"]), ppu: f(&t[4]["ppu"]) };
    let mask = SeaMask::new(&trace, &fit);
    let sea = |x: i64, y: i64| mask.is_sea(x, y);
    let pic = Picture { w: w as i64, h: h as i64, fit, sea: &sea };

    // the made-up lane water and kernel, as the fixture's
    let land = trace.land.clone();
    let open = |x: i64, y: i64| {
        let cx = ((x as f64 + fit.ox) / fit.ppu).floor() as i64;
        let cy = ((y as f64 + fit.oy) / fit.ppu).floor() as i64;
        cx >= 0
            && cy >= 0
            && cx < w as i64
            && cy < h as i64
            && land[(cy * w as i64 + cx) as usize] == 0
            && (x * 7 + y * 13).rem_euclid(53) != 0
    };
    let bay_open = |x: i64, y: i64| in_bay(x, y) && open(x, y);
    let open_native = |x: f64, z: f64| open_native(&open, x, z);
    let kernel =
        |x: f64, z: f64| ((x / 4096.0).floor() as i64 * 3 + (z / 4096.0).floor() as i64 * 5).rem_euclid(41) != 0;
    let kern = |on: &Value| if on.as_bool().unwrap() { Some(&kernel as NativeTest) } else { None };
    let sea_byte = |x: i64, y: i64| (x * 5 + y * 3).rem_euclid(7) != 0 && (x + 2 * y).rem_euclid(5) != 0;
    let native_of = |p: (f64, f64)| pic.native(p);

    let mut mouths: Vec<Mouth> = Vec::new();
    let mut seaward: Vec<u8> = Vec::new();
    check("e_world_lanes.json", 1100, |name, a| match name {
        "trace" => Value::Null,
        "sea" => {
            let mut bits = String::new();
            for y in -1..=h as i64 {
                for x in -1..=w as i64 {
                    bits.push(if sea(x, y) { '1' } else { '0' });
                }
            }
            Value::from(bits)
        }
        "water" => {
            let (x, y, beyond) = (i(&a[0]), i(&a[1]), a[2].as_bool().unwrap());
            let rum: Vec<bool> = a[3].as_array().unwrap().iter().map(|v| v.as_bool().unwrap()).collect();
            let rumare = |px: i64, py: i64| {
                let k = [(x - 1, y - 1), (x, y - 1), (x - 1, y), (x, y)].iter().position(|&q| q == (px, py));
                rum[k.expect("rumare asked off the case's square")]
            };
            let lane_open = |px: i64, py: i64| world_lane_open(px, py, &bay_open, &sea_byte, &rumare, beyond);
            json!([
                lane_open(x, y),
                dfo_rulesh::world_lanes::open_native(&lane_open, f(&a[4]), f(&a[5])),
                bay_lane_water(&sea_byte, x, y),
                on_world_sea(x, y, beyond)
            ])
        }
        "pathPx" => {
            let o = |v: &Value| (!v.is_null()).then(|| f(v));
            num(beyond_path_px(o(&a[0]), o(&a[1]), o(&a[2])))
        }
        "holds" => {
            let n = natives(&Value::Array(a.to_vec()));
            Value::from(holds_line(n[0], n[1], &open_native))
        }
        "straighten" => {
            let cells: Vec<(i64, i64)> = a[0].as_array().unwrap().iter().map(pair).collect();
            pts_out(&straighten(&cells, &open_native, kern(&a[1])))
        }
        "moor" => {
            let mut holds = |p: Native, q: Native| holds_line(p, q, &open_native) && kernel(p.0, p.1);
            match moor_cell(f(&a[0]), f(&a[1]), &sea, &native_of, &mut holds) {
                Some((x, y)) => json!([x, y]),
                None => Value::Null,
            }
        }
        "nearWay" => Value::from(near_way(&natives(&a[0]), (f(&a[1][0]), f(&a[1][1])), f(&a[2]))),
        "beyond" => {
            let (pa, pb) = (pair(&a[0]), pair(&a[1]));
            let reach = (!a[2].is_null()).then(|| f(&a[2]));
            let cap = beyond_path_px(reach, None, None);
            let k = kern(&a[3]);
            json!([
                way_out(beyond_lane_way(&pic, pa, pb, cap, &open_native, k)),
                beyond_far_path(&pic, pa, pb, &open_native, k).map_or(Value::Null, num),
                beyond_reaches(&pic, pa, pb, cap, &open_native, k)
            ])
        }
        "mouths" => {
            mouths = bay_mouths(&pic, &bay_open, &open);
            Value::Array(
                mouths
                    .iter()
                    .map(|m| {
                        let run: Vec<Value> = m.run.iter().map(|r| json!([r.0, r.1])).collect();
                        json!([[m.at.0, m.at.1], [m.out.0, m.out.1], run])
                    })
                    .collect(),
            )
        }
        "seaward" => {
            seaward = bay_seaward(&bay_open, &mouths);
            Value::Array(
                (0..500)
                    .map(|y| {
                        let n: usize = (0..1000).filter(|&x| seaward[y * 1000 + x] != 0).map(|x| x + 1).sum();
                        Value::from(n)
                    })
                    .collect(),
            )
        }
        "cross" => {
            let far: Vec<LanePort> = a[0].as_array().unwrap().iter().map(port).collect();
            let bay: Vec<LanePort> = a[1].as_array().unwrap().iter().map(port).collect();
            let lanes = cross_lanes(&far, &bay, &open, &bay_open, &seaward, f(&a[2]));
            Value::Array(
                lanes
                    .iter()
                    .map(|l| {
                        let (ra, rb) = (l.a.road.unwrap(), l.b.road.unwrap());
                        json!([l.key, num(l.a.id), [ra.0, ra.1], num(l.b.id), [rb.0, rb.1]])
                    })
                    .collect(),
            )
        }
        "crossWay" => way_out(cross_lane_way(
            &pic,
            pair(&a[0]),
            pair(&a[1]),
            BEYOND_LANE_PATH_PX,
            &bay_open,
            &open_native,
            &mouths,
            kern(&a[2]),
        )),
        "crossWayNone" => json!([
            way_out(cross_lane_way(&pic, (-1, 3), (5, 5), BEYOND_LANE_PATH_PX, &bay_open, &open_native, &mouths, None)),
            way_out(cross_lane_way(&pic, (5, 5), (5, 5), BEYOND_LANE_PATH_PX, &bay_open, &open_native, &[], None))
        ]),
        "mapId" => match world_lane_map_id(f(&a[0]) as u32, f(&a[1]), f(&a[2])) {
            Some(id) => json!([id, is_world_lane_map_id(f64::from(id))]),
            None => json!([null, null]),
        },
        "isLane" => Value::from(is_world_lane_map_id(f(&a[0]))),
        _ => panic!("unknown case {name}"),
    });
}
