//! The trade and land pages match the JS (conformance/assets/social_c.mjs): the Market's words and views, the Sigil
//! Broker's labels, the Stable's words, the Seat tab's own sentences and the Family tree's pan and zoom. Skips when
//! the fixture has not been written (`node conformance/run-all.mjs`).
use dfo_ui_social::broker::{
    broker_refusal, broker_sold, broker_turn_text, buy_label, insignia_label, panoply_label, panoply_rows, panoply_why,
    purse_text, stones_text, BrokerOffer, Insignia, OfferState, PANOPLY,
};
use dfo_ui_social::family::{
    centre_on, model_line, model_word, no_family_line, zoom_about, Model, NoFamily, TreeView, FAMILY_HOWTO_WORDS,
    FAMILY_PAGES, SEAT_HINT, TREE_NODE_H, TREE_NODE_W, TREE_ROW_H, TREE_SLOT_W, TREE_ZOOM_MAX, TREE_ZOOM_MIN,
    TREE_ZOOM_STEP,
};
use dfo_ui_social::holdings::{far_words, option_path, stable_words, StableModel, StableView, Transport};
use dfo_ui_social::market::{arrival_text, words, MarketView, MARKET_PAGES_MAX, MARKET_SHOWN, MARKET_VIEW_GROUPS};
use dfo_ui_social::seat::{
    self, panels, seat_about, seat_guide_open, seat_may_pledge_here, seat_next_step, seat_span_words,
    seat_tribute_line, Pledge, Seat, SeatData, SeatMine,
};
use serde_json::Value;

fn fixture() -> Option<Value> {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/social_c.json");
    let text = std::fs::read_to_string(p).ok()?;
    Some(serde_json::from_str(&text).expect("fixture is JSON"))
}

fn s(v: &Value) -> &str {
    v.as_str().unwrap()
}
fn f(v: &Value) -> f64 {
    v.as_f64().unwrap()
}
fn i(v: &Value) -> i64 {
    v.as_i64().unwrap()
}
fn b(v: &Value) -> bool {
    v.as_bool().unwrap()
}

#[test]
fn market_matches_the_js() {
    let Some(fx) = fixture() else { return };
    let m = &fx["market"];
    for c in m["arrival"].as_array().unwrap() {
        assert_eq!(arrival_text(f(&c[0]), 0.0), s(&c[1]), "{c}");
    }
    let views: Vec<_> = m["views"].as_array().unwrap().iter().map(|v| (s(&v[0]), s(&v[1]))).collect();
    let ours: Vec<_> = MarketView::ALL.iter().map(|v| (v.id(), v.label())).collect();
    assert_eq!(views, ours);
    let groups: Vec<_> = m["groups"]
        .as_array()
        .unwrap()
        .iter()
        .map(|g| (s(&g[0]).to_string(), g[1].as_array().unwrap().iter().map(|v| s(v).to_string()).collect::<Vec<_>>()))
        .collect();
    let ours: Vec<_> = MARKET_VIEW_GROUPS
        .iter()
        .map(|(p, v)| (p.to_string(), v.iter().map(|v| v.id().to_string()).collect()))
        .collect();
    assert_eq!(groups, ours);
    for v in MarketView::ALL {
        let want: Vec<&str> =
            m["sorts"].get(v.id()).map_or(vec![], |a| a.as_array().unwrap().iter().map(s).collect::<Vec<_>>());
        assert_eq!(v.sorts(), want.as_slice(), "{}", v.id());
        assert_eq!(v.paged(), m["paged"].as_array().unwrap().iter().any(|p| s(p) == v.id()));
    }
    assert_eq!((m["shown"].as_u64(), m["pagesMax"].as_u64()), (Some(MARKET_SHOWN), Some(MARKET_PAGES_MAX)));
    let w = &m["words"];
    for (k, ours) in [
        ("reading", words::READING),
        ("slow", words::SLOW),
        ("settled", words::SETTLED),
        ("suppliers", words::SUPPLIERS),
        ("noMaterials", words::NO_MATERIALS),
        ("noCrafted", words::NO_CRAFTED),
        ("noGoods", words::NO_GOODS),
        ("noGoodsKind", words::NO_GOODS_KIND),
        ("noOrders", words::NO_ORDERS),
        ("noHistory", words::NO_HISTORY),
        ("noListings", words::NO_LISTINGS),
        ("yourListings", words::YOUR_LISTINGS),
        ("noStores", words::NO_STORES),
    ] {
        assert_eq!(s(&w[k]), ours, "{k}");
    }
}

#[test]
fn broker_matches_the_js() {
    let Some(fx) = fixture() else { return };
    let x = &fx["broker"];
    for c in x["turn"].as_array().unwrap() {
        assert_eq!(broker_turn_text(f(&c[0])), s(&c[1]));
    }
    for c in x["purse"].as_array().unwrap() {
        assert_eq!(purse_text(i(&c[0]), i(&c[1])), s(&c[2]));
    }
    for c in x["stones"].as_array().unwrap() {
        assert_eq!(stones_text(i(&c[0])), s(&c[1]));
    }
    for (k, v) in x["refusals"].as_object().unwrap() {
        assert_eq!(broker_refusal(k), s(v));
    }
    assert_eq!(broker_sold("The Warden", 6), s(&x["sold"]));
    for c in x["offers"].as_array().unwrap() {
        let st = &c[0];
        let o = BrokerOffer {
            price: i(&st["price"]),
            state: OfferState { ok: b(&st["ok"]), reason: st["reason"].as_str().unwrap_or("").into() },
            ..BrokerOffer::default()
        };
        assert_eq!(buy_label(&o, i(&st["have"])), s(&c[1]));
    }
    for c in x["insig"].as_array().unwrap() {
        let g = Insignia { owned: b(&c[0]), worn: b(&c[1]), price: 40, ..Insignia::default() };
        assert_eq!(insignia_label(&g, i(&c[4]), b(&c[2]), b(&c[3])), s(&c[5]), "{c}");
    }
    let sink = i(&x["sink"]);
    for c in x["pan"].as_array().unwrap() {
        let rows = panoply_rows(c[0].as_str());
        let r = &rows[c[3].as_u64().unwrap() as usize];
        assert_eq!((r.bought, r.spent), (b(&c[4]), b(&c[5])));
        assert_eq!(panoply_label(r, i(&c[1]), sink, b(&c[2])), s(&c[6]), "{c}");
        assert_eq!(panoply_why(r, i(&c[1]), sink), s(&c[7]), "{c}");
    }
    let names: Vec<_> = x["names"].as_array().unwrap().iter().map(|n| (s(&n[0]), s(&n[1]))).collect();
    assert_eq!(names, PANOPLY.iter().map(|(_, n, k)| (*n, *k)).collect::<Vec<_>>());
}

#[test]
fn stable_matches_the_js() {
    let Some(fx) = fixture() else { return };
    let h = &fx["holdings"];
    let cases = h["cases"].as_array().unwrap();
    assert!(cases.len() > 1000);
    for c in cases {
        let view = StableView {
            persistence: b(&c["persistence"]),
            has_horse: b(&c["hasHorse"]),
            has_cart: b(&c["hasCart"]),
            transport: match s(&c["transport"]) {
                "Horse" => Transport::Horse,
                "Cart" => Transport::Cart,
                _ => Transport::Foot,
            },
            horse_mode: i(&c["horseMode"]) as u8,
            wagon_mode: i(&c["wagonMode"]) as u8,
            horse_at: Some(1500.0),
            wagon_at: Some(40.5),
            horse_stabled: b(&c["stabled"]),
            wagon_stabled: !b(&c["stabled"]),
            ..StableView::default()
        };
        let m = StableModel {
            hcc: b(&c["hcc"]),
            has_horse: view.has_horse,
            has_cart: view.has_cart,
            view: Some(view),
            ..StableModel::default()
        };
        let (horse, wagon) = stable_words(&m);
        let out = |w: Option<dfo_ui_social::holdings::Words>| w.map(|w| (w.state.to_string(), w.away, w.line));
        let want = |v: &Value| v.as_array().map(|a| (s(&a[0]).to_string(), b(&a[1]), s(&a[2]).to_string()));
        assert_eq!(out(horse), want(&c["horse"]), "{c}");
        assert_eq!(out(wagon), want(&c["wagon"]), "{c}");
    }
    for c in h["far"].as_array().unwrap() {
        assert_eq!(far_words(c[0].as_f64()), s(&c[1]), "{c}");
    }
    for c in h["paths"].as_array().unwrap() {
        assert_eq!(option_path(s(&c[0])), s(&c[1]));
    }
}

#[test]
fn seat_matches_the_js() {
    let Some(fx) = fixture() else { return };
    let x = &fx["seat"];
    let here = Seat { key: 7, name: "Wayrest".into(), region: 17 };
    assert_eq!(seat_about(&here), s(&x["about"]));
    for c in x["next"].as_array().unwrap() {
        let d = &c["d"];
        let mine = d["mine"].as_object().map(|m| {
            let rank = i(&m["rank"]);
            SeatMine {
                may_pledge: rank <= 1,
                may_tribute: rank == 0,
                pledges: m["pledges"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|p| Pledge {
                        region: i(&p["region"]),
                        key: i(&p["key"]),
                        held: p["held"].as_bool() == Some(true),
                    })
                    .collect(),
                seasoned: b(&m["seasoned"]),
                bound_elsewhere: m["bound"].as_str().is_some_and(|g| g != s(&m["guild"])),
                tribute_room: 0,
            }
        });
        let data = SeatData {
            phase: s(&d["phase"]).into(),
            reckoning_at: d["reckoningAt"].as_f64(),
            turning_at: d["turningAt"].as_f64(),
            mine,
        };
        let name_of = |k: i64| (k == 9).then(|| "Kambria".to_string());
        assert_eq!(seat_next_step(&here, &data, &name_of, 1000.0), s(&c["step"]), "{d}");
        assert_eq!(seat_may_pledge_here(&here, &data), b(&c["may"]), "{d}");
        assert_eq!(seat_guide_open(&here, Some(&data)), b(&c["open"]), "{d}");
    }
    for c in x["span"].as_array().unwrap() {
        assert_eq!(seat_span_words(f(&c[0])), s(&c[1]));
    }
    for c in x["tribute"].as_array().unwrap() {
        assert_eq!(seat_tribute_line(i(&c[0])), s(&c[1]));
    }
    let p = &x["panels"];
    for (k, ours) in [
        ("about", panels::ABOUT),
        ("guide", panels::GUIDE),
        ("words", panels::WORDS),
        ("week", panels::WEEK),
        ("battle", panels::BATTLE),
        ("standings", panels::STANDINGS),
        ("mine", panels::MINE),
        ("holding", panels::HOLDING),
        ("chronicle", panels::CHRONICLE),
    ] {
        assert_eq!(s(&p[k]), ours);
    }
    let phases: Vec<_> = x["phases"].as_array().unwrap().iter().map(|p| (s(&p[0]), s(&p[1]))).collect();
    assert_eq!(phases, seat::SEAT_PHASES.to_vec());
    assert_eq!(
        (s(&x["words"]["reading"]), s(&x["words"]["slow"]), s(&x["words"]["shut"])),
        (seat::READING, seat::SLOW, seat::SHUT)
    );
    let pl = &x["pledge"];
    assert_eq!(s(&pl[0]), seat::pledge_word("Wayrest"));
    assert_eq!(s(&pl[1]), seat::move_word("Wayrest"));
    assert_eq!(s(&pl[2]), seat::DROP_WORD);
    assert_eq!(s(&pl[3]), seat::full_word());
    assert_eq!(
        (s(&x["relinquish"]["arm"]), s(&x["relinquish"]["sure"])),
        (seat::RELINQUISH_ARM, seat::RELINQUISH_SURE)
    );
    let k = &x["consts"];
    assert_eq!(k[0].as_u64(), Some(seat::SEAT_PLEDGE_REGIONS_MAX as u64));
    assert_eq!(f(&k[1]), seat::SEAT_MEMBER_WAIT_S);
    assert_eq!(i(&k[2]), seat::TRIBUTE_MARKS_PER_INFLUENCE);
    assert_eq!(f(&k[3]), seat::SEAT_RELINQUISH_ARM_MS);
}

#[test]
fn family_matches_the_js() {
    let Some(fx) = fixture() else { return };
    let x = &fx["family"];
    let t: Vec<f64> = x["tree"].as_array().unwrap().iter().map(f).collect();
    assert_eq!(
        t,
        [TREE_NODE_W, TREE_NODE_H, TREE_SLOT_W, TREE_ROW_H, TREE_ZOOM_MIN, TREE_ZOOM_MAX, TREE_ZOOM_STEP].to_vec()
    );
    for c in x["zooms"].as_array().unwrap() {
        let v = zoom_about(TreeView { zoom: f(&c[0]), x: 12.0, y: -30.0 }, f(&c[1]), 100.0, 60.0);
        // serde_json reads a float to within an ulp or two
        let near = |a: f64, b: f64| (a - b).abs() < 1e-9;
        assert!(near(v.zoom, f(&c[2])) && near(v.x, f(&c[3])) && near(v.y, f(&c[4])), "{c}");
    }
    for c in x["centres"].as_array().unwrap() {
        let (x, y) = centre_on(f(&c[0]), f(&c[1]), 520.0, 340.0, f(&c[2]));
        assert!((x - f(&c[3])).abs() < 1e-9 && (y - f(&c[4])).abs() < 1e-9, "{c}");
    }
    let pages: Vec<_> = x["pages"].as_array().unwrap().iter().map(s).collect();
    assert_eq!(pages, FAMILY_PAGES.to_vec());
    assert_eq!((s(&x["howto"]), s(&x["seatHint"])), (FAMILY_HOWTO_WORDS, SEAT_HINT));
    for (m, c) in [Model::Bloodline, Model::Enduring].iter().zip(x["models"].as_array().unwrap()) {
        assert_eq!((model_word(*m), model_line(*m)), (s(&c[0]), s(&c[1])));
    }
    let why = [NoFamily::NoGame, NoFamily::LegacyOff, NoFamily::Casual, NoFamily::Online, NoFamily::NotYet];
    for (w, c) in why.iter().zip(x["noFamily"].as_array().unwrap()) {
        assert_eq!(no_family_line(*w), s(c));
    }
}
