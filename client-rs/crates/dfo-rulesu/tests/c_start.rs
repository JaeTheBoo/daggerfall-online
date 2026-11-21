//! The start menu's hand-off against the JS (conformance/dfo-rulesu/c_start.mjs).
mod common;

use common::check;
use serde_json::{json, Map, Value};

use dfo_rulesu::start_menu::{
    boot_params, classic_done, collect_classic_save_files, press, MenuAction, MenuStep, MAIN_MENU_STATUS,
    NO_EXIT_STATUS,
};
use dfo_ui::menu::{StartAction, StartWindow};

fn name(a: StartAction) -> &'static str {
    match a {
        StartAction::Load => "load",
        StartAction::NewGame => "newGame",
        StartAction::Exit => "exit",
    }
}

/// A run of the menu as the JS drives it (no save to restore; Cancel in the classic picker): the lines said and what
/// it resolved. Quit stands for the browser's Exit line (the module's named departure).
fn scenario(steps: &[Value]) -> Value {
    let win = StartWindow { art: None };
    let mut said = vec![MAIN_MENU_STATUS];
    let mut resolved = Value::Null;
    let mut in_classic = false;
    for s in steps {
        if resolved != Value::Null {
            break;
        }
        let step = if s == "cancel" {
            if !in_classic {
                continue;
            }
            in_classic = false;
            classic_done(false)
        } else {
            press(win.click(s[0].as_f64().unwrap(), s[1].as_f64().unwrap()), false)
        };
        match &step {
            MenuStep::Quit => said.push(NO_EXIT_STATUS),
            MenuStep::Resolve(MenuAction::NewGame) => resolved = json!("newGame"),
            MenuStep::Resolve(_) => panic!("{step:?}"),
            MenuStep::Classic => in_classic = true,
            _ => {}
        }
        said.extend(step.status());
    }
    json!({ "said": said, "resolved": resolved })
}

#[test]
fn the_start_menu_hands_off_as_the_js() {
    check("c_start.json", 50, |n, a| match n {
        "hitNative" => {
            let win = StartWindow { art: None };
            let xs = a[0].as_array().unwrap();
            json!(a[1]
                .as_array()
                .unwrap()
                .iter()
                .map(|y| xs
                    .iter()
                    .map(|x| win.click(x.as_f64().unwrap(), y.as_f64().unwrap()).map(name))
                    .collect::<Vec<_>>())
                .collect::<Vec<_>>())
        }
        "menu" => scenario(a[0].as_array().unwrap()),
        "collectClassicSaveFiles" => {
            let paths: Vec<&str> = a[0].as_array().unwrap().iter().map(|p| p.as_str().unwrap()).collect();
            let mut out = Map::new();
            for (slot, files) in collect_classic_save_files(paths) {
                out.insert(slot.to_string(), Value::Object(files.into_iter().map(|(n, i)| (n, json!(i))).collect()));
            }
            Value::Object(out)
        }
        "bootParams" => {
            let key = match &a[1] {
                Value::Null => None,
                Value::String(s) => Some(s.clone()),
                v => Some(v.to_string()),
            };
            let action = match a[0].as_str().unwrap() {
                "load" => Some(MenuAction::Load(key)),
                "classicload" => Some(MenuAction::ClassicLoad),
                _ => None,
            };
            let mut params: Vec<(String, String)> = a[2]
                .as_array()
                .unwrap()
                .iter()
                .map(|e| (e[0].as_str().unwrap().into(), e[1].as_str().unwrap().into()))
                .collect();
            boot_params(action.as_ref(), &mut params);
            json!(params.iter().map(|(k, v)| json!([k, v])).collect::<Vec<_>>())
        }
        _ => panic!("unknown case {n}"),
    });
}
