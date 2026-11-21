//! Forts, the crown castle, the seat's gifts, houses, homes, their listings and their votes against the JS
//! (conformance/fixtures/seats/law.json).
mod common;

use common::{check, f, num, untag};
use dfo_seats::{castle, fort, gift, home, home_listing as listing, home_vote as vote, house};
use serde_json::{json, Value};

fn s(v: &Value) -> &str {
    v.as_str().unwrap_or("")
}
fn opt_s(v: &Value) -> Option<&str> {
    v.as_str()
}
fn on(v: Option<f64>) -> Value {
    v.map_or(Value::Null, num)
}
/// `[[key, n]]` as pairs.
fn pairs(v: &Value) -> Vec<(String, f64)> {
    v.as_array()
        .map_or_else(Vec::new, |a| a.iter().map(|p| (p[0].as_str().unwrap_or("").to_string(), f(&p[1]))).collect())
}
fn pairs_json(p: &[(String, f64)]) -> Value {
    Value::Array(p.iter().map(|(k, n)| json!([k, num(*n)])).collect())
}
fn tier_json(t: &fort::FortTier) -> Value {
    json!({ "marks": t.marks, "needs": t.needs.iter().map(|(k, n)| json!([k, n])).collect::<Vec<_>>() })
}

fn run(name: &str, a: &[Value]) -> Value {
    match name {
        "fortWork" => fort::fort_work(s(&a[0])).map_or(Value::Null, |w| w.name.into()),
        "fortMaxTier" => json!(fort::fort_max_tier(s(&a[0]))),
        "fortTierRow" => fort::fort_tier_row(s(&a[0]), f(&a[1])).map_or(Value::Null, tier_json),
        "fortNeeds" => fort::fort_needs(s(&a[0]), f(&a[1]), a[2] == true).map_or(Value::Null, |(marks, needs)| {
            json!({ "marks": marks, "needs": needs.iter().map(|(k, n)| json!([k, n])).collect::<Vec<_>>() })
        }),
        "fortEffectWords" => fort::fort_effect_words(s(&a[0]), f(&a[1])).map_or(Value::Null, Value::from),
        "fortMayRaise" => json!(fort::fort_may_raise(s(&a[0]), opt_s(&a[1]), a[2] == true, f(&a[3]))),
        "fortMaterialOk" => json!(fort::fort_material_ok(s(&a[0]))),
        "fortStandsAt" => on(fort::fort_stands_at(f(&a[0]), f(&a[1]), a[2] == true)),
        "fortWanting" => {
            let needs = pairs(&a[0]);
            let held = pairs(&a[1]);
            let get = |k: &String| held.iter().find(|(m, _)| m == k).map_or(0.0, |(_, n)| *n);
            json!([pairs_json(&fort::fort_wanting(&needs, get)), fort::fort_met(&needs, get)])
        }
        "fortDropped" => num(fort::fort_dropped(f(&a[0]))),
        "gatehouseVitality" => num(fort::gatehouse_vitality(f(&a[0]))),
        "watchtowerShare" => on(fort::watchtower_share(f(&a[0]))),
        "barracksGuards" => on(fort::barracks_guards(f(&a[0]))),
        "marketHallListings" => num(fort::market_hall_listings(f(&a[0]), f(&a[1]))),
        "marketHallTitheCap" => num(fort::market_hall_tithe_cap(f(&a[0]), f(&a[1]))),
        "shrineGateInfluence" => json!([num(fort::shrine_standing(f(&a[0]))), num(fort::shrine_gate_influence(f(&a[0])))]),
        "harbourPort" => json!(fort::harbour_port(f(&a[0]))),
        "revoltDue" => json!(fort::revolt_due(f(&a[0]))),
        "defendersWaveMs" => num(fort::defenders_wave_ms(f(&a[0]), f(&a[1]))),
        "fortsAfterCapture" => pairs_json(&fort::forts_after_capture(&pairs(&a[0]), a[1] == true)),
        "fortsAfterSeason" => pairs_json(&fort::forts_after_season(&pairs(&a[0]))),
        "ramVitality" => num(fort::ram_vitality(a[0] == true)),
        "towersSee" => Value::Array(
            fort::towers_see(&pairs(&a[0]), s(&a[1]), f(&a[2]), f(&a[3]))
                .into_iter()
                .map(|t| json!({ "guild": t.guild, "influence": num(t.influence), "share": num(t.share) }))
                .collect(),
        ),
        "towersText" => fort::towers_text(s(&a[0]), s(&a[1]), f(&a[2])).into(),
        "stationSteps" => num(fort::station_steps(s(&a[0]), &pairs(&a[1]))),
        "hallStepsFor" => {
            let seat = fort::HallSeat {
                key: a[0]["key"].as_f64(),
                holder_guild: a[0]["holder"].as_str().map(str::to_string),
                forts: pairs(&a[0]["forts"]),
            };
            let (steps, at) = fort::hall_steps_for(Some(&seat), opt_s(&a[1]), s(&a[2]));
            json!({ "steps": num(steps), "seat": on(at) })
        }
        "harbourPortFor" => json!(fort::harbour_port_for(opt_s(&a[0]), f(&a[1]), opt_s(&a[2]))),
        "coastalAt" => json!(fort::coastal_at(f(&a[0]), f(&a[1]), |x, y| x == 11.0 && y == 10.0, a[2] == true)),
        "seaBears" => json!(fort::sea_bears(f(&a[0]), f(&a[1]), |x, y| x == 11.0 && y == 10.0)),
        "campSpent" => {
            let (rams, burnt) = fort::camp_spent(&pairs(&a[0]), a[1] == true, a[2] == true);
            json!({ "rams": num(rams), "burnt": pairs_json(&burnt) })
        }
        "fortWorkLine" => {
            let w = &a[1];
            let row = fort::WorkRow {
                tier: if w["tier"].is_null() { 0.0 } else { f(&w["tier"]) },
                building: w.get("building").filter(|b| !b.is_null()).map(f),
                stands_at: w.get("standsAt").filter(|b| !b.is_null()).map(f),
                needs: pairs(&w["needs"]),
                held: pairs(&w["held"]),
            };
            fort::fort_work_line(
                s(&a[0]),
                &row,
                |k, n| format!("{k}x{}", dfo_seats::js::num_str(n)),
                |ms| format!("at {}", dfo_seats::js::num_str(ms)),
                opt_s(&a[2]),
            )
            .into()
        }
        "castleMay" => json!(castle::castle_may(f(&a[0]), s(&a[1]))),
        "castleRegion" => json!([castle::castle_region_ok(f(&a[0])), castle::castle_city_of(f(&a[0]))]),
        "castleRegions" => json!(castle::castle_regions()),
        "castleKeyOk" => json!(castle::castle_key_ok(f(&a[0]))),
        "castleRefund" => json!([num(castle::castle_sale_refund(f(&a[0]))), num(castle::castle_lost_refund(f(&a[0])))]),
        "castleOffers" => {
            let holds: Vec<castle::Hold> = a[0]
                .as_array()
                .unwrap()
                .iter()
                .map(|h| castle::Hold { key: f(&h["key"]), region: f(&h["region"]), tier: s(&h["tier"]).into() })
                .collect();
            let kept: Vec<f64> = a[1].as_array().unwrap().iter().map(f).collect();
            Value::Array(
                castle::castle_offers(&holds, &kept).into_iter().map(|(r, k)| json!({ "region": r, "key": k })).collect(),
            )
        }
        "giftUnitsOk" => json!(gift::gift_units_ok(f(&a[0]))),
        "giftMaterialOk" => json!(gift::gift_material_ok(s(&a[0]), s(&a[1]))),
        "giftMaterials" => json!(gift::gift_materials(s(&a[0]))),
        "giftChoices" => {
            let look = |v: &Value, k: &str| {
                v.as_array().unwrap().iter().find(|p| p[0] == k).map_or(f64::NAN, |p| f(&p[1]))
            };
            Value::Array(
                gift::gift_choices(s(&a[0]), |k| look(&a[1], k), |k| look(&a[2], k))
                    .into_iter()
                    .map(|c| json!({ "key": c.key, "stores": num(c.stores), "bag": num(c.bag), "most": num(c.most) }))
                    .collect(),
            )
        }
        "houseNameOk" => json!([house::house_name_ok(&a[0]), house::house_given_ok(&a[0])]),
        "houseClaimOk" => json!(house::house_claim_ok(&a[0])),
        "romanOf" => house::roman_of(f(&a[0])).into(),
        "houseLine" => house::house_line(&a[0]).map_or(Value::Null, Value::from),
        "houseOfRecord" => house::house_of_record(&a[0], &a[1]).unwrap_or(Value::Null),
        "homeTownFactor" => num(home::home_town_factor(f(&a[0]))),
        "homeOnlinePrice" => num(home::home_online_price(f(&a[0]), f(&a[1]))),
        "homeGroundOk" => json!(home::home_ground_ok(f(&a[0]), f(&a[1]), f(&a[2]))),
        "homeGroundKept" => num(home::home_ground_kept(f(&a[0]))),
        "homeIds" => {
            let v = f(&a[0]);
            json!([home::home_map_id_ok(v), home::home_building_key_ok(v), home::home_region_ok(v), home::home_price_ok(v)])
        }
        "homeSaleRefund" => num(home::home_sale_refund(f(&a[0]))),
        "rentCost" => {
            let v = f(&a[0]);
            json!([num(home::rent_cost(v, f(&a[1]))), home::rent_room_ok(v), home::rent_price_ok(v), home::rent_days_ok(v)])
        }
        "homeEntryOk" => json!(home::home_entry_ok(s(&a[0]))),
        "regionDeedsOf" => json!(home::region_deeds_of(&a[0], f(&a[1]))),
        "deedsOfHouses" => json!(home::deeds_of_houses(&a[0])),
        "homeDeedOf" => home::home_deed_of(&a[0], f(&a[1]), f(&a[2]), f(&a[3])).unwrap_or(Value::Null),
        "deedIntoSave" => {
            let mut save = a[0].clone();
            let err = home::deed_into_save(&mut save, f(&a[1]), f(&a[2]), f(&a[3]), &a[4], &a[5]);
            json!([err, save])
        }
        "homeMayEnter" => {
            let door = a[0].as_object().map(|d| home::HomeDoor {
                hall: d.get("hall") == Some(&Value::Bool(true)),
                member: d.get("member") == Some(&Value::Bool(true)),
                mine: d.get("mine") == Some(&Value::Bool(true)),
                entry: d.get("entry").and_then(Value::as_str).unwrap_or("").into(),
                owner: d.get("owner").and_then(Value::as_str).unwrap_or("").into(),
                tenant: d.get("tenant").map_or(f64::NAN, f),
                guildmate: d.get("guildmate") == Some(&Value::Bool(true)),
            });
            let party: Vec<String> = a[1].as_array().unwrap().iter().map(|n| s(n).to_string()).collect();
            json!(home::home_may_enter(door.as_ref(), &party, f(&a[2])))
        }
        "homeLayout" => json!([home::home_layout_ok(&a[0]), home::home_layouts_match(&a[0], &a[1])]),
        "homeInArenaCell" => json!(home::home_in_arena_cell(f(&a[0]), f(&a[1]))),
        "rentAnchorOf" => home::rent_anchor_of(&a[0]).map_or(Value::Null, |p| json!([num(p[0]), num(p[1]), num(p[2])])),
        "rentUntil" => on(home::rent_until(f(&a[0]), f(&a[1]), f(&a[2]))),
        "rentDaysLeft" => num(home::rent_days_left(f(&a[0]), f(&a[1]))),
        "homeLookOf" => home::home_look_of(&a[0]).unwrap_or(Value::Null),
        "homeLookSig" => home::home_look_sig(&a[0]).into(),
        "homeListingProblems" => json!(listing::home_listing_problems(&a[0])),
        "homeListingsOf" => json!(listing::home_listings_of(&a[0])),
        "homeListings" => json!(listing::home_listings()),
        "homeKeyCell" => {
            let [x, y] = listing::home_key_cell(f(&a[0]));
            json!([num(x), num(y)])
        }
        "homeListingOf" => {
            let rows = a[2].as_array().unwrap();
            listing::home_listing_of(f(&a[0]), f(&a[1]), rows, &a[3]).cloned().unwrap_or(Value::Null)
        }
        "homeListedOff" => json!(listing::home_listed_off(f(&a[0]), f(&a[1]), a[2].as_array().unwrap(), &a[3])),
        "homeListedPrice" => {
            num(listing::home_listed_price(f(&a[0]), f(&a[1]), f(&a[2]), a[3].as_array().unwrap(), &a[4]))
        }
        "homeGroundPrice" => num(listing::home_ground_price(
            f(&a[0]),
            f(&a[1]),
            f(&a[2]),
            f(&a[3]),
            f(&a[4]),
            a[5].as_array().unwrap(),
            &a[6],
        )),
        "homeListingsUnplaced" => {
            let bundles = a[1].as_array().unwrap();
            let out = listing::home_listings_unplaced(a[0].as_array().unwrap(), |m| {
                let b = bundles.iter().find(|p| p[0].as_str().and_then(|k| k.parse::<f64>().ok()) == Some(m))?;
                Some(b[1].as_object().map(|e| (f(&e["w"]), f(&e["h"]))))
            });
            Value::Array(out.into_iter().map(|(row, why)| json!({ "row": row, "why": why })).collect())
        }
        "homeVote" => json!([vote::home_vote_ok(&a[0]), num(vote::home_my_vote_of(&a[0]))]),
        "homeVoteOwnerOk" => json!(vote::home_vote_owner_ok(&a[0])),
        "homeScore" => {
            let (sc, mine) = (&a[0], f(&a[1]));
            json!([
                num(vote::home_score_of(sc)),
                vote::home_shunned(sc),
                vote::home_score_text(sc),
                vote::home_votes_line(sc, mine),
                vote::home_voted_line(mine, sc)
            ])
        }
        "homeShunnedInsiderLine" => vote::home_shunned_insider_line(&a[0], a[1] == true).into(),
        "homeDecorShown" => {
            let seen = a[0].as_object().map(|o| vote::HomeSeen {
                mine: o.get("mine") == Some(&Value::Bool(true)),
                member: o.get("member") == Some(&Value::Bool(true)),
                insider: o.get("insider") == Some(&Value::Bool(true)),
                score: o.get("score").cloned().unwrap_or(Value::Null),
            });
            json!(vote::home_decor_shown(seen.as_ref()))
        }
        "homeVoteRefusalLine" => json!(vote::home_vote_refusal_line(s(&a[0]))),
        "decorStaysShunned" => json!(vote::decor_stays_shunned(opt_s(&a[0]["station"]))),
        other => panic!("no Rust for {other}"),
    }
}
#[test]
fn law_matches_the_js() {
    check("law.json", 2000, |n, a| run(n, &a.iter().map(untag).collect::<Vec<_>>()));
}
