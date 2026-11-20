//! The chat's stamp (the page's half), the admin's voice switch and the safety law held to the JS: every case of
//! `conformance/fixtures/netrest/side_chat.json`.

mod common;
use common::{check, f, num};

use dfo_netrest::side::chat::{self, ChatVoice, VoicePick, VoiceSend};
use dfo_netrest::side::safety;
use serde_json::{json, Value};

const MIN_CASES: usize = 230;

fn s(v: &Value) -> &str {
    v.as_str().unwrap_or("")
}

#[test]
fn side_chat() {
    check("side_chat.json", MIN_CASES, |name, args| match name {
        "stamp.consts" => json!([chat::STAMP_V, chat::STAMP_TABS, chat::PUBLIC_TABS]),
        "stamp.tab" => json!(chat::stamp_tab_of(s(&args[0]), Some(&args[1]))),
        "stamp.chan" => json!([chat::channel_of(s(&args[0])), chat::is_region_bus(s(&args[0]))]),
        "stamp.re" => json!(chat::stamp_ok(s(&args[0]))),
        "stamp.line" => json!(chat::stampable_line(Some(&args[0]))),
        "stamp.bytes" => {
            let l = &args[0];
            json!(chat::stamp_text(s(&l["tab"]), s(&l["sub"]), s(&l["name"]), f(&l["at"]), s(&l["text"])))
        }
        "voice.consts" => json!([
            "chatAs",
            chat::VOICE_ASK_MS,
            "Me",
            "Red",
            chat::VOICE_ASK_TEXT,
            chat::VOICE_SHOWN_TEXT,
            chat::VOICE_OPEN_PANEL_TEXT,
            chat::VOICE_HIDDEN_TEXT
        ]),
        "voice.cmd" => json!(chat::is_command_line(s(&args[0]))),
        "voice.run" => {
            let glyphs = args[0].as_array().unwrap().iter().map(|g| s(g).to_string()).collect();
            let mut v = ChatVoice::new(glyphs, s(&args[1]) == "red");
            let mut out = Vec::new();
            for op in args[2].as_array().unwrap() {
                let (o, now) = (&op[0], f(&op[1]));
                let mut said: Vec<Value> = Vec::new();
                let mut ret = Value::Null;
                let tab = match s(&o[0]) {
                    "adopt" => {
                        v.adopt(Some(&json!({ "hidden": o[1] })));
                        s(&o[2])
                    }
                    "pick" => {
                        if let VoicePick::Ask(text) = v.pick(s(&o[1]) == "red", now) {
                            said.push(json!([o[2], text]));
                        }
                        s(&o[2])
                    }
                    _ => {
                        ret = match v.send(s(&o[1]), s(&o[2])) {
                            VoiceSend::Send(text) => json!(["sent", o[1], text]),
                            VoiceSend::Held(text) => {
                                said.push(json!([o[1], text]));
                                json!(false)
                            }
                        };
                        s(&o[1])
                    }
                };
                out.push(json!([ret, v.mode(), v.asking(now), v.hidden(), v.shown(tab), said]));
            }
            Value::Array(out)
        }
        "safety.consts" => json!([
            safety::BLOCKS_MAX,
            safety::REPORT_REASONS,
            safety::REPORT_LINES_MAX,
            safety::REPORT_LINE_AGE_MS,
            safety::REPORT_LINE_AHEAD_MS,
            safety::REPORT_PICK_AGE_MS,
            safety::REPORT_NOTE_MAX,
            safety::LADDER_MIN,
            safety::LADDER_BAN_AT,
            safety::STRIKE_WINDOW_S,
            safety::BAN_DAYS_MAX,
            safety::BAN_DAYS_DEFAULT,
            safety::BAN_FOREVER,
            safety::SAFETY_COMMANDS,
            safety::MOD_HELP_LINES,
            safety::ban_range_text()
        ]),
        "safety.label" => json!(safety::report_reason_label(s(&args[0]))),
        "safety.ladder" => num(safety::ladder_minutes(match &args[0] {
            Value::Null => 0.0,
            v => f(v),
        })),
        "safety.until" => num(safety::ban_until(f(&args[0]), f(&args[1]))),
        "safety.report" => safety::report_shape(&args[0], f(&args[1])),
        "safety.order" => json!(safety::order_kind_of(Some(&args[0]))),
        "safety.parse" => safety::parse_safety_command(s(&args[0])).unwrap_or(Value::Null),
        _ => panic!("unknown case {name}"),
    });
}
