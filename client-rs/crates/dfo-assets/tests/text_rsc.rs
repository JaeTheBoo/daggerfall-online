//! TEXT.RSC reads the same records as src/formats/textRsc.js, from the file alone and with the carried Internal_RSC
//! rows (conformance/assets/text_rsc.mjs).
mod canon;
mod common;
use dfo_assets::text_rsc::{encode_rsc_record, parse_rsc_markup, TextRsc};
use serde_json::Value;

fn check(t: &TextRsc, id: u32, want: &Value) {
    assert_eq!(common::fnv(t.bytes_by_id(id).unwrap()), want["bytes"].as_str().unwrap(), "{id} bytes");
    assert_eq!(canon::canon_hash(&t.plain_text(id)), want["plain"].as_str().unwrap(), "{id} plainText");
    let n = t.variant_count(id);
    assert_eq!(n as u64, want["variants"].as_u64().unwrap(), "{id} variants");
    let rows: Vec<_> = (0..n).map(|v| t.lines_by_id(id, v)).collect();
    assert_eq!(canon::canon_hash(&rows), want["rows"].as_str().unwrap(), "{id} rows");
    assert_eq!(canon::canon_hash(&t.tokens_by_id(id)), want["tokens"].as_str().unwrap(), "{id} tokens");
    let tokens: Vec<_> = (0..n).map(|v| t.variant_tokens(id, v)).collect();
    assert_eq!(canon::canon_hash(&tokens), want["variantTokens"].as_str().unwrap(), "{id} variant tokens");
}

#[test]
fn text_rsc_matches_the_js_reader() {
    let Some((arena2, fx)) = common::fixture("text_rsc") else {
        eprintln!("skipped: no ARENA2 or no fixture (node conformance/run-all.mjs)");
        return;
    };
    let bytes = common::read_arena2(&arena2, "TEXT.RSC");
    let file = TextRsc::load(&bytes, false).unwrap();
    assert_eq!(file.record_count() as u64, fx["recordCount"].as_u64().unwrap());
    assert_eq!(serde_json::to_value(file.ids()).unwrap(), fx["ids"]);
    for id in file.ids() {
        check(&file, *id as u32, &fx["records"][id.to_string()]);
    }
    let with_table = TextRsc::load(&bytes, true).unwrap();
    for (id, want) in fx["table"].as_object().unwrap() {
        let id: u32 = id.parse().unwrap();
        check(&with_table, id, want);
        assert_eq!(serde_json::to_value(with_table.plain_text(id)).unwrap(), want["plainText"]);
    }
    let missing = &fx["missing"];
    let id = missing["id"].as_u64().unwrap() as u32;
    assert!(!file.has_record(id));
    assert!(missing["bytes"].is_null() && file.bytes_by_id(id).is_none());
    assert!(missing["plain"].is_null() && file.plain_text(id).is_none());
    assert_eq!(file.variant_count(id) as u64, missing["variants"].as_u64().unwrap());
    for case in fx["markup"].as_array().unwrap() {
        assert_eq!(serde_json::to_value(parse_rsc_markup(case[0].as_str().unwrap())).unwrap(), case[1], "{}", case[0]);
    }
    for case in fx["encode"].as_array().unwrap() {
        let v: Vec<&str> = case[0].as_array().unwrap().iter().map(|s| s.as_str().unwrap()).collect();
        assert_eq!(serde_json::to_value(encode_rsc_record(&v)).unwrap(), case[1]);
    }
}
