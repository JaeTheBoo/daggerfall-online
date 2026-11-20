//! Part c's gifts and keepsakes against the real JS (conformance/sysa/c_gifts.mjs): a knightly order's armour and
//! house, the lamp and its title, the music box and its sheets.

mod common;

use common::{check, f};
use dfo_sysa::knightly_gifts as kg;
use dfo_sysa::lamp_keeper as lk;
use dfo_sysa::music_box as mb;
use serde_json::{json, Value};

fn draws(v: &Value) -> impl FnMut() -> f64 {
    let d: Vec<f64> = v.as_array().unwrap().iter().map(f).collect();
    let mut i = 0;
    move || {
        i += 1;
        d.get(i - 1).copied().unwrap_or(f64::NAN)
    }
}
fn memb(v: &Value) -> kg::Membership {
    kg::Membership { rank: v.get("rank").map(f), flags: v.get("flags").map(f) }
}
fn opt_f(v: Option<&Value>) -> Option<f64> {
    v.filter(|x| !x.is_null()).map(f)
}

#[test]
fn gifts_and_keepsakes_match_the_js() {
    let mut music = mb::MusicBox::default();
    check("c_gifts.json", 700, |name, a| match name {
        "knightly" => {
            let m = memb(&a[0]);
            let mut r = m;
            kg::restore_knightly_order_flags(&mut r);
            let armor = match kg::receive_armor_decision(Some(&m), &mut draws(&a[1])) {
                kg::ArmorDecision::Refuse { text_id } => json!({ "kind": "refuse", "textId": text_id }),
                kg::ArmorDecision::Offer { text_id, pieces, mask } => {
                    json!({ "kind": "offer", "textId": text_id, "pieces": pieces.iter().map(|(p, m)| json!([p, m])).collect::<Vec<_>>(), "mask": mask })
                }
            };
            let ask = kg::HouseAsk {
                houses_full: a[5] == json!(true),
                houses_for_sale: f(&a[3]) as usize,
                rank_ceiling: opt_f(Some(&a[4])),
            };
            let house = match kg::receive_house_decision(Some(&m), ask, &mut draws(&a[2])) {
                kg::HouseDecision::RefuseLine(l) => json!({ "kind": "refuse", "line": l }),
                kg::HouseDecision::RefuseText(id) => json!({ "kind": "refuse", "textId": id }),
                kg::HouseDecision::RefuseFull(l) => json!({ "kind": "refuse", "result": null, "line": l }),
                kg::HouseDecision::RefuseNone => json!({ "kind": "refuse", "result": null }),
                kg::HouseDecision::Grant { text_id, house, mask } => {
                    json!({ "kind": "grant", "textId": text_id, "house": house, "mask": mask })
                }
            };
            let (mut c1, mut c2) = (m, m);
            let claim_house = kg::claim_house(&mut c1);
            let claim_armor = kg::claim_armor(&mut c2, f(&a[6]) as i32);
            let claimed = kg::has_claimed_armor(Some(&m), None);
            let material = kg::gift_armor_material(m.rank);
            json!({
                "restored": r.flags, "claimed": claimed, "material": material, "armor": armor, "house": house,
                "claimHouse": claim_house, "claimArmor": claim_armor,
            })
        }
        "knightlyNone" => {
            // claimHouse(null) is 0: the Rust claim takes a row, so none is no claim
            json!([kg::has_claimed_armor(None, None), 0, kg::gift_armor_material(None), kg::armor_mask_for_rank(33.0)])
        }
        "lamp" => {
            let pn = a[0].as_object().map(|p| lk::Person {
                texture_archive: p.get("textureArchive").map(f),
                texture_record: p.get("textureRecord").map(f),
                faction_id: p.get("factionID").map(f),
                position: p.get("position").map(f),
            });
            let w = &a[1];
            let wh = lk::Where {
                building_type: f(&w["buildingType"]),
                building_faction_id: f(&w["buildingFactionId"]),
                building_key: f(&w["buildingKey"]),
                map_id: f(&w["mapId"]),
                day: f(&w["day"]),
            };
            json!([
                lk::is_lamp_candidate(pn.as_ref(), wh.building_type, wh.building_faction_id),
                lk::is_lamp_keeper(pn.as_ref(), wh)
            ])
        }
        "lampLines" => json!(lk::lamp_lines(f(&a[0]))),
        "lampTitle" => {
            let mut title = lk::LampTitle::default();
            let mut acct: Option<String> = Some("a1".into());
            let mut answer = lk::Claim { ok: true, why: Some("guest".into()), ..Default::default() };
            let mut out = Vec::new();
            for s in a[0].as_array().unwrap() {
                let op = s[0].as_str().unwrap();
                match op {
                    "acct" => {
                        acct = s[1].as_str().map(str::to_string);
                        out.push(Value::Null);
                        continue;
                    }
                    "guest" => answer = lk::Claim { ok: true, why: Some("guest".into()), ..Default::default() },
                    "held" => answer = lk::Claim { ok: true, why: Some("held".into()), ..Default::default() },
                    "granted" => answer = lk::Claim { ok: true, granted: true, ..Default::default() },
                    "err" => answer = lk::Claim { error: s[1].as_str().map(str::to_string), ..Default::default() },
                    _ => {}
                }
                let mut p = title.speak(acct.as_deref(), true);
                let second =
                    if op == "busy" { json!(title.speak(acct.as_deref(), true).spoke.as_str()) } else { Value::Null };
                if op == "switch" {
                    acct = s[1].as_str().map(str::to_string);
                }
                if p.spoke == lk::Spoke::Asking {
                    p = title.answered(acct.as_deref(), if op == "throw" { None } else { Some(answer.clone()) });
                }
                let announced: Vec<Value> =
                    if p.announce { vec![json!(["title", lk::LAMP_TITLE])] } else { Vec::new() };
                out.push(json!({ "r": p.spoke.as_str(), "second": second, "said": p.said, "announced": announced }));
            }
            json!(out)
        }
        "lampOffline" => {
            let mut t = lk::LampTitle::default();
            let (p1, p2) = (t.speak(None, false), t.speak(None, false));
            let mut said = p1.said.clone();
            said.extend(p2.said.clone());
            json!([p1.spoke.as_str(), p2.spoke.as_str(), said])
        }
        "MUSIC_TUNES" => json!(mb::MUSIC_TUNES
            .iter()
            .map(|x| json!({ "key": x.key, "group": x.group, "n": x.n, "of": x.of }))
            .collect::<Vec<_>>()),
        "tuneOfSong" => json!(mb::tune_of_song(a[0].as_str())),
        "tuneName" => json!(mb::tune_name(a[0].as_str().unwrap())),
        "musicBox" => {
            music = mb::read_music_box(Some(&a[0]));
            let mut out = Vec::new();
            for op in a[1].as_array().unwrap() {
                match op[0].as_str().unwrap() {
                    "note" => out.push(json!(music.note_tune_heard(op[1].as_str(), f(&op[2])))),
                    "pick" => out.push(json!(music.set_box_pick(op[1].as_str().unwrap(), op[2].as_str()))),
                    "find" => out.push(json!(music.sheet_find(&mut draws(&op[1])))),
                    "read" => {
                        let r = music.read_sheet(&op[1], 20000.0);
                        out.push(json!([
                            r.as_ref().map(|(t, _)| json!({ "kind": "text", "text": t })),
                            if r.is_some_and(|(_, used)| used) { 0 } else { 1 }
                        ]));
                    }
                    "kill" => {
                        let key = mb::sheet_for_kill(
                            &music,
                            op[1].as_bool().unwrap(),
                            false,
                            op[2].as_bool().unwrap(),
                            &mut draws(&op[3]),
                        );
                        out.push(key.map_or(Value::Null, |k| {
                            let s = mb::mint_sheet_fields(k).unwrap();
                            json!([k, s["name"], s["message"], [mb::sheet_text_found(&mb::tune_name(k))]])
                        }));
                    }
                    _ => {
                        let here = op[1].as_str().unwrap().to_string();
                        out.push(json!(music.score_tune(|p| p == here)));
                    }
                }
            }
            let (held, total) = music.tune_count();
            json!({ "out": out, "heard": music.tunes, "count": { "held": held, "total": total }, "held": music.tunes_held(), "picks": music.picked_boxes(), "any": !music.picks.is_empty() })
        }
        "sheetTold" => {
            let items = a[1].as_array().unwrap();
            let (ok, said) = mb::sheet_told(&a[0], items);
            json!([ok, said.into_iter().collect::<Vec<_>>()])
        }
        _ => panic!("unknown case {name}"),
    });
}
