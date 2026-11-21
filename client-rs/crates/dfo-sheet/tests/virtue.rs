//! oblivionLeveling.js commitVirtueLevelUp: the purse spent, one level, the health roll, the latches let go.
use dfo_sheet::character::Character;
use dfo_sheet::level::{commit_virtue_level_up, level_rolls, roll_over_level_progress};
use serde_json::json;

fn owed() -> Character {
    serde_json::from_value(json!({
        "level": 3, "maxHealth": 40, "health": 30, "readyToLevelUp": true, "pendingLevel": 4,
        "career": { "hitPointsPerLevel": 10 },
        "stats": { "strength": 50, "intelligence": 50, "willpower": 50, "agility": 50,
                   "endurance": 50, "personality": 50, "speed": 50, "luck": 50 }
    }))
    .unwrap()
}

#[test]
fn a_spent_purse_takes_the_level() {
    let mut e = owed();
    let rolls = level_rolls(&e);
    assert!(commit_virtue_level_up(&mut e, &[2.0, 0.0, 0.0, 0.0, 3.0, 0.0, 0.0, 0.0], 0.0, rolls));
    assert_eq!(e.level.num(), 4.0);
    assert!(e.max_health.num() > 40.0, "the health roll lands on the maximum");
    assert_eq!(e.stats.as_ref().unwrap().or0(dfo_sheet::character::Stat::Strength), 52.0);
    assert!(!e.ready_to_level_up.truthy());
}

#[test]
fn a_purse_left_or_no_level_owed_takes_nothing() {
    let mut e = owed();
    let r = level_rolls(&e);
    assert!(!commit_virtue_level_up(&mut e, &[0.0; 8], 1.0, r));
    assert_eq!(e.level.num(), 3.0);
    let mut e: Character = serde_json::from_value(json!({ "level": 3, "readyToLevelUp": false })).unwrap();
    let r = level_rolls(&e);
    assert!(!commit_virtue_level_up(&mut e, &[0.0; 8], 0.0, r));
}

#[test]
fn the_bar_rolls_over() {
    let mut s = json!({ "levelProgress": 100, "levelRollUp": 130 });
    roll_over_level_progress(&mut s);
    assert_eq!(s, json!({ "levelProgress": 100.0, "levelRollUp": 30.0 }));
    let mut s = json!({ "levelRollUp": 20 });
    roll_over_level_progress(&mut s);
    assert_eq!(s["levelProgress"], json!(20.0));
}
