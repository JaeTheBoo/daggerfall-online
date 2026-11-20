//! `src/systems/foeTitle.js`: what a special foe is called, one home for every surface that names one (the target bar,
//! the hover, the death line, the body's title): a revenant by its own name, a follower by its band, a champion by its
//! trait, an elite by "Elite", a staff event's boss by "Mighty", a raid's leader by its party's word, a trait's word
//! before the rest, and "Unquiet" for a foe that carries the mark.

use serde_json::Value;

use crate::js::truthy;

fn text(v: Option<&Value>) -> Option<&str> {
    v.and_then(Value::as_str).filter(|s| !s.is_empty())
}

/// `foeTitle(entity, base, { traits })` with the default composition of a trait's word (`${word} ${name}`).
pub fn foe_title(entity: &Value, base: Option<&str>, traits: bool) -> Option<String> {
    foe_title_with(entity, base, traits, &|w, n| format!("{w} {n}"))
}

/// `foeTitle` with the host's composition of a trait's word and a name (`setTraitTitleFormat`).
pub fn foe_title_with(
    entity: &Value,
    base: Option<&str>,
    traits: bool,
    trait_title: &dyn Fn(&str, &str) -> String,
) -> Option<String> {
    let base = base?;
    if base.is_empty() {
        return Some(String::new());
    }
    let get = |k: &str| entity.get(k);
    let base = if get("wildGiant").is_some_and(truthy) { "Greater Giant" } else { base };
    if let Some(name) = text(get("revenant").and_then(|r| r.get("name"))) {
        return Some(name.to_string());
    }
    if let Some(band) = text(get("bandName")) {
        return Some(format!("{base} of {band}"));
    }
    let named = match text(get("champion")) {
        Some(c) => {
            let mut units = c.encode_utf16();
            let first = units.next().map(|u| String::from_utf16_lossy(&[u])).unwrap_or_default();
            let rest = String::from_utf16_lossy(&units.collect::<Vec<_>>());
            format!("{}{rest} {base}", first.to_uppercase())
        }
        None => base.to_string(),
    };
    let lead = text(get("raidLeader").and_then(|r| r.get("name")));
    let special = if get("staffBoss").is_some_and(truthy) {
        format!("Mighty {named}")
    } else if let Some(l) = lead {
        l.to_string()
    } else if get("eliteFoe").is_some_and(truthy) {
        format!("Elite {named}")
    } else {
        named
    };
    let traited = match text(get("bossTitle")) {
        Some(w) if traits => trait_title(w, &special),
        _ => special,
    };
    let unquiet = get("unquiet") == Some(&Value::Bool(true))
        && !get("wildFoe").is_some_and(truthy)
        && !get("wildGiant").is_some_and(truthy)
        && !get("bout").is_some_and(truthy)
        && get("eventFoe") != Some(&Value::Bool(true));
    Some(if unquiet { format!("Unquiet {traited}") } else { traited })
}
