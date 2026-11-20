//! Housing decor held to the JS: `conformance/tail/decor.mjs` writes `fixtures/tail/decor.json`.

mod common;

use std::cmp::Ordering;
use std::collections::HashSet;

use common::{dec, load, same_bits};
use dfo_tail::decor::{
    acts, catalogue, doors, doorways, draft, furnish, grants, law, look, placer, room, store, usage,
};
use serde_json::{json, Map, Value};

fn fixture() -> Value {
    load("decor.json")
}
/// Equal as JSON text: the same values with the keys in the same order.
fn same(case: &str, got: &Value, want: &Value) {
    assert_eq!(got.to_string(), want.to_string(), "{case}");
}
fn opt(v: Option<Value>) -> Value {
    v.unwrap_or(Value::Null)
}
fn num_eq(case: &str, got: f64, want: &Value) {
    assert!(same_bits(got, dec(want)), "{case}: got {got}, want {want}");
}
fn arr<'a>(v: &'a Value, k: &str) -> &'a Vec<Value> {
    v[k].as_array().unwrap_or_else(|| panic!("{k} is no list"))
}
/// A field that may be absent (the JS's undefined).
fn field<'a>(v: &'a Value, k: &str) -> Option<&'a Value> {
    v.as_object().and_then(|m| m.get(k))
}
fn strs(v: &Value) -> Vec<String> {
    v.as_array().map_or_else(Vec::new, |a| a.iter().map(|s| s.as_str().unwrap_or_default().to_string()).collect())
}

#[test]
fn decor_law_projections() {
    let f = fixture();
    let l = &f["law"];
    for c in arr(l, "capOf") {
        num_eq(&format!("capOf {c}"), law::decor_cap_of(dec(&c["g"])), &c["out"]);
    }
    for c in arr(l, "itemOf") {
        same(&format!("itemOf {}", c["in"]), &opt(law::decor_item_of(Some(&c["in"]))), &c["out"]);
    }
    for c in arr(l, "whatOf") {
        same(&format!("whatOf {}", c["in"]), &opt(law::decor_what_of(Some(&c["in"]))), &c["out"]);
    }
    for c in arr(l, "lightOf") {
        same(&format!("lightOf {}", c["in"]), &opt(law::decor_light_of(Some(&c["in"]))), &c["out"]);
    }
    for c in arr(l, "nameOf") {
        same(&format!("nameOf {}", c["in"]), &law::decor_name_of(Some(&c["in"])).to_value(), &c["out"]);
    }
    for c in arr(l, "placeOf") {
        same(&format!("placeOf {}", c["in"]), &opt(law::decor_place_of(Some(&c["in"]))), &c["out"]);
    }
    for c in arr(l, "pieceOf") {
        same(&format!("pieceOf {}", c["in"]), &opt(law::decor_piece_of(Some(&c["in"]))), &c["out"]);
    }
    for c in arr(l, "yardPlaceOf") {
        same(&format!("yardPlaceOf {}", c["in"]), &opt(law::decor_yard_place_of(Some(&c["in"]))), &c["out"]);
    }
    for c in arr(l, "yardPieceOf") {
        same(&format!("yardPieceOf {}", c["in"]), &opt(law::decor_yard_piece_of(Some(&c["in"]))), &c["out"]);
    }
    for c in arr(l, "yardHighOk") {
        assert_eq!(law::decor_yard_high_ok(Some(&c["in"])), c["out"], "yardHighOk {}", c["in"]);
    }
}

#[test]
fn decor_law_predicates_and_frames() {
    let f = fixture();
    let l = &f["law"];
    for c in arr(l, "preds") {
        let p = Some(&c["in"]);
        let case = format!("preds {}", c["in"]);
        assert_eq!(law::decor_is_mount(p), c["mount"], "{case} mount");
        assert_eq!(law::decor_is_trophy(p), c["trophy"], "{case} trophy");
        assert_eq!(law::decor_flat_mirrored(p), c["mirrored"], "{case} mirrored");
        assert_eq!(law::decor_is_figure(p), c["figure"], "{case} figure");
        same(&format!("{case} drawn"), &law::decor_drawn_scale(p), &c["drawn"]);
        assert_eq!(law::decor_scale_ok(p), c["scaleOk"], "{case} scaleOk");
    }
    for c in arr(l, "mountFrame") {
        let fr = law::decor_mount_frame(Some(&c["in"]));
        for (k, got) in [("normal", fr.normal), ("right", fr.right), ("up", fr.up)] {
            for i in 0..3 {
                num_eq(&format!("mountFrame {} {k}", c["in"]), got[i], &c["out"][k][i]);
            }
        }
    }
}

#[test]
fn decor_law_gold() {
    let f = fixture();
    let l = &f["law"];
    for c in arr(l, "price") {
        num_eq(&format!("price {c}"), law::decor_price(dec(&c["r"]), dec(&c["s"])), &c["out"]);
    }
    for c in arr(l, "refund") {
        num_eq(&format!("refund {c}"), law::decor_refund(Some(&c["in"])), &c["out"]);
    }
    for c in arr(l, "saleBack") {
        num_eq(&format!("saleBack {}", c["in"]), law::decor_sale_back(Some(&c["in"])), &c["out"]);
    }
    for c in arr(l, "rescale") {
        let r = law::decor_rescale(dec(&c["r"]), field(c, "p"), dec(&c["s"]));
        let case = format!("rescale {c}");
        num_eq(&case, r.pay, &c["out"]["pay"]);
        num_eq(&case, r.refund, &c["out"]["refund"]);
        num_eq(&case, r.paid, &c["out"]["paid"]);
    }
    for c in arr(l, "goldMove") {
        let ledger = if c["undef"] == true { None } else { Some(&c["ledger"]) };
        let m = law::decor_gold_move(Some(&c["was"]), Some(&c["now"]), ledger);
        let case = format!("goldMove {c}");
        num_eq(&case, m.delta, &c["out"]["delta"]);
        num_eq(&case, m.ledger, &c["out"]["ledger"]);
        num_eq(&case, law::decor_gold_delta(Some(&c["was"]), Some(&c["now"]), ledger), &c["out"]["delta"]);
    }
    for c in arr(l, "mint") {
        let draws: Vec<f64> = arr(c, "draws").iter().map(dec).collect();
        let mut it = draws.into_iter();
        assert_eq!(law::mint_decor_id(&mut || it.next().unwrap_or(0.0)), c["out"], "mint");
    }
}

#[test]
fn decor_law_keys_and_tables() {
    let f = fixture();
    let l = &f["law"];
    for c in arr(l, "baseKeys") {
        same(&format!("baseWhat {}", c["in"]), &opt(law::decor_base_what(Some(&c["in"]))), &c["what"]);
        assert_eq!(law::decor_is_door_key(Some(&c["in"])), c["door"], "door {}", c["in"]);
    }
    for c in arr(l, "baseKeyOf") {
        let (a, b, cc) = (dec(&c["a"]), dec(&c["b"]), dec(&c["c"]));
        assert_eq!(law::decor_base_model_key(a, b), c["m"]);
        assert_eq!(law::decor_base_flat_key(a, b, cc), c["f"]);
    }
    for c in arr(l, "hiddenOf") {
        let got = law::decor_hidden_of(Some(&c["in"])).map_or(Value::Null, |v| json!(v));
        same(&format!("hiddenOf {}", c["in"]), &got, &c["out"]);
    }
    for c in arr(l, "ids") {
        let s = c["s"].as_str().unwrap_or_default();
        assert_eq!(law::decor_id_ok(s), c["id"], "id {s}");
        assert_eq!(law::decor_txn_ok(&s.repeat(16)), c["txn"], "txn {s}");
        assert_eq!(law::decor_txn_ok(s), c["txn1"], "txn1 {s}");
    }
    for c in arr(l, "stations") {
        let s = c["s"].as_str().unwrap_or_default();
        num_eq(s, law::decor_station_fee(s).unwrap_or(f64::NAN), &c["fee"]);
        assert_eq!(law::decor_station_name(s), c["name"].as_str());
        assert_eq!(law::decor_station_service(s), c["service"].as_str());
    }
    let kept: Vec<i64> = arr(l, "keptBack").iter().filter_map(Value::as_i64).collect();
    assert_eq!(kept, law::DECOR_OWN_KEPT_BACK);
    assert_eq!(l["yardHighWhy"], law::DECOR_YARD_HIGH_WHY);
    let k = &l["consts"];
    for (got, key) in [
        (law::DECOR_CAP, "cap"),
        (law::DECOR_HALL_CAP, "hall"),
        (law::DECOR_YARD_CAP, "yardCap"),
        (law::DECOR_YARD_POS_MAX, "yardPos"),
        (law::DECOR_YARD_HIGH, "yardHigh"),
        (law::DECOR_HIDDEN_CAP as f64, "hidden"),
        (law::DECOR_PRICE_MAX, "priceMax"),
        (law::DECOR_BATCH_BYTES, "batch"),
    ] {
        num_eq(key, got, &k[key]);
    }
}

fn parts_of(v: &Value) -> draft::DraftParts {
    draft::DraftParts { delta: dec(&v["delta"]), pay: dec(&v["pay"]), back: dec(&v["back"]) }
}

#[test]
fn decor_draft() {
    let f = fixture();
    let d = &f["draft"];
    for c in arr(d, "delta") {
        let got = draft::decor_delta(Some(&c["before"]), Some(&c["after"]));
        same(&format!("delta {c}"), &json!({ "put": got.put, "drop": got.drop }), &c["out"]);
    }
    for c in arr(d, "parts") {
        let got = draft::decor_draft_parts(Some(&c["before"]), Some(&c["after"]));
        let case = format!("parts {c}");
        num_eq(&case, got.delta, &c["out"]["delta"]);
        num_eq(&case, got.pay, &c["out"]["pay"]);
        num_eq(&case, got.back, &c["out"]["back"]);
        num_eq(&case, draft::decor_draft_gold(Some(&c["before"]), Some(&c["after"])), &c["out"]["delta"]);
    }
    for c in arr(d, "text") {
        assert_eq!(draft::decor_draft_text(dec(&c["d"])), c["out"], "text {c}");
    }
    for c in arr(d, "hall") {
        let p = (!c["in"].is_null())
            .then(|| parts_of(&json!({ "delta": 0, "pay": c["in"]["pay"], "back": c["in"]["back"] })));
        assert_eq!(draft::decor_hall_draft_text(p.as_ref()), c["out"], "hall {c}");
    }
    for c in arr(d, "txn") {
        let draws: Vec<f64> = arr(c, "draws").iter().map(dec).collect();
        let mut it = draws.into_iter();
        assert_eq!(draft::mint_decor_txn(&mut || it.next().unwrap_or(0.0)), c["out"]);
    }
}

fn rows_of(v: &Value) -> Vec<acts::PayRow> {
    v.as_array()
        .into_iter()
        .flatten()
        .map(|r| acts::PayRow {
            now: dec(&r[0]),
            was: dec(&r[1]),
            station: r.get(2).and_then(Value::as_str).map(str::to_string),
        })
        .collect()
}
fn units_of(v: &Value) -> Map<String, Value> {
    v.as_object().cloned().unwrap_or_default()
}

#[test]
fn decor_acts() {
    let f = fixture();
    let a = &f["acts"];
    for c in arr(a, "payOf") {
        let (gold, units) = acts::decor_pay_of(&rows_of(&c["rows"]));
        num_eq(&format!("payOf {c}"), gold, &c["out"]["gold"]);
        num_eq(&format!("payOf {c}"), units, &c["out"]["units"]);
    }
    for c in arr(a, "payRule") {
        let units = units_of(&c["units"]);
        let w = c["w"].as_str().unwrap_or_default();
        let case = format!("payRule {c}");
        let mut after = units.clone();
        match acts::decor_pay_rule(&units, w, &rows_of(&c["rows"]), dec(&c["funds"])) {
            acts::ActOutcome::Done(d) => {
                assert_eq!(c["out"]["ok"], true, "{case}");
                num_eq(&case, d.gold, &c["paid"]);
                if let Some(u) = d.units {
                    after.insert(w.into(), dfo_tail::js::num(u));
                }
            }
            acts::ActOutcome::Refused(t) => {
                assert_eq!(c["out"]["ok"], false, "{case}");
                assert_eq!(c["out"]["text"], t, "{case}");
                num_eq(&case, 0.0, &c["paid"]);
            }
        }
        same(&case, &Value::Object(after), &c["units_after"]);
    }
    for c in arr(a, "backRule") {
        let units = units_of(&c["units"]);
        let w = c["w"].as_str().unwrap_or_default();
        let case = format!("backRule {c}");
        let mut after = units.clone();
        let sale = c["s"] == 1;
        match acts::decor_back_rule(&units, w, dec(&c["g"]), sale, c["account"] == true) {
            acts::ActOutcome::Done(d) => {
                assert_eq!(c["out"]["ok"], true, "{case}");
                num_eq(&case, d.gold, &c["given"]);
                match d.left {
                    Some(l) => {
                        after.insert(w.into(), dfo_tail::js::num(l));
                    }
                    None => {
                        after.remove(w);
                    }
                }
            }
            acts::ActOutcome::Refused(t) => {
                assert_eq!(c["out"]["ok"], false, "{case}");
                assert_eq!(c["out"]["text"], t, "{case}");
            }
        }
        same(&case, &Value::Object(after), &c["units_after"]);
    }
    for c in arr(a, "editPrice") {
        let r = acts::decor_edit_price(dec(&c["r"]), &c["was"], dec(&c["s"]));
        let case = format!("editPrice {c}");
        num_eq(&case, r.pay, &c["out"]["pay"]);
        num_eq(&case, r.refund, &c["out"]["refund"]);
        num_eq(&case, r.paid, &c["out"]["paid"]);
        assert_eq!(acts::decor_edit_text(&r), c["text"], "{case}");
    }
}

#[test]
fn decor_look() {
    let f = fixture();
    let l = &f["look"];
    for c in arr(l, "aimKind") {
        let a = Some(&c["in"]);
        let got = look::decor_aim_kind(a.and_then(|a| field(a, "key")), a.and_then(|a| field(a, "piece")));
        assert_eq!(got, c["out"].as_str(), "aimKind {c}");
    }
    for c in arr(l, "offers") {
        same(&format!("offers {c}"), &look::decor_look_offers(Some(&c["in"])), &c["out"]);
    }
    for c in arr(l, "plaque") {
        same(&format!("plaque {c}"), &look::decor_plaque(Some(&c["named"]), Some(&c["aim"])), &c["out"]);
    }
    for c in arr(l, "builtIn") {
        let got = look::decor_built_in_plaque(Some(&c["title"]), Some(&c["entry"]), c["editing"] == true);
        same(&format!("builtIn {c}"), &got, &c["out"]);
    }
    for c in arr(l, "labels") {
        let m = c["m"].as_str();
        assert_eq!(look::decor_use_label(m), c["use"]);
        assert_eq!(look::decor_rest_label(m), c["rest"]);
        assert_eq!(look::decor_use_next(m), c["next"]);
    }
    for c in arr(l, "hall") {
        num_eq(&format!("hall {c}"), look::decor_hall_rank_next(Some(&c["r"])), &c["next"]);
        assert_eq!(look::decor_hall_use_label(Some(&c["r"])), c["label"]);
    }
    for c in arr(l, "circle") {
        let (fr, pa) = look::decor_use_circle(arr(&c["in"], "friends"), arr(&c["in"], "party"), Some(&c["in"]["name"]));
        same("circle", &json!({ "friends": fr, "party": pa }), &c["out"]);
    }
    for c in arr(l, "press") {
        same(&format!("press {c}"), &opt(look::decor_press_frame(Some(&c["in"]))), &c["out"]);
    }
    for c in arr(l, "verbKey") {
        assert_eq!(look::decor_verb_key(Some(&c["k"])), c["out"]);
    }
}

fn v3(v: &Value) -> [f64; 3] {
    [dec(&v[0]), dec(&v[1]), dec(&v[2])]
}
fn way(v: &Value) -> doorways::Doorway {
    doorways::Doorway {
        center: v3(&v["center"]),
        normal: v3(&v["normal"]),
        width: dec(&v["width"]),
        height: dec(&v["height"]),
    }
}

#[test]
fn decor_geometry() {
    let f = fixture();
    let g = &f["geom"];
    for c in arr(g, "free") {
        let ws: Vec<_> = arr(c, "ways").iter().map(way).collect();
        let ds: Vec<Vec<f64>> =
            arr(c, "doors").iter().map(|d| d.as_array().unwrap().iter().map(dec).collect()).collect();
        let free = doorways::decor_doorways_free(&ws, &ds);
        let idx: Vec<usize> = free.iter().map(|w| ws.iter().position(|x| std::ptr::eq(x, *w)).unwrap()).collect();
        same(&format!("free {c}"), &json!(idx), &c["out"]);
    }
    for c in arr(g, "aimed") {
        let ws: Vec<_> = arr(c, "ways").iter().map(way).collect();
        let seen = |_m: [f64; 3], d: f64| d < 6.0;
        let s: Option<&dyn Fn([f64; 3], f64) -> bool> = if c["seen"] == true { Some(&seen) } else { None };
        let got = doorways::decor_doorway_aimed(&ws, v3(&c["eye"]), v3(&c["dir"]), dec(&c["reach"]), s);
        same(&format!("aimed {c}"), &json!(got), &c["out"]);
    }
    for c in arr(g, "fit") {
        let bx: Vec<f64> = arr(c, "box").iter().map(dec).collect();
        let got = doorways::decor_door_fit(&way(&c["way"]), &bx, c["flip"] == true);
        let case = format!("fit {c}");
        match got {
            None => assert!(c["out"].is_null(), "{case}"),
            Some(d) => {
                for i in 0..3 {
                    num_eq(&case, d.pos[i], &c["out"]["pos"][i]);
                }
                num_eq(&case, d.yaw, &c["out"]["yaw"]);
                num_eq(&case, d.scale, &c["out"]["scale"]);
                assert_eq!(d.fills, c["out"]["fills"], "{case}");
            }
        }
    }
    for c in arr(g, "quad") {
        let q = doorways::decor_doorway_quad(&way(&c["way"]));
        let o = &c["out"];
        for i in 0..3 {
            num_eq("quad pos", q.pos[i], &o["pos"][i]);
            num_eq("quad right", q.right[i], &o["right"][i]);
            num_eq("quad up", q.up[i], &o["up"][i]);
        }
        num_eq("quad size", q.size, &o["size"]);
        num_eq("quad stretch", q.stretch, &o["stretch"]);
    }
    for c in arr(g, "isDoor") {
        let m = &c["m"];
        assert_eq!(doorways::is_door_model(Some(m)), c["model"], "isDoor {c}");
        assert_eq!(doorways::decor_is_door(Some(&json!({ "model": m }))), c["piece"], "isDoor {c}");
        assert_eq!(doorways::decor_is_door(Some(&json!({ "model": m, "item": {} }))), c["own"], "isDoor {c}");
    }
    for c in arr(g, "nudge") {
        let got = placer::decor_nudge_step(dec(&c["y"]), c["d"].as_str().unwrap(), dec(&c["s"]));
        num_eq(&format!("nudge {c}"), got[0], &c["out"][0]);
        num_eq(&format!("nudge {c}"), got[1], &c["out"][1]);
    }
    for c in arr(g, "wall") {
        num_eq(&format!("wall {c}"), placer::decor_wall_offset(dec(&c["r"]), c["door"] == true), &c["out"]);
    }
    for c in arr(g, "wrap") {
        num_eq(&format!("wrap {c}"), placer::wrap_turn(dec(&c["d"])), &c["out"]);
    }
    for c in arr(g, "entries") {
        let e = Some(&c["in"]);
        assert_eq!(placer::decor_entry_sized(e), c["sized"], "sized {c}");
        assert_eq!(placer::decor_hangs(e), c["hangs"], "hangs {c}");
        if !c["yard"].is_null() {
            same(&format!("yardEntry {c}"), &placer::decor_yard_entry(e), &c["yard"]);
        }
    }
    for c in arr(g, "hungFoot") {
        let size = &c["size"];
        let (w, h) = if size.is_null() { (None, None) } else { (Some(dec(&size["w"])), Some(dec(&size["h"]))) };
        let got = placer::decor_hung_foot(Some(&c["rot"]), w, h, dec(&c["radius"]), dec(&c["k"]));
        let want = arr(c, "out");
        assert_eq!(got.len(), want.len(), "hungFoot {c}");
        for (g, w) in got.iter().zip(want) {
            num_eq("hungFoot", g[0], &w[0]);
            num_eq("hungFoot", g[1], &w[1]);
        }
    }
}

/// `localeCompare` for the fixture's names (ASCII letters, digits and spaces): by the letters first, a lowercase
/// letter before its capital.
fn locale_cmp(a: &str, b: &str) -> Ordering {
    a.to_lowercase().cmp(&b.to_lowercase()).then_with(|| b.cmp(a))
}

#[test]
fn decor_misc() {
    let f = fixture();
    let m = &f["misc"];
    for c in arr(m, "hotbar") {
        let got = store::load_decor_hotbar(c["raw"].as_str());
        same(&format!("hotbar {c}"), &json!(got), &c["out"]);
    }
    for c in arr(m, "hotSave") {
        let slots: Vec<Option<String>> = arr(c, "slots").iter().map(|s| s.as_str().map(str::to_string)).collect();
        assert_eq!(store::decor_hotbar_text(&slots), c["out"], "hotSave {c}");
    }
    for c in arr(m, "hotId") {
        assert_eq!(store::decor_hot_id(Some(&c["k"])), c["out"], "hotId {c}");
    }
    for c in arr(m, "favs") {
        same(&format!("favs {c}"), &json!(store::load_decor_favourites(c["raw"].as_str())), &c["out"]);
    }
    for c in arr(m, "favToggle") {
        let ids = store::load_decor_favourites(c["raw"].as_str());
        let out = store::toggle_decor_favourite(&ids, Some(&c["key"]));
        same(&format!("favToggle {c}"), &json!(out), &c["out"]);
        if !c["text"].is_null() {
            assert_eq!(store::decor_favourites_text(&out), c["text"], "favToggle text {c}");
        }
    }
    for c in arr(m, "doorKeys") {
        let got = doors::interior_door_index(Some(&c["k"]));
        match got {
            None => assert!(c["index"].is_null(), "doorKeys {c}"),
            Some(i) => num_eq(&format!("doorKeys {c}"), i, &c["index"]),
        }
    }
    for c in arr(m, "doorList") {
        same(&format!("doorList {c}"), &json!(doors::interior_door_keys(Some(&c["in"]))), &json!(strs(&c["out"])));
    }
    for c in arr(m, "removable") {
        assert_eq!(doors::is_removable_interior_door(Some(&c["in"])), c["out"], "removable {c}");
    }
    for c in arr(m, "whatKind") {
        assert_eq!(catalogue::decor_what_kind(Some(&c["in"])), c["out"].as_str(), "whatKind {c}");
    }
    for c in arr(m, "modelKind") {
        assert_eq!(catalogue::model_kind(Some(&c["m"])), c["out"], "modelKind {c}");
    }
    for c in arr(m, "flatKind") {
        assert_eq!(catalogue::flat_kind(&c["a"]), c["out"], "flatKind {c}");
    }
    for c in arr(m, "key") {
        assert_eq!(catalogue::decor_key(&c["in"]), c["out"], "key {c}");
    }
    for c in arr(m, "dungeon") {
        assert_eq!(catalogue::is_dungeon_furnishing(Some(&c["m"])), c["dungeon"], "dungeon {c}");
        assert_eq!(catalogue::is_street_piece(Some(&c["m"])), c["street"], "street {c}");
    }
    for c in arr(m, "size") {
        assert_eq!(catalogue::decor_size(Some(dec(&c["r"]))), c["out"].as_str(), "size {c}");
    }
    for c in arr(m, "from") {
        num_eq("from", catalogue::decor_from(c[0].as_str().unwrap()).unwrap_or(f64::NAN), &c[1]);
    }
    let kinds = arr(m, "kinds");
    assert_eq!(kinds.len(), catalogue::DECOR_KINDS.len());
    for (c, (k, w)) in kinds.iter().zip(catalogue::DECOR_KINDS) {
        assert_eq!(c[0], k);
        assert_eq!(c[1], w);
    }
    let re = &m["roomEntries"];
    let entries = arr(re, "entries");
    for c in arr(re, "cases") {
        let r = &c["room"];
        let offer = (!r.is_null()).then(|| catalogue::RoomOffer {
            hall: r["hall"] == true,
            yard: r["yard"] == true,
            seat: r["seat"] == true,
            nature_base: field(r, "natureBase").cloned(),
        });
        let mods: Option<HashSet<String>> = (!c["mods"].is_null()).then(|| strs(&c["mods"]).into_iter().collect());
        let got: Vec<&Value> = catalogue::decor_room_entries(entries, offer.as_ref(), c["show"] == true, mods.as_ref());
        let keys: Vec<&Value> = got.iter().map(|e| &e["key"]).collect();
        same(&format!("roomEntries {c}"), &json!(keys), &c["out"]);
    }
    let fl = &m["filter"];
    let entries = arr(fl, "entries");
    for c in arr(fl, "cases") {
        let o = &c["opts"];
        let opts = catalogue::DecorFilter {
            kinds: field(o, "kinds").map(strs),
            text: o["text"].as_str().unwrap_or_default().to_string(),
            size: o["size"].as_str().map(str::to_string),
            storage: o["storage"].as_bool(),
            light: o["light"].as_bool(),
            favourite: field(o, "favourite").map(|f| strs(f).into_iter().collect()),
            sort: o["sort"].as_str().unwrap_or("common").to_string(),
        };
        let radius = |e: &Value| e["r"].as_f64();
        let got = catalogue::filter_decor(entries, &opts, &radius, &locale_cmp);
        let keys: Vec<&Value> = got.iter().map(|e| &e["key"]).collect();
        same(&format!("filter {o}"), &json!(keys), &c["out"]);
    }
    for c in arr(m, "use") {
        let p = Some(&c["in"]);
        let classic_v = c["classic"].clone();
        let classic = move |v: Option<&Value>| {
            if classic_v.is_null() {
                usage::classic_plain(v)
            } else {
                classic_v.as_f64().unwrap()
            }
        };
        let case = format!("use {c}");
        assert_eq!(usage::decor_bed(p, &classic), c["bed"], "{case}");
        assert_eq!(usage::decor_hearth(p, &classic), c["hearth"], "{case}");
        let mut asked = 0;
        let yes = usage::use_decor_piece(p, &classic, &mut || {
            asked += 1;
            true
        });
        assert_eq!(yes.is_some(), c["useYes"], "{case}");
        assert_eq!(f64::from(asked), dec(&c["asked"]), "{case}");
        assert_eq!(usage::use_decor_piece(p, &classic, &mut || false).is_some(), c["useNo"], "{case}");
    }
    for c in arr(m, "furnish") {
        let it = Some(&c["in"]);
        assert_eq!(furnish::is_furnishing(it), c["is"], "furnish {c}");
        same(&format!("kinds {c}"), &json!(furnish::furnishing_kinds(it)), &c["kinds"]);
        let entries = vec![
            json!({"kind": "bed", "key": "a"}),
            json!({"kind": "decor", "key": "b"}),
            json!({"kind": "furniture", "key": "c"}),
        ];
        let looks: Vec<&Value> = furnish::furnishing_looks(it, &entries).iter().map(|e| &e["key"]).collect();
        same(&format!("looks {c}"), &json!(looks), &c["looks"]);
    }
    for t in arr(m, "furnitureGroup") {
        assert!(furnish::furniture_template(dec(t)), "furniture {t}");
    }
    assert_eq!(arr(m, "furnitureGroup").len(), 29);
    for c in arr(m, "lines") {
        let n = dec(&c["n"]);
        assert_eq!(furnish::furnishing_back_line(n), c["back"]);
        assert_eq!(furnish::decor_own_back_line(n), c["own"]);
        assert_eq!(furnish::stranded_back_line(n), c["stranded"]);
    }
    for c in arr(m, "delivered") {
        assert_eq!(furnish::furnishing_delivered_line(&strs(&c["names"])), c["out"]);
    }
    for c in arr(m, "ownBack") {
        assert_eq!(furnish::own_back_lines(arr(c, "items"), &furnish::decor_own_back_line), c["out"], "ownBack {c}");
    }
    for c in arr(m, "descriptor") {
        same(&format!("descriptor {c}"), &opt(furnish::decor_descriptor_of(Some(&c["in"]))), &c["out"]);
    }
    assert_eq!(strs(&m["neverGroups"]), furnish::DECOR_OWN_NEVER_GROUPS);
    for c in arr(m, "roomKeys") {
        assert_eq!(room::decor_list_key(dec(&c["m"]), dec(&c["b"]), c["s"] == true), c["out"]);
    }
    for c in arr(m, "idOfKey") {
        let k = c["k"].as_str();
        assert_eq!(k.and_then(room::decor_id_of_key), c["out"].as_str(), "idOfKey {c}");
        if let Some(k) = k {
            assert_eq!(room::decor_key_of(k), c["key"]);
        }
    }
    assert_eq!(room::decor_door_aim_line(3.0), m["aimLine"]);
}

#[test]
fn decor_grants() {
    let f = fixture();
    for c in arr(&f, "grants") {
        let s = &c["script"];
        let mut g = grants::DecorGrants::default();
        let mut asked = 0;
        let ask = g.begin(s["none"] != true);
        let open = |g: &grants::DecorGrants, id: &str, online: bool, asked: &mut i32| match g.open_own_chest(id, online)
        {
            grants::ChestOpen::Shut { .. } => false,
            grants::ChestOpen::Shared => true,
            grants::ChestOpen::Save => {
                *asked += 1;
                true
            }
        };
        assert_eq!(g.station_shut("zz"), c["before"]["shut"], "before {c}");
        assert_eq!(open(&g, "c1", false, &mut asked), c["before"]["open"], "before {c}");
        if s["none"] != true {
            g.heard(ask, s["ok"] != false, field(s, "data"), "7", "99");
        }
        for (id, q) in c["q"].as_object().unwrap() {
            assert_eq!(g.may_storage(id), q["storage"], "{id} {c}");
            assert_eq!(g.may_station(id), q["station"], "{id} {c}");
            assert_eq!(g.station_shut(id), q["shut"], "{id} {c}");
            assert_eq!(g.is_shared(id), q["shared"], "{id} {c}");
        }
        assert_eq!(g.may_rest("7", "99"), c["rest"][0]);
        assert_eq!(g.may_rest("7", "98"), c["rest"][1]);
        assert_eq!(open(&g, "c1", true, &mut asked), c["open"][0], "open {c}");
        assert_eq!(open(&g, "c1", false, &mut asked), c["open"][1], "open {c}");
        assert_eq!(f64::from(asked), dec(&c["asked"]), "asked {c}");
        g.note_shared("c1", true);
        g.note_shared("c2", false);
        assert_eq!(g.is_shared("c1"), c["after"]["c1"]);
        assert_eq!(g.is_shared("c2"), c["after"]["c2"]);
    }
}
