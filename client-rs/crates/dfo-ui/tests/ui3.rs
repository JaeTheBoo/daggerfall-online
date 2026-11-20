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

#[test]
fn controls_layout_matches_the_js() {
    use dfo_ui::controls::*;
    let Some(fx) = fixture() else { return };
    let c = &fx["controls"];
    let got: Vec<(String, f64, f64)> = grid_buttons().iter().map(|b| (b.action.to_string(), b.x, b.y)).collect();
    let want: Vec<(String, f64, f64)> = c["buttons"]
        .as_array()
        .unwrap()
        .iter()
        .map(|b| (b[0].as_str().unwrap().to_string(), f(&b[1]), f(&b[2])))
        .collect();
    assert_eq!(got, want);
    assert_eq!((f(&c["btn"]["w"]), f(&c["btn"]["h"]), f(&c["btn"]["stride"])), (KEY_BTN_W, KEY_BTN_H, KEY_BTN_STRIDE));
    let r = |v: &Value| [f(&v[0]), f(&v[1]), f(&v[2]), f(&v[3])];
    let t = &c["tabs"];
    assert_eq!(r(&t["joystick"]), TAB_JOYSTICK);
    assert_eq!(r(&t["advanced"]), TAB_ADVANCED);
    assert_eq!(r(&t["defaults"]), TAB_DEFAULTS);
    assert_eq!(r(&t["continue"]), TAB_CONTINUE);
    assert_eq!(r(&t["whichDict"]), TAB_WHICH_DICT);
    assert_eq!(r(&c["mlook"]), MLOOK_ALT_RECT);
}

#[test]
fn shop_and_trade_rects_match_the_js() {
    use dfo_ui::shops::*;
    use dfo_ui::trade::{self, TradeMode};
    let Some(fx) = fixture() else { return };
    let s = &fx["shops"];
    let r = |v: &Value| [f(&v[0]), f(&v[1]), f(&v[2]), f(&v[3])];
    let panel = |p: &Value| [f(&p["x"]), f(&p["y"]), f(&p["w"]), f(&p["h"])];
    assert_eq!(panel(&s["merchant"]), MERCHANT_PANEL);
    let mr = &s["merchant"]["rects"];
    assert_eq!([r(&mr["talk"]), r(&mr["service"]), r(&mr["exit"])], [MERCHANT_TALK, MERCHANT_SERVICE, MERCHANT_EXIT]);
    assert_eq!(panel(&s["repair"]), TALL_PANEL);
    let rr = &s["repair"]["rects"];
    assert_eq!(
        [r(&rr["repair"]), r(&rr["talk"]), r(&rr["sell"]), r(&rr["exit"])],
        [REPAIR_REPAIR, REPAIR_TALK, REPAIR_SELL, REPAIR_EXIT]
    );
    assert_eq!(panel(&s["guild"]), TALL_PANEL);
    let gr = &s["guild"]["rects"];
    assert_eq!(
        [r(&gr["join"]), r(&gr["talk"]), r(&gr["service"]), r(&gr["exit"])],
        [GUILD_JOIN, GUILD_TALK, GUILD_SERVICE, GUILD_EXIT]
    );
    assert_eq!(r(&s["guild"]["reforge"]), REFORGE_RECT);
    assert_eq!(r(&s["guild"]["rowBg"]), ROW_BG);
    for row in s["shopRows"].as_array().unwrap() {
        assert_eq!(shop_row_rect(f(&row[0]), i(&row[1]) as usize), r(&row[2]));
    }
    let t = &s["trade"]["rects"];
    assert_eq!(r(&t["costPanel"]), trade::COST_PANEL);
    assert_eq!(r(&t["actionPanel"]), trade::ACTION_PANEL);
    assert_eq!(r(&t["exit"]), trade::EXIT);
    assert_eq!(r(&t["modeAction"]), trade::MODE_ACTION);
    assert_eq!(r(&t["clear"]), trade::CLEAR);
    assert_eq!(r(&t["steal"]), trade::STEAL);
    let art = &s["trade"]["art"];
    for (k, m) in [("Buy", TradeMode::Buy), ("SellMagic", TradeMode::SellMagic), ("Repair", TradeMode::Repair)] {
        assert_eq!(art[k].as_str().unwrap(), m.action_art());
    }
    assert_eq!(art["Identify"].as_str().unwrap(), TradeMode::Identify.action_art());
    let tabs: Vec<_> = [TradeMode::Buy, TradeMode::Sell, TradeMode::Repair, TradeMode::Identify]
        .map(|m| format!("{:?}", trade::initial_tab(m)).to_lowercase())
        .to_vec();
    let want: Vec<_> = s["trade"]["tabs"].as_array().unwrap().iter().map(|v| v.as_str().unwrap().to_string()).collect();
    assert_eq!(tabs, want);
}

#[test]
fn settings_map_matches_the_js() {
    use dfo_ui::settingsmap::CATEGORIES;
    let Some(fx) = fixture() else { return };
    let want = fx["settingsMap"].as_array().unwrap();
    assert_eq!(CATEGORIES.len(), want.len());
    for (t, w) in CATEGORIES.iter().zip(want) {
        assert_eq!((t.id, t.title), (w[0].as_str().unwrap(), w[1].as_str().unwrap()));
        let secs = w[2].as_array().unwrap();
        assert_eq!(t.sections.len(), secs.len(), "{}", t.id);
        for (s, ws) in t.sections.iter().zip(secs) {
            assert_eq!((s.id, s.title), (ws[0].as_str().unwrap(), ws[1].as_str().unwrap()));
            let items: Vec<&str> = ws[2].as_array().unwrap().iter().map(|v| v.as_str().unwrap()).collect();
            assert_eq!(s.items, items.as_slice(), "{}/{}", t.id, s.id);
        }
    }
}

#[test]
fn quest_time_words_match_the_js() {
    use dfo_ui::quest::{remain_words, time_left_words};
    let Some(fx) = fixture() else { return };
    for c in fx["questWords"].as_array().unwrap() {
        assert_eq!(remain_words(f(&c[0])), c[1].as_str().unwrap(), "{c}");
        assert_eq!(time_left_words(f(&c[0])), c[2].as_str().unwrap(), "{c}");
    }
}
