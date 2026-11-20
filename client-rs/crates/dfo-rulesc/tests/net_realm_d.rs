//! The realm's page laws, fourth part, against the JS: conformance/fixtures/rulesc/net_realm_d.json.

mod common;
mod netkit;

use dfo_rulesc::net::realm::save_codec::{self as rc, SaveText};
use dfo_rulesc::net::realm::{piece_book_shape as pb, practice_pace as pp};
use netkit::a;
use serde_json::{json, Value};

#[test]
fn realm_d() {
    common::check("net_realm_d.json", 4000, |name, args| {
        let args = &netkit::untag(args);
        match name {
            "consts" => json!({
                "paced": [pp::PACED, pp::SERVED_COUNTS, pp::FREE_COUNTS],
                "piece": [pb::ARRIVALS_MAX, pb::ACCEPTED_MAX, pb::AWAY_MAX, pb::STACK_ROOMS_MAX, pb::OFFERED_MAX,
                    pb::BOUGHT_MAX, pb::WORN_MAX, pb::WEAR_MOST, pb::UNPROVED_MAX, pb::MENDS_PAID_MAX, pb::SERVED_KEPT_MAX,
                    pb::PIECE_MARKS_MAX],
                "codec": rc::REALM_TEXT_MAX_BYTES,
            }),
            "practiceOf" => json!(pp::practice_of(a(args, 0))),
            "practiceCounts" => pp::practice_counts(a(args, 0)),
            "pieceBookOf" => json!(pb::piece_book_of(a(args, 0))),
            "wearOk" => json!(pb::wear_ok(&args[0])),
            "saveText" => {
                let bytes: Vec<u8> =
                    args[1].as_array().into_iter().flatten().filter_map(|b| b.as_u64().map(|b| b as u8)).collect();
                let text = match rc::save_text_of(&bytes, common::f(&args[2]) as usize) {
                    SaveText::Text(t) => json!(t),
                    SaveText::Gzip => json!("gzip"),
                    SaveText::TooBig => Value::Null,
                };
                json!({ "gz": rc::is_gzip(&bytes), "size": rc::gzip_size_of(&bytes), "text": text })
            }
            _ => Value::String(format!("unported {name}")),
        }
    });
}
