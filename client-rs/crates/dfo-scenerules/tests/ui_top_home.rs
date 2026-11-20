//! A home's transfer against the JS windows: conformance/fixtures/scenerules/ui_top_home.json. The test walks the
//! same steps the fixture pressed, building each window's lines and the sent body from the Rust rules.

mod common;

use common::check;
use dfo_scenerules::ui::top::home_transfer_window::*;
use serde_json::{json, Value};

fn word(code: &str) -> String {
    format!("refused:{code}")
}

#[test]
fn ui_top_home_matches_js() {
    let (m, b) = (json!(3), json!(9));
    check("ui_top_home.json", 25, |name, a| {
        let (mut lines, mut said, mut sent) = (Vec::<Value>::new(), Vec::<String>::new(), Vec::<Value>::new());
        let mut ok_send = |body: Value, said: &mut Vec<String>, ok: bool, err: &str| {
            let op = body["op"].as_str().unwrap().to_string();
            sent.push(body);
            said.push(result_line(&op, ok).unwrap_or_else(|| word(err)));
        };
        match name {
            "offerPath" => {
                let steps: Vec<&str> = a[0].as_array().unwrap().iter().map(|s| s.as_str().unwrap()).collect();
                let mut i = 0;
                lines.push(json!([transfer_title()]));
                let to = loop {
                    match transfer_name(steps[i]) {
                        Some(n) => break n,
                        None => {
                            said.push(bad_name_line());
                            lines.push(json!([transfer_title()]));
                            i += 1;
                        }
                    }
                };
                lines.push(json!([offer_to_line(&to)]));
                let price = transfer_price(steps[i + 1]);
                lines.push(json!([leave_furnishings_line()]));
                let decor = steps[i + 2] == "KeyY";
                let mut j = i + 3;
                let items = if decor {
                    lines.push(json!([leave_goods_line()]));
                    j += 1;
                    steps[i + 3] == "KeyY"
                } else {
                    false
                };
                lines.push(json!([confirm_line(&to, price, decor, items)]));
                if steps[j] == "KeyY" {
                    ok_send(offer_body(&m, &b, &to, price, decor, items), &mut said, true, "");
                }
            }
            "withdraw" | "refused" => {
                lines.push(json!([offer_out_line()]));
                let id = if name == "withdraw" { "off1" } else { "x" };
                ok_send(act_body("cancel", &json!(id), &m, &b), &mut said, name == "withdraw", "not-owner");
            }
            "answer" => {
                let accept = a[1].as_bool().unwrap();
                if let Some((line, price)) = answer_line(&a[0], accept) {
                    lines.push(json!([line]));
                    if accept && accept_short(price, a[2].as_f64()) {
                        said.push(word("realm-gold"));
                    } else {
                        let op = if accept { "accept" } else { "decline" };
                        ok_send(act_body(op, &a[0]["offer"]["id"], &m, &b), &mut said, true, "");
                    }
                }
            }
            _ => panic!("unknown case {name}"),
        }
        json!({ "lines": lines, "said": said, "sent": sent })
    });
}
