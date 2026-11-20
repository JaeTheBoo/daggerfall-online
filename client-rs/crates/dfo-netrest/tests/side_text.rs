//! A ranked game's receipt, the heralds' card and the journal's pages held to the JS: every case of
//! `conformance/fixtures/netrest/side_text.json`.

mod common;
use common::{check, f};

use std::collections::HashMap;

use dfo_netrest::side::{herald_card as hc, iliac, journal_page as jp, marks_book as mb};
use serde_json::{json, Value};

const MIN_CASES: usize = 390;

fn s(v: &Value) -> &str {
    v.as_str().unwrap_or("")
}

#[test]
fn side_text() {
    check("side_text.json", MIN_CASES, |name, args| match name {
        "iliac.consts" => {
            json!([iliac::ILIAC_HOW, iliac::ILIAC_RECEIPT_V, iliac::ILIAC_RECEIPT_TTL_S, iliac::ILIAC_RECEIPT_MAX])
        }
        "iliac.valid" => json!(iliac::iliac_receipt_valid(&args[0])),
        "iliac.read" => iliac::read_iliac_receipt(Some(&args[0])).unwrap_or(Value::Null),
        "iliac.verdict" => json!(iliac::iliac_claim_verdict(Some(&args[0]))),
        "herald.consts" => {
            let fams: Vec<Value> = hc::HERALD_FAMILIES.iter().map(|f| json!([f.0, f.1, f.2, f.3])).collect();
            let css: Vec<String> = ["gate", "serpent", "abyss", "spire", "ketch", "nope"].map(hc::herald_css).to_vec();
            json!([
                fams,
                css,
                [
                    hc::HERALD_CONTENT_MAX,
                    hc::HERALD_TITLE_MAX,
                    hc::HERALD_TEXT_MAX,
                    hc::HERALD_FIELDS_MAX,
                    hc::HERALD_FIELD_NAME_MAX,
                    hc::HERALD_FIELD_VALUE_MAX,
                    hc::HERALD_FOOTER_MAX,
                    hc::HERALD_EMBED_MAX
                ]
            ])
        }
        "herald.hook" => json!(hc::herald_webhook(Some(&args[0]))),
        "herald.role" => json!([hc::herald_role(Some(&args[0])), hc::herald_thread(Some(&args[0]))]),
        "herald.url" => json!(hc::herald_post_url(s(&args[0]), args[1].as_str())),
        "herald.name" => json!(hc::herald_name(Some(&args[0]))),
        "herald.when" => json!([hc::herald_stamp(f(&args[0]), "R"), hc::herald_when(f(&args[0]))]),
        "herald.who" => json!(hc::herald_who(Some(&args[0]), args.get(1))),
        "herald.card" => {
            let card = hc::herald_card(&args[0]);
            let n = hc::herald_embed_size(&card);
            json!([card, n])
        }
        "herald.size" => json!(hc::herald_embed_size(&args[0])),
        "page.refusal" => json!(jp::page_refusal_text(s(&args[0]))),
        "page.letter" => {
            let lines: Vec<String> = args[1].as_array().unwrap().iter().map(|l| s(l).to_string()).collect();
            jp::letter_of_page(s(&args[0]), &lines)
        }
        "page.text" => {
            let (n, h) = (s(&args[0]), s(&args[1]));
            json!([jp::page_offer_text(n, h), jp::page_shown_text(n), jp::page_too_far_text(n)])
        }
        "page.consts" => json!([
            jp::PAGE_LETTER_SUBJECT,
            jp::PAGE_HOLD_MS,
            jp::PAGE_NOTICE_MS,
            jp::PAGE_OFFERS_MAX,
            jp::PAGE_UNSUPPORTED_TEXT,
            jp::PAGE_NO_READERS_TEXT,
            jp::PAGE_GONE_TEXT
        ]),
        "page.offers" => {
            let mut o = jp::PageOffers::new();
            let mut got: HashMap<String, Vec<u64>> = HashMap::new();
            let mut out = Vec::new();
            for op in args[0].as_array().unwrap() {
                let id = s(&op[1]).to_string();
                let ret = match s(&op[0]) {
                    "offer" => json!(o.offer(&id, op[2].clone(), op[3].as_str(), f(&op[4]))),
                    "get" => match o.get(&id, f(&op[2])) {
                        Some(g) => {
                            got.entry(id).or_default().push(g.serial);
                            json!({"page": g.page, "name": g.name, "kept": g.kept})
                        }
                        None => Value::Null,
                    },
                    "mark" => {
                        let ss = got.get(&id).cloned().unwrap_or_default();
                        let pick = if s(&op[2]) == "last" { ss.last() } else { ss.first() };
                        if let Some(&serial) = pick {
                            o.mark_kept(&id, serial);
                        }
                        Value::Null
                    }
                    "keep" => {
                        let keep: Vec<&str> = op[1].as_array().unwrap().iter().map(s).collect();
                        o.keep_only(|k| keep.contains(&k));
                        Value::Null
                    }
                    _ => {
                        o.clear();
                        Value::Null
                    }
                };
                out.push(json!([ret, o.ids()]));
            }
            Value::Array(out)
        }
        "marks.consts" => {
            let words: Vec<Value> = mb::FIND_WORDS.iter().map(|(k, w)| json!([k, w])).collect();
            let capped: Vec<String> = ["breach", "town", "serpent", "Redoubt"].map(mb::text_capped).to_vec();
            json!([
                mb::MARKS_PENDING_KEY,
                mb::FIND_DROPS,
                mb::MARKS_FINAL,
                mb::MARKS_TRIES,
                mb::MARKS_RETRY_MS,
                words,
                mb::FINDS_OWED_MAX,
                mb::MARKS_OWED_KEY,
                mb::TEXT_KEPT,
                capped
            ])
        }
        "marks.text" => {
            let (a, b, g) = (f(&args[0]), f(&args[1]), args[2].as_str());
            json!([
                mb::text_struck(a, b),
                mb::text_deed(a, g),
                mb::text_contract(a, g),
                mb::text_sold(a, b),
                mb::text_settled(a, b),
                mb::text_moved_in(a),
                mb::text_moved_out(a)
            ])
        }
        "marks.found" => json!(mb::text_found(f(&args[0]), args[1].as_f64(), s(&args[2]))),
        "marks.rid" => {
            let mut b = [0u8; 15];
            for (d, v) in b.iter_mut().zip(args[0].as_array().unwrap()) {
                *d = f(v) as u8;
            }
            json!(mb::mint_marks_rid(&b))
        }
        _ => panic!("unknown case {name}"),
    });
}
