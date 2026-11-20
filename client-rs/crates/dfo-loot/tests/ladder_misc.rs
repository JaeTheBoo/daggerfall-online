//! The ladder's satellites against the JS (`conformance/loot/ladder-misc.mjs`): the lifting, the drought, the codex
//! and the imprint, the scrying, and the worn-line fold.
mod common;

use common::{check, f, num};
use dfo_items::{Item, ItemRules};
use dfo_loot::codex::{codex_find_words, codex_key, Codex};
use dfo_loot::curse::{cursed_known, lift_curse, lift_price, lift_refusal};
use dfo_loot::drought::{drought_mult, valid_drought_record, Drought};
use dfo_loot::imprint::{codex_found_in, imprint_choices_of, imprint_piece_of, imprint_refusal_of};
use dfo_loot::rarity::fold::rehomed_print;
use dfo_loot::rarity::Ladder;
use dfo_loot::scry::{family_places, longitude_latitude_to_map_pixel, nearest_hidden, scry_refusal, ScryRow};
use serde_json::{json, Value};

fn item(v: &Value) -> Item {
    Item::from_value(v).unwrap_or_default()
}

fn items(v: &Value) -> Vec<Item> {
    v.as_array().map(|a| a.iter().map(item).collect()).unwrap_or_default()
}

fn opt_str(s: Option<&str>) -> Value {
    s.map_or(Value::Null, Value::from)
}

/// The JS's `Number(v)`, as the drought reads its argument.
fn js_number(v: &Value) -> f64 {
    match v {
        Value::Null => 0.0,
        Value::String(s) if common::tagged(v).is_none() => s.trim().parse().unwrap_or(f64::NAN),
        _ => f(v),
    }
}

fn row(v: &Value) -> ScryRow {
    ScryRow {
        map_id: f(&v["mapId"]),
        discovered: v["discovered"].as_bool().unwrap_or(false),
        dungeon_type: f(&v["dungeonType"]),
        name: v["name"].as_str().unwrap_or_default().into(),
        region_name: v["regionName"].as_str().unwrap_or_default().into(),
        x: f(&v["x"]),
        y: f(&v["y"]),
    }
}

fn row_json(r: &ScryRow) -> Value {
    json!({ "mapId": num(r.map_id), "discovered": r.discovered, "dungeonType": num(r.dungeon_type), "name": r.name,
            "regionName": r.region_name, "x": num(r.x), "y": num(r.y) })
}

fn refused(r: Result<(), &str>) -> Value {
    match r {
        Ok(()) => json!({ "ok": true }),
        Err(why) => json!({ "ok": false, "reason": why }),
    }
}

fn run(l: &Ladder, name: &str, a: &[Value]) -> Value {
    match name {
        "lift" => {
            let mut x = item(&a[0]);
            let gold = f(&a[1]);
            let price = lift_price(l, &x).map_or(Value::Null, num);
            let refusal = opt_str(lift_refusal(l, &x, gold));
            let out = match lift_curse(l, &mut x, a[2].as_bool().unwrap_or(false), gold) {
                Ok(p) => json!({ "ok": true, "price": num(p) }),
                Err(why) => json!({ "ok": false, "reason": why }),
            };
            json!({ "price": price, "refusal": refusal, "out": out, "after": x.0 })
        }
        "cursedKnown" => json!(cursed_known(&items(&a[0]))),
        "droughtMult" => num(drought_mult(js_number(&a[0]))),
        "validDrought" => num(valid_drought_record(&a[0])),
        "noteTaken" => {
            let mut d = Drought::default();
            let out: Vec<Value> = items(&a[0])
                .into_iter()
                .map(|mut x| {
                    let counted = d.note_taken(l, &mut x);
                    json!([x.0, counted, num(d.count), num(d.finder(l))])
                })
                .collect();
            json!(out)
        }
        "codex" => codex_case(l, &a[0], &items(&a[1]), f(&a[2])),
        "codexWords" => json!([
            codex_find_words("Wyrmbane", "legendary"),
            codex_find_words("X", "aetheric"),
            codex_find_words("Y", "gilded")
        ]),
        "familyPlaces" => json!(family_places(a[0].as_str().unwrap_or_default())),
        "scry" => {
            let rows: Vec<ScryRow> = a[0].as_array().map(|r| r.iter().map(row).collect()).unwrap_or_default();
            let family = a[1].as_str().unwrap_or_default();
            let at = a[2].is_object().then(|| (f(&a[2]["x"]), f(&a[2]["y"])));
            let known: Vec<f64> = a[3].as_array().map(|k| k.iter().map(f).collect()).unwrap_or_default();
            let known = |id: f64| known.contains(&id);
            let nearest = at.and_then(|at| nearest_hidden(&rows, family, at, &known)).map_or(Value::Null, row_json);
            let refusal = scry_refusal(l.on, family, &rows, at, &known, f(&a[4]), f(&a[5]));
            json!({ "nearest": nearest, "refusal": opt_str(refusal) })
        }
        "mapPixel" => {
            let (x, y) = longitude_latitude_to_map_pixel(f(&a[0]), f(&a[1]));
            json!({ "x": num(x), "y": num(y) })
        }
        "fold" => {
            let worn = items(&a[0]);
            let it = item(&a[1]);
            let replaces = items(&a[2]);
            let resist: Vec<Value> = ["Fire", "Frost", "Shock", "Magic", "Poison", "Disease"]
                .iter()
                .map(|e| {
                    let (w, c) = l.rolled_resist_of(&worn, e);
                    json!({ "worn": num(w), "counts": num(c) })
                })
                .collect();
            json!({
                "fold": l.affix_fold(&worn),
                "resist": resist,
                "compare": l.line_comparison(&worn, &it, &replaces),
                "worth": num(l.crafted_rarity_worth(&it)),
                "card": l.technique_card_view(&it),
                "powers": Ladder::power_ids_of(&it),
            })
        }
        "repairs" => {
            let xs = items(&a[0]);
            let (mut p, mut q, mut r) = (xs.clone(), xs.clone(), xs);
            let pack = |v: &[Item]| json!(v.iter().map(|x| x.0.clone()).collect::<Vec<_>>());
            json!({
                "crafted": [l.repair_crafted_names(&mut p), pack(&p)],
                "names": [l.repair_rarity_names(&mut q), pack(&q)],
                "bases": [l.repair_rarity_bases(&mut r), pack(&r)],
            })
        }
        "rehomedPrint" => json!(rehomed_print(a[0].as_str().unwrap_or_default(), a[1].as_str().unwrap_or_default())),
        _ => panic!("unknown case {name}"),
    }
}

fn codex_case(l: &Ladder, rec: &Value, pieces: &[Item], day: f64) -> Value {
    let valid = Codex::valid_record(l, rec);
    let mut c = Codex::restore(l, rec);
    let page = json!({
        "valid": valid.save_data(),
        "rows": c.rows(l),
        "sets": c.sets(),
        "gilded": c.gilded_rows(),
        "count": c.count(l),
    });
    let notes: Vec<Value> = pieces
        .iter()
        .map(|p| {
            let key = codex_key(l, p).map_or(Value::Null, |(kind, id)| json!({ "kind": kind, "id": id }));
            json!([key, c.note_find(l, p, day, true).is_some()])
        })
        .collect();
    let found = |id: &str| codex_found_in(l, rec, id);
    let mut ids: Vec<String> = l.all_legendaries().map(|r| r.id.clone()).collect();
    ids.extend(["no-such-record".into(), "Bad Id".into()]);
    let found_ids: Vec<&String> = ids.iter().filter(|id| found(id)).collect();
    let mut page = page;
    page["notes"] = json!(notes);
    page["saved"] = c.save_data();
    page["foundIds"] = json!(found_ids);
    page["imprints"] = Value::Null;
    page
}

fn imprint_case(l: &Ladder, rec: &Value, case: &Value) -> Value {
    let found = |id: &str| codex_found_in(l, rec, id);
    let args = &case["args"];
    let mut y = item(&args[0]);
    let id = args[1].as_str().unwrap_or_default();
    let (shards, gold) = (f(&args[2]), f(&args[3]));
    let choices: Vec<&str> = imprint_choices_of(l, &y, &found).iter().map(|r| r.id.as_str()).collect();
    let refusal = imprint_refusal_of(l, &y, id, shards, gold, &found);
    let out = refused(imprint_piece_of(l, &mut y, id, true, shards, gold, &found));
    json!({ "args": args, "choices": choices, "refusal": opt_str(refusal), "out": out, "after": y.0 })
}

#[test]
fn satellites_match_the_js() {
    let rules = ItemRules::default();
    let l = Ladder::new(&rules);
    // the imprint's cases ride the codex case's answer: their own inputs (the piece as the JS altered it before the
    // press) are in each one's `args`, so they are checked against the answer itself
    let all = common::cases("ladder-misc.json");
    let dump = std::env::var("LADDER_DUMP").ok();
    let mut out = dump.as_ref().and_then(|p| std::fs::File::create(p).ok());
    check("ladder-misc.json", 1000, |name, a| {
        let mut got = run(&l, name, a);
        if name == "codex" {
            let me = all.iter().find(|c| c[0] == "codex" && c[1].as_array().is_some_and(|x| x[0] == a[0]));
            let imprints = me.and_then(|c| c[2]["imprints"].as_array().cloned()).unwrap_or_default();
            got["imprints"] = json!(imprints.iter().map(|c| imprint_case(&l, &a[0], c)).collect::<Vec<_>>());
        }
        if let Some(o) = out.as_mut() {
            use std::io::Write;
            let _ = writeln!(o, "{got}");
        }
        got
    });
}
