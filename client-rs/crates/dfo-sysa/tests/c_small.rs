//! Part c's small leaves against the real JS (conformance/sysa/c_small.mjs): every case as the JS answered it.

mod common;

use std::cell::RefCell;
use std::rc::Rc;

use common::{check, f};
use dfo_sysa::home_claims::HomeClaims;
use dfo_sysa::hunt_journal::{is_hunt_quest_id, HuntJournal};
use dfo_sysa::immersive_travel_tables as itt;
use dfo_sysa::key_codes::{dom_code_for_key_code, is_bindable_key_code, key_code_for_dom_code};
use dfo_sysa::lands_switch::{tamriel_lands_on, LandsAsk};
use dfo_sysa::light_source::LightSource;
use dfo_sysa::locale_catalog as lc;
use dfo_sysa::localized_book as lb;
use dfo_sysa::loiter_home::LoiterHome;
use dfo_sysa::made_level::{made_level_here, made_level_rule, made_level_says, Rule};
use dfo_sysa::mend_told::MendTold;
use dfo_sysa::mentor_text as mt;
use serde_json::{json, Value};

fn s(v: &Value) -> Option<&str> {
    v.as_str()
}
fn has_not(c: &str) -> bool {
    !["ja", "pt-BR"].contains(&c)
}
fn opt<T: Into<Value>>(o: Option<T>) -> Value {
    o.map_or(Value::Null, Into::into)
}

#[test]
fn small_leaves_match_the_js() {
    check("c_small.json", 300, |name, a| {
        match name {
        "homeClaims" => {
            let mut h = HomeClaims::default();
            let mut out = Vec::new();
            for op in a[0].as_array().unwrap() {
                if op[0] == "set" {
                    h.set(op[1].as_bool().unwrap(), op[2].as_str());
                    out.push(Value::Null);
                } else {
                    out.push(json!(h.on(op[1].as_bool().unwrap())));
                }
            }
            json!(out)
        }
        "isHuntQuestId" => json!(is_hunt_quest_id(s(&a[0]))),
        "abandonHuntQuest" => {
            let mut j = HuntJournal::default();
            if a[0] == "door" {
                j.set(Some(Box::new(|id: &str| match id {
                    "boom" => Err(()),
                    "no" => Ok(false),
                    other => Ok(!other.is_empty()),
                })));
            }
            json!(j.abandon(s(&a[1])))
        }
        "loiterHome" => {
            let mut h = LoiterHome::default();
            let mut out = Vec::new();
            for op in a[0].as_array().unwrap() {
                match op[0].as_str().unwrap() {
                    "set" => h.set(match f(&op[1]) as u64 {
                        0 => None,
                        n => Some(n),
                    }),
                    "left" => h.left(f(&op[1]) as u64),
                    _ => {
                        let hours = if op[1].is_string() { f64::NAN } else { f(&op[1]) };
                        out.push(h.done(hours).map_or(Value::Null, |(n, h)| json!({ "n": n, "h": h })));
                    }
                }
            }
            json!(out)
        }
        "mendTold" => {
            let heard = Rc::new(RefCell::new(Vec::new()));
            let mut m = MendTold::default();
            m.told(&json!({ "u": 1 }), &[]);
            let h = heard.clone();
            m.set(Some(Box::new(move |u, on| h.borrow_mut().push(json!([u, on])))));
            m.told(&json!({ "u": 2 }), &[json!({ "u": 3 })]);
            m.set(None);
            m.told(&json!({ "u": 4 }), &[]);
            let out = heard.borrow().clone();
            json!(out)
        }
        "lightSource" => {
            let heard = Rc::new(RefCell::new(Vec::new()));
            let mut ls = LightSource::default();
            let h = heard.clone();
            let off = ls.add(Box::new(move |id, now, was| {
                h.borrow_mut().push(json!(["a", id, now, was]));
                Ok(())
            }));
            ls.add(Box::new(|_, _, _| Err("bad".into())));
            let mut e1 = json!({ "id": 1 });
            let mut e2 = json!({ "id": 2, "lightSource": { "t": "torch" } });
            let mut said = Vec::new();
            for st in a[0].as_array().unwrap() {
                let e = if f(&st[0]) == 1.0 { &mut e1 } else { &mut e2 };
                let id = f(&st[0]) as u64;
                said.extend(ls.set(id, e, &st[1]));
            }
            ls.remove(off);
            said.extend(ls.set(1, &mut e1, &json!({ "t": "torch" })));
            let heard = heard.borrow().clone();
            json!({ "heard": heard, "said": said, "count": ls.count(), "e1": e1["lightSource"], "e2": e2["lightSource"] })
        }
        "tamrielLandsOn" => {
            let o = &a[0];
            json!(tamriel_lands_on(LandsAsk {
                lands_param: o["lands"].as_str(),
                online_page: o["online"].as_bool().unwrap(),
                forced: if o["forced"].is_null() { None } else { Some(dfo_sysa::js::truthy(&o["forced"])) },
                pref: o["pref"].as_bool().unwrap(),
                enhanced: o["enhanced"].as_bool().unwrap(),
            }))
        }
        "domCodeForKeyCode" => {
            let n = a[0].as_str().unwrap();
            json!([opt(dom_code_for_key_code(n)), is_bindable_key_code(n)])
        }
        "keyCodeForDomCode" => opt(key_code_for_dom_code(a[0].as_str().unwrap())),
        "immersiveTravelTables" => json!([itt::CAPITAL_MAP_IDS.to_vec(), itt::LARGE_DOCK_MAP_IDS.to_vec(), itt::DOCK_PIXEL_IDS.to_vec()]),
        "LOCALE_CATALOG" => json!(lc::LOCALE_CATALOG
            .iter()
            .map(|l| {
                let mut o = json!({ "dir": l.dir, "source": l.source, "code": l.code, "name": l.name, "englishName": l.english_name, "script": l.script });
                if l.drafting {
                    o["drafting"] = json!(true);
                }
                if l.hidden {
                    o["hidden"] = json!(true);
                }
                o
            })
            .collect::<Vec<_>>()),
        "localeFileOf" => lc::locale_file_of(s(&a[0]).unwrap_or("")).map_or(Value::Null, |(c, t)| json!({ "code": c, "table": t })),
        "resolveLocale" => {
            let w = a[0].as_str().unwrap();
            json!(if f(&a[1]) == 1.0 { lc::resolve_locale(w, has_not) } else { lc::resolve_locale(w, |_| true) })
        }
        "localeForBrowser" => {
            let l: Vec<String> = a[0].as_array().unwrap().iter().map(|x| x.as_str().unwrap().to_string()).collect();
            opt(if f(&a[1]) == 1.0 { lc::locale_for_browser(&l, has_not) } else { lc::locale_for_browser(&l, |_| true) })
        }
        "localizedBookName" => opt(lb::localized_book_name(s(&a[0]).unwrap_or(""))),
        "localizedBook" => {
            let lines = lb::read_all_lines(a[0].as_str().unwrap());
            let (book, said) = if lines.is_empty() {
                (Value::Null, Vec::new())
            } else {
                let (b, said) = lb::parse_localized_book(&lines);
                (
                    json!({ "title": b.title, "author": b.author, "isNaughty": b.is_naughty, "price": b.price, "isUnique": b.is_unique, "whenVarSet": b.when_var_set, "content": b.content }),
                    said,
                )
            };
            json!({ "lines": lines, "book": book, "said": said })
        }
        "madeLevel" => {
            let lv = s(&a[0]);
            let rule = a[1].as_str().unwrap();
            let r = match made_level_rule(lv, rule) {
                Rule::Null => Value::Null,
                Rule::Word(w) => json!(w),
                Rule::Secs(x) => json!(x),
            };
            json!([r, made_level_says(lv, rule)])
        }
        "madeLevelHere" => opt(made_level_here(s(&a[0]))),
        "mentor" => {
            let e = if a[0].is_null() { None } else { Some(&a[0]) };
            let tile = mt::mentor_hud_tile(e).map_or(Value::Null, |t| json!({ "name": t.name, "foot": t.foot, "pupil": t.pupil }));
            let (meta, lines) = mt::mentor_tip_card(e);
            json!([mt::mentor_status_text(e), opt(mt::pupil_status_text(e)), tile, { "meta": meta, "lines": lines }, opt(mt::mentor_party_note(e))])
        }
        "mentorScale" => {
            let k = if a[0].is_null() { None } else { Some(f(&a[0])) };
            json!([mt::firmament_mentoring_text(k), mt::path_mentoring_text(k)])
        }
        "mentorFixed" => json!([mt::pupil_bonus_pct(), mt::mentor_ended_text(), mt::level_short(Some(&json!(9)))]),
        _ => panic!("unknown case {name}"),
    }
    });
}
