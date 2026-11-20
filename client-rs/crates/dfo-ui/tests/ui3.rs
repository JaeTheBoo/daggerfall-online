//! UI round 3 matches the JS (conformance/assets/ui3.mjs): the doll's record for every wearable template, material,
//! variant and slot, and the rects and laws of the controls, trade, merchant and guild service windows.
use dfo_ui::paperdoll::{paperdoll_item_image, DyeTarget, ItemGroup, WornPiece};
use serde_json::Value;

fn fixture() -> Option<Value> {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/ui3.json");
    let text = std::fs::read_to_string(p).ok()?;
    Some(serde_json::from_str(&text).expect("fixture is JSON"))
}

fn i(v: &Value) -> i32 {
    v.as_i64().unwrap() as i32
}

#[test]
fn doll_records_match_the_js() {
    let Some(f) = fixture() else { return };
    let cases = f["doll"].as_array().unwrap();
    assert!(cases.len() > 1000);
    for c in cases {
        let group = match c["group"].as_str().unwrap() {
            "MensClothing" => ItemGroup::MensClothing,
            "WomensClothing" => ItemGroup::WomensClothing,
            "Armor" => ItemGroup::Armor,
            "Weapons" => ItemGroup::Weapons,
            "Jewellery" => ItemGroup::Jewellery,
            _ => ItemGroup::Other,
        };
        let p = WornPiece {
            group,
            template_index: i(&c["templateIndex"]),
            template_archive: i(&c["archive"]),
            template_record: i(&c["record"]),
            variants: i(&c["variants"]),
            draw_order: i(&c["drawOrder"]),
            material: i(&c["material"]),
            variant: i(&c["variant"]),
            dye: c["dye"].as_u64().map(|d| d as u8),
            equip_slot: i(&c["equipSlot"]),
            either_hand: c["either"].as_bool().unwrap(),
            artifact_record: c["artifact"].as_bool().unwrap().then_some(3),
            no_layer: false,
        };
        let got = paperdoll_item_image(&p, c["female"].as_bool().unwrap(), i(&c["morphology"])).map(|r| {
            let t = r.target.map(|t| if t == DyeTarget::Clothing { 0 } else { 1 });
            (r.archive, r.record, r.dye as i32, t)
        });
        let want = c["res"]
            .as_array()
            .map(|r| (i(&r[0]), i(&r[1]), r[2].as_i64().map_or(18, |d| d as i32), r[3].as_i64().map(|t| t as i32)));
        assert_eq!(got, want, "{c}");
    }
}

fn f(v: &Value) -> f64 {
    v.as_f64().unwrap()
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9 * (1.0 + b.abs())
}

#[test]
fn spell_icon_rects_match_the_js() {
    use dfo_ui::spellbook::{element_icon_rect, spell_icon_rect, target_icon_rect};
    let Some(fx) = fixture() else { return };
    let s = &fx["spellIcons"];
    let rect = |v: &Value| v.as_array().map(|r| [f(&r[0]), f(&r[1]), f(&r[2]), f(&r[3])]);
    for c in s["spell"].as_array().unwrap() {
        assert_eq!(spell_icon_rect(320.0, i(&c[0])), rect(&c[1]), "{c}");
    }
    for c in s["target"].as_array().unwrap() {
        assert_eq!(Some(target_icon_rect(i(&c[0]))), rect(&c[1]), "{c}");
    }
    for c in s["element"].as_array().unwrap() {
        assert_eq!(Some(element_icon_rect(i(&c[0]))), rect(&c[1]), "{c}");
    }
}

#[test]
fn exterior_camera_matches_the_js() {
    use dfo_ui::automapcam::{compute_exterior_zoom, player_marker_layout_pos, ExteriorCam};
    let Some(fx) = fixture() else { return };
    let e = &fx["exteriorCam"];
    for z in e["zooms"].as_array().unwrap() {
        assert_eq!(compute_exterior_zoom(f(&z[0])), f(&z[1]));
    }
    let mut c = ExteriorCam::new(4.0, (10.0, -6.0));
    for s in e["steps"].as_array().unwrap() {
        let (a, b) = (f(&s[1]), f(&s[2]));
        match s[0].as_str().unwrap() {
            "zoom" => c.zoom(a),
            "turn" => {
                c.run_verb(
                    if a > 0.0 { "ActionRotateLeft" } else { "ActionRotateRight" },
                    b,
                    (0.0, 0.0),
                    (1.0, 1.0),
                    4.0,
                );
            }
            "around" => c.rotate_around(a, b, (30.0, -12.0)),
            _ => c.drag_pan(a, b),
        }
        let want = (f(&s[3]), f(&s[4]), f(&s[5]), f(&s[6]));
        assert!(
            close(c.center.0, want.0)
                && close(c.center.1, want.1)
                && close(c.yaw_deg, want.2)
                && c.ortho_size == want.3,
            "{s} {c:?}"
        );
    }
    for m in e["marker"].as_array().unwrap() {
        let (x, z) = player_marker_layout_pos(f(&m[0]), f(&m[1]), None);
        assert!(close(x, f(&m[2])) && close(z, f(&m[4])), "{m} {x} {z}");
    }
    let cam = ExteriorCam { center: (5.0, -3.0), yaw_deg: 33.0, ortho_size: 40.0 };
    for p in e["screen"].as_array().unwrap() {
        let (sx, sy) = cam.plan_view(200.0).to_screen([10.0, 20.0, 300.0, 200.0], f(&p[0]), f(&p[1]));
        assert!(close(sx, f(&p[2])) && close(sy, f(&p[3])), "{p} {sx} {sy}");
    }
}
