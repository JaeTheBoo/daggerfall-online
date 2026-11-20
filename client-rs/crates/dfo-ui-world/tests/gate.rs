//! The gate's and the Elite Breach's pure models match the JS (conformance/assets/worldui_gate.mjs): the chart's
//! numbers and model, the title card, the ground view, the ring's texels, a half's line, the countdowns, and the
//! breach's clocks, ranks, recap lines, company and party rows, the fall, the door marker, the form factor, the
//! touch and pad maps and the danger palettes.
use dfo_ui_world::elitegates as eg;
use dfo_ui_world::gate as g;
use serde_json::Value;

fn fixture() -> Option<Value> {
    let p =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/worldui_gate.json");
    let text = std::fs::read_to_string(p).ok()?;
    Some(serde_json::from_str(&text).expect("fixture is JSON"))
}

fn f(v: &Value) -> f64 {
    v.as_f64().unwrap_or(f64::NAN)
}

fn opt_f(v: &Value) -> Option<f64> {
    v.as_f64()
}

fn s(v: &Value) -> &str {
    v.as_str().unwrap_or("")
}

fn rgb(v: &Value) -> Option<[f64; 3]> {
    v.as_array().map(|a| [f(&a[0]), f(&a[1]), f(&a[2])])
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9 * (1.0 + b.abs())
}

#[test]
fn chart_numbers_and_shares_match() {
    let Some(x) = fixture() else { return };
    for c in x["gate"]["numbers"].as_array().unwrap() {
        assert_eq!(g::chart_number(f(&c[0])), s(&c[1]), "{c}");
    }
    for c in x["gate"]["shares"].as_array().unwrap() {
        assert_eq!(g::chart_share(f(&c[0]), f(&c[1])), s(&c[2]), "{c}");
    }
    for c in x["gate"]["countdowns"].as_array().unwrap() {
        assert_eq!(g::countdown_text(f(&c[0])), s(&c[1]), "{c}");
    }
}

#[test]
fn damage_charts_match() {
    let Some(x) = fixture() else { return };
    for c in x["gate"]["charts"].as_array().unwrap() {
        let dm: Vec<g::DmRow> = c["dm"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| g::DmRow {
                n: s(&r["n"]).into(),
                l: r["l"].as_i64().unwrap(),
                d: f(&r["d"]),
                h: f(&r["h"]),
                b: f(&r["b"]),
                x: f(&r["x"]),
                f: f(&r["f"]),
                a: opt_f(&r["a"]),
                hl: opt_f(&r["hl"]),
            })
            .collect();
        let got =
            g::damage_chart_model(&dm, c["n"].as_i64(), "The Warden", c["me"].as_str(), 0.0, f(&c["now"]), "Crystals");
        let m = &c["m"];
        let Some(got) = got else {
            assert!(m.is_null(), "{c}");
            continue;
        };
        assert!(close(got.alpha, f(&m["alpha"])), "alpha {c}");
        assert_eq!(got.entering, m["entering"].as_bool().unwrap());
        assert_eq!(got.sub, s(&m["sub"]));
        assert_eq!(got.more, s(&m["more"]));
        let head: Vec<&str> = m["head"].as_array().unwrap().iter().map(s).collect();
        assert_eq!(got.head, head);
        let row_eq = |r: &g::ChartRow, w: &Value| {
            assert_eq!(r.rank as i64, w["rank"].as_i64().unwrap());
            assert_eq!(r.name, s(&w["name"]));
            assert_eq!(r.level, s(&w["level"]));
            assert_eq!(r.damage, s(&w["damage"]));
            assert!(close(r.frac, f(&w["frac"])));
            assert_eq!(
                (r.share.as_str(), r.blows.as_str(), r.best.as_str()),
                (s(&w["share"]), s(&w["blows"]), s(&w["best"]))
            );
            assert_eq!((r.crystals.as_str(), r.falls.as_str()), (s(&w["crystals"]), s(&w["falls"])));
            assert_eq!(r.mine, w["mine"].as_bool().unwrap());
            assert_eq!(r.host.as_deref(), w["host"].as_str());
            assert_eq!(r.heal.as_deref(), w["heal"].as_str());
        };
        let rows = m["rows"].as_array().unwrap();
        assert_eq!(got.rows.len(), rows.len());
        got.rows.iter().zip(rows).for_each(|(r, w)| row_eq(r, w));
        match (&got.mine, m["mine"].is_null()) {
            (Some(r), false) => row_eq(r, &m["mine"]),
            (None, true) => {}
            _ => panic!("mine differs {c}"),
        }
    }
}

#[test]
fn title_cards_match() {
    let Some(x) = fixture() else { return };
    for c in x["gate"]["titles"].as_array().unwrap() {
        let main = if c == &x["gate"]["titles"][8] { "" } else { "Main" };
        let beat = g::Beat {
            kind: "wake".into(),
            at: 1000.0,
            until: 4000.0,
            kicker: "K".into(),
            main: main.into(),
            sub: "Sub".into(),
            color: None,
        };
        let got = g::title_card_model(&beat, f(&c["now"]));
        let m = &c["m"];
        match got {
            None => assert!(m.is_null(), "{c}"),
            Some(t) => {
                assert_eq!(t.key, s(&m["key"]));
                assert!(close(t.alpha, f(&m["alpha"])), "{c}");
                assert_eq!(t.fresh, m["fresh"].as_bool().unwrap());
            }
        }
    }
}

#[test]
fn ground_views_match() {
    let Some(x) = fixture() else { return };
    for c in x["gate"]["grounds"].as_array().unwrap() {
        let p = &c["peril"];
        let peril = (!p.is_null()).then(|| g::Peril {
            name: s(&p["name"]).into(),
            order: p["order"].as_str().map(Into::into),
            t: f(&p["t"]),
            now: p["now"].as_bool().unwrap_or(false),
            color: rgb(&p["color"]),
            arrow: opt_f(&p["arrow"]),
        });
        let inside = c["inside"].as_bool().unwrap();
        let gi = g::GroundIn {
            inside,
            ground: if inside { "Rime".into() } else { String::new() },
            color: Some([1.0, 0.5, 0.2]),
            bite_at: opt_f(&c["biteAt"]).unwrap_or(f64::NEG_INFINITY),
            bite_color: Some([1.0, 0.0, 0.0]),
            now: f(&c["now"]),
            peril,
            blind_at: opt_f(&c["blindAt"]).unwrap_or(f64::NEG_INFINITY),
        };
        let got = g::ground_view_model(&gi);
        let m = &c["m"];
        let Some(v) = got else {
            assert!(m.is_null(), "{c}");
            continue;
        };
        assert!(close(v.edge, f(&m["edge"])), "edge {c}");
        assert!(close(v.blind, f(&m["blind"])), "blind {c}");
        assert_eq!(format!("{}, {}, {}", v.rgb[0], v.rgb[1], v.rgb[2]), s(&m["rgb"]));
        assert_eq!(v.warn.as_deref(), m["warn"].as_str());
        assert_eq!(v.arrow, opt_f(&m["arrow"]));
    }
}

#[test]
fn ring_texels_and_halves_match() {
    let Some(x) = fixture() else { return };
    for c in x["gate"]["rings"].as_array().unwrap() {
        let m = g::GateRing { cx: f(&c["m"]["cx"]), cy: f(&c["m"]["cy"]), r: f(&c["m"]["r"]) };
        let i = |k: &str| c[k].as_i64().unwrap() as i32;
        let want: Vec<(i32, i32)> = c["t"]
            .as_array()
            .unwrap()
            .iter()
            .map(|p| (p[0].as_i64().unwrap() as i32, p[1].as_i64().unwrap() as i32))
            .collect();
        assert_eq!(g::gate_ring_texels(&m, i("ox"), i("oy"), i("w"), i("h")), want);
    }
    for c in x["gate"]["halves"].as_array().unwrap() {
        let h = g::HalfIn {
            kneels: c["kn"].as_i64().unwrap(),
            stun_until: f(&c["su"]),
            shield_until: f(&c["sh"]),
            alone: c["lo"].as_bool().unwrap(),
        };
        assert_eq!(g::half_state(&h, f(&c["now"])), s(&c["t"]), "{c}");
    }
}

#[test]
fn breach_words_match() {
    let Some(x) = fixture() else { return };
    let e = &x["eg"];
    for c in e["clocks"].as_array().unwrap() {
        assert_eq!(eg::eg_board_clock(f(&c[0])), s(&c[1]));
    }
    for c in e["counts"].as_array().unwrap() {
        assert_eq!(eg::eg_count_text(f(&c[0])), s(&c[1]));
    }
    for c in e["ranks"].as_array().unwrap() {
        assert_eq!(eg::eg_rank_text(f(&c[0])), s(&c[1]));
    }
    for c in e["lines"].as_array().unwrap() {
        assert_eq!(eg::eg_board_line(s(&c["k"]), s(&c["br"]), c["rank"].as_i64().unwrap()), s(&c["t"]), "{c}");
    }
    for c in e["members"].as_array().unwrap() {
        let m = &c["m"];
        let r = eg::RecapMember {
            numeral: s(&m["numeral"]).into(),
            name: s(&m["name"]).into(),
            falls: m["falls"].as_i64().unwrap(),
            recall: s(&m["recall"]).into(),
            left: s(&m["left"]).into(),
            share: m["share"].as_str().map(Into::into),
            healed: opt_f(&m["healed"]),
        };
        assert_eq!(eg::eg_recap_member_line(&r), s(&c["t"]), "{c}");
    }
    for c in e["names"].as_array().unwrap() {
        let n: Vec<String> = c[0].as_array().unwrap().iter().map(|v| s(v).to_string()).collect();
        assert_eq!(eg::eg_names_text(&n), s(&c[1]));
    }
}

fn company(e: &Value) -> Vec<eg::Member> {
    e["co"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| {
            let b = |i: usize| c[i].as_i64().unwrap() == 1;
            eg::Member {
                sub: s(&c[0]).into(),
                name: s(&c[1]).into(),
                n: c[2].as_i64().unwrap(),
                alive: b(3),
                home: b(4),
                inside: b(5),
                witness: b(6),
                forsaken: b(7),
                falls: c[8].as_i64().unwrap(),
                recall: b(9),
            }
        })
        .collect()
}

#[test]
fn company_and_party_rows_match() {
    let Some(x) = fixture() else { return };
    let e = &x["eg"];
    let co = company(e);
    assert_eq!(eg::eg_company_rows(&co), s(&e["company"]));
    for c in e["parties"].as_array().unwrap() {
        let pin = eg::PartyIn {
            trial: s(&c["sg"]) == "trial",
            hall_woke: f(&c["hw"]),
            marks: vec![
                ("s1".into(), 2, 99_999.0),
                ("s1".into(), 3, 99_999.0),
                ("s1".into(), 2, 99_999.0),
                ("s2".into(), 5, 99_999.0),
                ("s2".into(), 3, 10.0),
            ],
            mementos: vec![("s3".into(), Some("s2".into()))],
        };
        let absent = vec![("s1".to_string(), 1000.0), ("s2".to_string(), 8000.0)];
        let roads: Vec<(String, i64)> = if c["split"].as_bool().unwrap() {
            vec![("s1".into(), 0), ("s2".into(), 1)]
        } else {
            vec![("s1".into(), 0)]
        };
        let got = eg::eg_party_rows(&co, &pin, 60_000.0, &absent, &roads);
        let want = c["rows"].as_array().unwrap();
        assert_eq!(got.len(), want.len());
        for ((k, r), w) in got.iter().zip(want) {
            let w1 = &w[1];
            assert_eq!(k, s(&w[0]));
            assert_eq!(r.label, s(&w1["label"]), "{c}");
            assert_eq!(r.state, s(&w1["state"]));
            assert_eq!(
                (r.cracked, r.memento, r.carries),
                (w1["cracked"].as_bool().unwrap(), w1["memento"].as_bool().unwrap(), w1["carries"].as_bool().unwrap())
            );
            assert_eq!(r.road, s(&w1["road"]));
            match (r.absent, w1["absent"].is_null()) {
                (Some((l, fr)), false) => {
                    assert!(close(l, f(&w1["absent"]["left"])) && close(fr, f(&w1["absent"]["frac"])))
                }
                (None, true) => {}
                _ => panic!("absent differs {c}"),
            }
        }
    }
}

#[test]
fn falls_doors_and_layouts_match() {
    let Some(x) = fixture() else { return };
    let e = &x["eg"];
    for c in e["falls"].as_array().unwrap() {
        let fl = &c["f"];
        let fall = eg::Fall {
            at: f(&fl["at"]),
            down: fl["down"].as_bool().unwrap(),
            fin: fl["fin"].as_bool().unwrap(),
            lost: fl["lost"].as_i64().unwrap(),
        };
        let got = eg::eg_fall_model(&fall, f(&c["now"]), c["still"].as_bool().unwrap());
        let m = &c["m"];
        let Some(got) = got else {
            assert!(m["none"].as_bool().unwrap_or(false), "{c}");
            continue;
        };
        assert_eq!(got.phase, s(&m["phase"]), "{c}");
        assert!(
            close(got.sink, f(&m["sink"])) && close(got.sat, f(&m["sat"])) && close(got.veil, f(&m["veil"])),
            "{c}"
        );
        assert_eq!(got.eye, s(&m["eye"]));
        match (&got.card, m["card"].is_null()) {
            (Some(k), false) => {
                assert_eq!(
                    (k.main.as_str(), k.sub.as_str(), k.lost.as_str()),
                    (s(&m["card"]["main"]), s(&m["card"]["sub"]), s(&m["card"]["lost"]))
                );
                assert!(close(k.alpha, f(&m["card"]["alpha"])));
            }
            (None, true) => {}
            _ => panic!("card differs {c}"),
        }
    }
    for c in e["dither"].as_array().unwrap() {
        assert_eq!(eg::eg_dither_cells(f(&c[0])).len() as i64, c[1].as_i64().unwrap());
    }
    for c in e["doors"].as_array().unwrap() {
        let d = eg::eg_door_marker(1.0, 2.0, f(&c["x"]), f(&c["z"]), f(&c["yaw"]));
        let m = &c["m"];
        assert!(close(d.rel, f(&m["rel"])), "{c}");
        assert_eq!(d.ahead, m["ahead"].as_bool().unwrap());
        assert!(close(d.x, f(&m["x"])) && close(d.y, f(&m["y"])) && close(d.dist, f(&m["dist"])), "{c}");
    }
    for c in e["ff"].as_array().unwrap() {
        assert_eq!(eg::eg_form_factor(f(&c[0]), f(&c[1])), s(&c[2]));
    }
    for c in e["touch"].as_array().unwrap() {
        let b = |k: &str| c[k].as_bool().unwrap();
        let got = eg::eg_touch_buttons(b("witness"), b("rest"), b("bridge"), f(&c["ping"]));
        let want: Vec<(String, String)> =
            c["b"].as_array().unwrap().iter().map(|v| (s(&v["id"]).into(), s(&v["label"]).into())).collect();
        let got: Vec<(String, String)> = got.into_iter().map(|(i, l)| (i.to_string(), l)).collect();
        assert_eq!(got, want, "{c}");
    }
    for c in e["pads"].as_array().unwrap() {
        let o = &c["o"];
        let b = |k: &str| o[k].as_bool().unwrap_or(false);
        let up = eg::PadUp { recap: b("recap"), panel: b("panel"), witness: b("witness"), bridge: b("bridge") };
        let got = eg::eg_pad_act(s(&c["dir"]), s(&c["kind"]), up);
        let a = &c["a"];
        let want = if a.is_null() {
            None
        } else {
            let d = a["d"].as_i64().unwrap_or(0) as i32;
            Some(match s(&a["k"]) {
                "close" => eg::PadAct::Close,
                "focus" => eg::PadAct::Focus(d),
                "take" => eg::PadAct::Take,
                "no" => eg::PadAct::No,
                "watch" => eg::PadAct::Watch(d),
                "ping" => eg::PadAct::Ping,
                "forsake" => eg::PadAct::Forsake,
                _ => eg::PadAct::Bridge,
            })
        };
        assert_eq!(got, want, "{c}");
    }
}

#[test]
fn danger_palettes_and_sight_match() {
    let Some(x) = fixture() else { return };
    let e = &x["eg"];
    for c in e["cvd"].as_array().unwrap() {
        let lab = eg::eg_cvd(rgb(&c["c"]).unwrap(), c["k"].as_str());
        let want = rgb(&c["lab"]).unwrap();
        assert!((0..3).all(|i| (lab[i] - want[i]).abs() < 1e-9), "{c}");
    }
    for c in e["dist"].as_array().unwrap() {
        let d = eg::eg_cvd_distance([1.0, 0.24, 0.28], [1.0, 0.82, 0.38], c["k"].as_str());
        assert!((d - f(&c["d"])).abs() < 1e-9);
    }
    for c in e["fills"].as_array().unwrap() {
        assert_eq!(eg::eg_fill_of(c[0].as_f64()), f(&c[1]), "{c}");
    }
    for c in e["palettes"].as_array().unwrap() {
        let p = eg::eg_palette_of(s(&c["k"]));
        assert_eq!((p.key, p.name), (s(&c["key"]), s(&c["name"])));
        assert_eq!(
            (p.danger, p.safety, p.hazard),
            (rgb(&c["danger"]).unwrap(), rgb(&c["safety"]).unwrap(), rgb(&c["hazard"]).unwrap())
        );
        assert_eq!((p.keyline as i64, p.hatch as i64), (c["keyline"].as_i64().unwrap(), c["hatch"].as_i64().unwrap()));
    }
}
