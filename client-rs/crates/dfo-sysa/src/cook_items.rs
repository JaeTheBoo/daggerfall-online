//! `src/systems/cookItems.js`: the cook's dishes - what eating one lays on (a fortify per stat, or the tart's
//! stamina), renewed never stacked, the Chef's feast shared with the party, and the lines it says. The dish's
//! effects are laid by the page today (CLIENT-DECIDES: the home would lay them on the eat act). Minting a dish is the
//! craft act's (the judge's).

use serde_json::{json, Value};

/// The tart's stamina effect's kind, and how much slower stamina drains under it.
pub const DISH_STAMINA_KIND: &str = "dishStamina";
pub const DISH_STAMINA_DIVISOR: f64 = 1.2;
/// `src/net/recipeLaw.js`: the dishes' icon, the hands, the Chef's feast length.
pub const DISH_ICON: f64 = 3.0;
pub const HAND_CHEF: f64 = 1.0;
pub const HAND_PROVISIONER: f64 = 2.0;
pub const CHEF_FEAST: f64 = 1.5;

/// One dish (`src/net/recipeLaw.js` DISHES).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Dish {
    pub id: &'static str,
    pub name: &'static str,
    pub template_index: f64,
    /// The stats fortified, in order, and by how much.
    pub stats: &'static [(&'static str, f64)],
    pub stamina: Option<f64>,
    pub minutes: f64,
    pub party: bool,
}

/// `DISHES`.
pub const DISHES: [Dish; 4] = [
    Dish {
        id: "stew",
        name: "Hunter's Stew",
        template_index: 685.0,
        stats: &[("endurance", 5.0)],
        stamina: None,
        minutes: 120.0,
        party: false,
    },
    Dish {
        id: "supper",
        name: "Fisherman's Supper",
        template_index: 686.0,
        stats: &[("agility", 5.0)],
        stamina: None,
        minutes: 120.0,
        party: false,
    },
    Dish {
        id: "tart",
        name: "Orchard Tart",
        template_index: 687.0,
        stats: &[],
        stamina: Some(20.0),
        minutes: 240.0,
        party: false,
    },
    Dish {
        id: "feast",
        name: "Feast of the Hearth",
        template_index: 688.0,
        stats: &[("strength", 5.0), ("endurance", 5.0), ("willpower", 5.0)],
        stamina: None,
        minutes: 1440.0,
        party: true,
    },
];

/// `dishOf(id)`: a dish by its id or one of its recipes' (`stew:north`).
pub fn dish_of(id: &str) -> Option<&'static Dish> {
    DISHES.iter().find(|d| d.id == id || id.strip_prefix(d.id).is_some_and(|r| r.starts_with(':')))
}

/// The dish recipes' ids (`src/net/recipeLaw.js` RECIPES of kind `dish`).
pub const DISH_RECIPES: [&str; 7] =
    ["stew:north", "stew:south", "supper:north", "supper:south", "tart:north", "tart:south", "feast:hearth"];

/// `dishMinutes(d, hand)`: a Chef's feast lasts half again.
pub fn dish_minutes(d: &Dish, hand: Option<f64>) -> f64 {
    if d.party && hand == Some(HAND_CHEF) {
        crate::js::round(d.minutes * CHEF_FEAST)
    } else {
        d.minutes
    }
}

/// `isDish(item)`.
pub fn is_dish(item: &Value) -> bool {
    let t = item.get("templateIndex").and_then(Value::as_f64);
    DISHES.iter().any(|d| Some(d.template_index) == t)
        && item.get("recipe").and_then(Value::as_str).is_some_and(|r| DISH_RECIPES.contains(&r))
}

/// `handOfDish(item)`.
pub fn hand_of_dish(item: &Value) -> Option<f64> {
    if item.get("chef") == Some(&Value::Bool(true)) {
        Some(HAND_CHEF)
    } else if item.get("noRot") == Some(&Value::Bool(true)) {
        Some(HAND_PROVISIONER)
    } else {
        None
    }
}

fn live(a: &Value) -> bool {
    !a.get("ended").is_some_and(crate::js::truthy)
}

/// `dishStaminaFactor(entity)` over its active effects.
pub fn dish_stamina_factor(effects: &[Value]) -> f64 {
    let on = effects.iter().any(|a| {
        a.get("kind").and_then(Value::as_str) == Some(DISH_STAMINA_KIND)
            && live(a)
            && a.get("roundsRemaining").and_then(Value::as_f64).is_some_and(|r| r > 0.0)
    });
    if on {
        1.0 / DISH_STAMINA_DIVISOR
    } else {
        1.0
    }
}

/// `isPartyDishSpell(name)`.
pub fn is_party_dish_spell(name: &str) -> bool {
    DISHES.iter().any(|d| d.party && d.name == name)
}

/// `dishEntry(a, name)`: an effect that is this dish's - its own (no settings key, not a gift), or a feast's gift
/// whose stat and settings are the feast's (`feast_entry(name, "stat/settingsKey")`).
pub fn dish_entry(a: &Value, name: &str, feast_entry: &dyn Fn(&str, &str) -> bool) -> bool {
    let kind = a.get("kind").and_then(Value::as_str);
    if kind != Some("fortifyAttribute") && kind != Some(DISH_STAMINA_KIND) {
        return false;
    }
    let ally = a.get("bundleAlly") == Some(&Value::Bool(true));
    match a.get("settingsKey") {
        None | Some(Value::Null) => !ally,
        Some(k) => {
            ally && feast_entry(
                name,
                &format!("{}/{}", crate::js::js_string(a.get("stat").unwrap_or(&Value::Null)), crate::js::js_string(k)),
            )
        }
    }
}

/// `renewDish(entity, name, rounds)`: false when one of the dish's lasts as long already; else every bundle of it
/// is taken off (to be laid again).
pub fn renew_dish(effects: &mut Vec<Value>, name: &str, rounds: f64, feast_entry: &dyn Fn(&str, &str) -> bool) -> bool {
    let mine: Vec<&Value> = effects
        .iter()
        .filter(|a| {
            a.get("bundleId").is_some_and(|b| !b.is_null())
                && live(a)
                && a.get("bundleName").and_then(Value::as_str) == Some(name)
                && dish_entry(a, name, feast_entry)
        })
        .collect();
    if mine.iter().any(|a| a.get("roundsRemaining").and_then(Value::as_f64).is_some_and(|r| r >= rounds)) {
        return false;
    }
    let ids: Vec<Value> = mine.iter().map(|a| a["bundleId"].clone()).collect();
    if !ids.is_empty() {
        effects.retain(|a| !a.get("bundleId").is_some_and(|b| ids.contains(b)));
    }
    true
}

/// `src/systems/effects.js` assignModBundle as the dish asks it: a bundle of `kind` named `name` for `rounds`, its effect.
pub type ModBundle<'a> = dyn FnMut(&mut Vec<Value>, &str, &str, f64) -> Value + 'a;

/// `feedEffect(entity, d, hand)`: the effects laid (none when the dish already lasts as long). The first stat's
/// bundle is made by `bundle`; the others join it.
pub fn feed_effect(
    effects: &mut Vec<Value>,
    d: &Dish,
    hand: Option<f64>,
    feast_entry: &dyn Fn(&str, &str) -> bool,
    bundle: &mut ModBundle,
) -> Vec<Value> {
    let rounds = dish_minutes(d, hand);
    if !renew_dish(effects, d.name, rounds, feast_entry) {
        return Vec::new();
    }
    if d.stats.is_empty() {
        let mut e = bundle(effects, d.name, DISH_STAMINA_KIND, rounds);
        e["bundleIcon"] = json!(DISH_ICON);
        set_last(effects, &e);
        return vec![e];
    }
    let mut out: Vec<Value> = Vec::new();
    for (stat, magnitude) in d.stats {
        if out.is_empty() {
            let mut e = bundle(effects, d.name, "fortifyAttribute", rounds);
            e["stat"] = json!(stat);
            e["magnitude"] = crate::js::jnum(*magnitude);
            e["bundleIcon"] = json!(DISH_ICON);
            set_last(effects, &e);
            out.push(e);
            continue;
        }
        let first = &out[0];
        let e = json!({
            "kind": "fortifyAttribute",
            "stat": stat,
            "magnitude": crate::js::jnum(*magnitude),
            "roundsRemaining": crate::js::jnum(rounds - 1.0),
            "bundleId": first.get("bundleId").cloned().unwrap_or(Value::Null),
            "bundleName": first.get("bundleName").cloned().unwrap_or(Value::Null),
            "bundleType": first.get("bundleType").cloned().unwrap_or(Value::Null),
            "bundleIcon": DISH_ICON,
            "bundleSelfCast": true,
        });
        effects.push(e.clone());
        out.push(e);
    }
    out
}

/// The JS changes the bundle's effect in place; the copy kept in the list is brought up to date.
fn set_last(effects: &mut [Value], e: &Value) {
    let id = e.get("bundleId");
    if let Some(x) = effects.iter_mut().rev().find(|a| a.get("bundleId") == id && a.get("kind") == e.get("kind")) {
        *x = e.clone();
    }
}

/// `dishStandsLine(d)`.
pub fn dish_stands_line(d: Option<&Dish>) -> String {
    match d {
        Some(d) if d.party => "The feast you already enjoy lasts longer.".into(),
        Some(d) => format!("The {} you already enjoy lasts longer.", d.name),
        None => "The dish you already enjoy lasts longer.".into(),
    }
}

/// `shareFeastWith(peers, { isMate, send, nameOf })`: the mates the feast went to, by name.
pub fn share_feast_with(
    peers: &[String],
    is_mate: impl Fn(&str) -> bool,
    mut send: impl FnMut(&str) -> bool,
    name_of: impl Fn(&str) -> Option<String>,
) -> Vec<String> {
    let mut out = Vec::new();
    for id in peers {
        if is_mate(id) && send(id) {
            out.push(name_of(id).unwrap_or_else(|| "a party member".into()));
        }
    }
    out
}

/// `feastSharedLine(names)`.
pub fn feast_shared_line(names: &[String]) -> Option<String> {
    let mut list: Vec<&str> = Vec::new();
    for n in names.iter().filter(|n| !n.is_empty()) {
        if !list.contains(&n.as_str()) {
            list.push(n);
        }
    }
    let (last, rest) = list.split_last()?;
    let who = if rest.is_empty() { last.to_string() } else { format!("{} and {last}", rest.join(", ")) };
    Some(format!("The feast is shared with {who}."))
}
