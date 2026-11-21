//! The Fleet's refits and ledger against the JS (conformance/dfo-rulesn/a_fleet.mjs).
mod common;

use common::{check, f, num};
use dfo_items::TemplateBook;
use dfo_rulesn::fleet::{materials_for, upgrade_cost, Binds, Fleet, MatCount, MATERIALS};
use serde_json::{json, Value};

fn kind_of(k: &str) -> &'static str {
    MATERIALS.iter().find(|m| m.0 == k).map(|m| m.0).expect("a known store")
}

fn view(fleet: &Fleet) -> Value {
    let ships: Vec<Value> = fleet
        .fleet_ships()
        .iter()
        .map(|r| {
            json!({
                "uid": num(r.uid), "hull": num(r.hull), "variant": num(r.variant), "value": num(r.value),
                "name": r.name, "upgrades": r.upgrades.iter().map(|&u| num(u)).collect::<Vec<_>>(),
                "credit": r.credit.as_ref().map(|c| json!({"region": num(c.region), "due": num(c.due)})),
                "port": r.port.as_ref().map(|p| json!([p.name, p.ether])), "plaque": r.plaque,
            })
        })
        .collect();
    json!({ "ships": ships, "book": fleet.book().iter().map(|&u| num(u)).collect::<Vec<_>>() })
}

const UIDS: [f64; 11] =
    [1.0, 2.0, 3.0, 5.0, 8.0, 13.0, 9_007_199_254_740_992.0, 9_007_199_254_740_991.0, 0.0, -4.0, 1.5];

#[test]
fn fleet_matches_js() {
    let book = TemplateBook::embedded(false);
    let binds = Binds { book: &book, realm_locked: &[] };
    check("a_fleet.json", 1990, |name, a| match name {
        "upgradeCost" => {
            let hull = if a[0] == "#undefined" { None } else { Some(&a[0]) };
            match upgrade_cost(hull, a[1].as_str().unwrap(), f(&a[2])) {
                // the JS throws on a fractional metal tier; Rust answers None
                None if f(&a[2]) > 3.0 && f(&a[2]).fract() != 0.0 => json!("throws"),
                None => Value::Null,
                Some(c) => json!({
                    "gold": num(c.gold),
                    "mats": c.mats.iter().map(|m| json!({"kind": m.kind, "n": num(m.n)})).collect::<Vec<_>>(),
                    "level": num(c.level),
                }),
            }
        }
        "materialsFor" => {
            let lists: Vec<Vec<Value>> =
                a[0].as_array().unwrap().iter().map(|l| l.as_array().unwrap().clone()).collect();
            let mats: Vec<MatCount> = a[1]
                .as_array()
                .unwrap()
                .iter()
                .map(|m| MatCount { kind: kind_of(m["kind"].as_str().unwrap()), n: f(&m["n"]) })
                .collect();
            Value::Bool(materials_for(&lists, &mats, &binds))
        }
        "fleet" => {
            let mut fleet = Fleet::default();
            fleet.restore(&a[0]);
            let mut crossed: Vec<Value> = UIDS.iter().map(|&u| Value::Bool(fleet.fleet_crossed(u))).collect();
            // the JS's last uid is the string '6', never crossed
            crossed.push(Value::Bool(false));
            let mut steps = vec![json!(["view", view(&fleet), crossed])];
            for s in a[1].as_array().unwrap() {
                if s[0] == "know" {
                    let v: Vec<f64> = s[1].as_array().unwrap().iter().map(f).collect();
                    let got = fleet.know_ship(v[0], v[1], v[2], v[3]).map(|r| num(r.uid));
                    steps.push(json!(["know", got, view(&fleet)]));
                } else {
                    fleet.forget_ship(f(&s[1]));
                    steps.push(json!(["forget", view(&fleet)]));
                }
            }
            Value::Array(steps)
        }
        _ => panic!("{name}"),
    });
}
