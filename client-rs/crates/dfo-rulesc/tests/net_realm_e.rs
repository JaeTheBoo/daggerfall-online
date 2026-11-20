//! The realm's page laws, fifth part, against the JS: conformance/fixtures/rulesc/net_realm_e.json.

mod common;
mod netkit;

use dfo_rulesc::net::board_law as bl;
use dfo_rulesc::net::realm::{leap_law as ll, own_seats as os, proof_book as pb};
use netkit::a;
use serde_json::{json, Value};

#[test]
fn realm_e() {
    common::check("net_realm_e.json", 2400, |name, args| {
        let args = &netkit::untag(args);
        match name {
            "consts" => json!({
                "seats": [os::SEAT_EVENT_KINDS, os::SKILL_WEIGHED_MAX],
                "proof": [pb::PROOF_CHARS_MAX, pb::PROOF_SPENT_MAX, pb::PROOF_BOOK_CHARS_MAX, pb::PROOF_KINDS_MAX],
                "board": [bl::NOTES_LIVE_MAX, bl::BOARD_CACHE_MS, bl::GUILD_NOTES_LIVE_MAX],
            }),
            "leapPixelOk" => json!(ll::leap_pixel_ok(a(args, 0))),
            "leapBookOf" => json!(ll::leap_book_of(a(args, 0))),
            "seatNonceOk" => json!(os::seat_nonce_ok(a(args, 0))),
            "useMarksValid" => json!(os::use_marks_valid(&args[0])),
            "seatEventValid" => json!(os::seat_event_valid(&args[0])),
            "proofValid" => json!(pb::proof_valid(a(args, 0))),
            "proofBookOf" => json!(pb::proof_book_of(a(args, 0))),
            "boardKeyOk" => json!(bl::board_key_ok(a(args, 0))),
            "noteIdOk" => json!(bl::note_id_ok(args[0].as_str().unwrap_or(""))),
            "unseenCount" => json!(bl::unseen_count(a(args, 0), a(args, 1))),
            "noteReplySubject" => json!(bl::note_reply_subject(a(args, 0))),
            _ => Value::String(format!("unported {name}")),
        }
    });
}
