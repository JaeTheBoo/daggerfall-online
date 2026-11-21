//! `src/systems/online/onlineHomes.js` `homesGoneFrom`: the homes this save keeps things in that its account holds
//! no more. Each such scene gives the character's own things back and is let go. A home in the arena's cell
//! (`home_in_arena_cell`) and one `own_now` says the account holds are kept.

use std::collections::HashSet;

use dfo_realm::online::homes::{home_scene_name, home_scene_of};
use dfo_seats::home::home_in_arena_cell;
use dfo_sysb::sw::scene_cache::SceneCache;
use serde_json::Value;

/// `homesGoneFrom(cache, held, { ownNow })`: answers the things given back and the homes' scenes let go. `held` is
/// the account's homes (None: not a list).
pub fn homes_gone_from(
    cache: &mut SceneCache,
    held: Option<&[Value]>,
    own_now: &dyn Fn(f64, f64) -> bool,
) -> (Vec<Value>, Vec<String>) {
    let keep: HashSet<String> = held
        .unwrap_or(&[])
        .iter()
        .map(|h| {
            let m = dfo_items::js::to_number(h.get("mapId"));
            format!(
                "{}:{}",
                dfo_js::to_uint32(m),
                h.get("buildingKey").map_or("undefined".into(), dfo_items::js::value_to_string)
            )
        })
        .collect();
    let mut names: Vec<String> = cache.names().into_iter().map(str::to_string).collect();
    for p in cache.permanent() {
        if !names.contains(p) {
            names.push(p.clone());
        }
    }
    let (mut own, mut gone) = (Vec::new(), Vec::<String>::new());
    for name in names {
        let Some((map_id, key)) = home_scene_of(&name) else { continue };
        if keep.contains(&format!("{}:{}", dfo_js::num_str(map_id), dfo_js::num_str(key)))
            || home_in_arena_cell(map_id, key)
            || own_now(map_id, key)
        {
            continue;
        }
        own.extend(cache.take_scene_own(&name));
        let g = home_scene_name(map_id, key);
        if !gone.contains(&g) {
            gone.push(g);
        }
    }
    for g in &gone {
        cache.remove_permanent_scene(g);
    }
    (own, gone)
}
