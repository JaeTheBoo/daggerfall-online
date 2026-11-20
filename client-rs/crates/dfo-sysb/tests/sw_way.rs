//! The way out on the compass against the JS: conformance/fixtures/sysb/sw_way.json.

mod common;

use common::{check, f, num};
use serde_json::{json, Value};

use dfo_sysb::sw::way_out::{self as w, Point, Portal, TrailCells, WayField, WayOut, WayPace};

fn keys(v: &Value) -> Vec<String> {
    v.as_array().map(|a| a.iter().map(|k| k.as_str().unwrap_or("").to_string()).collect()).unwrap_or_default()
}

fn cells_of(k: &[String]) -> TrailCells {
    let mut c = TrailCells::default();
    w::trail_cells(k, &mut c);
    c
}

fn pt(p: &Point) -> Value {
    json!([num(p[0]), num(p[1]), num(p[2])])
}

fn point(v: &Value) -> Option<Point> {
    v.as_array().map(|a| [f(&a[0]), f(&a[1]), f(&a[2])])
}

fn cells_out(c: &TrailCells) -> Value {
    let mut col: Vec<(f64, &Vec<usize>)> = c.col.iter().map(|(k, l)| (f64::from_bits(*k), l)).collect();
    col.sort_by(|a, b| a.0.total_cmp(&b.0));
    json!([
        c.pts.iter().map(pt).collect::<Vec<_>>(),
        col.iter().map(|(k, l)| json!([num(*k), l])).collect::<Vec<_>>(),
        c.read
    ])
}

fn sees_of(mode: u8) -> impl FnMut(&Point) -> bool {
    move |p: &Point| match mode {
        0 => true,
        1 => false,
        _ => ((p[0].floor() * 3.0 + p[2].floor()) % 3.0 + 3.0) % 3.0 != 0.0,
    }
}

fn clear_of(i: usize, j: usize) -> bool {
    !(i * 7 + j * 13).is_multiple_of(5)
}

fn field_out(fl: &WayField) -> Value {
    json!([fl.next, fl.jump])
}

fn way_field(a: &[Value]) -> Value {
    let c = cells_of(&keys(&a[0]));
    let exit = f(&a[1]) as i64;
    let ps: Vec<(i64, i64)> = a[2].as_array().unwrap().iter().map(|p| (f(&p[0]) as i64, f(&p[1]) as i64)).collect();
    let mut calls = 0;
    let fl = if a[3] == Value::Bool(true) {
        w::way_field(
            &c,
            exit,
            &ps,
            Some(&mut |i, j| {
                calls += 1;
                clear_of(i, j)
            }),
        )
    } else {
        w::way_field(&c, exit, &ps, None)
    };
    let n = c.pts.len() as i64;
    let mut aims = Vec::new();
    for mode in 0..3 {
        for from in [0, 1, n / 3, n - 1, -1, n] {
            aims.push(
                w::way_point(&c, &fl, from, &mut sees_of(mode), w::WAY_LOOK_CELLS).map_or(Value::Null, |p| pt(&p)),
            );
        }
    }
    json!([fl.next, fl.jump, calls, aims])
}

fn way_out(a: &[Value]) -> Value {
    let k = keys(&a[0]);
    let all = cells_of(&k);
    let at = |i: usize| all.pts[i.min(all.pts.len() - 1)];
    let mut t = 0.0;
    let mut clock = || {
        t += 0.4;
        t
    };
    let mut way = WayOut::new(WayPace { step_asks: 40.0, ..WayPace::default() });
    let mut out = Vec::new();
    for s in 0..24usize {
        let grown = k.len().min(10 + s * k.len().div_ceil(12));
        let size = if s == 15 { 4 } else { grown };
        let trail = &k[..size];
        let portals: Vec<Option<Portal>> =
            if s > 8 { vec![Some(Portal { entrance: Some(at(grown - 1)), exit: Some(at(1)) }), None] } else { vec![] };
        let exit_at = match s {
            20 => None,
            19.. => Some(at(2)),
            _ => Some(at(0)),
        };
        let feet = if s == 21 {
            [9e9, 0.0, 9e9]
        } else {
            at([grown - 1, grown >> 1, 0, grown.saturating_sub(4), grown * 2 / 3][s % 5])
        };
        let now = s as f64 * 0.7;
        let mode = (s % 3) as u8;
        let mut step = |p: &Point, q: &Point| ((p[0] + q[2]).floor() % 4.0 + 4.0) % 4.0 != 0.0;
        let sc: w::StepClear<'_> = if s % 4 == 3 { None } else { Some(&mut step) };
        let r = way.aim(trail, &portals, exit_at, Some(feet), &mut sees_of(mode), now, sc, &mut clock);
        out.push(json!([
            size,
            !portals.is_empty(),
            exit_at.map_or(Value::Null, |p| pt(&p)),
            pt(&feet),
            num(now),
            mode,
            s % 4 != 3,
            r.map_or(Value::Null, |p| json!([num(p[0]), num(p[1])])),
            way.builds()
        ]));
    }
    Value::Array(out)
}

#[test]
fn sw_way_matches_js() {
    check("sw_way.json", 300, |name, a| match name {
        "cellColumn" => num(w::cell_column(f(&a[0]), f(&a[1]))),
        "stepKey" => num(w::step_key(f(&a[0]), f(&a[1]))),
        "stepHitCuts" => json!(w::step_hit_cuts(f(&a[0]), f(&a[1]), w::WAY_STEP_END_M)),
        "trailCells" => cells_out(&cells_of(&keys(&a[0]))),
        "trailCellsGrow" => {
            let mut c = cells_of(&keys(&a[0]));
            let before = cells_out(&c);
            w::trail_cells(&keys(&a[1]), &mut c);
            json!([before, cells_out(&c)])
        }
        "nearestCell" => json!(w::nearest_cell(&cells_of(&keys(&a[0])), point(&a[1]), f(&a[2]))),
        "wayField" => way_field(a),
        "attachCells" => {
            let half = keys(&a[0]);
            let mut c = cells_of(&half);
            let mut fl = w::way_field(&c, 0, &[], Some(&mut clear_of));
            let from = c.pts.len();
            w::trail_cells(&keys(&a[1]), &mut c);
            w::attach_cells(&c, &mut fl, from, Some(&mut clear_of));
            field_out(&fl)
        }
        "wayOut" => way_out(a),
        _ => panic!("unknown case {name}"),
    });
}
