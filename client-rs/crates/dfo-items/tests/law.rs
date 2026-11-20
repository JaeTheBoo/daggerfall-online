//! Holds the item law to the JS: `conformance/itemlaw.fixture.mjs` writes the law's tables and its answers on a few
//! thousand honest and forged items (`node conformance/run-all.mjs`); each must come out the same here. The game
//! server's wire claim cases (`fixtures/gs/items.json`) get the JS's verdicts through this law.

use std::path::PathBuf;

use dfo_items::js;
use dfo_items::law::{NoArena, WireLaw};
use dfo_items::lawdata::LAW_JSON;
use dfo_items::{ItemRules, Rri};
use dfo_wire::gs::room::{ItemLaw, ItemVerdict};
use serde_json::Value;

fn fixture(path: &str) -> Value {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../conformance/fixtures")
        .join(path);
    let text = std::fs::read_to_string(&p)
        .unwrap_or_else(|e| panic!("{}: {e} (run node conformance/run-all.mjs)", p.display()));
    serde_json::from_str(&text).expect("fixture JSON")
}

#[test]
fn embedded_law_is_the_fixtures() {
    let embedded: Value = serde_json::from_str(LAW_JSON).expect("data/law.json");
    assert!(
        embedded == fixture("itemlaw/law.json"),
        "data/law.json is not conformance/fixtures/itemlaw/law.json: copy it over"
    );
}

/// The six answers on one item, as the fixture writes them.
fn answers(rules: &ItemRules, wire: &str) -> [Value; 6] {
    let v: Value = serde_json::from_str(wire).expect("item JSON");
    let join = |f: Vec<&str>| Value::from(f.join(","));
    let list = rules.valid_loot_list(&Value::Array(vec![v.clone()]), &NoArena);
    let (verdict, kept) = match list.as_deref() {
        None => ("n", Value::Null),
        Some([]) => ("r", Value::Null),
        Some([it, ..]) => (
            "i",
            Value::from(js::key_of("o", &js::stringify(&it.to_value()))),
        ),
    };
    [
        join(rules.item_findings(&v, false)),
        join(rules.item_findings(&v, true)),
        Value::from(verdict),
        kept,
        Value::from(js::number_to_string(rules.worth_ceiling(&v))),
        Value::from(js::number_to_string(rules.item_worth(&v))),
    ]
}

const COLS: [&str; 6] = [
    "findings", "receiver", "verdict", "kept", "ceiling", "worth",
];

#[test]
fn every_item_is_judged_as_the_js() {
    let cases = fixture("itemlaw/cases.json");
    let items: Vec<&str> = cases["items"]
        .as_array()
        .expect("items")
        .iter()
        .map(|s| s.as_str().expect("item string"))
        .collect();
    let on = &cases["configs"]["rriOn"];
    let moved = &cases["configs"]["rriOff"]["moved"];
    let mut bad = Vec::new();
    for (name, rules) in [
        ("rriOn", ItemRules::new(Rri::default())),
        ("rriOff", ItemRules::new(Rri::OFF)),
    ] {
        let mut kept_seen = 0;
        for (i, wire) in items.iter().enumerate() {
            let got = answers(&rules, wire);
            for (c, col) in COLS.iter().enumerate() {
                let want = match moved.get(i.to_string()) {
                    Some(m) if name == "rriOff" => &m[*col],
                    _ => &on[*col][i],
                };
                if &got[c] != want {
                    bad.push(format!(
                        "{name} #{i} {col}: got {} want {want}\n  {wire}",
                        got[c]
                    ));
                }
            }
            // the first kept items whole, so a mismatch in `kept` reads as a diff
            if name == "rriOn"
                && got[2] == "i"
                && kept_seen < on["keptFirst"].as_array().map_or(0, Vec::len)
            {
                let v: Value = serde_json::from_str(wire).expect("item JSON");
                let list = rules
                    .valid_loot_list(&Value::Array(vec![v]), &NoArena)
                    .unwrap_or_default();
                let mine = js::stringify(&list[0].to_value());
                let want = on["keptFirst"][kept_seen].as_str().unwrap_or("");
                if mine != js::law_form(want) {
                    bad.push(format!("kept #{i}:\n  got  {mine}\n  want {want}"));
                }
                kept_seen += 1;
            }
        }
    }
    assert!(
        bad.is_empty(),
        "{} answers differ from the JS:\n{}",
        bad.len(),
        bad.iter().take(25).cloned().collect::<Vec<_>>().join("\n")
    );
}

#[test]
fn gs_claim_pieces_get_the_js_verdicts() {
    let rules = ItemRules::default();
    let law = WireLaw {
        rules: &rules,
        arena: &NoArena,
    };
    let items = fixture("gs/items.json");
    let items = items.as_object().expect("gs items");
    assert!(!items.is_empty());
    for (record, want) in items {
        let v: Value = serde_json::from_str(record).expect("record JSON");
        let got = match law.judge(&v) {
            ItemVerdict::NotAnItem => "none",
            ItemVerdict::Refused => "refused",
            ItemVerdict::Item => "item",
        };
        assert_eq!(got, want, "{record}");
    }
}

#[test]
fn dfrandom_and_book_prices_draw_as_the_js() {
    use dfo_items::dfrandom::{book_price_of_file, DfRandom};
    let cases = fixture("itemlaw/cases.json");
    for c in cases["dfrandom"].as_array().expect("dfrandom") {
        let seed = c["seed"].as_u64().expect("seed") as u32;
        let mut r = DfRandom::new(seed);
        let draws: Vec<i64> = (0..8).map(|_| r.rand()).collect();
        let want: Vec<i64> = c["draws"]
            .as_array()
            .expect("draws")
            .iter()
            .filter_map(Value::as_i64)
            .collect();
        assert_eq!(draws, want, "seed {seed}");
        // the two ranges are the seed's first and second draws
        let mut r = DfRandom::new(seed);
        assert_eq!(
            r.range_inclusive(300, 800),
            c["inclusive"].as_i64(),
            "seed {seed}"
        );
        assert_eq!(r.range(5, 17), c["range"].as_i64(), "seed {seed}");
    }
    for b in cases["books"].as_array().expect("books") {
        let hex = b["hex"].as_str().expect("hex");
        let bytes: Vec<u8> = (0..hex.len() / 2)
            .map(|i| u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).expect("hex byte"))
            .collect();
        let name = b["name"].as_str().expect("name");
        assert_eq!(
            book_price_of_file(name, &bytes),
            b["price"].as_i64(),
            "{name} {hex}"
        );
    }
}

/// Book files by id, as dfo-assets would hand them over.
struct Shelf(Vec<(f64, String, Vec<u8>)>);
impl dfo_items::law::ArenaData for Shelf {
    fn book_file(&self, id: f64) -> Option<(&str, &[u8])> {
        self.0
            .iter()
            .find(|(k, _, _)| *k == id)
            .map(|(_, n, b)| (n.as_str(), b.as_slice()))
    }
}

#[test]
fn a_book_crosses_the_wire_at_its_files_price() {
    let cases = fixture("itemlaw/cases.json");
    let hex = |h: &str| -> Vec<u8> {
        (0..h.len() / 2)
            .map(|i| u8::from_str_radix(&h[2 * i..2 * i + 2], 16).expect("hex byte"))
            .collect()
    };
    let shelf_cases = cases["shelf"].as_array().expect("shelf");
    // the JS keys the legacy 10000 as 5: the host hands that file over under 5
    let shelf = Shelf(
        shelf_cases
            .iter()
            .map(|b| {
                let id = b["id"].as_f64().expect("id");
                let key = if id == 10000.0 { 5.0 } else { id };
                (
                    key,
                    b["name"].as_str().expect("name").to_string(),
                    hex(b["hex"].as_str().expect("hex")),
                )
            })
            .collect(),
    );
    let rules = ItemRules::default();
    for b in shelf_cases {
        let rec = serde_json::json!([{ "group": "Books", "templateIndex": 277, "message": b["id"], "value": 1 }]);
        let kept = rules.valid_loot_list(&rec, &shelf).expect("a list");
        let got = kept.first().and_then(|it| it.num("value"));
        assert_eq!(got, b["value"].as_f64(), "book {}", b["id"]);
    }
}
