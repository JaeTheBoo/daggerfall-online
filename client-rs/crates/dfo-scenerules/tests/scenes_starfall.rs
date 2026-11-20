//! The star's grant, its spoils' level and the Renown it adopts against the JS:
//! conformance/fixtures/scenerules/scenes_starfall.json.

mod common;

use common::{check, f, num};
use dfo_scenerules::scenes::starfall::*;
use serde_json::{json, Value};

#[test]
fn scenes_starfall_matches_js() {
    check("scenes_starfall.json", 470, |name, a| match name {
        "spoilsLevel" => {
            let cl = if a[1].is_null() { f64::NAN } else { f(&a[1]) };
            num(spoils_level(f(&a[0]), cl))
        }
        "starGrant" => match star_grant(&a[0], a[1].as_str(), f(&a[2])) {
            None => Value::Null,
            Some(g) => json!({
                "day": g.day, "acct": g.acct, "seed": num(g.seed), "night": num(g.night), "star": num(g.star),
                "level": num(g.level), "text": g.text, "owner": g.owner, "kept": g.kept,
            }),
        },
        "starRenown" => {
            let said = (!a[2].is_null()).then(|| f(&a[2]));
            star_renown(&a[0], a[1].as_str(), said).map_or(Value::Null, |r| renown_json(&r))
        }
        _ => panic!("unknown case {name}"),
    });
}
