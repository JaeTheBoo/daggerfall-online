//! `src/systems/survival/env.js`: the minute's surroundings as survival reads them. The host's reading filled out with
//! the defaults (a swimmer whose head is above water wades), and what the rest gate reads (the felt word, a fire,
//! a roof). The feed's body context (vampirism, race, resistances) and the last feed kept per body are the host's.

use serde_json::{json, Map, Value};

use dfo_travel::survival::temperature_word;

/// The surroundings' defaults (`ENV_DEFAULTS`).
pub fn env_defaults() -> Map<String, Value> {
    let v = json!({
        "climateIndex": 232, "month": 0, "hour": 12, "weather": "sunny", "insideBuilding": false, "insideDungeon": false,
        "inSunlight": false, "falling": null, "swimming": false, "submerged": false, "wading": false, "transport": false,
        "byFire": false, "resting": false, "sleeping": null, "sheltered": false, "castle": false, "lycanthrope": false,
        "beastForm": false, "fireResist": 0, "frostResist": 0
    });
    v.as_object().cloned().unwrap_or_default()
}

/// The host's reading over the defaults (`survivalFeed`'s `full`): a swimmer not under, with no word on wading, wades.
pub fn full_env(env: &Map<String, Value>) -> Map<String, Value> {
    let mut full = env_defaults();
    for (k, v) in env {
        full.insert(k.clone(), v.clone());
    }
    let t = |k: &str| crate::js::truthy(full.get(k));
    if t("swimming") && !t("submerged") && !env.contains_key("wading") {
        full.insert("wading".into(), Value::Bool(true));
    }
    full
}

/// What the rest gate reads (`restGateEnv`): the felt word (comfortable without a felt temperature), a fire, a roof.
pub fn rest_gate_env(felt: Option<f64>, by_fire: bool, inside_building: bool) -> (&'static str, bool, bool) {
    let word = felt.filter(|f| f.is_finite()).map_or("comfortable", temperature_word);
    (word, by_fire, inside_building)
}
