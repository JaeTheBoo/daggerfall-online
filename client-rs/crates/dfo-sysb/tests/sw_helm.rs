//! The journey's hand on the helm against the JS: conformance/fixtures/sysb/sw_helm.json. The seeded runs draw
//! the same frames off mulberry32 as conformance/sysb/sw_helm.mjs, in the same order.

mod common;

use common::{check, f, num};
use serde_json::{json, Value};

use dfo_sysb::js::mulberry32;
use dfo_sysb::sw::sea_helm::{self as h, HelmAsk, Sails, SeaClock, SeaHelm};

const INF: f64 = f64::INFINITY;

fn pick(r: &mut impl FnMut() -> f64, l: &[f64]) -> f64 {
    l[(r() * l.len() as f64).floor() as usize]
}

fn helm_run(seed: u32) -> Value {
    let mut r = mulberry32(seed);
    let mut st = SeaHelm::default();
    let (has_sails, square_only, landfall, crewed, free) = (r() < 0.85, r() < 0.3, r() < 0.3, r() < 0.3, r() < 0.2);
    let mut frames = Vec::new();
    for _ in 0..50 {
        let heading = (r() - 0.5) * 720.0;
        let bearing = (r() - 0.5) * 720.0;
        let wind = [(r() - 0.5) * 4.0, (r() - 0.5) * 4.0];
        let (sails_up, can_sail) = (r() < 0.5, r() < 0.8);
        let way = (r() - 0.2) * 12.0;
        let dt = pick(&mut r, &[0.016, 0.5, 2.0, 5.0]);
        let land_ahead = pick(&mut r, &[INF, 50.0, 110.0, 150.0, 400.0]);
        let freer = pick(&mut r, &[-1.0, 1.0]);
        let (oar_way, sail_way) = (r() * 4.0, r() * 6.0);
        let mark_ahead = pick(&mut r, &[INF, 90.0, 300.0]);
        let hull_ahead = pick(&mut r, &[INF, INF, 100.0]);
        let dist = r() * 40000.0;
        let q = HelmAsk {
            heading,
            bearing,
            wind,
            has_sails,
            square_only,
            sails_up,
            can_sail,
            way,
            dt,
            landfall,
            land_ahead,
            freer,
            crewed,
            oar_way,
            sail_way,
            free,
            mark_ahead,
            hull_ahead,
            dist,
        };
        let o = h::sea_helm_step(&mut st, &q);
        let sails = match o.sails {
            Some(Sails::Raise) => json!("raise"),
            Some(Sails::Lower) => json!("lower"),
            None => Value::Null,
        };
        frames.push(json!([
            num(o.turn),
            sails,
            o.row,
            num(o.course),
            num(st.tack),
            num(st.stall),
            num(st.oars),
            num(st.reach)
        ]));
    }
    Value::Array(frames)
}

fn no_way_run(seed: u32) -> Value {
    let mut r = mulberry32(seed * 7);
    let mut st = SeaClock::default();
    let mut dist = 5000.0;
    let mut frames = Vec::new();
    for _ in 0..200 {
        dist += (r() - 0.6) * 30.0;
        let reach = if r() < 0.2 { 200.0 } else { 0.0 };
        let gs = pick(&mut r, &[1.0, 5.0, 10.0]);
        let stop = h::sea_no_way(&mut st, reach, dist, gs);
        frames.push(json!([stop, num(st.best), num(st.r#ref), num(st.best_s), num(st.detour_s)]));
    }
    Value::Array(frames)
}

#[test]
fn sw_helm_matches_js() {
    check("sw_helm.json", 130, |name, a| match name {
        "foldDeg" => num(h::fold_deg(f(&a[0]))),
        "headingOf" => num(h::heading_of(f(&a[0]), f(&a[1]))),
        "reach" => {
            let st = SeaHelm { reach: f(&a[1]), ..SeaHelm::default() };
            let w = f(&a[0]);
            json!([
                num(h::sea_helm_reach(w)),
                num(h::sea_helm_look(&st, w)),
                num(h::sea_helm_look(&SeaHelm::default(), w))
            ])
        }
        "squareOnly" => json!(h::square_only(f(&a[0]) as usize, f(&a[1]) as usize)),
        "seaHelmStep" => helm_run(f(&a[0]) as u32),
        "seaNoWay" => no_way_run(f(&a[0]) as u32),
        _ => panic!("unknown case {name}"),
    });
}
