//! spawnGroundDry and createSpawnGround against the JS (conformance/dfo-rulesab/b_ground.mjs): the made-up height map,
//! (b_ground.json, b_spawn.json) and the default fit's Ghostfence and Red Mountain from dfo-rulesj.
mod common;

use common::{cases, check, i, Windows};
use dfo_rulesab::spawn_ground::*;
use dfo_rulesg::biomes::{AuthoredLand, DEFAULT_FIT};
use dfo_rulesj::ghostfence::GhostfenceFrame;
use dfo_rulesj::red_mountain::RedMountainFrame;
use serde_json::{json, Value};

#[test]
fn ground_dry_matches_js() {
    check("b_ground.json", 160, |name, a| match name {
        "groundDry" => json!(spawn_ground_dry(&Windows::new(&a[2]), i(&a[0]), i(&a[1]))),
        _ => panic!("unknown case {name}"),
    });
}

#[test]
fn spawn_ground_matches_js() {
    let all = cases("b_spawn.json");
    let rows: Vec<&Value> = all.iter().filter(|c| c[0] == "spawnGround").collect();
    // one ground over every case, as the JS asked them: the woods answers every window any case read
    let windows: Vec<Value> = rows.iter().flat_map(|c| c[1][2].as_array().unwrap().clone()).collect();
    let woods = Windows::new(&Value::Array(windows));
    let rm = RedMountainFrame::stand(&AuthoredLand { fit: DEFAULT_FIT }).unwrap();
    let fence = GhostfenceFrame::new(&rm);
    let ground = SpawnGround::new(&woods, |x, y| fence.on(x, y), |x, y| rm.lava_in(x, y));
    let (mut fenced, mut lava) = (0, 0);
    for c in &rows {
        let (px, py) = (i(&c[1][0]), i(&c[1][1]));
        let want = &c[2];
        assert_eq!(json!(fence.on(px, py)), want["fence"], "fence {px},{py}");
        assert_eq!(json!(rm.lava_in(px, py)), want["lava"], "lava {px},{py}");
        assert_eq!(json!(ground.dry(px, py)), want["dry"], "dry {px},{py}");
        fenced += usize::from(want["fence"] == true);
        lava += usize::from(want["lava"] == true);
    }
    assert!(rows.len() >= 216 && fenced > 0 && lava > 0);
}
