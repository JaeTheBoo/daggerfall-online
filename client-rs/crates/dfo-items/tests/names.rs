//! Holds item naming, the name filter and a painting's draws to the JS: `conformance/itemnames.fixture.mjs` writes the
//! tables (`names.json`) and the JS's answers (`cases.json`); each must come out the same here.

use std::path::PathBuf;

use dfo_items::locale::{load_string_table_csv, MagicItemTemplate};
use dfo_items::namefilter::{
    check_name, collapse_runs, entry_verdict, mask_text, normalise_name, text_caught, NameVerdict,
    NAMES_JSON,
};
use dfo_items::naming::{armor_should_show_material, maker_mark, NameOpts};
use dfo_items::painting::{painting_info, painting_macros, PaintSource};
use dfo_items::{Item, ItemRules};
use serde_json::{json, Value};

fn fixture(path: &str) -> Value {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../conformance/fixtures/itemnames")
        .join(path);
    let text = std::fs::read_to_string(&p)
        .unwrap_or_else(|e| panic!("{}: {e} (run node conformance/run-all.mjs)", p.display()));
    serde_json::from_str(&text).expect("fixture JSON")
}

#[test]
fn embedded_names_are_the_fixtures() {
    let embedded: Value = serde_json::from_str(NAMES_JSON).expect("data/names.json");
    assert!(
        embedded == fixture("names.json"),
        "data/names.json is not conformance/fixtures/itemnames/names.json: copy it over"
    );
}

fn verdict(v: NameVerdict, ok: Value) -> Value {
    match v {
        NameVerdict::Ok => ok,
        NameVerdict::Fallback => json!("fallback"),
        NameVerdict::Refused(r) => json!([r.kind, r.word, r.reason]),
    }
}

#[test]
fn the_filter_reads_every_text_as_the_js() {
    let cases = fixture("cases.json");
    let mut bad = Vec::new();
    for c in cases["filter"].as_array().expect("filter") {
        let t = c["t"].as_str().expect("text");
        let flat = normalise_name(t);
        let got = [
            ("flat", json!(flat)),
            ("runs", json!(collapse_runs(&flat))),
            ("check", verdict(check_name(t), Value::Null)),
            ("entry", verdict(entry_verdict(&[t]), Value::Null)),
            ("caught", json!(text_caught(t))),
            ("mask", json!(mask_text(t))),
            ("mark", json!(maker_mark(&json!(t)))),
        ];
        for (k, v) in got {
            if v != c[k] {
                bad.push(format!("{k} of {t:?}: got {v} want {}", c[k]));
            }
        }
    }
    assert!(
        bad.is_empty(),
        "{} differ:\n{}",
        bad.len(),
        bad[..bad.len().min(25)].join("\n")
    );
}

#[test]
fn every_item_is_named_as_the_js() {
    let cases = fixture("cases.json");
    let rules = ItemRules::default();
    let mut bad = Vec::new();
    for c in cases["naming"].as_array().expect("naming") {
        let wire = c["item"].as_str().expect("item");
        let item =
            Item::from_value(&serde_json::from_str(wire).expect("item JSON")).expect("an object");
        let setting = c["setting"].as_i64().expect("setting");
        let opts = NameOpts {
            helm_shield_material: setting,
            plant_regions: c["plants"].as_bool().expect("plants"),
        };
        let parts = rules.item_name_parts(&item, opts);
        let got = [
            ("shown", json!(rules.shown_item_name(&item))),
            ("resolve", json!(rules.resolve_item_name(&item))),
            ("long", json!(rules.item_long_name(&item, opts))),
            ("parts", json!([parts.name, parts.material])),
            ("says", json!(rules.item_says_material(&item, opts))),
            (
                "show",
                if item.in_group("Armor") {
                    json!(armor_should_show_material(&item, setting))
                } else {
                    Value::Null
                },
            ),
        ];
        for (k, v) in got {
            if v != c[k] {
                bad.push(format!(
                    "{k}: got {v} want {}\n  {wire} setting {setting}",
                    c[k]
                ));
            }
        }
    }
    assert!(
        bad.is_empty(),
        "{} differ:\n{}",
        bad.len(),
        bad[..bad.len().min(25)].join("\n")
    );
}

/// The fixture's made-up PAINT.DAT and TEXT.RSC.
struct Made;
impl PaintSource for Made {
    fn record(&self, index: u32) -> Option<[u8; 40]> {
        let mut r = [0xffu8; 40];
        for slot in 0..4u32 {
            let len = (index * 7 + slot * 3) % 11;
            for j in 0..len {
                r[(slot * 10 + j) as usize] = ((index + slot * 5 + j) % 17) as u8;
            }
        }
        Some(r)
    }
    fn variant_count(&self, id: i64) -> usize {
        (id * 13 % 5) as usize
    }
}

#[test]
fn a_painting_draws_as_the_js() {
    let cases = fixture("cases.json");
    for p in cases["paintings"].as_array().expect("paintings") {
        let item = Item::from_value(
            &json!({ "group": "Paintings", "templateIndex": 0, "message": p["message"] }),
        )
        .expect("an object");
        let (info, mut rng) = painting_info(&item, &Made).expect("a painting");
        let m = painting_macros(&mut rng, &info, &Made, "sen");
        let got = json!({
            "message": p["message"],
            "info": [info.filename, info.file_idx, info.sub, info.adj, info.pp1, info.pp2, info.rows],
            "macros": [m.sub, m.adj, m.pp1, m.pp2, m.gender, m.bank, m.artist],
            "after": rng.seed(),
        });
        assert_eq!(&got, p, "painting {}", p["message"]);
    }
}

fn painted(p: &Value, nord_suffix: &str) -> Value {
    let item = Item::from_value(
        &json!({ "group": "Paintings", "templateIndex": 0, "message": p["message"] }),
    )
    .expect("an object");
    let (info, mut rng) = painting_info(&item, &Made).expect("a painting");
    let m = painting_macros(&mut rng, &info, &Made, nord_suffix);
    json!({
        "message": p["message"],
        "info": [info.filename, info.file_idx, info.sub, info.adj, info.pp1, info.pp2, info.rows],
        "macros": [m.sub, m.adj, m.pp1, m.pp2, m.gender, m.bank, m.artist],
        "after": rng.seed(),
    })
}

#[test]
fn every_locale_names_as_the_js() {
    let cases = fixture("locales.json");
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../locales");
    let magic: Vec<MagicItemTemplate> = cases["magic"]
        .as_array()
        .expect("magic")
        .iter()
        .map(|m| MagicItemTemplate {
            name: m["name"].as_str().expect("name").into(),
            kind: m["type"].as_f64().expect("type"),
            index: m["index"].as_f64().expect("index"),
        })
        .collect();
    let mut bad = Vec::new();
    for l in cases["locales"].as_array().expect("locales") {
        let code = l["code"].as_str().expect("code");
        let mut rules = ItemRules::default();
        rules.text.locale = code.into();
        rules.text.magic_items = magic.clone();
        let csv = std::fs::read_to_string(root.join(code).join("Port_Strings.csv"))
            .expect("Port_Strings.csv");
        let rows = load_string_table_csv(&csv).expect("rows");
        let port = dfo_items::js::key_of("csv", &dfo_items::js::stringify(&json!(rows)));
        if json!(port) != l["port"] {
            bad.push(format!(
                "{code}: Port_Strings.csv parses to {port}, the JS to {}",
                l["port"]
            ));
        }
        rules.text.patch(code, "Port_Strings", rows);
        let home = l["home"].as_str().expect("home");
        for (table, rows) in l["pack"].as_object().expect("pack") {
            let rows = rows.as_array().expect("rows").iter().map(|r| {
                (
                    r[0].as_str().expect("key").to_string(),
                    r[1].as_str().expect("value").to_string(),
                )
            });
            rules.text.patch(home, table, rows);
        }
        for n in l["names"].as_array().expect("names") {
            let wire = n[0].as_str().expect("item");
            let item = Item::from_value(&serde_json::from_str(wire).expect("item JSON"))
                .expect("an object");
            let opts = NameOpts {
                helm_shield_material: n[1].as_i64().expect("setting"),
                plant_regions: n[2].as_bool().expect("plants"),
            };
            let parts = rules.item_name_parts(&item, opts);
            let got = json!([
                n[0],
                n[1],
                n[2],
                rules.shown_item_name(&item),
                rules.resolve_item_name(&item),
                rules.item_long_name(&item, opts),
                parts.name,
                parts.material,
                rules.item_says_material(&item, opts),
            ]);
            if &got != n {
                bad.push(format!("{code}: got {got}\n  want {n}"));
            }
        }
        let suffix = rules
            .text
            .localized_text("nordSurnameImmutableSuffix", "sen");
        for p in l["paintings"].as_array().expect("paintings") {
            let got = painted(p, &suffix);
            if &got != p {
                bad.push(format!("{code} painting: got {got}\n  want {p}"));
            }
        }
    }
    assert!(
        bad.is_empty(),
        "{} differ:\n{}",
        bad.len(),
        bad[..bad.len().min(20)].join("\n")
    );
}
