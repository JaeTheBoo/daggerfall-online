//! The travel leftovers match the JS (conformance/assets/worldui_places.mjs): the paths overlay's cells and dots, the
//! junction map's pips, the travel view's route, edge marks, chevrons and crowds, and the location info rows.
use dfo_ui_world::travel::options::{location_info_rows, InfoBuilding};
use dfo_ui_world::travel::paths::{draw_location, draw_path, junction_direction_index};
use dfo_ui_world::travel::view::{
    chevron_degrees, declutter_travellers, edge_hold, route_runs, route_svg, Mark, Placed, Projected,
};
use serde_json::Value;

fn fixture() -> Option<Value> {
    let p =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/worldui_places.json");
    Some(serde_json::from_str(&std::fs::read_to_string(p).ok()?).expect("fixture is JSON"))
}

fn f(v: &Value) -> f64 {
    v.as_f64().unwrap()
}

fn u32s(v: &Value) -> Vec<u32> {
    v.as_array().unwrap().iter().map(|x| x.as_u64().unwrap() as u32).collect()
}

fn proj(v: &Value) -> Projected {
    Projected { x: f(&v[0]), y: f(&v[1]), front: v[2].as_bool().unwrap() }
}

#[test]
fn paths_overlay_matches_the_js() {
    let Some(fx) = fixture() else { return };
    let p = &fx["paths"];
    let px = p["px"].as_u64().unwrap() as u32;
    for c in p["pathCells"].as_array().unwrap() {
        let mut buf = vec![0u32; 15 * 15];
        draw_path(&mut buf, 5 * 15 + 5, 15, c[0].as_u64().unwrap() as u8, px);
        assert_eq!(buf, u32s(&c[1]), "path byte {}", c[0]);
    }
    for l in p["locs"].as_array().unwrap() {
        let mut buf = vec![0u32; 7 * 7];
        let hi = l[1].as_bool().unwrap().then_some(0xff00ff00);
        draw_location(&mut buf, 8, 7, px, l[0].as_bool().unwrap(), hi);
        assert_eq!(buf, u32s(&l[2]));
    }
    for j in p["junction"].as_array().unwrap() {
        assert_eq!(junction_direction_index(j[0].as_u64().unwrap() as u8), j[1].as_i64().unwrap());
    }
}

#[test]
fn travel_view_matches_the_js() {
    let Some(fx) = fixture() else { return };
    for r in fx["routes"].as_array().unwrap() {
        let pts: Vec<Option<Projected>> =
            r[0].as_array().unwrap().iter().map(|p| (!p.is_null()).then(|| proj(p))).collect();
        assert_eq!(route_svg(&route_runs(&pts, f(&r[1]), f(&r[2]))), r[3].as_str().unwrap());
    }
    for h in fx["holds"].as_array().unwrap() {
        let got = edge_hold(proj(h), 800.0, 600.0, 28.0, 60.0, 90.0);
        match got {
            None => assert!(h[3].is_null(), "{h}"),
            Some((x, y, a)) => {
                for (g, w) in [(x, &h[3]["x"]), (y, &h[3]["y"]), (a, &h[3]["angle"])] {
                    assert!((g - f(w)).abs() < 1e-9, "{h}: {g}");
                }
            }
        }
    }
    for c in fx["chevrons"].as_array().unwrap() {
        let got = chevron_degrees(proj(&c[0]), proj(&c[1]));
        assert_eq!(got.is_none(), c[2].is_null());
        if let Some(g) = got {
            assert!((g - f(&c[2])).abs() < 1e-9);
        }
    }
    let placed: Vec<Placed> = fx["placedIn"]
        .as_array()
        .unwrap()
        .iter()
        .map(|q| Placed {
            mark: Mark {
                key: q[0].as_str().unwrap().into(),
                label: q[1].as_str().unwrap().into(),
                kind: q[2].as_str().unwrap().into(),
                x: 0.0,
                y: 0.0,
                front: true,
                pick: false,
                badge: !q[6].is_null(),
            },
            x: f(&q[3]),
            y: f(&q[4]),
            held: q[5].as_bool().unwrap(),
        })
        .collect();
    let got = declutter_travellers(placed, (320.0, 220.0));
    let want = fx["crowd"].as_array().unwrap();
    assert_eq!(got.len(), want.len());
    for (g, w) in got.iter().zip(want) {
        assert_eq!(
            (g.mark.key.as_str(), g.mark.label.as_str(), g.mark.kind.as_str()),
            (w[0].as_str().unwrap(), w[1].as_str().unwrap(), w[2].as_str().unwrap())
        );
        assert_eq!((g.x, g.y, g.mark.badge), (f(&w[3]), f(&w[4]), !w[5].is_null()));
    }
}

#[test]
fn info_rows_match_the_js() {
    let Some(fx) = fixture() else { return };
    for c in fx["infos"].as_array().unwrap() {
        let b: Vec<InfoBuilding> = c[1]
            .as_array()
            .unwrap()
            .iter()
            .map(|x| InfoBuilding {
                building_type: x[0].as_u64().unwrap() as u32,
                display_name: x[1].as_str().unwrap().into(),
                named: x[2].as_bool().unwrap(),
            })
            .collect();
        let got = location_info_rows(c[0].as_u64().unwrap() as u32, &b, &|t| format!("type {t}"));
        match (got, &c[2]) {
            (None, w) => assert!(w.is_null()),
            (Some(g), w) => {
                assert_eq!(g.guilds, w["guilds"].as_str().unwrap());
                let rows: Vec<(u32, String, usize)> = w["rows"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|r| {
                        (
                            r["type"].as_u64().unwrap() as u32,
                            r["name"].as_str().unwrap().to_string(),
                            r["count"].as_u64().unwrap() as usize,
                        )
                    })
                    .collect();
                assert_eq!(g.rows, rows);
            }
        }
    }
}
