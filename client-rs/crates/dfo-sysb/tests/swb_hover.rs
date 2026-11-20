//! What the crosshair is on, against the JS: conformance/fixtures/sysb/swb_hover.json.

mod common;

use common::{check, f, num};
use serde_json::{json, Map, Value};

use dfo_sysb::swb::world_hover::{self as h, Hit, HoverAction, HoverFrame, HoverRow, ItemRow, Named, Selection};

/// The JS's own answer for a row, carried on the item (`_n`, `_r`, `_m`); a string item reads as JS reads it.
fn row_of(it: &Value) -> ItemRow {
    ItemRow {
        name: it.get("_n").and_then(Value::as_str).unwrap_or("").into(),
        rarity: it.get("_r").and_then(Value::as_str).map(str::to_string),
        mine: it.get("_m") == Some(&Value::Bool(true)),
    }
}

fn named(v: &Value) -> Option<Named> {
    let o = v.as_object()?;
    let s = |k: &str| o.get(k).and_then(Value::as_str).map(str::to_string);
    Some(Named {
        title: s("title").unwrap_or_default(),
        subs: o
            .get("subs")
            .and_then(Value::as_array)
            .map(|a| a.iter().map(|x| x.as_str().unwrap_or("").to_string()).collect())
            .unwrap_or_default(),
        tone: s("tone"),
        unlisted: o.get("unlisted") == Some(&Value::Bool(true)),
        actions: o.get("actions").and_then(Value::as_array).map(|a| {
            a.iter()
                .map(|a| HoverAction {
                    id: a.get("id").cloned().unwrap_or(Value::Null),
                    label: a.get("label").and_then(Value::as_str).unwrap_or("").into(),
                    disabled: a.get("disabled") == Some(&Value::Bool(true)),
                    why: a.get("why").and_then(Value::as_str).map(str::to_string),
                })
                .collect()
        }),
        actions_unlit: o.get("actionsUnlit") == Some(&Value::Bool(true)),
        actions_start: o.get("actionsStart").map(f),
        renown: o.get("renown").map(f),
    })
}

fn row_out(r: &HoverRow) -> Value {
    match &r.action {
        Some((id, dis)) => {
            json!({ "name": r.name, "id": id, "disabled": dis, "stack": 0, "rarity": null, "item": null })
        }
        None => json!({ "name": r.name, "stack": num(r.stack), "rarity": r.rarity, "mine": r.mine, "item": r.item }),
    }
}

fn frame_out(fr: Option<&HoverFrame>) -> Value {
    let Some(fr) = fr else { return Value::Null };
    let mut m = Map::new();
    m.insert("key".into(), fr.key.clone());
    m.insert("kind".into(), json!(fr.kind.word()));
    m.insert("title".into(), json!(fr.title));
    m.insert("subs".into(), json!(fr.subs));
    m.insert("rows".into(), fr.rows.iter().map(row_out).collect());
    m.insert("rest".into(), json!(fr.rest));
    m.insert("empty".into(), json!(fr.empty));
    if let Some(t) = &fr.tone {
        m.insert("tone".into(), json!(t));
    }
    if fr.preview {
        m.insert("preview".into(), json!(true));
    }
    if let Some(r) = fr.renown {
        m.insert("renown".into(), num(r));
    }
    if fr.start_unlit {
        m.insert("startUnlit".into(), json!(true));
    }
    if let Some(s) = fr.start_row {
        m.insert("startRow".into(), json!(s));
    }
    if let Some(a) = fr.above {
        m.insert("above".into(), json!(a));
    }
    Value::Object(m)
}

fn sel_out(s: Option<&Selection>) -> Value {
    match s {
        None => Value::Null,
        Some(s) => match &s.id {
            Some(id) => json!({ "key": s.key, "row": s.row, "id": id }),
            None => json!({ "key": s.key, "row": s.row }),
        },
    }
}

fn items(v: &Value) -> Option<Vec<Value>> {
    v.as_array().cloned()
}

fn resolve(a: &[Value]) -> Value {
    let hit = a[0].as_object().map(|o| Hit {
        key: o.get("key").cloned().unwrap_or(Value::Null),
        distance: f(&o["distance"]),
        reach: f(&o["reach"]),
    });
    let (nm, ct) = (named(&a[1]), items(&a[2]));
    let mut name_fn = |_: &Value, _: &Hit| nm.clone();
    let mut ct_fn = |_: &Value| ct.clone();
    let fr = h::resolve_hover(
        hit.as_ref(),
        (a[3] == Value::Bool(true)).then_some(&mut name_fn as _),
        (a[4] == Value::Bool(true)).then_some(&mut ct_fn as _),
        &row_of,
    );
    let mut sels = Vec::new();
    let mut prev = None;
    if let Some(fr) = &fr {
        let k = fr.key.clone();
        let prevs = [
            None,
            Some(Selection { key: k.clone(), row: 2, id: None }),
            Some(Selection { key: k.clone(), row: 1, id: Some(json!("v1")) }),
            Some(Selection { key: json!("other"), row: 0, id: None }),
            Some(Selection { key: k, row: 0, id: Some(json!("gone")) }),
        ];
        for p in &prevs {
            for d in [0.0, 1.0, -1.0, 5.0, f64::NAN, 2.7] {
                sels.push(sel_out(h::next_selection(p.as_ref(), Some(fr), d).as_ref()));
            }
        }
        prev = h::next_selection(None, Some(fr), 0.0);
    }
    let lit = if fr.is_some() { h::selected_row(prev.as_ref(), fr.as_ref()) } else { -1 };
    let mut wins = Vec::new();
    if fr.is_some() {
        for (l, from) in [(lit, 0.0), (0, 3.0), (9, 0.0), (-1, 100.0), (4, 2.5)] {
            let (w, top) = h::plaque_window(fr.as_ref(), l, from, h::HOVER_MAX);
            let drawn = w.as_ref().or(fr.as_ref());
            wins.push(json!([
                top,
                if w.is_some() { frame_out(w.as_ref()) } else { json!("same") },
                h::frame_signature(drawn)
            ]));
        }
    }
    json!([frame_out(fr.as_ref()), sels, lit, wins, h::frame_signature(fr.as_ref())])
}

#[test]
fn swb_hover_matches_js() {
    check("swb_hover.json", 900, |name, a| match name {
        "keys" => json!([h::key_itemises(&a[0]), h::key_previews(&a[0])]),
        "resolveHover" => resolve(a),
        "hoverItemAt" => {
            let it = items(&a[0]);
            json!(h::hover_item_at(it.as_deref(), f(&a[1]), if a[2].is_null() { f64::INFINITY } else { f(&a[2]) }))
        }
        "hoverLines" => {
            let it = items(&a[0]);
            let (shown, rest, empty) = h::hover_lines(it.as_deref(), f(&a[1]) as usize, &row_of);
            json!({ "shown": shown.iter().map(row_out).collect::<Vec<_>>(), "rest": rest, "empty": empty })
        }
        "composeActivationTargets" => {
            let own: Vec<i64> = a[0].as_array().map(|x| x.iter().map(|v| f(v) as i64).collect()).unwrap_or_default();
            let lists: Vec<Option<Vec<i64>>> = a[1]
                .as_array()
                .map(|x| x.iter().map(|l| l.as_array().map(|l| l.iter().map(|v| f(v) as i64).collect())).collect())
                .unwrap_or_default();
            let mut fns: Vec<Box<dyn FnMut() -> Option<Vec<i64>>>> = lists
                .into_iter()
                .map(|l| Box::new(move || l.clone()) as Box<dyn FnMut() -> Option<Vec<i64>>>)
                .collect();
            let mut refs: Vec<&mut dyn FnMut() -> Option<Vec<i64>>> = fns.iter_mut().map(|b| b.as_mut() as _).collect();
            json!(h::compose_activation_targets(own, &mut refs))
        }
        _ => panic!("unknown case {name}"),
    });
}
