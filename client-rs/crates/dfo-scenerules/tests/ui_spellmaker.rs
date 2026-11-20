//! The spell maker window's rules against the real SpellMakerWindow: conformance/fixtures/scenerules/ui_spellmaker.json.

mod common;

use common::{check, f};
use dfo_magic::maker::{Purchase, NO_EFFECTS_TEXT};
use dfo_scenerules::ui::top::spell_maker_window::{SheetSlot, SpellSheet};
use serde_json::{json, Value};

#[test]
fn ui_spellmaker_matches_js() {
    check("ui_spellmaker.json", 4, |name, a| match name {
        "run" => {
            let (has_book, gold) = (a[1].as_bool().unwrap(), f(&a[2]));
            let effect = |k: &str| {
                let e = a[3].as_array().unwrap().iter().find(|e| e[0] == json!(k)).unwrap();
                SheetSlot { key: k.into(), kind: f(&e[1]) as i64, sub_type: f(&e[2]) as i64 }
            };
            let mut s = SpellSheet::default();
            let mut boxed: Option<Vec<String>> = None;
            let mut states = Vec::new();
            for op in a[0].as_array().unwrap() {
                let kind = op[0].as_str().unwrap();
                if kind != "delete" && kind != "cancel" {
                    boxed = None;
                }
                match kind {
                    "add" => {
                        s.add_and_edit(effect(op[1].as_str().unwrap()));
                    }
                    "close" => s.editor_closed(),
                    "addEffect" => boxed = s.add_effect_refusal().map(|id| vec![format!("T{id}")]),
                    "target" => {
                        s.set_target(f(&op[1]) as u8);
                    }
                    "element" => {
                        s.set_element(f(&op[1]) as u8);
                    }
                    "icon" if f(&op[1]) == 70.0 => s.icon = 68.0,
                    "icon" => s.step_icon(f(&op[1])),
                    "name" => s.name = op[1].as_str().unwrap().into(),
                    "editOrDelete" => {
                        if let Some(id) = s.edit_or_delete(f(&op[1]) as usize) {
                            boxed = Some(vec![format!("T{id}")]);
                        }
                    }
                    "delete" => {
                        if boxed.take().is_some() {
                            s.delete_held();
                        }
                    }
                    "cancel" => {
                        if boxed.take().is_some() {
                            s.cancel_held();
                        }
                    }
                    "buy" => {
                        // a used sheet's gold cost is at least 1 here: the fixture's 1- and 5-gold purses fall short
                        let (cost, _) = s.costs(|| (10.0, 5.0));
                        boxed = match s.buy_check(has_book, gold, cost) {
                            Purchase::Ok => None,
                            Purchase::Refused(id) => Some(vec![format!("T{id}")]),
                            Purchase::NoEffects => Some(vec![NO_EFFECTS_TEXT.into()]),
                        };
                    }
                    other => panic!("{other}"),
                }
                let empty = s.slots.iter().all(Option::is_none);
                states.push(json!({
                    "slots": s.slots.iter().map(|x| x.as_ref().map(|x| x.key.clone())).collect::<Vec<_>>(),
                    "targets": s.allowed_targets,
                    "elements": s.allowed_elements,
                    "range": s.range_type,
                    "element": s.element,
                    "icon": s.icon,
                    "held": s.edit_or_delete.map_or(-1, |h| h as i64),
                    "box": boxed,
                    "zero": if empty { json!([0, 0]) } else { Value::Null },
                }));
            }
            json!(states)
        }
        _ => panic!("unknown case {name}"),
    });
}
