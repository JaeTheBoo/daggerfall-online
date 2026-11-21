//! The deeds the realm gave a character, held for it (`src/systems/online/onlineHomes.js` `realmDeedAt`,
//! `realmDeedsOf`, `holdRealmDeeds`, `homeClaimLayout`): a Knightly Order's house is never for sale to its owner and
//! the homes service holds it from everyone else, at the grant and at every boot.

use dfo_items::js::{to_number, to_uint32};
use dfo_seats::home::{home_deed_of, region_deeds_of};
use dfo_sysa::layout_pins::{LayoutPins, LayoutWorld, CLASSIC_LAYOUT};
use serde_json::{json, Value};

/// `realmDeedAt(houses, region, mapId, buildingKey)`: the character's own deed (one the realm gave), standing
/// (`stands`: banking.js `deedStands`, its town in the layout it was given in), names this building.
pub fn realm_deed_at(
    houses: &Value,
    region: f64,
    map_id: f64,
    building_key: &Value,
    stands: &dyn Fn(&Value) -> bool,
) -> bool {
    // homeDeedOf refuses a key that is not an integer, a string among them
    let Some(key) = building_key.as_f64() else { return false };
    home_deed_of(houses, region, map_id, key).is_some_and(|slot| stands(&slot))
}

/// `realmDeedsOf(houses)`: every standing deed the realm gave, `{ region, mapId, buildingKey }`, the map id unsigned.
pub fn realm_deeds_of(houses: &Value, stands: &dyn Fn(&Value) -> bool) -> Vec<Value> {
    let n = houses.as_array().map_or(0, Vec::len);
    (0..n)
        .flat_map(|region| {
            region_deeds_of(houses, region as f64).into_iter().filter_map(move |slot| {
                let map_id = f64::from(to_uint32(to_number(slot.get("mapId"))));
                let key = slot.get("buildingKey").cloned().unwrap_or(Value::Null);
                realm_deed_at(houses, region as f64, map_id, &key, stands)
                    .then(|| json!({ "region": region, "mapId": map_id, "buildingKey": key }))
            })
        })
        .collect()
}

/// `holdRealmDeeds(homes, { houses, layoutOf })`: each standing deed held (`hold`: the registry's `holdDeed`, handed the
/// deed and the layout its town stands in now), in order, answered `{ ...deed, r }` with the service's word.
pub fn hold_realm_deeds(
    houses: &Value,
    stands: &dyn Fn(&Value) -> bool,
    layout_of: &dyn Fn(f64) -> Option<String>,
    mut hold: impl FnMut(&Value) -> Value,
) -> Vec<Value> {
    realm_deeds_of(houses, stands)
        .into_iter()
        .map(|mut d| {
            let mut ask = d.clone();
            ask["layout"] = layout_of(d["mapId"].as_f64().unwrap_or(0.0)).map_or(Value::Null, Value::from);
            d["r"] = hold(&ask);
            d
        })
        .collect()
}

/// `homeClaimLayout(mapId)`: the layout this town stands in for the homes service, None for Daggerfall's own.
pub fn home_claim_layout(pins: &LayoutPins, w: &dyn LayoutWorld, map_id: f64) -> Option<String> {
    claim_layout_of_stamp(&pins.layout_stamp_of_map_id(w, &json!(map_id)))
}

/// The stamp's half of `homeClaimLayout`: a stamp other than the classic layout's.
pub fn claim_layout_of_stamp(stamp: &str) -> Option<String> {
    (!stamp.is_empty() && stamp != CLASSIC_LAYOUT).then(|| stamp.to_string())
}
