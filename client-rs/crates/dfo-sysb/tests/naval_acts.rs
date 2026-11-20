//! The sea acts' readers against the JS: conformance/fixtures/sysb/naval_acts.json.

mod common;

use common::{check, f, num};
use dfo_sysb::naval::{sea_acts, sea_fight, sea_tasks};
use serde_json::json;

#[test]
fn naval_acts_match_js() {
    check("naval_acts.json", 100, |name, a| match name {
        "jobParts" => {
            let (port, day, n) = sea_acts::job_parts(a[0].as_str().unwrap());
            json!({ "port": port, "day": num(day), "n": num(n) })
        }
        "seaStarHeld" => num(sea_fight::sea_star_held(a[0].as_str().unwrap(), f(&a[1]))),
        "harm" => json!([num(sea_fight::harm_most()), num(sea_fight::harm_least())]),
        "yardChartsOf" => {
            json!(sea_acts::yard_charts_of(&a[0]).into_iter().map(|(x, y)| json!([x, y])).collect::<Vec<_>>())
        }
        "yardJobsOf" => json!(sea_acts::yard_jobs_of(&a[0])),
        "seaTasksOf" => json!(sea_tasks::sea_tasks_of(&a[0])),
        "seaTaskOf" => json!(sea_tasks::sea_task_of(&a[0], a[1].as_str().unwrap())),
        "seaFightsOf" => {
            let (f_, g, l) = sea_fight::sea_fights_of(&a[0]);
            json!({ "f": f_, "g": g, "l": l })
        }
        "fightRowOf" => json!(sea_fight::fight_row_of(&a[0], f(&a[1]))),
        _ => panic!("unknown case {name}"),
    });
}
