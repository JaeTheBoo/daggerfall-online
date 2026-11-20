//! Holds part a's small systems to the JS: each case in conformance/fixtures/sysa/a_small.json (and a_caravan.json)
//! is `[name, args, answer]`, written by conformance/sysa/a_small.mjs from the real modules.

mod common;

use common::{check, f, num, same};
use serde_json::{json, Map, Value};

use dfo_sysa::boat_cabin_ownership::{self as boat, CabinLink, SceneCache};
use dfo_sysa::breath::{BreathState, Breather};
use dfo_sysa::chapter_act::{self as ch, ActPlace};
use dfo_sysa::*;

fn s(v: &Value) -> &str {
    v.as_str().unwrap_or("")
}
fn opt_s(v: &Value) -> Option<&str> {
    v.as_str()
}
fn arr(v: &Value) -> Vec<Value> {
    v.as_array().cloned().unwrap_or_default()
}

fn link_value(out: &CabinLink) -> Value {
    let cands =
        |c: &[boat::Candidate]| Value::Array(c.iter().map(|b| json!({ "uid": b.uid, "hull": b.hull })).collect());
    match out {
        CabinLink::Linked(l) => json!({ "status": "linked", "link": l }),
        CabinLink::Choose(c) => json!({ "status": "choose", "candidates": cands(c) }),
        CabinLink::Unmatched(c) => json!({ "status": "unmatched", "candidates": cands(c) }),
        CabinLink::Conflict(c) => json!({ "status": "conflict", "candidates": cands(c) }),
    }
}

fn run(name: &str, a: &[Value]) -> Value {
    match name {
        "containers.is" => json!(containers::is_house_container_model(f(&a[0]))),
        "containers.record" => num(containers::container_texture_record(f(&a[0]))),
        "compass" => json!(compass_words::scene_compass_word(f(&a[0]), f(&a[1]))),
        "cape.drawn" => cape_shown::drawn_equip_table(a[0] == json!(true), &a[1], a[2] == json!(true)),
        "cape.hidden" => json!(cape_shown::look_capes_hidden(&a[0])),
        "breach.run" => {
            let mut b = breach_book::BreachBook::default();
            let out: Vec<bool> = arr(&a[0])
                .iter()
                .map(|t| b.book_for(&json!({ "templateIndex": t }), || Some(json!({}))).is_some())
                .collect();
            json!([out, b.given])
        }
        "belt.switch" => json!(true),
        "blow.run" => {
            let mut b = blow_taken::BlowTaken::default();
            for r in arr(&a[0]) {
                let m = r[1].clone();
                let f: Option<blow_taken::BlowTakenMod> = if m.is_null() {
                    None
                } else {
                    Some(Box::new(move |_, _, _, _| if m == json!("throw") { None } else { Some(f(&m)) }))
                };
                b.register(s(&r[0]), f);
            }
            let n = Value::Null;
            let hits: Vec<Value> = arr(&a[1]).iter().map(|d| num(b.taken(f(d), &n, &n, &n, &n))).collect();
            json!([b.names(), num(b.scale(&n, &n, &n, &n)), hits])
        }
        "belt.run" => {
            let mut items = arr(&a[0]);
            let light = &a[1];
            let at = f(&a[2]) as usize;
            let ix = belt_lantern::belt_lantern_of(&items).map_or(-1, |i| i as i64);
            // the light is one of the items (by its place) or a lantern of its own
            let waist = match belt_lantern::waist_lantern_of(light, &items, true) {
                None => Value::Null,
                Some(belt_lantern::WaistLantern::Lit) => json!("lit"),
                Some(belt_lantern::WaistLantern::Belt(i)) => json!(i),
            };
            let hung = !items.is_empty() && belt_lantern::hang_belt_lantern(&mut items, at);
            let after = Value::Array(items.clone());
            let u = f(&a[3]) as usize;
            let un = items.get_mut(u).is_some_and(belt_lantern::unhang_belt_lantern);
            json!([ix, waist, hung, after, un, items])
        }
        "boat.candidates" => {
            let c = boat::bank_cabin_candidates(&a[0], &arr(&a[1]), &arr(&a[2]));
            Value::Array(c.iter().map(|b| json!({ "uid": b.uid, "hull": b.hull })).collect())
        }
        "boat.link" => {
            let mut player = a[0].clone();
            let mut cache = a[1].as_array().map(|c| SceneCache {
                scenes: arr(&c[0])
                    .iter()
                    .map(|kv| (s(&kv[0]).to_string(), kv[1].clone()))
                    .collect::<Map<String, Value>>(),
                permanent: arr(&c[1]).iter().map(|k| s(k).to_string()).collect(),
            });
            let chosen = (!a[4].is_null()).then_some(&a[4]);
            let out = boat::link_bank_cabin(&mut player, cache.as_mut(), &arr(&a[2]), &arr(&a[3]), chosen);
            let cache =
                cache.map(|c| json!([c.scenes.iter().map(|(k, v)| json!([k, v])).collect::<Vec<_>>(), c.permanent]));
            json!([link_value(&out), player.get("boatCabinLink").cloned().unwrap_or(Value::Null), cache])
        }
        "brew.items" => {
            let base = a[1].clone();
            let items = alchemy_items::brew_items(&a[0], |_| json!({ "value": base }));
            Value::Array(
                items.iter().map(|it| json!([it.get("potent").cloned().unwrap_or(Value::Null), it["value"]])).collect(),
            )
        }
        "brew.text" => json!(alchemy_items::brewed_text(&a[0])),
        "svc.parts" => {
            let lot = arr(&a[0]);
            let parts = counter_service_ask::service_parts(&lot, f(&a[1]), |p| p.iter().map(|it| f(&it["cost"])).sum());
            Value::Array(parts.iter().map(|p| json!({ "n": p.lot.len(), "g": num(p.g) })).collect())
        }
        "svc.act" => json!(counter_service_ask::service_act(s(&a[0])).is_some()),
        "board.tokens" => {
            let msg = a[1].as_array().map(|m| m.as_slice());
            Value::Array(bulletin_board::bulletin_board_tokens(opt_s(&a[0]), msg))
        }
        "board.rows" => {
            let msg = a[1].as_array().map(|m| m.as_slice());
            Value::Array(bulletin_board::bulletin_board_rows(opt_s(&a[0]), msg, |t| {
                t.iter().map(|x| json!({ "text": x["text"], "f": x["formatting"] })).collect()
            }))
        }
        "shelf.building" => json!(bookshelf::is_bookshelf_building(f(&a[0]))),
        "breath.deep" => num(breath::deep_breath(&a[0], f(&a[1]))),
        "conceal" => {
            let mut list = arr(&a[0]);
            let out = concealment::break_normal_power_concealment(&mut list);
            json!([out, list])
        }
        "peek.container" => {
            let bag = peek_bag(&a[2]);
            let restock = arr(&a[3]);
            let cs = arr(&a[1]);
            let out = container_preview::container_preview_items(s(&a[0]), &a[1], &bag, |c| {
                cs.iter().position(|x| x == c).is_some_and(|i| restock[i] == json!(true))
            });
            out.map_or(Value::Null, |v| Value::Array(v.clone()))
        }
        "peek.decor" => {
            let bag = peek_bag(&a[1]);
            let storage = a[2] == json!(true);
            let its = a[3].as_array().cloned();
            container_preview::decor_preview_items(s(&a[0]), &bag, |_| storage, |_| its.clone())
                .map_or(Value::Null, Value::Array)
        }
        "chapter.wire" => ch::chapter_sheet_wire(&a[0], &a[1]).unwrap_or(Value::Null),
        "chapter.hall" => json!(ch::hall_faction_of_key(s(&a[0]))),
        "caravan.entry" => {
            let mut items = arr(&a[0]);
            let out = caravan_visit::set_driven_caravan_entry(&mut items, s(&a[1]));
            json!([out, items])
        }
        "caravan.enter" => {
            let party: Vec<String> = arr(&a[1]).iter().map(|n| s(n).to_string()).collect();
            json!(caravan_visit::caravan_may_enter(&a[0], &party, &a[2]))
        }
        "caravan.tag" => json!(caravan_visit::caravan_guild_tag(&a[0])),
        "caravan.doc" => caravan_visit::caravan_decor_doc(&a[0], &a[1]),
        "caravan.read" => json!([caravan_visit::read_caravan_decor(&a[0]), caravan_visit::read_caravan_hidden(&a[0])]),
        "aff.guild" => affiliations::guild_for_membership(&json!({ "guild": a[0] }))
            .map_or(Value::Null, |g| json!([g.name, g.faction_id])),
        _ => json!(format!("#unknown case {name}")),
    }
}

fn peek_bag(v: &Value) -> container_preview::PeekBag {
    let b = |k: &str| v.get(k) == Some(&json!(true));
    container_preview::PeekBag { owned: b("owned"), shut: b("shut"), hall: b("hall"), unborn: b("unborn") }
}

#[test]
fn a_small_matches_the_js() {
    // these are replayed whole in their own tests below
    let replays = ["breath.steps", "court.run", "chapter.refusals", "shelf.titles"];
    let all = common::cases("a_small.json");
    assert!(all.len() >= 3000, "a_small.json shrank: {}", all.len());
    let mut failed = Vec::new();
    for c in all.iter().filter(|c| !replays.contains(&s(&c[0]))) {
        let (name, a, want) = (s(&c[0]), arr(&c[1]), &c[2]);
        let got = run(name, &a);
        if !same(&got, want) && failed.len() < 25 {
            failed.push(format!("{name}({a:?})\n  js:   {want}\n  rust: {got}"));
        }
    }
    assert!(failed.is_empty(), "cases differ:\n{}", failed.join("\n"));
}

#[test]
fn a_caravan_decor_matches_the_js() {
    check("a_caravan.json", 20, run);
}

fn replayed(name: &str) -> Vec<(Vec<Value>, Value)> {
    common::cases("a_small.json")
        .into_iter()
        .filter(|c| c[0] == json!(name))
        .map(|c| (arr(&c[1]), c[2].clone()))
        .collect()
}

#[test]
fn breath_matches_the_js() {
    let cases = replayed("breath.steps");
    assert!(cases.len() >= 50);
    for (a, steps) in cases {
        let full = f(&a[0]);
        let mut e = Breather { current_breath: f(&a[2][0]), race_id: f(&a[1]) };
        let mut st = BreathState { tally: f(&a[2][1]) };
        for step in arr(&steps) {
            let (sub, r) = (step[0] == json!(true), f(&step[1]));
            let drowned = breath::breath_step(&mut e, sub, false, &mut st, || full, || r);
            let got = json!([
                sub,
                r,
                if drowned { json!("drowned") } else { Value::Null },
                num(e.current_breath),
                num(st.tally)
            ]);
            assert!(same(&got, &step), "breath {a:?}: js {step} rs {got}");
        }
    }
}

#[test]
fn court_rules_match_the_js() {
    let cases = replayed("court.run");
    assert!(cases.len() >= 30);
    for (_, ops) in cases {
        let mut c = court_rules::CourtRules::default();
        for op in arr(&ops) {
            match s(&op[0]) {
                "set" => c.set(op[1] == json!(true), f(&op[2])),
                "hurt" => c.hurt(f(&op[1]), f(&op[2])),
                _ => {
                    let body = (!op[3].is_null()).then(|| (s(&op[3]), op[4] == json!(true)));
                    let got = c.share(f(&op[1]), s(&op[2]), body);
                    assert!(same(&num(got), &op[5]), "court {op}: rs {got}");
                    assert!(same(&num(c.paused_ms()), &op[6]), "court paused {op}");
                }
            }
        }
    }
}

#[test]
fn shelf_titles_drop_the_untitled() {
    for (a, want) in replayed("shelf.titles") {
        let titles = arr(&want[2]);
        let books = arr(&a[0]);
        let title = |id: &Value| books.iter().position(|b| b == id).and_then(|i| titles[i].as_str().map(String::from));
        assert_eq!(json!(bookshelf::bookshelf_titles(&books, title)), want[1]);
        assert_eq!(bookshelf::bookshelf_access(bookshelf::GUILD_HALL, Some(false)), Some(bookshelf::MEMBERS_ONLY_TEXT));
        assert_eq!(bookshelf::bookshelf_access(bookshelf::LIBRARY, None), None);
    }
}

#[test]
fn chapter_refusals_match_the_js() {
    let cases = replayed("chapter.refusals");
    let rows = arr(&cases[0].1);
    assert!(rows.len() >= 300);
    let mut sheet: Option<ch::ChapterSheet> = None;
    for r in rows {
        let set = match ch::read_chapter_sheet(&r[0]) {
            ch::SheetRead::Forget => {
                sheet = None;
                false
            }
            ch::SheetRead::Hold(sh) => {
                sheet = Some(sh);
                true
            }
            ch::SheetRead::Refused => false,
        };
        assert_eq!(json!(set), r[1], "set {}", r[0]);
        let place = match &r[2] {
            Value::Object(p) => Some(ActPlace::At {
                region: p.get("regionIndex").cloned().unwrap_or(Value::Null),
                building_faction: p.get("building").and_then(|b| b.get("factionId")).cloned().unwrap_or(Value::Null),
            }),
            _ => Some(ActPlace::Unplaced),
        };
        let place = if r[3] == json!(true) { place } else { None };
        let opts = &r[6];
        let hall = (r[7] == json!(true)).then(|| &opts["hall"]);
        let guild = (r[8] == json!(true)).then(|| opts["guild"].as_str());
        let (own, pat) = (f(&r[9]), r[10].as_f64());
        let calls = std::cell::Cell::new(0);
        let got =
            ch::chapter_factor_refusal(sheet.as_ref(), place.as_ref(), &r[4], s(&r[5]), hall, guild, |_, _, _| {
                calls.set(calls.get() + 1);
                if calls.get() == 1 {
                    own
                } else {
                    pat.unwrap_or(f64::NAN)
                }
            });
        assert_eq!(json!(got), r[11], "refusal {r}");
        let held = sheet.as_ref().map_or(
            Value::Null,
            |h| json!({ "rev": num(h.rev), "closed": h.closed, "dev": h.dev, "chapters": h.of.len() }),
        );
        assert!(same(&held, &r[12]), "held {r}");
    }
}
