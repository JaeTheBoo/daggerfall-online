//! src/systems/crimeGuilds.js against the JS: conformance/fixtures/rulesf/c_crime_guilds.json.

mod common;

use dfo_rulesf::systems::crime_guilds::{self as g, CrimeGuilds};
use serde_json::{json, Value};

fn plain(e: &CrimeGuilds) -> Value {
    json!({
        "timeForThievesGuildLetter": e.time_for_thieves_guild_letter,
        "timeForDarkBrotherhoodLetter": e.time_for_dark_brotherhood_letter,
        "thievesGuildRequirementTally": e.thieves_guild_requirement_tally,
        "darkBrotherhoodRequirementTally": e.dark_brotherhood_requirement_tally,
    })
}

/// A JS entity's fields as the step wrote them (a field never set is left out there; zero here).
fn same_fields(js: &Value, e: &CrimeGuilds) -> Value {
    let mut p = plain(e);
    if let (Some(o), Some(js)) = (p.as_object_mut(), js.as_object()) {
        o.retain(|k, v| js.contains_key(k) || v.as_f64() != Some(0.0));
    }
    p
}

#[test]
fn crime_guilds_match_js() {
    let cases = common::cases("c_crime_guilds.json");
    let want: Vec<Value> = cases.iter().filter(|c| c[0] == "run").map(|c| c[2].clone()).collect();
    let mut runs = want.iter();
    common::check("c_crime_guilds.json", 60, |name, a| match name {
        "defaults" => plain(&CrimeGuilds::default()),
        "run" => {
            let js_steps = runs.next().unwrap().as_array().unwrap();
            let mut e = CrimeGuilds {
                thieves_guild_requirement_tally: a[0]["thievesGuildRequirementTally"].as_f64().unwrap_or(0.0),
                ..CrimeGuilds::default()
            };
            let mut out = Vec::new();
            for (s, js) in a[1].as_array().unwrap().iter().zip(js_steps) {
                let js_e = js.as_array().unwrap().last().unwrap();
                if s[0] == "tally" {
                    let r = g::tally_crime_guild_requirements(
                        &mut e,
                        s[1].as_bool().unwrap(),
                        common::f(&s[2]),
                        s[3].as_f64(),
                    );
                    out.push(json!(["tally", s[1], s[2], s[3], r, same_fields(js_e, &e)]));
                } else {
                    let host = s[4].as_str().unwrap();
                    let mut start = |_: &str, _: f64| host == "start";
                    let r = g::handle_starting_crime_guild_quests(
                        &mut e,
                        common::f(&s[1]),
                        s[2].as_bool().unwrap(),
                        s[3].as_bool().unwrap(),
                        (host != "none").then_some(&mut start as &mut dyn FnMut(&str, f64) -> bool),
                    );
                    out.push(json!(["handle", s[1], s[2], s[3], host, r, same_fields(js_e, &e)]));
                }
            }
            json!(out)
        }
        other => panic!("unknown case {other}"),
    });
}
