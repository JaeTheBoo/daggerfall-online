//! The held map and its ink match the JS (conformance/assets/worldui_held.mjs): the stage, the thumbs' key and the
//! cuffs, the coast tracing and rounding, the view's clamp, zoom and fit, the name placement, the cut at the Bay's
//! edge and the stitch, the contour, the floor strip, the orbit, the map scale and tab strip, the panel projection,
//! a place's way and the zoom settle.
use dfo_ui_world::canvas::Pt;
use dfo_ui_world::extautomap::{to_panel_screen, PanelCam};
use dfo_ui_world::heldmap::{
    extend_cuffs, held_stage_rect, held_stage_rect_arm, key_thumb_pixels, sheet_fits, thumb_box, way_words, Stage,
    ZoomSettle, HAND_CHROMA, THUMB_GROW,
};
use dfo_ui_world::ink::{
    boundary_segments, clamp_view, fit_view, ink_chain, link_segments, mark_kind, place_names, round_corners,
    simplify_chain, zoom_at, Band, InkMark, Limits, PanBox, View,
};
use dfo_ui_world::inkplan::{ease_orbit, floor_strip_layout, orbit_buttons_layout, Floor, FloorMarks, Orbit};
use dfo_ui_world::mapui::{
    grab_hit, map_scale_label, map_ui_scale, strip_layout, MapContext, MapScale, PaperBox, Sheet, SheetSlot,
};
use dfo_ui_world::tamriel::{
    bay_coast_ends, chaikin_capped, clip_outside_rect, contour_segments, drop_edge_runs, stitch_to_bay,
    view_leaves_bay, BAY_RECT, STITCH_REACH,
};
use serde_json::Value;

fn fixture() -> Option<Value> {
    let p =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/worldui_held.json");
    let text = std::fs::read_to_string(p).ok()?;
    Some(serde_json::from_str(&text).expect("fixture is JSON"))
}

fn f(v: &Value) -> f64 {
    v.as_f64().unwrap_or(f64::NAN)
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-9 * (1.0 + a.abs().max(b.abs())) || (a.is_nan() && b.is_nan())
}

fn pts(v: &Value) -> Vec<Pt> {
    v.as_array().unwrap().iter().map(|p| (f(&p[0]), f(&p[1]))).collect()
}

fn same_pts(a: &[Pt], b: &[Pt], what: &str) {
    assert_eq!(a.len(), b.len(), "{what}: {a:?} vs {b:?}");
    for (p, q) in a.iter().zip(b) {
        assert!(close(p.0, q.0) && close(p.1, q.1), "{what}: {p:?} vs {q:?}");
    }
}

fn view(v: &Value) -> View {
    View { ox: f(&v["ox"]), oy: f(&v["oy"]), scale: f(&v["scale"]) }
}

fn same_view(a: View, b: &Value, what: &str) {
    assert!(
        close(a.ox, f(&b["ox"])) && close(a.oy, f(&b["oy"])) && close(a.scale, f(&b["scale"])),
        "{what}: {a:?} vs {b}"
    );
}

fn limits(v: &Value) -> Limits {
    Limits {
        map_w: f(&v["mapW"]),
        map_h: f(&v["mapH"]),
        paper_w: f(&v["paperW"]),
        paper_h: f(&v["paperH"]),
        map_x0: v["mapX0"].as_f64().unwrap_or(0.0),
        map_y0: v["mapY0"].as_f64().unwrap_or(0.0),
    }
}

fn same_stage(a: Stage, b: &Value) {
    for (x, k) in [(a.x, "x"), (a.y, "y"), (a.w, "w"), (a.h, "h")] {
        assert!(close(x, f(&b[k])), "stage {k}: {a:?} vs {b}");
    }
}

#[test]
fn the_stage_matches() {
    let Some(fx) = fixture() else { return };
    for c in fx["stage"].as_array().unwrap() {
        let (w, h) = (f(&c[0]), f(&c[1]));
        same_stage(held_stage_rect(w, h), &c[2]);
        same_stage(held_stage_rect_arm(w, h), &c[3]);
    }
    for c in fx["fitsSheet"].as_array().unwrap() {
        let cs = pts(&c[0]);
        assert_eq!(sheet_fits(&[cs[0], cs[1], cs[2], cs[3]], f(&c[1]), f(&c[2]), 0.06), c[3].as_bool().unwrap());
    }
}

#[test]
fn tracing_and_rounding_match() {
    let Some(fx) = fixture() else { return };
    let (w, h) = (fx["mask"]["w"].as_i64().unwrap() as i32, fx["mask"]["h"].as_i64().unwrap() as i32);
    let bits: Vec<bool> = fx["mask"]["bits"].as_str().unwrap().chars().map(|c| c == '1').collect();
    let land = |x: i32, y: i32| bits[(y * w + x) as usize];
    let segs = boundary_segments(&land, w, h);
    assert_eq!(segs.len() as u64, fx["segs"].as_u64().unwrap());
    let chains = link_segments(&segs);
    let want = fx["chains"].as_array().unwrap();
    assert_eq!(chains.len(), want.len());
    for (c, wv) in chains.iter().zip(want) {
        same_pts(c, &pts(wv), "chain");
    }
    for (c, wv) in chains.iter().zip(fx["inkChains"].as_array().unwrap()) {
        same_pts(&ink_chain(c, 0.7), &pts(wv), "inkChain");
    }
    for c in fx["simplify"].as_array().unwrap() {
        same_pts(&simplify_chain(&pts(&c[0]), f(&c[1])), &pts(&c[2]), "simplify");
    }
    for c in fx["round"].as_array().unwrap() {
        same_pts(&round_corners(&pts(&c[0]), f(&c[1])), &pts(&c[2]), "round");
    }
    let segs2 = contour_segments(&land, w, h);
    let want: Vec<[f64; 4]> =
        fx["contour"].as_array().unwrap().iter().map(|s| [f(&s[0]), f(&s[1]), f(&s[2]), f(&s[3])]).collect();
    assert_eq!(segs2, want);
}

#[test]
fn the_view_matches() {
    let Some(fx) = fixture() else { return };
    for c in fx["clamp"].as_array().unwrap() {
        let l = limits(&c[0]);
        let pan = c[0].get("pan").map(|p| PanBox {
            x0: f(&p["x0"]),
            x1: f(&p["x1"]),
            y0: f(&p["y0"]),
            y1: f(&p["y1"]),
            me: Some((f(&p["me"][0]), f(&p["me"][1]))),
        });
        let prev = c[0].get("prev").map(view);
        same_view(clamp_view(view(&c[1]), &l, pan, prev), &c[2], "clamp");
    }
    for c in fx["zooms"].as_array().unwrap() {
        same_view(zoom_at(view(&c[0]), f(&c[1]), f(&c[2]), f(&c[3])), &c[4], "zoom");
    }
    let lim = Limits { map_w: 1000.0, map_h: 500.0, paper_w: 640.0, paper_h: 400.0, map_x0: 0.0, map_y0: 0.0 };
    let past =
        Limits { map_w: 3000.0, map_h: 2400.0, paper_w: 700.0, paper_h: 420.0, map_x0: -1400.0, map_y0: -1200.0 };
    let fits = fx["fits"].as_array().unwrap();
    same_view(fit_view(&lim, None), &fits[0], "fit");
    same_view(fit_view(&lim, Some((400.0, 300.0))), &fits[1], "fit focus");
    same_view(fit_view(&past, Some((-900.0, 600.0))), &fits[2], "fit past the Bay");
}

#[test]
fn names_are_placed_as_the_js_places_them() {
    let Some(fx) = fixture() else { return };
    let marks: Vec<InkMark> = fx["marks"]
        .as_array()
        .unwrap()
        .iter()
        .enumerate()
        .map(|(i, m)| {
            let ci = m[2].as_u64().unwrap() as u8;
            InkMark {
                x: f(&m[0]),
                y: f(&m[1]),
                color_index: ci,
                kind: mark_kind(ci),
                name: format!("Place {i}"),
                port: false,
                carriage: m[3].as_bool().unwrap(),
                hub: m[4].as_bool().unwrap(),
                seat: m[5].as_bool().unwrap(),
            }
        })
        .collect();
    let measure = |t: &str, size: f64, _city: bool| t.chars().count() as f64 * size * 0.5;
    for c in fx["names"].as_array().unwrap() {
        let (band, scale) = match c[0].as_str().unwrap() {
            "far" => (Band::Far, 3.0),
            "mid" => (Band::Mid, 4.0),
            _ => (Band::Near, 6.0),
        };
        let got = place_names(&marks, View { ox: 0.0, oy: 0.0, scale }, band, 640.0, 400.0, &measure);
        let want = c[1].as_array().unwrap();
        assert_eq!(got.len(), want.len(), "{band:?}");
        for (g, w) in got.iter().zip(want) {
            assert_eq!(g.mark as u64, w[0].as_u64().unwrap());
            assert!(close(g.x, f(&w[1])) && close(g.y, f(&w[2])) && close(g.w, f(&w[4])), "{g:?} vs {w}");
            assert!(close(g.b.y, f(&w[5][1])) && close(g.b.h, f(&w[5][3])));
        }
    }
}

#[test]
fn the_cut_at_the_bay_and_the_stitch_match() {
    let Some(fx) = fixture() else { return };
    for c in fx["clip"].as_array().unwrap() {
        let got = clip_outside_rect(&pts(&c[0]), BAY_RECT);
        let want = c[1].as_array().unwrap();
        assert_eq!(got.len(), want.len(), "clip {}", c[0]);
        for (g, w) in got.iter().zip(want) {
            same_pts(g, &pts(w), "clip");
        }
    }
    for c in fx["edgeRuns"].as_array().unwrap() {
        let got = drop_edge_runs(&pts(&c[0]), BAY_RECT);
        let want = c[1].as_array().unwrap();
        assert_eq!(got.len(), want.len());
        for (g, w) in got.iter().zip(want) {
            same_pts(g, &pts(w), "edge runs");
        }
    }
    let bay: Vec<Vec<Pt>> = vec![
        vec![(0.0, 120.0), (40.0, 140.0), (0.0, 200.0)],
        vec![(300.0, 0.0), (320.0, 40.0)],
        vec![(1000.0, 300.0), (960.0, 310.0)],
    ];
    let ends = bay_coast_ends(&bay);
    same_pts(&ends, &pts(&fx["ends"]), "ends");
    let input: Vec<Vec<Pt>> = fx["stitch"]["input"].as_array().unwrap().iter().map(pts).collect();
    let (out, joined) = stitch_to_bay(&input, &ends, STITCH_REACH);
    assert_eq!(joined as u64, fx["stitch"]["joined"].as_u64().unwrap());
    for (g, w) in out.iter().zip(fx["stitch"]["out"].as_array().unwrap()) {
        same_pts(g, &pts(w), "stitch");
    }
    for c in fx["chaikin"].as_array().unwrap() {
        let cut = c[2].as_f64().unwrap_or(f64::INFINITY);
        same_pts(&chaikin_capped(&pts(&c[0]), c[1].as_u64().unwrap() as usize, cut), &pts(&c[3]), "chaikin");
    }
    for c in fx["leaves"].as_array().unwrap() {
        assert_eq!(view_leaves_bay(view(&c[0]), f(&c[1]), f(&c[2])), c[3].as_bool().unwrap());
    }
}

#[test]
fn the_floor_strip_and_the_orbit_match() {
    let Some(fx) = fixture() else { return };
    for c in fx["strips"].as_array().unwrap() {
        let n = c[0].as_i64().unwrap() as i32;
        let floors: Vec<Floor> = (0..n).map(|i| Floor { index: i, label: format!("Floor {}", i + 1) }).collect();
        let o = &c[3];
        let ints = |v: &Value| v.as_array().map(|a| a.iter().map(|x| x.as_i64().unwrap() as i32).collect::<Vec<_>>());
        let marks = FloorMarks {
            you: o["you"].as_i64().map(|v| v as i32),
            exit: o["exit"].as_i64().map(|v| v as i32),
            quest: ints(&o["quest"]).unwrap_or_default(),
            seen: ints(&o["seen"]),
            reserve_top: o["reserveTop"].as_f64().unwrap_or(0.0),
            hands: o["hands"]
                .as_array()
                .unwrap()
                .iter()
                .map(|h| [f(&h["x0"]), f(&h["y0"]), f(&h["x1"]), f(&h["y1"])])
                .collect(),
        };
        let s = floor_strip_layout(&floors, c[1].as_i64().unwrap() as i32, f(&c[2]), None, &marks);
        let want = c[4].as_array().unwrap();
        assert_eq!(s.rows.len(), want.len(), "rows of {n}");
        for (r, w) in s.rows.iter().zip(want) {
            assert_eq!(r.index as i64, w[0].as_i64().unwrap());
            assert_eq!(r.more as i64, w[1].as_i64().unwrap());
            assert!(close(r.at.x, f(&w[2])) && close(r.at.y, f(&w[3])) && close(r.at.w, f(&w[4])), "{r:?} vs {w}");
            let flags = [r.live, r.you, r.exit, r.quest, r.faint];
            for (k, b) in flags.iter().enumerate() {
                assert_eq!(*b, w[6 + k].as_bool().unwrap(), "{r:?} vs {w}");
            }
        }
    }
    for c in fx["buttons"].as_array().unwrap() {
        let hands: Vec<[f64; 4]> =
            c[2].as_array().unwrap().iter().map(|h| [f(&h[0]), f(&h[1]), f(&h[2]), f(&h[3])]).collect();
        let got = orbit_buttons_layout(f(&c[0]), f(&c[1]), &hands);
        for (b, w) in got.iter().zip(c[3].as_array().unwrap()) {
            assert!(close(b.x, f(&w[0])) && close(b.y, f(&w[1])) && close(b.r, f(&w[2])));
        }
    }
    for c in fx["orbits"].as_array().unwrap() {
        let o = |v: &Value| Orbit {
            yaw: f(&v["yaw"]),
            pitch: f(&v["pitch"]),
            goal_yaw: f(&v["goalYaw"]),
            goal_pitch: f(&v["goalPitch"]),
        };
        let got = ease_orbit(o(&c[0]), f(&c[1]));
        let want = o(&c[2]);
        assert!(close(got.yaw, want.yaw) && close(got.pitch, want.pitch), "{got:?} vs {want:?}");
    }
}

#[test]
fn the_map_scale_and_the_tabs_match() {
    let Some(fx) = fixture() else { return };
    for c in fx["scales"].as_array().unwrap() {
        let pref = c[1].as_f64().map_or(MapScale::Auto, MapScale::Fixed);
        assert!(close(map_ui_scale(f(&c[0]), pref), f(&c[2])));
        assert_eq!(map_scale_label(pref, f(&c[0])), c[3].as_str().unwrap());
    }
    for c in fx["tabs"].as_array().unwrap() {
        let context = match c[0].as_str().unwrap() {
            "town" => MapContext::Town,
            "dungeon" => MapContext::Dungeon,
            "building" => MapContext::Building,
            _ => MapContext::Wilderness,
        };
        let wanted = c[1].as_str().map(|s| if s == "world" { Sheet::World } else { Sheet::Town });
        let slot: SheetSlot = SheetSlot::new(context, wanted, None);
        let l = strip_layout(&slot, f(&c[2]), None, c[3].as_bool().unwrap());
        let want = c[4].as_array().unwrap();
        assert_eq!(l.tabs.len(), want.len());
        for (t, w) in l.tabs.iter().zip(want) {
            assert_eq!(t.title, w[1].as_str().unwrap());
            assert!(
                close(t.at.x, f(&w[2]))
                    && close(t.at.y, f(&w[3]))
                    && close(t.at.w, f(&w[4]))
                    && close(t.at.h, f(&w[5]))
            );
            assert_eq!(t.live, w[6].as_bool().unwrap());
        }
    }
    let boxes = [
        PaperBox { x: 0.0, y: 0.0, w: 10.0, h: 10.0 },
        PaperBox { x: 0.0, y: 12.0, w: 10.0, h: 10.0 },
        PaperBox { x: 30.0, y: 0.0, w: 5.0, h: 5.0 },
    ];
    for c in fx["grabs"].as_array().unwrap() {
        let want = c[2].as_i64().unwrap();
        assert_eq!(grab_hit(&boxes, f(&c[0]), f(&c[1]), 6.0).map_or(-1, |i| i as i64), want, "{c}");
    }
}

#[test]
fn the_art_keys_match() {
    let Some(fx) = fixture() else { return };
    let bytes = |v: &Value| v.as_array().unwrap().iter().map(|b| b.as_u64().unwrap() as u8).collect::<Vec<u8>>();
    let t = &fx["thumb"];
    let (w, h) = (t["w"].as_u64().unwrap() as usize, t["h"].as_u64().unwrap() as usize);
    let mut d = bytes(&t["input"]);
    key_thumb_pixels(&mut d, w, h, false, HAND_CHROMA, THUMB_GROW);
    assert_eq!(d, bytes(&t["keyed"]));
    let b = thumb_box(&d, w, h, 300, 400, 1648, 1086).unwrap();
    for (k, x) in ["x0", "x1", "y0", "y1"].iter().zip(b) {
        assert!(close(x, f(&t["box"][k])));
    }
    let c = &fx["cuff"];
    let (cw, ch) = (c["w"].as_u64().unwrap() as usize, c["h"].as_u64().unwrap() as usize);
    let mut d = bytes(&c["input"]);
    extend_cuffs(&mut d, cw, ch, 0.5, 128);
    assert_eq!(d, bytes(&c["out"]));
}

#[test]
fn the_projection_the_way_and_the_settle_match() {
    let Some(fx) = fixture() else { return };
    for c in fx["cams"].as_array().unwrap() {
        let cam = PanelCam {
            center: [f(&c[0]["center"][0]), f(&c[0]["center"][1]), f(&c[0]["center"][2])],
            yaw_deg: f(&c[0]["yawDeg"]),
            ortho_size: f(&c[0]["orthoSize"]),
        };
        let r = [f(&c[1][0]), f(&c[1][1]), f(&c[1][2]), f(&c[1][3])];
        let (x, y) = to_panel_screen(cam, r, f(&c[2]), f(&c[3]));
        assert!(close(x, f(&c[4][0])) && close(y, f(&c[4][1])));
    }
    for c in fx["ways"].as_array().unwrap() {
        let got =
            way_words((f(&c[0][0]), f(&c[0][1])), (c[1][0].as_i64().unwrap() as i32, c[1][1].as_i64().unwrap() as i32));
        assert_eq!(got, c[2].as_str().unwrap(), "{c}");
    }
    let mut s = ZoomSettle::new(150.0);
    for c in fx["settle"].as_array().unwrap() {
        assert_eq!(s.settling(f(&c[0]), f(&c[1])), c[2].as_bool().unwrap(), "{c}");
    }
}
