//! A feast shared (src/scenes/professionsHost.js `setFeastShare` over src/systems/cookItems.js `shareFeastWith`): a
//! party dish eaten, its spell goes to each party mate at the table through the ally cast's frame (allyCast.js
//! `allyCastFrame`, a beneficial spell at the dish's level, laid on by the mate's own client), and the names it went to
//! are said.
//! A dish used from the pack runs cookItems.js `dishUse` (dfo-rulesac) through [`Door`], whose share is this.

use dfo_net::intent::NetWorld;
use dfo_net::relay::RelaySession;
use serde_json::{json, Value};

/// recipeLaw.js `DISH_LEVEL`: the level a dish's spell is cast at.
pub const DISH_LEVEL: f64 = 30.0;

/// The mates the feast `spell` went to, by name: each party peer the relay sees, sent the ally cast's frame.
// shortcut: the relay's posed peers stand for the ones in sight (host.peersNear); the room's halo is not read.
pub fn share(relay: Option<&mut RelaySession>, w: &NetWorld, spell: &Value, now: f64) -> Vec<String> {
    let Some(r) = relay else { return Vec::new() };
    let peers: Vec<(String, Option<String>)> = r
        .peers
        .values()
        .filter(|p| !p.pose.is_null())
        .map(|p| (p.id.clone(), p.name.as_str().map(str::to_string)))
        .collect();
    let ids: Vec<String> = peers.iter().map(|p| p.0.clone()).collect();
    let party = &w.social.picture;
    dfo_sysa::cook_items::share_feast_with(
        &ids,
        |id| party.is_party_peer(id),
        |id| {
            let frame = dfo_rulesf::systems::ally_cast::ally_cast_frame(spell, &json!(DISH_LEVEL), &json!(id));
            r.send_directed("cast", &frame, now)
        },
        |id| peers.iter().find(|p| p.0 == id).and_then(|p| p.1.clone()),
    )
}

/// effects.js `settingsKeyOf`: an effect's settings joined, a missing one empty as the JS's join.
fn settings_key_of(e: &Value) -> String {
    const KEYS: [&str; 11] = [
        "durationBase",
        "durationMod",
        "durationPerLevel",
        "chanceBase",
        "chanceMod",
        "chancePerLevel",
        "magnitudeBaseLow",
        "magnitudeBaseHigh",
        "magnitudeLevelBase",
        "magnitudeLevelHigh",
        "magnitudePerLevel",
    ];
    let part = |k: &str| match e.get(k) {
        None | Some(Value::Null) => String::new(),
        Some(Value::Number(n)) => dfo_travel::js::num_str(n.as_f64().unwrap_or(f64::NAN)),
        Some(v) => v.as_str().map_or_else(|| v.to_string(), str::to_string),
    };
    KEYS.iter().map(|k| part(k)).collect::<Vec<_>>().join(",")
}

/// cookItems.js `FEAST_FORMS`' entries: whether `stat/settingsKey` is the feast `name`'s own (a plain or a Chef's).
pub fn feast_entry(name: &str, key: &str) -> bool {
    use dfo_sysa::cook_items::{DISHES, HAND_CHEF};
    DISHES.iter().filter(|d| d.party && d.name == name).any(|d| {
        [None, Some(HAND_CHEF)].into_iter().filter_map(|h| dfo_rulesac::dish_use::dish_spell(d, h)).any(|sp| {
            let effects = sp.get("effects").and_then(Value::as_array).cloned().unwrap_or_default();
            effects.iter().zip(d.stats).any(|(e, (stat, _))| format!("{stat}/{}", settings_key_of(e)) == key)
        })
    })
}

/// The dish door online: the pack's dish eaten, its effect laid on the save's `activeEffects`, the feast shared.
pub struct Door<'a> {
    pub relay: Option<&'a mut RelaySession>,
    pub world: &'a NetWorld,
    pub now: f64,
    /// The player's Climates & Calories setting (`pref:survival`), as stored.
    pub survival: Option<Value>,
    /// The eater (the save without its pack), the meal's record and sickness written on it.
    pub entity: Value,
    /// The character's own minute (`ownMinutes`).
    pub minute: f64,
}

impl dfo_rulesac::dish_use::DishDoor for Door<'_> {
    fn survival_on(&self) -> bool {
        dfo_rulesc::systems::survival::switch::survival_on(self.survival.as_ref())
    }
    /// cookItems.js dishUse's `eatFood` at the tier's rules (Casual's when none).
    fn eat_food(&mut self, item: &Value, collection: &mut Vec<Value>) -> Option<Value> {
        let rules = dfo_rulesc::systems::survival::switch::survival_rules(self.survival.as_ref())
            .or_else(|| dfo_travel::survival::rules_for_tier("casual"))?;
        let at = collection.iter().position(|x| x == item);
        let mut rolls = super::prof::dice;
        super::survival_eat::eat_food(item, collection, at, Some(&mut self.entity), self.minute, &mut rolls, &rules)
    }
    fn food_name(&self, item: &Value) -> String {
        let it: dfo_travel::survival::CarriedItem = serde_json::from_value(item.clone()).unwrap_or_default();
        dfo_travel::survival::food_name(&it)
    }
    /// effects.js `assignModBundle`: a self-cast Spell bundle entry of `kind`, the page's next bundle id, pushed with its
    /// first round run (pushActive). A dish's kinds (a Fortify, the stamina) do nothing on a round, so the round is
    /// its count alone.
    fn bundle(&self, effects: &mut Vec<Value>, name: &str, kind: &str, rounds: f64) -> Value {
        use std::sync::atomic::{AtomicU64, Ordering};
        static SEQ: AtomicU64 = AtomicU64::new(0);
        let id = SEQ.fetch_add(1, Ordering::Relaxed) + 1;
        let e = json!({ "kind": kind, "roundsRemaining": rounds - 1.0, "bundleId": id, "bundleName": name,
            "bundleType": "Spell", "bundleIcon": 0, "bundleSelfCast": true });
        effects.push(e.clone());
        e
    }
    fn feast_entry(&self, name: &str, key: &str) -> bool {
        feast_entry(name, key)
    }
    fn share(&mut self, spell: &Value, _name: &str) -> Option<Vec<String>> {
        let relay = self.relay.as_deref_mut()?;
        Some(share(Some(relay), self.world, spell, self.now))
    }
}

/// A dish used from the pack online (`registerItemUseHandler` for each dish's template): eaten, its line said; any
/// other use handed on.
pub fn take(
    d: &mut super::driver::Driver,
    w: &NetWorld,
    intents: Vec<dfo_intent::Intent>,
    now: f64,
    survival: Option<Value>,
) -> Vec<dfo_intent::Intent> {
    let mut rest = Vec::new();
    for i in intents {
        let dfo_intent::Intent::UseItem { item } = i else {
            rest.push(i);
            continue;
        };
        let Some(save) = d.entity.as_mut() else {
            rest.push(i);
            continue;
        };
        let mut items = save["items"].as_array().cloned().unwrap_or_default();
        let at = items.iter().enumerate().position(|(n, v)| v["id"].as_f64().map_or(n as u64, |x| x as u64) == item);
        let Some(at) = at.filter(|a| dfo_sysa::cook_items::is_dish(&items[*a])) else {
            rest.push(i);
            continue;
        };
        let it = items[at].clone();
        let mut effects = save["activeEffects"].as_array().cloned().unwrap_or_default();
        let mut entity = save.clone();
        if let Some(o) = entity.as_object_mut() {
            o.remove("items");
        }
        let minute = dfo_sysa::guild_acts::own_minutes(save);
        let had = effects.len();
        let mut door = Door { relay: d.relay.as_mut(), world: w, now, survival: survival.clone(), entity, minute };
        let out = dfo_rulesac::dish_use::dish_use(&mut door, &it, &mut items, Some(at), Some(&mut effects));
        let eater = door.entity;
        // a meal's sickness lands on the eater before the dish's own effect, as the JS lays them on one list
        let sick: Vec<Value> =
            eater["activeEffects"].as_array().map_or(Vec::new(), |l| l.iter().skip(had).cloned().collect());
        let first_new = effects.len().min(had);
        effects.splice(first_new..first_new, sick);
        if let Some(save) = d.entity.as_mut() {
            save["items"] = Value::Array(items);
            save["activeEffects"] = Value::Array(effects);
            if let Some(s) = eater.get("survival") {
                save["survival"] = s.clone();
            }
        }
        if let Some(t) = out.as_ref().and_then(|o| o["text"].as_str()).filter(|t| !t.is_empty()) {
            d.said.push(t.to_string());
        }
    }
    rest
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn with_no_relay_the_feast_goes_to_no_one() {
        let w = NetWorld::default();
        assert!(share(None, &w, &json!({ "name": "Feast" }), 0.0).is_empty());
        let feast = dfo_sysa::cook_items::DISHES.iter().find(|d| d.party).expect("a feast");
        let sp = dfo_rulesac::dish_use::dish_spell(feast, None).expect("its spell");
        let key = format!("{}/{}", feast.stats[0].0, settings_key_of(&sp["effects"][0]));
        assert!(feast_entry(feast.name, &key));
        assert!(!feast_entry("Not a feast", &key));
    }
}
