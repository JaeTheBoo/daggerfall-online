//! A realm character's owned copy against the JS: conformance/fixtures/rulesc/net_owned_fields.json.

mod common;
mod netkit;

use dfo_rulesc::net::realm::owned_fields as o;
use netkit::a;
use serde_json::{json, Value};

#[test]
fn owned_fields() {
    common::check("net_owned_fields.json", 850, |name, args| {
        let args = &netkit::untag(args);
        let null = Value::Null;
        let at = |i: usize| a(args, i).unwrap_or(&null);
        match name {
            "consts" => json!([
                o::OWN_V,
                o::OWN_GROUPS,
                o::OWN_MODES,
                o::OWN_SERVER_GROUPS,
                o::OWN_EVENT_KINDS,
                o::OWN_DIFF_MAX,
                o::OWN_UNMEASURED_USES,
                o::OWN_SKILL_SLOTS,
                o::OWN_USES_MAX
            ]),
            "ownOf" => o::own_of(at(0)),
            "ownDiff" => {
                let (diffs, more) = o::own_diff(at(0), at(1));
                let diffs: Vec<Value> =
                    diffs.into_iter().map(|d| json!({ "g": d.g, "k": d.k, "own": d.own, "page": d.page })).collect();
                json!({ "diffs": diffs, "more": more })
            }
            "ownGroupsApart" => json!(o::own_groups_apart(at(0), at(1))),
            "ownShift" => {
                let mut own = at(0).clone();
                o::own_shift(&mut own, at(1), at(2));
                own
            }
            "ownValid" => json!(o::own_valid(a(args, 0))),
            "ownEventValid" => json!(o::own_event_valid(a(args, 0))),
            "ownModeRefusal" => json!(o::own_mode_refusal(a(args, 0))),
            "ownModesOf" => json!(o::own_modes_of(a(args, 0))),
            "heldGroupsOf" => json!(o::held_groups_of(a(args, 0))),
            "piece" => json!([o::piece_key_of(at(0)), o::piece_count_of(at(0))]),
            _ => Value::String(format!("unported {name}")),
        }
    });
}
