//! sdHost.js createSdHost's hollowOf against the JS (conformance/dfo-rulesr/f_hollow.mjs).
mod common;

use std::cell::RefCell;
use std::rc::Rc;

use common::{check, f, num};
use serde_json::{json, Value};

use dfo_events::super_dungeon::site::{SdPlace, SdSite};
use dfo_rulesr::hollow::{HollowMemo, HollowWorld, SdRec};

/// f_hollow.mjs citiesOf and siteOf.
fn cities_of(r: f64) -> Vec<SdPlace> {
    if r % 4.0 == 3.0 {
        return Vec::new();
    }
    let n = 1 + (r.abs() % 3.0) as usize;
    (0..n)
        .map(|i| SdPlace { name: format!("City {}.{i}", dfo_js::num_str(r)), region: r, ..SdPlace::default() })
        .collect()
}
fn site_of(at: SdRec, scan: f64, cities: &[SdPlace]) -> Option<SdSite> {
    if cities.is_empty() || (at.s + scan) % 5.0 == 0.0 {
        return None;
    }
    let c = &cities[((at.s + scan) % cities.len() as f64) as usize];
    Some(SdSite {
        s: at.s,
        px: ((at.s * 37.0 + scan * 11.0) % 1400.0) - 100.0,
        py: ((at.s * 13.0 + scan * 7.0) % 700.0) - 50.0,
        city: c.clone(),
        city_name: c.name.clone(),
        city_region: c.region,
        region: at.r,
        lane: None,
    })
}

fn hollow_case(a: &[Value]) -> Value {
    let rescan = a[0] == true;
    let tcount = f(&a[1]) as usize;
    let scans: Vec<Option<Rc<f64>>> = vec![None, Some(Rc::new(1.0)), Some(Rc::new(2.0)), Some(Rc::new(3.0))];
    let log = RefCell::new(Vec::<Value>::new());
    let sc = RefCell::new(None::<Rc<f64>>);
    let mut memo: HollowMemo<f64, String> = HollowMemo::new(rescan);
    let mut answers = Vec::new();
    for p in a[2].as_array().unwrap() {
        let rec = p[0].as_object().map(|o| SdRec { s: f(&o["s"]), r: f(&o["r"]) });
        *sc.borrow_mut() = scans[f(&p[1]) as usize].clone();
        log.borrow_mut().push(json!(["press"]));
        let mut scan = || {
            log.borrow_mut().push(json!(["scan"]));
            sc.borrow().clone()
        };
        let mut warm = || log.borrow_mut().push(json!(["warm"]));
        let mut cities = |r: f64| {
            log.borrow_mut().push(json!(["cities", num(r)]));
            cities_of(r)
        };
        let mut find = |at: SdRec, scan: &f64, near: &[SdPlace]| {
            log.borrow_mut().push(json!(["site", num(at.s), num(at.r), num(*scan), near.len()]));
            site_of(at, *scan, near)
        };
        let mut templates = || {
            log.borrow_mut().push(json!(["templates"]));
            tcount
        };
        let mut locate = |r: SdRec, site: &SdSite, t: usize| {
            log.borrow_mut().push(json!(["locate", num(r.s), num(r.r), t]));
            (r.s % 7.0 != 5.0).then(|| format!("{} hollow {}/{t}", site.city_name, dfo_js::num_str(r.s)))
        };
        let mut w = HollowWorld {
            scan: &mut scan,
            warm_scan: &mut warm,
            cities: &mut cities,
            find_site: &mut find,
            templates: &mut templates,
            locate: &mut locate,
        };
        let h = memo.hollow_of(rec, &mut w);
        answers.push(h.map_or(Value::Null, |h| {
            json!({ "s": num(h.s), "key": h.key, "px": num(h.site.px), "py": num(h.site.py), "city": h.site.city_name,
                "region": num(h.site.region), "loc": h.loc })
        }));
    }
    json!({ "answers": answers, "log": log.into_inner() })
}

#[test]
fn hollow_of_matches_the_js() {
    check("f_hollow.json", 160, |name, a| match name {
        "hollow" => hollow_case(a),
        _ => panic!("unknown case {name}"),
    });
}
