//! The sea's screens match the JS (conformance/assets/worldui_naval.mjs): the naval HUD's layout laws (the card's top
//! and centre, a crewman's bar and bubble, the tags' fade, boxes and clearing, the plate's place, the card's scale),
//! the plunder window's words, the yard's notes, the Fleet page's words and the Ether chart's view and model.
use std::collections::HashSet;

use dfo_ui_world::etherchart as ec;
use dfo_ui_world::fleet as fl;
use dfo_ui_world::naval::hud as h;
use dfo_ui_world::naval::plunder as pl;
use dfo_ui_world::naval::yard as yd;
use serde_json::Value;

fn fixture() -> Option<Value> {
    let p =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/worldui_naval.json");
    let text = std::fs::read_to_string(p).ok()?;
    Some(serde_json::from_str(&text).expect("fixture is JSON"))
}

fn f(v: &Value) -> f64 {
    v.as_f64().unwrap_or(f64::NAN)
}

fn s(v: &Value) -> String {
    v.as_str().unwrap_or("").to_string()
}

fn opt_s(v: &Value) -> Option<String> {
    v.as_str().map(str::to_string)
}

fn arr(v: &Value) -> &Vec<Value> {
    v.as_array().unwrap()
}

#[track_caller]
fn near(a: f64, b: f64, what: &str) {
    assert!((a - b).abs() < 1e-6 || (a.is_nan() && b.is_nan()), "{what}: rust {a} js {b}");
}

fn bounds(v: &Value) -> h::Bounds {
    h::Bounds { left: f(&v["left"]), top: f(&v["top"]), right: f(&v["right"]), bottom: f(&v["bottom"]) }
}

#[track_caller]
fn same_bounds(a: h::Bounds, b: &Value, what: &str) {
    near(a.left, f(&b["left"]), what);
    near(a.top, f(&b["top"]), what);
    near(a.right, f(&b["right"]), what);
    near(a.bottom, f(&b["bottom"]), what);
}

#[test]
fn hud_layout_matches_the_js() {
    let Some(fx) = fixture() else { return };
    let hud = &fx["hud"];
    for c in arr(&hud["cardTop"]) {
        near(h::card_top_px(f(&c[0]), f(&c[1])), f(&c[2]), "cardTopPx");
    }
    for c in arr(&hud["centre"]) {
        let b = h::Bounds { left: f(&c["left"]), right: f(&c["right"]), ..Default::default() };
        near(h::card_centre_under(b, f(&c["w"]), f(&c["k"])), f(&c["c"]), "cardCentreUnder");
    }
    for c in arr(&hud["bars"]) {
        let feet = [f(&c["feet"][0]), f(&c["feet"][1]), f(&c["feet"][2])];
        let p = h::crew_bar_point(feet, f(&c["height"]), c["up"].as_f64());
        for k in 0..3 {
            near(p[k], f(&c["p"][k]), "crewBarPoint");
        }
    }
    for c in arr(&hud["says"]) {
        let (w, hh) = h::crew_say_box(&s(&c["t"]), f(&c["s"]));
        near(w, f(&c["b"]["w"]), "crewSayBox w");
        near(hh, f(&c["b"]["h"]), "crewSayBox h");
    }
    for c in arr(&hud["alphas"]) {
        near(h::tag_alpha(f(&c[0]), f(&c[1]), h::TAG_FADE_FROM), f(&c[2]), "tagAlpha");
    }
    for c in arr(&hud["tags"]) {
        let pts: Vec<h::ShipSeen> = arr(&c["pts"])
            .iter()
            .map(|t| h::ShipSeen {
                id: opt_s(&t["id"]),
                name: s(&t["name"]),
                state: s(&t["state"]),
                boarded: t["boarded"].as_bool().unwrap_or(false),
                faction: s(&t["faction"]),
                hostile: t["hostile"].as_bool().unwrap_or(false),
                friendly: t["friendly"].as_bool().unwrap_or(false),
                bound: opt_s(&t["bound"]),
                line: opt_s(&t["line"]),
                distance: t["distance"].as_f64(),
                x: f(&t["x"]),
                y: f(&t["y"]),
                target: t["target"].as_bool().unwrap_or(false),
                ..Default::default()
            })
            .collect();
        let scale = f(&c["scale"]);
        for (i, t) in pts.iter().enumerate() {
            same_bounds(h::naval_tag_box(t, false, scale), &c["boxes"][i][0], "navalTagBox");
            same_bounds(h::naval_tag_box(t, true, scale), &c["boxes"][i][1], "navalTagBox detail");
            assert_eq!(h::tag_state(t), s(&c["states"][i][0]), "tagState");
            assert_eq!(h::tag_line(t), s(&c["states"][i][1]), "tagLine");
        }
        let focus = c["focus"].is_object().then(|| (f(&c["focus"]["x"]), f(&c["focus"]["y"])));
        let held: HashSet<String> = c["held"].as_array().map(|a| a.iter().map(s).collect()).unwrap_or_default();
        let laid = h::layout_naval_tags(&pts, scale, focus, &held);
        let want: Vec<(usize, bool)> =
            arr(&c["laid"]).iter().map(|l| (l[0].as_u64().unwrap() as usize, l[1].as_bool().unwrap())).collect();
        assert_eq!(laid, want, "layoutNavalTags");
    }
    for c in arr(&hud["plates"]) {
        let a = &c["a"];
        let r = h::PlateRoom {
            scale: f(&a["scale"]),
            w: f(&a["W"]),
            h: f(&a["H"]),
            plate_w: f(&a["plateW"]),
            plate_h: f(&a["plateH"]),
            vitals: a["vitals"].is_object().then(|| bounds(&a["vitals"])),
            over: a["over"].as_array().map(|o| o.iter().map(bounds).collect()).unwrap_or_default(),
            bands: a["bands"]
                .as_array()
                .map(|o| o.iter().map(|b| h::Band { bottom: f(&b["bottom"]), half: f(&b["half"]) }).collect())
                .unwrap_or_default(),
            ..Default::default()
        };
        let (k, foot) = h::plate_place(&r);
        near(k, f(&c["r"]["scale"]), "platePlace scale");
        near(foot, f(&c["r"]["bottom"]), "platePlace bottom");
    }
    for c in arr(&hud["cards"]) {
        let k = h::card_scale(f(&c["scale"]), f(&c["H"]), f(&c["top"]), c["warn"].as_bool().unwrap());
        assert_eq!(k.is_some(), c["k"].is_number(), "cardScale null");
        if let Some(k) = k {
            near(k, f(&c["k"]), "cardScale");
        }
    }
}

struct Prize<'a>(&'a Value);

impl pl::PlunderState for Prize<'_> {
    fn name(&self) -> String {
        s(&self.0["name"])
    }
    fn class_line(&self) -> Option<String> {
        opt_s(&self.0["classLine"])
    }
    fn captain(&self) -> Option<String> {
        opt_s(&self.0["captain"])
    }
    fn raid(&self) -> bool {
        self.0["raid"].as_bool().unwrap()
    }
    fn items(&self) -> Vec<String> {
        arr(&self.0["items"]).iter().map(|i| s(&i["name"])).collect()
    }
    fn mine(&self) -> Option<String> {
        opt_s(&self.0["mine"])
    }
    fn offers(&self) -> Vec<pl::Offer> {
        Vec::new()
    }
    fn chosen(&self) -> Option<String> {
        None
    }
    fn claim_offer(&self) -> Option<String> {
        opt_s(&self.0["claim"])
    }
}

#[test]
fn plunder_words_match_the_js() {
    let Some(fx) = fixture() else { return };
    for c in arr(&fx["plunder"]["taken"]) {
        let r = c["r"].is_object().then(|| pl::Taken {
            taken: c["r"]["taken"].as_i64().unwrap(),
            left: c["r"]["left"].as_i64().unwrap(),
            to_hold: c["r"]["where"] == "hold",
        });
        assert_eq!(pl::taken_text(r.as_ref(), c["n"].as_str()), s(&c["text"]));
    }
    for c in arr(&fx["plunder"]["text"]) {
        let t = pl::plunder_text(&Prize(&c["m"]));
        let j = &c["t"];
        assert_eq!(t.title, s(&j["title"]));
        assert_eq!(t.sub, s(&j["sub"]));
        assert_eq!(t.lede, s(&j["lede"]));
        assert_eq!(t.count, s(&j["count"]));
        assert_eq!(t.rows, arr(&j["rows"]).iter().map(s).collect::<Vec<_>>());
        assert_eq!(t.more, j["more"].as_bool().unwrap());
        assert_eq!(t.take, s(&j["take"]));
        assert_eq!(t.claim, opt_s(&j["claim"]));
    }
}

#[test]
fn yard_notes_match_the_js() {
    let Some(fx) = fixture() else { return };
    for c in arr(&fx["yard"]["notes"]) {
        let r = &c["r"];
        let res = if r["bought"].is_array() {
            yd::YardResult::All { ok: r["ok"].as_bool().unwrap(), cost: f(&r["cost"]), whole: r["whole"] == true }
        } else {
            yd::YardResult::One {
                id: s(&r["id"]),
                ok: r["ok"].as_bool().unwrap(),
                n: r["n"].as_i64().unwrap_or(0),
                cost: f(&r["cost"]),
                short: r["short"].as_f64(),
            }
        };
        let want = c["note"].is_object().then(|| (s(&c["note"]["text"]), c["note"]["warn"].as_bool().unwrap()));
        assert_eq!(yd::yard_note(&res), want, "{r}");
    }
}

#[test]
fn fleet_words_match_the_js() {
    let Some(fx) = fixture() else { return };
    let fleet = &fx["fleet"];
    for c in arr(&fleet["ships"]) {
        let j = &c["s"];
        let ship = fl::Ship {
            place: match j["where"].as_str().unwrap() {
                "sailing" => fl::Where::Sailing,
                "here" => fl::Where::Here,
                "away" => fl::Where::Away,
                "laidup" => fl::Where::LaidUp,
                "packed" => fl::Where::Packed,
                _ => fl::Where::Lost,
            },
            docked: opt_s(&j["docked"]),
            metres: j["metres"].as_f64(),
            way: opt_s(&j["way"]),
            port: opt_s(&j["port"]),
            ..Default::default()
        };
        let (state, line) = fl::where_words(&ship);
        assert_eq!(state, s(&c["w"]["state"]), "{j}");
        assert_eq!(line, s(&c["w"]["line"]), "{j}");
    }
    for c in arr(&fleet["lines"]) {
        let u: Vec<(String, usize)> =
            c["u"].as_object().unwrap().iter().map(|(k, v)| (k.clone(), v.as_u64().unwrap() as usize)).collect();
        assert_eq!(fl::refit_line(&u), opt_s(&c["line"]));
    }
    for c in arr(&fleet["rows"]) {
        let r = &c["r"];
        let row = fl::RefitRow {
            label: s(&r["label"]),
            tier: r["tier"].as_u64().unwrap() as usize,
            what: s(&r["what"]),
            share: f(&r["share"]),
            next: r["next"].is_object().then(|| fl::NextRefit {
                share: f(&r["next"]["share"]),
                gold: f(&r["next"]["gold"]),
                mats: arr(&r["next"]["mats"])
                    .iter()
                    .map(|m| fl::Mat {
                        label: s(&m["label"]),
                        n: m["n"].as_i64().unwrap(),
                        have: m["have"].as_i64().unwrap(),
                        melt: m["melt"].as_i64().unwrap(),
                        ..Default::default()
                    })
                    .collect(),
                locked: r["next"]["locked"] == true,
                level: r["next"]["level"].as_i64().unwrap_or(0),
            }),
            ..Default::default()
        };
        let w = fl::refit_row_words(&row);
        let j = &c["w"];
        assert_eq!(w.name, s(&j["name"]));
        assert_eq!(w.gain, s(&j["gain"]));
        assert_eq!(w.asks, opt_s(&j["asks"]));
        assert_eq!(w.melt, opt_s(&j["melt"]));
        assert_eq!(w.lock, opt_s(&j["lock"]));
    }
}

fn view(v: &Value) -> ec::ChartView {
    ec::ChartView { cx: f(&v["cx"]), cy: f(&v["cy"]), zoom: v["zoom"].as_u64().unwrap() as usize }
}

fn isle(v: &Value) -> ec::Isle {
    ec::Isle {
        key: s(&v["key"]),
        name: s(&v["name"]),
        kind: s(&v["kind"]),
        px: f(&v["px"]),
        py: f(&v["py"]),
        r: f(&v["r"]),
        good: opt_s(&v["good"]),
    }
}

#[track_caller]
fn same_box(a: Option<ec::Box4>, b: &Value, what: &str) {
    assert_eq!(a.is_some(), b.is_array(), "{what}: rust {a:?} js {b}");
    if let Some(a) = a {
        for k in 0..4 {
            near(a[k], f(&b[k]), what);
        }
    }
}

#[test]
fn chart_view_matches_the_js() {
    let Some(fx) = fixture() else { return };
    let c = &fx["chart"];
    let (w, hh) = (f(&c["W"]), f(&c["H"]));
    for p in arr(&c["screen"]) {
        let v = view(&p["v"]);
        let (x, y) = (f(&p["x"]), f(&p["y"]));
        let a = ec::to_screen(v, x + v.cx, y + v.cy, w, hh);
        near(a.0, f(&p["s"][0]), "toScreen x");
        near(a.1, f(&p["s"][1]), "toScreen y");
        let b = ec::to_chart(v, x, y, w, hh);
        near(b.0, f(&p["c"][0]), "toChart x");
        near(b.1, f(&p["c"][1]), "toChart y");
    }
    for z in arr(&c["zooms"]) {
        let r = ec::chart_zoom_at(view(&z["v"]), z["d"].as_i64().unwrap() as i32, 200.0, 100.0, w, hh);
        let j = view(&z["r"]);
        assert_eq!(r.zoom, j.zoom);
        near(r.cx, j.cx, "chartZoomAt cx");
        near(r.cy, j.cy, "chartZoomAt cy");
    }
    for z in arr(&c["clamps"]) {
        assert_eq!(ec::clamp_chart_view(view(&z["v"])), view(&z["r"]));
    }
    for z in arr(&c["scales"]) {
        let (l, px, words) = ec::scale_bar(z["z"].as_u64().unwrap() as usize);
        near(l, f(&z["r"]["leagues"]), "scaleBar leagues");
        near(px, f(&z["r"]["px"]), "scaleBar px");
        assert_eq!(words, s(&z["r"]["words"]));
    }
    for z in arr(&c["ways"]) {
        let from = (8000.0, -5200.0);
        assert_eq!(ec::way_words(from, (from.0 + f(&z["dx"]), from.1 + f(&z["dy"]))), s(&z["w"]), "{z}");
    }
    for z in arr(&c["edges"]) {
        let (x, y, a) = ec::edge_pointer(f(&z["x"]), f(&z["y"]), w, hh);
        near(x, f(&z["e"]["x"]), "edgePointer x");
        near(y, f(&z["e"]["y"]), "edgePointer y");
        near(a, f(&z["e"]["a"]), "edgePointer a");
    }
}

#[test]
fn chart_model_matches_the_js() {
    let Some(fx) = fixture() else { return };
    let c = &fx["chart"];
    let (w, hh) = (f(&c["W"]), f(&c["H"]));
    let isles: Vec<ec::Isle> = arr(&c["isles"]).iter().map(isle).collect();
    for m in arr(&c["models"]) {
        let j = &m["word"];
        let word = ec::ChartWord {
            px: f(&j["px"]),
            py: f(&j["py"]),
            yaw: f(&j["yaw"]),
            charted: arr(&j["charted"]).iter().filter_map(|k| isles.iter().find(|i| i.key == s(k)).cloned()).collect(),
            home: isle(&c["home"]),
            stats: ec::Stats {
                charted: j["stats"]["charted"].as_i64().unwrap_or(0),
                deepest: j["stats"]["deepest"].as_i64().unwrap_or(0),
                crossings: j["stats"]["crossings"].as_i64().unwrap_or(0),
                legends: j["stats"]["legends"].as_i64().unwrap_or(0),
            },
            pvp: j["pvp"] == true,
            storm: j["storm"].is_object().then(|| ec::Storm {
                x: f(&j["storm"]["x"]),
                y: f(&j["storm"]["y"]),
                r: f(&j["storm"]["r"]),
            }),
            ..Default::default()
        };
        let got = ec::chart_model(&word, view(&m["v"]), w, hh, None, m["picked"].as_str());
        let what = format!("view {} pick {}", m["v"], m["picked"]);
        assert_eq!(got.isles.len(), arr(&m["isles"]).len(), "isles {what}");
        for (a, b) in got.isles.iter().zip(arr(&m["isles"])) {
            assert_eq!(a.key, s(&b["key"]));
            near(a.x, f(&b["x"]), "isle x");
            near(a.y, f(&b["y"]), "isle y");
            near(a.r, f(&b["r"]), "isle r");
            near(a.icon, f(&b["icon"]), "isle icon");
            assert_eq!(a.home, b["home"] == true);
            assert_eq!(a.label, b["label"] == true, "label {} {what}", a.key);
            same_box(a.boxed, &b["box"], &format!("isle box {} {what}", a.key));
        }
        assert_eq!(got.bands.len(), arr(&m["bands"]).len(), "bands");
        for (a, b) in got.bands.iter().zip(arr(&m["bands"])) {
            near(a.0, f(&b["x"]), "band x");
            assert_eq!(a.1, s(&b["name"]));
            assert_eq!(a.2, b["line"] == true);
        }
        assert_eq!(got.veil, m["veil"].as_f64(), "veil");
        assert_eq!(got.depths.len(), arr(&m["depths"]).len(), "depths");
        for (a, b) in got.depths.iter().zip(arr(&m["depths"])) {
            assert_eq!(a.0, s(&b["id"]));
            near(a.1, f(&b["x0"]), "depth x0");
            near(a.2, f(&b["x1"]), "depth x1");
        }
        assert_eq!(got.ruler.len(), arr(&m["ruler"]).len(), "ruler");
        for (a, b) in got.ruler.iter().zip(arr(&m["ruler"])) {
            assert_eq!(a.id, s(&b["id"]));
            near(a.x0, f(&b["x0"]), "ruler x0");
            near(a.x1, f(&b["x1"]), "ruler x1");
            assert_eq!(a.words.map(str::to_string), opt_s(&b["words"]), "ruler words");
        }
        for k in 0..4 {
            near(got.edge[k], f(&m["edge"][k]), "edge");
        }
        let xs: Vec<f64> = arr(&m["grid"]["xs"]).iter().map(f).collect();
        let ys: Vec<f64> = arr(&m["grid"]["ys"]).iter().map(f).collect();
        assert_eq!(got.grid.0.len(), xs.len(), "grid xs");
        assert_eq!(got.grid.1.len(), ys.len(), "grid ys");
        for (a, b) in got.grid.0.iter().zip(&xs).chain(got.grid.1.iter().zip(&ys)) {
            near(*a, *b, "grid");
        }
        let sh = &m["ship"];
        near(got.ship.x, f(&sh["x"]), "ship x");
        near(got.ship.y, f(&sh["y"]), "ship y");
        assert_eq!(got.ship.on, sh["on"] == true);
        assert_eq!(got.ship.way, s(&sh["way"]));
        assert_eq!(got.ship.label.as_ref().map(|l| l.2.clone()), opt_s(&sh["label"]["words"]));
        same_box(got.ship.label.as_ref().map(|l| l.3), &sh["label"]["box"], "ship label box");
        assert_eq!(got.peace.is_some(), m["peace"].is_object(), "peace");
        if let Some(p) = got.peace {
            near(p.0, f(&m["peace"]["x"]), "peace x");
            near(p.2, f(&m["peace"]["r"]), "peace r");
            assert_eq!(p.4, m["peace"]["named"] == true);
        }
        assert_eq!(got.storm.is_some(), m["storm"].is_object(), "storm");
        if let Some(st) = got.storm {
            near(st.0, f(&m["storm"]["x"]), "storm x");
            near(st.2, f(&m["storm"]["r"]), "storm r");
            assert_eq!(st.3, m["storm"]["named"] == true);
        }
        assert_eq!(got.pick.is_some(), m["pick"].is_object(), "pick {what}");
        if let Some(p) = &got.pick {
            assert_eq!(p.title, s(&m["pick"]["title"]));
            assert_eq!(p.words, s(&m["pick"]["words"]));
            same_box(Some(p.boxed), &m["pick"]["box"], "pick box");
        }
        assert_eq!(got.title, s(&m["title"]));
        assert_eq!(got.sub, s(&m["sub"]));
    }
}
