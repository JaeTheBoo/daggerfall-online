//! A beaten revenant's trophy (`src/systems/revenant/revenantTrophy.js`): the weapon it drops - the best one it
//! carried, or its kind's own - its name (`Given's Fang`), its rarity, and the line that names its kind.

use dfo_items::weapons::w;
use dfo_items::ItemRules;
use serde_json::Value;

use super::js::{get, hash_str, int, js_string, nullish, to_number};
use super::kinds as m;
use super::personality::possessive;

/// `TROPHY_KIND_WEAPONS`: each kind's weapons.
pub fn kind_weapons(t: i64) -> Option<&'static [i64]> {
    Some(match t {
        m::RAT => &[w::DAGGER],
        m::IMP => &[w::DAGGER, w::TANTO],
        m::SPRIGGAN => &[w::STAFF],
        m::GIANT_BAT => &[w::DAGGER],
        m::GRIZZLY_BEAR => &[w::WAR_AXE],
        m::SABERTOOTH_TIGER => &[w::TANTO, w::KATANA],
        m::SPIDER => &[w::DAGGER],
        m::ORC => &[w::WAR_AXE, w::BATTLE_AXE],
        m::CENTAUR => &[w::LONG_BOW, w::LONGSWORD],
        m::WEREWOLF => &[w::DAGGER, w::TANTO],
        m::NYMPH => &[w::SHORT_BOW, w::STAFF],
        m::SLAUGHTERFISH => &[w::TANTO],
        m::ORC_SERGEANT => &[w::BATTLE_AXE, w::BROADSWORD],
        m::HARPY => &[w::SABER, w::DAGGER],
        m::WEREBOAR => &[w::MACE, w::FLAIL],
        m::SKELETAL_WARRIOR => &[w::BROADSWORD, w::CLAYMORE],
        m::GIANT => &[w::WARHAMMER, w::MACE],
        m::ZOMBIE => &[w::MACE, w::FLAIL],
        m::GHOST => &[w::DAI_KATANA, w::KATANA],
        m::MUMMY => &[w::SABER, w::WAKAZASHI],
        m::GIANT_SCORPION => &[w::SHORTSWORD],
        m::ORC_SHAMAN => &[w::STAFF],
        m::GARGOYLE => &[w::WARHAMMER, w::MACE],
        m::WRAITH => &[w::DAI_KATANA, w::KATANA],
        m::ORC_WARLORD => &[w::CLAYMORE, w::BATTLE_AXE],
        m::FROST_DAEDRA => &[w::CLAYMORE, w::LONGSWORD],
        m::FIRE_DAEDRA => &[w::SABER, w::BROADSWORD],
        m::DAEDROTH => &[w::WAR_AXE, w::FLAIL],
        m::VAMPIRE => &[w::SABER, w::KATANA],
        m::DAEDRA_SEDUCER => &[w::SABER, w::KATANA],
        m::VAMPIRE_ANCIENT => &[w::KATANA, w::DAI_KATANA],
        m::DAEDRA_LORD => &[w::DAI_KATANA, w::CLAYMORE],
        m::LICH | m::ANCIENT_LICH => &[w::STAFF],
        m::DRAGONLING | m::DRAGONLING_ALTERNATE => &[w::SABER],
        m::FIRE_ATRONACH => &[w::SABER],
        m::IRON_ATRONACH => &[w::WARHAMMER],
        m::FLESH_ATRONACH => &[w::MACE],
        m::ICE_ATRONACH => &[w::CLAYMORE],
        m::DREUGH => &[w::FLAIL, w::TANTO],
        m::LAMIA => &[w::WAKAZASHI, w::SHORT_BOW],
        m::MAGE => &[w::STAFF],
        m::SPELLSWORD => &[w::LONGSWORD],
        m::BATTLEMAGE => &[w::WAR_AXE],
        m::SORCERER => &[w::STAFF],
        m::HEALER => &[w::MACE],
        m::NIGHTBLADE => &[w::WAKAZASHI],
        m::BARD => &[w::SABER],
        m::BURGLAR => &[w::DAGGER],
        m::ROGUE => &[w::SHORTSWORD],
        m::ACROBAT => &[w::TANTO],
        m::THIEF => &[w::DAGGER],
        m::ASSASSIN => &[w::TANTO],
        m::MONK => &[w::STAFF],
        m::ARCHER => &[w::LONG_BOW],
        m::RANGER => &[w::SHORT_BOW],
        m::BARBARIAN => &[w::CLAYMORE],
        m::WARRIOR => &[w::LONGSWORD],
        m::KNIGHT => &[w::BROADSWORD],
        _ => return None,
    })
}

/// `TROPHY_NOUNS`: each weapon's nouns.
pub fn trophy_nouns(ti: i64) -> Option<&'static [&'static str]> {
    Some(match ti {
        w::DAGGER => &["Fang", "Shiv", "Sting"],
        w::TANTO => &["Kiss", "Whisper"],
        w::STAFF => &["Rod", "Crook", "Stave"],
        w::SHORTSWORD => &["Bite", "Edge"],
        w::WAKAZASHI => &["Edge", "Whisper"],
        w::BROADSWORD => &["Blade", "Reaver"],
        w::SABER => &["Wing", "Slash"],
        w::LONGSWORD => &["Oath", "Blade"],
        w::KATANA => &["Edge", "Song"],
        w::CLAYMORE => &["Greatblade", "Ruin"],
        w::DAI_KATANA => &["Edge", "Requiem"],
        w::MACE => &["Maul", "Cudgel"],
        w::FLAIL => &["Scourge", "Flail"],
        w::WARHAMMER => &["Hammer", "Maul"],
        w::BATTLE_AXE => &["Cleaver", "Axe"],
        w::WAR_AXE => &["Reaver", "Axe"],
        w::SHORT_BOW => &["Bow", "Sting"],
        w::LONG_BOW => &["Longbow", "Reach"],
        _ => return None,
    })
}

/// `TROPHY_RARITY`.
pub const RARITY_LEGENDARY: f64 = 0.12;
pub const RARITY_RARE: f64 = 0.33;
pub const RARITY_LEGENDARY_PER_RANK: f64 = 0.05;
pub const RARITY_RARE_PER_RANK: f64 = 0.04;

/// `carriedWeaponTemplate(entity)`: the most valuable melee weapon or bow it carried. `items` is its `items`.
pub fn carried_weapon_template(items: Option<&Value>) -> Option<f64> {
    let mut best: Option<&Value> = None;
    for it in items.and_then(Value::as_array).map(|a| a.as_slice()).unwrap_or(&[]) {
        if get(Some(it), "group").and_then(Value::as_str) != Some("Weapons") {
            continue;
        }
        if !get(Some(it), "templateIndex")
            .and_then(Value::as_f64)
            .is_some_and(|t| (113.0..=130.0).contains(&t) && t.trunc() == t)
        {
            continue;
        }
        let v = |x: Option<&Value>| {
            let n = to_number(get(x, "value"));
            if n.is_nan() {
                0.0
            } else {
                n
            }
        };
        if best.is_none() || v(Some(it)) > v(best) {
            best = Some(it);
        }
    }
    best.and_then(|b| get(Some(b), "templateIndex")).and_then(Value::as_f64)
}

/// `trophyTemplate(r, entity)`: what it carried, else its kind's pick by the hash of its id.
pub fn trophy_template(r: Option<&Value>, items: Option<&Value>) -> f64 {
    if let Some(c) = carried_weapon_template(items) {
        return c;
    }
    let pool = int(get(r, "mobileType")).and_then(|t| kind_weapons(t as i64)).unwrap_or(&[w::LONGSWORD]);
    let id = match get(r, "id") {
        None | Some(Value::Null) => String::new(),
        v => js_string(v),
    };
    pool[(hash_str(&format!("trophy:{id}")) as usize) % pool.len()] as f64
}

/// `trophyName(r, templateIndex)`.
pub fn trophy_name(rules: &ItemRules, r: Option<&Value>, template_index: f64) -> String {
    let own: Vec<String> =
        match trophy_nouns(template_index as i64).filter(|_| template_index.trunc() == template_index) {
            Some(n) => n.iter().map(|s| s.to_string()).collect(),
            None => {
                vec![rules.book.by_index(template_index).and_then(|t| t.name.clone()).unwrap_or_else(|| "Blade".into())]
            }
        };
    let id = match get(r, "id") {
        None | Some(Value::Null) => String::new(),
        v => js_string(v),
    };
    let noun = &own[(hash_str(&format!("noun:{id}")) as usize) % own.len()];
    let g = if !nullish(get(r, "given")) {
        get(r, "given")
    } else if !nullish(get(r, "name")) {
        get(r, "name")
    } else {
        None
    };
    let given = g.map_or_else(|| "Nameless".to_string(), |v| js_string(Some(v)));
    let given = given.trim_matches(crate::decor::val::is_js_space);
    let given = if given.is_empty() { "Nameless" } else { given };
    format!("{} {noun}", possessive(given))
}

/// `trophyRarity(rank, rolls)`: one draw.
pub fn trophy_rarity(rank: i32, rolls: &mut dyn FnMut() -> f64) -> &'static str {
    let k = f64::from((rank.wrapping_sub(1)).clamp(0, 4));
    let leg = RARITY_LEGENDARY + RARITY_LEGENDARY_PER_RANK * k;
    let rare = RARITY_RARE + RARITY_RARE_PER_RANK * k;
    let x = rolls();
    if x < leg {
        "legendary"
    } else if x < leg + rare {
        "rare"
    } else {
        "magic"
    }
}

/// `revenantTrophy(r, { entity, level, rolls })`: the weapon minted, its rarity laid on and its name given.
/// `mint(templateIndex, level, rolls)` is the JS's two `randomMaterial` draws, `createWeapon`, `setItemFields` and
/// `mintCondition`; `apply_rarity(item, tier, rolls)` is `applyRarity`. A Dread's trophy is always legendary.
#[allow(clippy::type_complexity)]
pub fn revenant_trophy(
    rules: &ItemRules,
    r: Option<&Value>,
    items: Option<&Value>,
    level: i32,
    rolls: &mut dyn FnMut() -> f64,
    mint: &mut dyn FnMut(f64, i32, &mut dyn FnMut() -> f64) -> Option<Value>,
    apply_rarity: &mut dyn FnMut(&mut Value, &str, &mut dyn FnMut() -> f64),
) -> Option<Value> {
    let ti = trophy_template(r, items);
    let mut item = mint(ti, level.max(1), rolls)?;
    let rank = match get(r, "rank") {
        None | Some(Value::Null) => 1,
        v => super::js::i32_of(v),
    };
    let tier = trophy_rarity(rank, rolls);
    let tier = if super::js::truthy(get(r, "dread")) { "legendary" } else { tier };
    apply_rarity(&mut item, tier, rolls);
    if let Some(o) = item.as_object_mut() {
        o.insert("name".into(), Value::String(trophy_name(rules, r, ti)));
    }
    Some(item)
}

/// `trophyKindWords(item)`: `Legendary Katana`.
pub fn trophy_kind_words(rules: &ItemRules, item: Option<&Value>) -> String {
    let tier = get(item, "rarity")
        .filter(|v| super::js::truthy(Some(v)))
        .map(|v| super::js::cap_first(&js_string(Some(v))))
        .unwrap_or_default();
    let base = get(item, "templateIndex")
        .and_then(Value::as_f64)
        .and_then(|i| rules.book.by_index(i))
        .and_then(|t| t.name.clone())
        .unwrap_or_else(|| "weapon".into());
    [tier, base].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" ")
}
