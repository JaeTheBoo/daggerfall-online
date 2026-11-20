//! travel/travelViewFilters.js against the JS: conformance/fixtures/rulesc/a_view_filters.json.

mod common;

use common::num;
use dfo_rulesc::js::stringify;
use dfo_rulesc::systems::travel::view_filters as v;
use serde_json::{json, Value};

fn opt_num(x: Option<f64>) -> Value {
    x.map_or(Value::Null, num)
}

#[test]
fn view_filters() {
    let marks = common::cases("a_view_filters.json")
        .into_iter()
        .find(|c| c[0] == "countGroups")
        .unwrap()[1][0]
        .as_array()
        .unwrap()
        .clone();
    common::check("a_view_filters.json", 60, |name, a| match name {
        "scenario" => {
            let (mut fw, mut ww) = (a[0].as_str().map(String::from), a[1].as_str().map(String::from));
            let mut x = v::ViewFilters::read(fw.as_deref(), ww.as_deref());
            let mut out = Vec::new();
            for s in a[2].as_array().unwrap() {
                let arg = s.get(1).and_then(Value::as_str).unwrap_or("");
                let got = match s[0].as_str().unwrap() {
                    "shown" => x.filters_json(),
                    "toggle" => {
                        let b = x.toggle(arg);
                        if v::TV_FILTER_GROUPS.contains(&arg) {
                            fw = Some(stringify(&x.filters_json()));
                        }
                        json!(b)
                    }
                    "who" => {
                        let b = x.toggle_who(arg);
                        if v::TV_WHO_GROUPS.contains(&arg) {
                            ww = Some(stringify(&x.who.to_json()));
                        }
                        json!(b)
                    }
                    "renown" => {
                        let r = x.cycle_renown();
                        ww = Some(stringify(&x.who.to_json()));
                        num(r)
                    }
                    "node" => {
                        let r = x.cycle_node_km();
                        ww = Some(stringify(&x.who.to_json()));
                        opt_num(r)
                    }
                    "players" => json!(x.players_on_maps()),
                    _ => Value::Array(marks.iter().map(|m| json!(x.mark_shown(m))).collect()),
                };
                out.push(json!([got, fw, ww]));
            }
            Value::Array(out)
        }
        "markGroup" => json!(v::mark_group(a[0].as_str().unwrap_or(""))),
        "countGroups" => Value::Object(v::count_groups(a[0].as_array().unwrap())),
        "isYardMark" => json!(v::is_yard_mark(&a[0])),
        "travellerKin" => json!(v::traveller_kin(&a[0], a[1].as_str())),
        "text" => {
            let t = |k| v::filter_text(k).unwrap();
            let w = |k| v::who_text(k).unwrap();
            json!([
                t("title"),
                t("towns"),
                t("distant"),
                t("dungeons"),
                t("enemies"),
                t("travellers"),
                t("gathering"),
                v::filter_tip("Towns", true),
                v::filter_tip("Distant", false),
                w("title"),
                w("friends"),
                w("guild"),
                w("others"),
                v::who_renown_text(0.0),
                v::who_renown_text(20.0),
                v::who_node_km_text(None),
                v::who_node_km_text(Some(0.5)),
                v::who_tip("Guild", true),
                w("renownTip"),
                v::who_all_text(true),
                v::who_all_text(false),
                v::who_all_tip(false),
                w("nodeTip"),
                v::TV_KIN_FRIEND,
                v::TV_KIN_GUILD,
                v::TV_KIN_LEGEND[0].1,
                v::TV_KIN_LEGEND[1].1
            ])
        }
        _ => panic!("unknown case {name}"),
    });
}
