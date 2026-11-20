//! Holds `dfo_realm::settings` (DFU settings, mod switches) and `dfo_realm::online::lane` to
//! `conformance/realm/settings.mjs`.
mod common;

use common::{n, undef};
use dfo_realm::online::lane;
use dfo_realm::settings::mods::{self, ModStore, Page};
use dfo_realm::settings::*;
use serde_json::{json, Map, Value};
use std::cell::RefCell;

fn opt(v: Option<Value>) -> Value {
    v.unwrap_or_else(undef)
}

fn settings_run(raw: &Value, online: bool) -> Value {
    let mut s = Settings::load(raw.as_str(), online);
    let reads = [
        ("Video", "FieldOfView"),
        ("Controls", "WeaponSwingMode"),
        ("Controls", "AllowMagicRepairs"),
        ("Enhancements", "PlayerTorchFromItems"),
        ("GUI", "Crosshair"),
        ("Controls", "MouseLookSensitivity"),
        ("Nope", "Key"),
        ("Video", "ResolutionWidth"),
        ("Controls", "SoundVolume"),
        ("X", "Bool"),
        ("X", "Int"),
        ("X", "F"),
        ("X", "Hex"),
        ("X", "Num"),
        ("X", "Neg"),
    ];
    let mut out = Map::new();
    for (sec, k) in reads {
        out.insert(
            format!("{sec}/{k}"),
            json!([
                s.get_bool(sec, k),
                n(s.get_int(sec, k, None)),
                n(s.get_int(sec, k, Some((10.0, 50.0)))),
                n(s.get_float(sec, k, None)),
                n(s.get_float(sec, k, Some((-1.0, 1.5)))),
                s.get_string(sec, k)
            ]),
        );
    }
    let mut events = vec![
        s.set_value("Video", "FieldOfView", &SetTo::Num(65.0)),
        s.set_value("GUI", "Crosshair", &SetTo::Bool(true)),
        s.set_value("X", "New", &SetTo::Num(2.5)),
        s.set_value("Controls", "WeaponSwingMode", &SetTo::Text("0".into())),
        s.set_value("Controls", "AllowMagicRepairs", &SetTo::Bool(true)),
    ];
    let after = s.effective();
    let saved = s.to_text();
    events.extend(s.reset());
    json!({
        "out": out,
        "events": events.iter().map(|(a, b, c)| json!([a, b, c])).collect::<Vec<_>>(),
        "after": after,
        "saved": saved,
    })
}

fn mod_run(raw: &Value, mode: &str) -> Value {
    let (store, changed) = ModStore::load(raw.as_str());
    let page = Page { online: mode == "on", room_roll: u32::from(mode == "roll") };
    let mut out = Map::new();
    // the JS loads (and so migrates and re-saves) the store only when a read reaches it
    let mut reached = false;
    for (v, d) in mods::mod_settings() {
        let mut keys = Map::new();
        for k in d["keys"].as_object().into_iter().flat_map(Map::keys) {
            reached |= mods::online_mod_setting(v, k, page).is_none();
            keys.insert(k.clone(), store.get(v, k, page).unwrap_or(Value::Null));
        }
        out.insert(v.clone(), Value::Object(keys));
    }
    let stored = match raw {
        Value::Null => Value::Null,
        _ if changed && reached => json!(store.to_text()),
        r => r.clone(),
    };
    json!({"out": out, "stored": stored})
}

#[test]
fn settings_match_js() {
    let store = RefCell::new(ModStore::default());
    let off = Page::default();
    common::run("settings", |f, a| {
        let last_online = || a.last().and_then(Value::as_bool).unwrap_or(false);
        Some(Ok(match f {
            "SETTINGS_DEFAULTS" => Value::Object(defaults().clone()),
            "MOD_SETTINGS" => Value::Object(mods::mod_settings().clone()),
            "tables" => json!({
                "ALL_KEYS": all_keys(),
                "LIVE": &LIVE[..],
                "UNAVAILABLE": UNAVAILABLE,
                "PORT_DEFAULTS": {
                    "Enhancements": { "PlayerTorchFromItems": "True" },
                    "Controls": { "WeaponSwingMode": "2", "AllowMagicRepairs": "True", "InstantRepairs": "True" }
                },
                "SHELL_AT_LAUNCH": SHELL_AT_LAUNCH,
                "BOOT_DOOR_KEYS": lane::BOOT_DOOR_KEYS,
                "ONLINE_REFUSED_FLAGS": lane::ONLINE_REFUSED_FLAGS,
                "ONLINE_PLAYERS_OWN_PREFS": &lane::ONLINE_PLAYERS_OWN_PREFS[..],
                "ONLINE_FORCED_SETTINGS": { "Controls": { "AllowMagicRepairs": "True" } },
                "ONLINE_ROOM_MOD_KEYS": lane::online_room_mod_keys(),
                "ONLINE_PLAYERS_OWN_MODS": lane::ONLINE_PLAYERS_OWN_MODS,
                "ONLINE_WHOLE_MODS": lane::ONLINE_WHOLE_MODS,
                "ONLINE_LAND_TRAVEL_REFUSAL": lane::ONLINE_LAND_TRAVEL_REFUSAL,
                "KEY_MIGRATIONS": mods::KEY_MIGRATIONS.iter().map(|(v, k, w)| json!({"vendor": v, "key": k, "was": w})).collect::<Vec<_>>(),
                "SWITCH_RESETS": mods::SWITCH_RESETS.iter().map(|(v, k, s)| json!({"vendor": v, "key": k, "stamp": s})).collect::<Vec<_>>(),
                "RETIRED_KEYS": mods::RETIRED_KEYS.iter().map(|(v, k)| json!({"vendor": v, "key": k})).collect::<Vec<_>>(),
            }),
            "tierOf" => json!(tier_of(a[0].as_str()?, false).word()),
            "tierOfShell" => json!(tier_of(a[0].as_str()?, true).word()),
            "settingsRun" => settings_run(&a[0], a[1].as_bool()?),
            "modRun" => mod_run(&a[0], a[1].as_str()?),
            "setModSetting" => return Some(store.borrow_mut().set(a[0].as_str()?, a[1].as_str()?, &a[2])),
            "storedAfterWrites" => json!(store.borrow().to_text()),
            "storedModSetting" => opt(store.borrow().stored(a[0].as_str()?, a[1].as_str()?)),
            "modSettingIfDeclared" => opt(store.borrow().get_if_declared(a[0].as_str()?, a[1].as_str()?, off)),
            "modSettingsOf" => return Some(store.borrow().settings_of(a[0].as_str()?, off).map(Value::Object)),
            "modSetting" => return Some(store.borrow().get(a[0].as_str()?, a[1].as_str()?, off)),
            "colorKeyHex" => json!(mods::color_key_hex(&a[0])),
            "flattenModPreset" => Value::Object(mods::flatten_mod_preset(a[0].as_str()?, &a[1])),
            "onlineForcedSetting" => {
                opt(lane::online_forced_setting(a[0].as_str()?, a[1].as_str()?, last_online()).map(|s| json!(s)))
            }
            "onlineForcedModSetting" => {
                opt(lane::online_forced_mod_setting(a[0].as_str()?, a[1].as_str()?, last_online()).cloned())
            }
            "onlineWholeModKey" => {
                json!(lane::online_whole_mod_key(a[0].as_str()?, a[1].as_str()?, last_online(), false, false))
            }
            "onlineWholeModKeyOffline" => {
                json!(lane::online_whole_mod_key(a[0].as_str()?, a[1].as_str()?, false, false, true))
            }
            "onlineModSetting" => opt(mods::online_mod_setting(
                a[0].as_str()?,
                a[1].as_str()?,
                Page { online: last_online(), room_roll: 0 },
            )),
            "publishBootParams" => json!(lane::boot_search(&url_params(a[0].as_str()?))),
            "refuseOnlinePowerFlags" => {
                let p = url_params(a[0].as_str()?);
                let keys: Vec<String> = p.split('&').map(|kv| kv.split('=').next().unwrap_or("").to_string()).collect();
                json!(lane::refuse_online_power_flags(&|k| keys.iter().any(|x| x == k)))
            }
            "declaredPrefs" => {
                let mut p = lane::Prefs::default();
                use lane::PrefAnswer::*;
                p.declare(&[
                    ("waterOn", Forced(true)),
                    ("aiOn", Forced(false)),
                    ("gentleActs", Forced(true)),
                    ("hudLocked", Player),
                    ("newDial", Player),
                ]);
                p.declare(&[("waterOn", Player)]);
                json!({"forced": p.forced.iter().map(|(k, v)| json!([k, v])).collect::<Vec<_>>(), "own": p.players_own})
            }
            _ => return None,
        }))
    });
}

/// `String(new URLSearchParams(p))` for the plain cases the fixture uses: a bare name gains its `=`.
fn url_params(p: &str) -> String {
    p.split('&')
        .filter(|kv| !kv.is_empty())
        .map(|kv| if kv.contains('=') { kv.to_string() } else { format!("{kv}=") })
        .collect::<Vec<_>>()
        .join("&")
}
