//! The realm's small page laws, second part, against the JS: conformance/fixtures/rulesc/net_realm_b.json.

mod common;
mod netkit;

use dfo_items::ItemRules;
use dfo_rulesc::net::realm::save_owners::Owners;
use dfo_rulesc::net::realm::{hand_place as hp, own_read, pocket_law as pl, quest_kept_pieces, MEND_ON_MAX};
use dfo_rulesc::net::SEA_HOLD_F;
use netkit::{a, f};
use serde_json::{json, Value};

const PAGE_KEYS: [&str; 7] = ["yardShips", "yardCargo", "guildMemberships", "factionRep", "legalRep", "gold", "skills"];

fn lv(v: Option<&Value>) -> Option<f64> {
    v.filter(|v| !v.is_null()).map(common::f)
}

#[test]
fn realm_b() {
    let mut owners = Owners::default();
    let rules = ItemRules::default();
    common::check("net_realm_b.json", 1400, |name, args| {
        let args = &netkit::untag(args);
        match name {
            "consts" => {
                json!([hp::HAND_PLACES_MAX, pl::POCKET_NOTHING, own_read::OWN_READ_SLACK_MS, MEND_ON_MAX, SEA_HOLD_F])
            }
            "groupsHeard" => {
                owners.groups_heard(a(args, 0));
                let held: Vec<bool> =
                    ["fleet", "guilds", "law", "standing", "nope"].iter().map(|g| owners.group_held(g)).collect();
                let page: Vec<bool> = PAGE_KEYS.iter().map(|k| owners.held_page_field(k)).collect();
                json!({ "said": owners.groups_said(), "held": held, "page": page, "standing": owners.standing_held })
            }
            "handPlacesOf" => json!(hp::hand_places_of(a(args, 0))),
            "handPlaced" => json!(hp::hand_placed(a(args, 0), a(args, 1))),
            "handPlaceRefused" => json!(hp::hand_place_refused(a(args, 0), a(args, 1))),
            "pocketFrameOk" => json!(pl::pocket_frame_ok(a(args, 0))),
            "readPocketAnswer" => json!(pl::read_pocket_answer(a(args, 0))),
            "pocketChance" => common::num(pl::pocket_chance(f(args, 0), f(args, 1), lv(a(args, 2)))),
            "pocketRolled" => {
                let mut draws = args[3].as_array().cloned().unwrap_or_default().into_iter().map(|d| common::f(&d));
                pl::pocket_rolled(f(args, 0), f(args, 1), lv(a(args, 2)), &mut || draws.next().unwrap_or(f64::NAN))
            }
            "ownReadTakes" => {
                let mut read = args[0].clone();
                let r = if read.is_null() { None } else { Some(&mut read) };
                let takes = own_read::own_read_takes(r, f(args, 1), a(args, 2), a(args, 3));
                json!({ "takes": takes, "read": read })
            }
            "piecesLaidIn" => {
                let mut target = args[0].clone();
                let n = quest_kept_pieces::pieces_laid_in(&rules, &mut target, a(args, 1).filter(|v| !v.is_null()));
                json!({ "n": n, "target": target })
            }
            _ => Value::String(format!("unported {name}")),
        }
    });
}
