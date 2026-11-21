//! Small window rules against the JS: conformance/fixtures/scenerules/ui_misc.json.

mod common;

use common::{check, f};
use dfo_scenerules::ui::guild::guild_ranks_page::guild_powers_changed;
use dfo_scenerules::ui::top::book_tokens::{chapter_roll_tokens, tokens_to_lines};
use dfo_scenerules::ui::top::event_map_marks::MarkBox;
use dfo_scenerules::ui::vendor::vendor_map_mark::read_vendor_mark_in;
use serde_json::{json, Value};

#[test]
fn ui_misc_matches_js() {
    check("ui_misc.json", 30, |name, a| match name {
        "vendorMark" => {
            let b = &a[1];
            json!(read_vendor_mark_in(
                &a[0],
                MarkBox { x0: f(&b["x0"]), y0: f(&b["y0"]), w: f(&b["w"]), h: f(&b["h"]) }
            ))
        }
        "powersChanged" => Value::Object(guild_powers_changed(&a[0], f(&a[1]) as i64)),
        "chapterRoll" => {
            let lines: Vec<String> = a[1].as_array().unwrap().iter().map(|l| l.as_str().unwrap().into()).collect();
            json!(chapter_roll_tokens(a[0].as_str().unwrap(), &lines))
        }
        "tokensToLines" => json!(tokens_to_lines(a[0].as_array().unwrap())),
        _ => panic!("unknown case {name}"),
    });
}
