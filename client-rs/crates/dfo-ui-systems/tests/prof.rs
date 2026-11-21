//! The professions pages' laws match the JS (conformance/assets/sysui_prof.mjs): the Stores' filter, sort and split,
//! the first-time bonus words, the toasts' queue, the reticle's geometry and marks, and the pages' constants.
use dfo_ui_systems::professions::hall::{
    first_badge, firsts_line, owed_name, stores_rows, stores_split, OwedFirst, Standing, StoreEntry, StoresSort,
};
use dfo_ui_systems::professions::hud::{ToastQueue, PROF_BANNER_S, PROF_TOASTS_MAX, PROF_TOAST_S};
use dfo_ui_systems::professions::reticle::{self, marks_of, offset_of, reach_px, ActKind, Marks};
use dfo_ui_systems::professions::{ProfTab, CRAFT_TIMES_MAX, PROF_RANK_MAX, STATION_TILES, WITHDRAW_MAX};
use serde_json::Value;

fn fixture() -> Option<Value> {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/sysui_prof.json");
    Some(serde_json::from_str(&std::fs::read_to_string(p).ok()?).expect("fixture is JSON"))
}

fn i(v: &Value) -> i64 {
    v.as_i64().unwrap_or(0)
}

fn s(v: &Value) -> String {
    v.as_str().unwrap_or_default().to_string()
}

fn entries(f: &Value) -> Vec<StoreEntry> {
    f["entries"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| StoreEntry {
            material: s(&e["material"]),
            name: s(&e["name"]),
            family: e["family"].as_str().map(Into::into),
            tier: i(&e["tier"]),
            value: i(&e["value"]),
            own: i(&e["own"]),
            bought: i(&e["bought"]),
            gold: i(&e["gold"]),
            loose: i(&e["loose"]),
            carried: i(&e["carried"]),
            uncounted: i(&e["uncounted"]),
        })
        .collect()
}

#[test]
fn stores_match_the_js() {
    let Some(f) = fixture() else { return };
    let all = entries(&f);
    assert!(all.len() > 10);
    for (e, j) in all.iter().zip(f["entries"].as_array().unwrap()) {
        assert_eq!(stores_split(e, j["withdrawable"].as_bool().unwrap()), s(&j["split"]), "{}", e.material);
    }
    for v in f["views"].as_array().unwrap() {
        let sort = match v["sort"].as_str().unwrap() {
            "name" => StoresSort::Name,
            "count" => StoresSort::Count,
            _ => StoresSort::Tier,
        };
        let got: Vec<String> = stores_rows(&all, v["family"].as_str(), v["query"].as_str().unwrap(), sort)
            .iter()
            .map(|r| r.material.clone())
            .collect();
        let want: Vec<String> = v["order"].as_array().unwrap().iter().map(s).collect();
        assert_eq!(got, want, "{v}");
    }
}

#[test]
fn words_match_the_js() {
    let Some(f) = fixture() else { return };
    for c in f["firsts"].as_array().unwrap() {
        let st = (!c["s"].is_null()).then(|| Standing {
            all: i(&c["s"]["all"]),
            spent: i(&c["s"]["spent"]),
            share: i(&c["s"]["share"]),
            closed: c["s"]["closed"].as_bool().unwrap(),
        });
        assert_eq!(firsts_line(st), s(&c["line"]));
    }
    for b in f["badges"].as_array().unwrap() {
        assert_eq!(first_badge(b[0].as_bool()), s(&b[1]));
    }
    for c in f["owed"].as_array().unwrap() {
        let o = OwedFirst {
            name: s(&c["f"]["name"]),
            tier: i(&c["f"]["tier"]),
            kinds: c["f"]["kinds"].as_array().unwrap().iter().map(s).collect(),
        };
        assert_eq!(owed_name(&o), s(&c["name"]));
    }
}

#[test]
fn toasts_match_the_js() {
    let Some(f) = fixture() else { return };
    let mut q = ToastQueue::default();
    for st in f["toasts"].as_array().unwrap() {
        match st["op"].as_str().unwrap() {
            "push" => q.push(st["a"].as_str().unwrap(), st["keep"].as_bool().unwrap()),
            _ => q.tick(st["a"].as_f64().unwrap()),
        }
        let got: Vec<(String, bool)> = q.lines().iter().map(|l| (l.text.clone(), l.keep)).collect();
        let want: Vec<(String, bool)> =
            st["lines"].as_array().unwrap().iter().map(|l| (s(&l[0]), l[1].as_bool().unwrap())).collect();
        assert_eq!(got, want, "{st}");
    }
}

#[test]
fn reticle_matches_the_js() {
    let Some(f) = fixture() else { return };
    let pair = |v: &Value| [v[0].as_f64().unwrap(), v[1].as_f64().unwrap()];
    for c in f["offsets"].as_array().unwrap() {
        let aim = (!c["aim"].is_null()).then(|| pair(&c["aim"]));
        let got = offset_of(pair(&c["p"]), aim, c["focal"].as_f64().unwrap());
        let want = pair(&c["at"]);
        assert!((got[0] - want[0]).abs() < 1e-9 && (got[1] - want[1]).abs() < 1e-9, "{c}");
    }
    for r in f["reach"].as_array().unwrap() {
        assert!((reach_px(r[0].as_f64().unwrap(), 500.0) - r[1].as_f64().unwrap()).abs() < 1e-9);
    }
    for m in f["marks"].as_array().unwrap() {
        let kind = match m[0].as_str().unwrap() {
            "mine" => ActKind::Mine,
            "chop" => ActKind::Chop,
            "hand" => ActKind::Hand,
            "steady" => ActKind::Steady,
            "trace" => ActKind::Trace,
            "basket" => ActKind::Basket,
            _ => ActKind::Fish,
        };
        let want = match m[2].as_str().unwrap() {
            "mine" => Marks::Mine,
            "chop" => Marks::Chop,
            "hold" => Marks::Hold,
            "trace" => Marks::Trace,
            "basket" => Marks::Basket,
            _ => Marks::Fish,
        };
        assert_eq!(marks_of(kind, m[1].as_bool().unwrap()), want);
    }
    let k = &f["consts"];
    let pts: Vec<[f64; 2]> = k["minePoints"].as_array().unwrap().iter().map(pair).collect();
    assert_eq!(pts, reticle::MINE_POINTS);
    let spots: Vec<[f64; 2]> = k["basketSpots"].as_array().unwrap().iter().map(pair).collect();
    assert_eq!(spots, reticle::BASKET_SPOTS);
    assert_eq!(k["mineRadius"].as_f64(), Some(reticle::MINE_RADIUS_DEG));
    assert_eq!(k["ringFrom"].as_f64(), Some(reticle::CHOP_RING_FROM));
    assert_eq!(k["ringTo"].as_f64(), Some(reticle::CHOP_RING_TO));
    assert_eq!(k["traceStart"].as_f64(), Some(reticle::TRACE_START_DEG));
    assert_eq!(k["notch"].as_f64(), Some(reticle::NOTCH_PX));
    assert_eq!(k["arc"].as_f64(), Some(reticle::ARC_PX));
    assert_eq!(k["hintMs"].as_f64(), Some(reticle::HINT_MS));
    assert_eq!(k["focal"].as_f64(), Some(reticle::FOCAL_FALLBACK));
    let spread: Vec<f64> = k["spread"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
    assert_eq!(spread, reticle::BASKET_SPREAD);
}

#[test]
fn page_constants_match_the_js() {
    let Some(f) = fixture() else { return };
    let k = &f["consts"];
    assert_eq!(i(&k["craftTimesMax"]), CRAFT_TIMES_MAX);
    assert_eq!(i(&k["owedShown"]) as usize, dfo_ui_systems::professions::hall::OWED_SHOWN);
    assert_eq!(i(&k["owedKindsMax"]) as usize, dfo_ui_systems::professions::hall::OWED_KINDS_MAX);
    assert_eq!(i(&k["toastsMax"]) as usize, PROF_TOASTS_MAX);
    assert_eq!(k["toastS"].as_f64(), Some(PROF_TOAST_S));
    assert_eq!(k["bannerS"].as_f64(), Some(PROF_BANNER_S));
    assert_eq!(i(&k["withdrawMax"]), WITHDRAW_MAX);
    assert_eq!(i(&k["rankMax"]), PROF_RANK_MAX);
    let tiles: Vec<(String, String)> = f["tiles"].as_array().unwrap().iter().map(|t| (s(&t[0]), s(&t[1]))).collect();
    let ours: Vec<(String, String)> = STATION_TILES.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect();
    assert_eq!(tiles, ours);
    let sections: Vec<String> = f["sections"].as_array().unwrap().iter().map(s).collect();
    assert_eq!(sections, ProfTab::ALL.iter().map(|t| t.word().to_string()).collect::<Vec<_>>());
}
