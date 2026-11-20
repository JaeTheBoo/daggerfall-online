//! Who owns each field of a realm save against the JS: conformance/fixtures/rulesc/net_save_owners.json.

mod common;
mod netkit;

use dfo_rulesc::net::realm::save_owners::{self as so, Owners};
use netkit::{a, b, f, st};
use serde_json::{json, Map, Value};

fn owners(v: &Value) -> Owners {
    let mut o = Owners::default();
    o.hold_all_skills(v.get("all").and_then(Value::as_bool).unwrap_or(false));
    o.hold_page_fields(v.get("page"));
    o.standing_held = v.get("st").and_then(Value::as_bool).unwrap_or(false);
    o
}

fn keys(v: &Value) -> Vec<&str> {
    v.as_array().map(|a| a.iter().filter_map(Value::as_str).collect()).unwrap_or_default()
}

fn map(v: Option<&Value>) -> Map<String, Value> {
    v.and_then(Value::as_object).cloned().unwrap_or_default()
}

#[test]
fn save_owners() {
    common::check("net_save_owners.json", 3000, |name, args| {
        let args = &netkit::untag(args);
        let o = args.first().map(owners).unwrap_or_default();
        match name {
            "tables" => json!([
                so::SERVER_FIELDS.iter().map(|(k, r)| json!([k, r])).collect::<Vec<_>>(),
                so::CLIENT_FIELDS.to_vec(),
                so::PAGE_FIELDS.to_vec(),
                so::BASE_SKILL_SLOTS,
                so::FIELD_RULES
            ]),
            "ownerOf" => json!(keys(&args[1]).iter().map(|k| o.owner_of(k)).collect::<Vec<_>>()),
            "ruleOf" => json!(keys(&args[1])
                .iter()
                .map(|k| so::SERVER_FIELDS.iter().find(|(n, _)| n == k).map_or("act", |(_, r)| *r))
                .collect::<Vec<_>>()),
            "skillsAllHeld" => json!(o.skills_all_held()),
            "heldPageField" => json!(keys(&args[1]).iter().map(|k| o.held_page_field(k)).collect::<Vec<_>>()),
            "lawfulSet" => json!(so::lawful_set(&map(a(args, 0)))),
            "seaFightsCopy" => so::sea_fights_copy(a(args, 0)),
            "canonical" => json!(so::canonical(a(args, 0))),
            "sameValue" => json!(so::same_value(a(args, 0), a(args, 1))),
            "bookWithin" => json!(so::book_within(a(args, 0), a(args, 1))),
            "fallsWithin" => json!(so::falls_within(a(args, 0), a(args, 1))),
            "bareCareer" => so::bare_career(a(args, 0)).unwrap_or(Value::Null),
            "careerWithMirrors" => so::career_with_mirrors(a(args, 0), &args[1]).unwrap_or(Value::Null),
            "slotValue" => so::slot_value(st(args, 0), a(args, 1), f(args, 2) as usize),
            "serverFieldsOf" => Value::Object(o.server_fields_of(a(args, 1), b(args, 2))),
            "slotsTaken" => o.slots_taken(st(args, 1), a(args, 2), a(args, 3)).unwrap_or(Value::Null),
            "serverSetOf" => o.server_set_of(a(args, 1)).map_or(Value::Null, |m| Value::Object(m.clone())),
            "summaryOwned" => so::summary_owned(a(args, 0), a(args, 1)).unwrap_or(Value::Null),
            "withActSlots" => {
                let r = so::with_act_slots(&map(a(args, 0)), a(args, 1), &map(a(args, 2)));
                let d: Map<String, Value> = r.d.iter().map(|(i, n)| (i.to_string(), json!(n))).collect();
                json!({ "save": r.save, "told": r.told, "d": d, "rest": r.rest })
            }
            "withServerSet" => Value::Object(so::with_server_set(&map(a(args, 0)), &map(a(args, 1)))),
            "mergeServerFields" => {
                let r = o.merge_server_fields(
                    &map(a(args, 1)),
                    &map(a(args, 2)),
                    f(args, 3),
                    a(args, 4).filter(|v| !v.is_null()),
                );
                json!({ "save": r.save, "kept": r.kept, "told": r.told, "fields": r.fields, "held": r.held })
            }
            _ => Value::String(format!("unported {name}")),
        }
    });
}
