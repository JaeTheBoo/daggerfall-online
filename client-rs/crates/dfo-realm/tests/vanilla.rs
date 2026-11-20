//! Vanilla Enhanced held to the JS (`conformance/realm/vanilla.mjs`).
mod common;

use common::f;
use dfo_realm::vanilla::{self as ve, TexMod};
use serde_json::{json, Value};

fn tex(v: &Value) -> TexMod {
    TexMod {
        key: v["key"].as_str().unwrap_or("").into(),
        file_name: v["fileName"].as_str().unwrap_or("").into(),
        title: v["title"].as_str().unwrap_or("").into(),
        guid: v["guid"].as_str().map(String::from),
        deps: v["deps"].as_array().into_iter().flatten().filter_map(|d| d.as_str().map(String::from)).collect(),
        enabled: v["enabled"] == json!(true),
    }
}

/// The door's state as the fixture records it: mods, Replace Game Artwork, the loose count, the pref, the card's path.
fn door(a: &[Value]) -> (Vec<TexMod>, bool, usize, Option<&Value>, &str) {
    let mods = a[0].as_array().into_iter().flatten().map(tex).collect();
    (mods, a[1] == json!(true), f(&a[2]) as usize, Some(&a[3]).filter(|p| !p.is_null()), a[4].as_str().unwrap_or(""))
}

fn after(replacement: bool, mods: &[TexMod], pref: Option<Value>) -> Value {
    let on: Vec<bool> = mods.iter().map(|m| m.enabled).collect();
    json!({ "replacement": replacement, "enabled": on, "pref": pref.unwrap_or(Value::Null) })
}

fn switch(mods: &mut [TexMod], keys: &[String], on: bool) {
    for m in mods.iter_mut().filter(|m| keys.contains(&m.key)) {
        m.enabled = on;
    }
}

#[test]
fn vanilla_matches_js() {
    common::run("vanilla", |func, a| {
        let out = match func {
            "family" => {
                let m = tex(&a[0]);
                json!([ve::is_ve_base(&m), ve::is_ve_family(&m), ve::is_iil_mod(&m)])
            }
            "shipped" => {
                let mut s = ve::shipped_mods();
                s.sort();
                Value::Array(s.into_iter().map(|(k, on)| json!([k, on])).collect())
            }
            "packTables" => json!({
                "source": { "repo": ve::VE_PACK_SOURCE.0, "commit": ve::VE_PACK_SOURCE.1 },
                "mods": ve::VE_PACK_MODS,
                "env": ve::ENVIRONMENT_PACK_MODS,
                "on": ve::ON_BY_DEFAULT,
            }),
            "packUrl" => json!(ve::ve_pack_url(a[0].as_str()?, a[1].as_str()?, a[2].as_str()?)),
            "packFile" => {
                let path = ve::ve_pack_file(a[0].as_str()?, a[1].as_str()?);
                json!(ve::ve_pack_url(&path, a[3].as_str()?, a[2].as_str()?))
            }
            "door" => {
                let (mods, rep, loose, _, packs) = door(a);
                let keys = |v: Vec<&TexMod>| v.into_iter().map(|m| m.key.clone()).collect::<Vec<_>>();
                json!({
                    "worn": ve::ve_worn(rep, &mods),
                    "classic": ve::classic_textures_worn(rep, &mods, loose),
                    "loose": ve::loose_textures_worn(rep, loose),
                    "blocked": ve::classic_blocked(rep, loose, packs),
                    "note": ve::custom_texture_note(rep, &mods, loose, packs),
                    "base": ve::ve_base(&mods).map(|m| m.key.clone()),
                    "addons": keys(ve::ve_addons(&mods)),
                    "textureMods": keys(ve::texture_mods(&mods)),
                })
            }
            "wearVe" => {
                let (mut mods, rep, _, pref, _) = door(a);
                let plan = ve::wear_vanilla_enhanced(rep, &mods, pref);
                switch(&mut mods, &plan.enable, true);
                after(rep || plan.asset_injection, &mods, pref.cloned())
            }
            "wearClassic" => {
                let (mut mods, rep, _, pref, _) = door(a);
                let (kept, off) = ve::wear_classic_textures(rep, &mods);
                switch(&mut mods, &off, false);
                after(rep, &mods, kept.map(|k| json!(k)).or(pref.cloned()))
            }
            "setAddon" => {
                let (mut mods, rep, _, pref, _) = door(a);
                let key = a[5].as_str()?;
                let on = a[6] == json!(true);
                let kept = ve::set_ve_addon(pref, key, on);
                switch(&mut mods, &[key.to_string()], on);
                after(rep, &mods, Some(json!(kept)))
            }
            _ => return None,
        };
        Some(Ok(out))
    });
}
