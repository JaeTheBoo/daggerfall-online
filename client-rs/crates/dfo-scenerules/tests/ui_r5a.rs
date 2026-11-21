//! Round-5 small UI rules against the JS: conformance/fixtures/scenerules/ui_r5a.json.

mod common;

use common::{check, f, num};
use dfo_scenerules::ui::hud::hud_advance::{
    advance_reach, skill_line, stars_line, unplaced_stars, AskClock, BookSeen, Span,
};
use dfo_scenerules::ui::hud::hud_escort_faces::{
    create_face_details_foe, create_face_details_person, escort_start_y, layout_escort_faces, resolve_face_image,
    EscortFaces,
};
use dfo_scenerules::ui::top::chat_item_link::{
    chat_items_of, chat_text_parts, match_bag_items, open_link_query, prune_pending_links, take_pending_links, BagRow,
    ChatPart,
};
use dfo_scenerules::ui::top::effect_text::{effect_look, effect_name, effect_slot_name, effects_held_of};
use serde_json::{json, Value};

fn strs(v: &Value) -> Vec<String> {
    v.as_array().unwrap().iter().map(|x| x.as_str().unwrap().to_string()).collect()
}

fn span(v: &Value) -> Option<Span> {
    v.is_object().then(|| Span { left: f(&v["left"]), right: f(&v["right"]), width: f(&v["width"]) })
}

#[test]
fn ui_r5a_matches_js() {
    check("ui_r5a.json", 120, |name, a| match name {
        "effectWords" => {
            let (s, k) = (a[0].as_str().unwrap(), a[1].as_str().unwrap());
            json!([effect_name(s, k), effect_look(s, k), effect_slot_name(s)])
        }
        "effectsHeld" => effects_held_of(&a[0]),
        "chatItemsOf" => {
            let (recs, valid) = (a[1].as_array().unwrap(), a[2].as_array().unwrap());
            let v = |r: &Value| {
                recs.iter().position(|x| x == r).and_then(|k| Some(valid[k].clone()).filter(|x| !x.is_null()))
            };
            json!(chat_items_of(&a[0], &v))
        }
        "chatTextParts" => json!(chat_text_parts(a[0].as_str().unwrap(), &strs(&a[1]))
            .into_iter()
            .map(|p| match p {
                ChatPart::Plain(t) => json!({ "plain": t }),
                ChatPart::Link(k) => json!({ "link": k }),
            })
            .collect::<Vec<_>>()),
        "openLinkQuery" => match open_link_query(a[0].as_str().unwrap(), f(&a[1])) {
            Some((start, query)) => json!({ "start": start, "query": query }),
            None => Value::Null,
        },
        "matchBag" => {
            let worn = a[1].as_array().unwrap();
            let rows: Vec<BagRow> = strs(&a[0])
                .into_iter()
                .zip(worn)
                .map(|(label, w)| BagRow { label, equipped: w.as_bool().unwrap() })
                .collect();
            json!(match_bag_items(&rows, a[2].as_str().unwrap(), f(&a[3])))
        }
        "matchBagReal" => {
            let rows: Vec<BagRow> = strs(&a[0]).into_iter().map(|label| BagRow { label, equipped: false }).collect();
            json!(match_bag_items(&rows, a[1].as_str().unwrap(), f(&a[2])))
        }
        "prunePending" => {
            let p = a[0].as_array().unwrap();
            let (t, m) = (a[1].as_str().unwrap(), f(&a[2]));
            json!([prune_pending_links(p, t, m), take_pending_links(p, t, m)])
        }
        "skillLine" => json!(skill_line(f(&a[0]))),
        "starsLine" => json!(stars_line(f(&a[0]), f(&a[1]))),
        "unplacedStars" => match unplaced_stars(&a[0]) {
            Some(u) => json!({ "stars": num(u.stars), "craft": num(u.craft) }),
            None => Value::Null,
        },
        "askBook" => {
            let mut clock = AskClock::default();
            json!(a[0]
                .as_array()
                .unwrap()
                .iter()
                .map(|s| {
                    let book =
                        BookSeen { readable: true, sending: s[0].as_bool().unwrap(), unread: s[1].as_bool().unwrap() };
                    clock.ask_when_due(book, s[2].as_f64(), f(&s[3]))
                })
                .collect::<Vec<_>>())
        }
        "advanceReach" => {
            let (l, r) = advance_reach(span(&a[0]), span(&a[1]), f(&a[2]));
            json!({ "left": num(l), "right": num(r) })
        }
        "facePerson" => {
            let fac = a[1].clone();
            // the fixture's `factions[id]`: the id read as a property key
            let lookup =
                |id: &Value| Some(fac[dfo_scenerules::js::template_string(Some(id))].clone()).filter(|v| !v.is_null());
            create_face_details_person(&a[0], &lookup, f(&a[2]))
        }
        "faceDrop" => {
            let mut faces = EscortFaces::default();
            for r in a[0].as_array().unwrap() {
                faces.add(r, &|_: &Value| None, f(&a[2]));
            }
            faces.drop(&a[1]);
            json!(faces.save_data(&|_| false))
        }
        "faceFoe" => create_face_details_foe(&a[0], f(&a[1])),
        "faceImage" => {
            let i = resolve_face_image(&a[0]);
            json!({ "file": i.file, "record": i.record, "special": i.special })
        }
        "faceLayout" => {
            let hs: Vec<Option<f64>> = a[0].as_array().unwrap().iter().map(Value::as_f64).collect();
            json!(layout_escort_faces(&hs, f(&a[1]))
                .into_iter()
                .map(|p| json!({ "x": num(p.x), "y": num(p.y), "enabled": p.enabled }))
                .collect::<Vec<_>>())
        }
        "escortStartY" => num(escort_start_y(f(&a[0]), f(&a[1]))),
        _ => panic!("unknown case {name}"),
    });
}
