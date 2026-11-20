//! Part c's doors and windows against the real JS (conformance/sysa/c_places.mjs): Identify's pass, an instance
//! door's quests and rows, and the inventory window's session rules.

mod common;

use common::{check, f};
use dfo_items::Item;
use dfo_sysa::identify_ask::{identify_cast, identify_served, identify_told, Served};
use dfo_sysa::instance_places as ip;
use dfo_sysa::inventory_session as inv;
use serde_json::{json, Value};

fn b(v: &Value) -> bool {
    v.as_bool().unwrap_or(false)
}
fn arr(v: &Value) -> Vec<Value> {
    v.as_array().cloned().unwrap_or_default()
}
fn refusal(r: &inv::Refusal) -> Value {
    json!({ "reason": r.reason, "text": r.text })
}
fn toggle(t: inv::Toggle) -> Value {
    match t {
        inv::Toggle::Refused(r) => json!({ "ok": false, "refusal": refusal(&r) }),
        inv::Toggle::Wagon(w) => json!({ "ok": true, "usingWagon": w }),
        inv::Toggle::Bag(bag, w) => json!({ "ok": true, "usingBag": bag, "usingWagon": w }),
    }
}
fn icon(i: inv::DropIcon) -> Value {
    json!({ "archive": i.archive, "texture": common::num(i.texture) })
}

#[test]
fn doors_and_windows_match_the_js() {
    check("c_places.json", 700, |name, a| match name {
        "identify" => {
            let s = Served { home_lays: b(&a[0]["home"]), deed: b(&a[0]["deed"]), casts: b(&a[0]["casts"]) };
            let staged = arr(&a[1]);
            let draws: Vec<f64> = arr(&a[3]).iter().map(f).collect();
            let c = identify_cast(s, &staged, f(&a[2]), &draws);
            json!({
                "served": identify_served(s, &staged), "successCount": c.success_count, "total": c.total,
                "spendMagicka": c.spend_magicka, "said": c.said, "identified": c.identified, "deed": c.deed,
            })
        }
        "identifyTold" => json!(identify_told(&a[0]).is_some()),
        "questsAtSite" => {
            let quests = arr(&a[0]);
            json!([ip::quests_at_site(&quests, &a[1]), ip::opener_quest_of(&quests, &a[1])])
        }
        "questInstanceEpoch" => {
            let mut q = a[0].clone();
            let five = q.get("instanceEpoch") == Some(&json!(5));
            json!(ip::quest_instance_epoch(&mut q, || json!(if five { "nothex" } else { "feedbeef" })))
        }
        "remainsWholeAt" => {
            let rows = arr(&a[0]);
            let got = ip::remains_whole_at(&rows, &a[1]);
            json!(got.iter().map(|r| rows.iter().position(|x| std::ptr::eq(x, *r)).unwrap()).collect::<Vec<_>>())
        }
        "remainsInstanceEpoch" => json!(ip::remains_instance_epoch(&a[0])),
        "questMountsHere" => json!(ip::quest_mounts_here(b(&a[0]), a[1].as_str())),
        "questDungeonWhole" => json!(ip::quest_dungeon_whole(b(&a[0]), b(&a[1]), b(&a[2]))),
        "startPublicShut" => json!(ip::start_public_shut(b(&a[0]), b(&a[1]), b(&a[2]))),
        "partnerInstances" => {
            let members = arr(&a[0]);
            let owners: Vec<String> = arr(&a[2]).iter().map(|o| o.as_str().unwrap().to_string()).collect();
            let owner_of = |acct: &str| acct[1..].parse::<usize>().ok().map(|k| owners[k % 4].clone());
            let stood = (!a[3].is_null()).then(|| ip::Instance {
                base: a[3]["base"].as_str().unwrap().into(),
                owner: a[3]["owner"].as_str().unwrap().into(),
                epoch: a[3]["epoch"].as_str().unwrap().into(),
            });
            let got = ip::partner_instances(&members, a[1].as_str(), owner_of, stood);
            json!(got
                .iter()
                .map(|p| json!({ "acct": p.acct, "name": p.name, "owner": p.owner, "epoch": p.epoch }))
                .collect::<Vec<_>>())
        }
        "instanceOffer" => {
            let o = &a[0];
            let ask = ip::OfferAsk {
                online: b(&o["online"]),
                instance_ok: b(&o["instanceOk"]),
                is_hold: b(&o["isHold"]),
                quest_here: b(&o["questHere"]),
                relaid: b(&o["relaid"]),
                partners: arr(&o["partners"])
                    .iter()
                    .map(|p| ip::Partner {
                        acct: p["acct"].as_str().unwrap().into(),
                        name: p["name"].as_str().unwrap().into(),
                        owner: p["owner"].as_str().unwrap().into(),
                        epoch: p["epoch"].as_str().unwrap().into(),
                    })
                    .collect(),
                castle: o["castle"]
                    .as_object()
                    .map(|c| (c["owner"].as_str().unwrap().into(), c["epoch"].as_str().unwrap().into())),
                start_lair: b(&o["startLair"]),
            };
            json!(ip::instance_offer(&ask))
        }
        "inventory" => inventory(&a[0]),
        "holdChestSave" => {
            let mut g = inv::ChestGate { saving: b(&a[0]["saving"]), saved: b(&a[0]["saved"]) };
            let held = inv::hold_chest_save(&mut g, b(&a[1]));
            json!([held, { "saving": g.saving, "saved": g.saved }])
        }
        "refusals" => {
            json!([inv::no_wagon().text, inv::exit_too_far().text, inv::chest_alone().text, inv::chest_act().text])
        }
        _ => panic!("unknown case {name}"),
    });
}

fn inventory(o: &Value) -> Value {
    let items: Vec<Item> = arr(&o["items"]).iter().map(|v| Item::from_value(v).unwrap()).collect();
    let loot = o["loot"].as_object().map(|l| inv::Loot {
        commits: b(&l["commits"]),
        player_owned: b(&l["playerOwned"]),
        storage: l["storage"] == json!(true),
        capacity: l.get("capacity").and_then(Value::as_object).map(|c| {
            (if c.contains_key("inf") { f64::INFINITY } else { f(&c["kg"]) }, c["name"].as_str().unwrap().to_string())
        }),
        texture_archive: l.get("textureArchive").map(f),
        texture_record: l.get("textureRecord").map(f),
        stolen_from: b(&l["stolenFrom"]),
    });
    let allowed: Vec<bool> = o["cart"]["allowed"].as_array().map(|x| x.iter().map(b).collect()).unwrap_or_default();
    let access = move |c: inv::StorageContext| inv::Access {
        allowed: allowed[c as usize],
        denial: format!("no {}", c as usize),
    };
    let horse_cart = o["cart"].as_object().map(|c| inv::HorseCart { select_wagon: b(&c["select"]), access: &access });
    let dungeon = o["dungeon"].as_object().map(|d| inv::Dungeon {
        wagon_prompt: b(&d["wagonPrompt"]),
        inside: b(&d["inside"]),
        near_exit: b(&d["near"]),
    });
    let deps = inv::Deps {
        loot,
        choose_one: b(&o["chooseOne"]),
        horse_cart,
        dungeon,
        items: items.clone(),
        drop_refusal: (!o["dropRefusal"].is_null()).then(|| o["dropRefusal"].clone()),
        store_refusal: if o["storeRefusal"] == "none" {
            None
        } else {
            Some((!o["storeRefusal"].is_null()).then(|| o["storeRefusal"].clone()))
        },
        // the wild store lock: no blow landed in this run
        wild_refusal: None,
    };
    let st = &o["state"];
    let state = inv::State {
        using_wagon: b(&st["usingWagon"]),
        using_bag: b(&st["usingBag"]),
        choose_one: b(&st["chooseOne"]),
        allow_dungeon_wagon_access: b(&st["allowDungeonWagonAccess"]),
        dungeon_exit_access_granted: b(&st["dungeonExitAccessGranted"]),
    };
    let choose = if deps.choose_one { json!({ "items": [] }) } else { Value::Null };
    let op = inv::open_state(&deps);
    let mut open = json!({ "mode": op.mode, "usingWagon": op.using_wagon, "allowDungeonWagonAccess": op.allow_dungeon_wagon_access });
    if let Some(g) = op.dungeon_exit_access_granted {
        open["dungeonExitAccessGranted"] = json!(g);
    }
    open["chooseOne"] = choose;
    if let Some(r) = &op.refusal {
        open["refusal"] = refusal(r);
    }
    let ic =
        o["icon"].as_object().map(|i| inv::DropIcon { archive: f(&i["archive"]) as i64, texture: f(&i["texture"]) });
    let close = inv::close_session(&deps, ic, f(&o["dropped"]) as usize, f(&o["contents"]) as usize);
    let n = f(&o["dropped"]) as usize + if close.moves_container { f(&o["contents"]) as usize } else { 0 };
    json!({
        "open": open,
        "ground": inv::ground_refusal_of(&deps, &state),
        "store": inv::store_refusal_of(&deps, &state),
        "capacity": inv::store_capacity_of(&deps, &state).map(|(kg, name)| json!({ "kg": kg, "name": name })),
        "type": inv::remote_target_type(&deps, &state) as u8,
        "theft": inv::theft_target(&deps, &state),
        "openIcon": icon(inv::open_drop_icon(&deps, deps.choose_one)),
        "canChange": inv::can_change_drop_icon(&deps, &state),
        "cycle": ic.map(|i| icon(inv::cycle_drop_icon(i, f(&o["by"])))),
        "record": ic.and_then(|i| inv::drop_icon_record(i.archive, i.texture)),
        "wagon": toggle(inv::plan_wagon_toggle(&deps, &state)),
        "bag": toggle(inv::plan_bag_toggle(&deps, &state)),
        "chestAct": inv::chest_act_refusal(&deps, b(&o["wear"]), b(&o["inPack"])).map(|r| refusal(&r)),
        "transport": [inv::transport_item(&items, "mount"), inv::transport_item(&items, "wagon")],
        "hasCart": inv::has_cart(&items), "hasHorse": inv::has_horse(&items), "hasBag": inv::has_materials_bag(&items),
        "close": if close.drops { json!({ "n": n, "rec": close.drop_icon.map(|(a, r)| json!({ "archive": a, "record": r })) }) } else { Value::Null },
    })
}
