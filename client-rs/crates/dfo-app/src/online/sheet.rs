//! The Player view's sheet from a realm save (the entity save.js restores): class, level, gold, the attributes,
//! the skills by the career's groups, the pack, and the game server hello's `sheet` claim (src/net/gsSheet.js).

use dfo_intent::{Item, Player, Skill};
use dfo_items::equip::slot;
use dfo_items::inventory::is_enchanted;
use dfo_items::weapons::{weapon_skill_used, HAND_WRAPS_TEMPLATE};
use dfo_sheet::character::{Character, Stat};
use dfo_sheet::gs_sheet::{gs_sheet_of, HandWeapon};
use dfo_sheet::skills::{display_skill_value, SKILL_COUNT, SKILL_NAMES_EN};
use dfo_sheet::stats::live_stat;
use serde_json::{json, Value};

use crate::itemart::rules;

/// The save's items as item records (`snap.items`); a non-object entry is skipped, as recordsOf does.
fn items_of(save: &Value) -> Vec<dfo_items::Item> {
    save["items"].as_array().into_iter().flatten().filter_map(dfo_items::Item::from_value).collect()
}

/// The classic inventory's tab: 0 weapons and armour, 1 magic items, 2 clothing and the rest, 3 ingredients.
fn tab_of(it: &dfo_items::Item) -> u8 {
    match it.group() {
        _ if is_enchanted(it) => 1,
        Some("Weapons" | "Armor") => 0,
        Some(g) if g.ends_with("Ingredients") => 3,
        _ => 2,
    }
}

/// One pack line from a save item. Its picture is the law's for the player's body.
// shortcut: no `look` is built, so the paper doll draws no worn piece online; build one from the picture law's
// archive and record when the doll window is wired to the online view.
fn line_of(i: usize, it: &dfo_items::Item, p: &Player) -> Item {
    let r = rules();
    let stack = it.num_or("stackCount", 1.0).max(1.0);
    let icon = crate::itemart::law_key(it, crate::itemart::identity(p)).map_or((0, 0), |k| (k.0, k.1));
    let condition = match (it.num("currentCondition"), it.num("maxCondition")) {
        (Some(now), Some(max)) if max > 0.0 => Some((now as i32, max as i32)),
        _ => None,
    };
    Item {
        id: it.num("id").map_or(i as u64, |n| n as u64),
        name: r.item_long_name(it, Default::default()),
        tab: tab_of(it),
        icon,
        stack: stack as u32,
        weight: (r.effective_unit_weight_kg(it) * stack) as f32,
        worn: it.num("equipSlot").map(|s| s as u8),
        condition,
        ..Item::default()
    }
}

/// The sheet's page for a skill: 1 primary, 2 major, 3 minor, 4 miscellaneous (the career's groups).
fn page_of(me: &Character, skill: usize) -> u8 {
    let Some(c) = me.career.as_ref() else { return 4 };
    let has = |l: &Option<Vec<dfo_sheet::jsval::JsNum>>| l.iter().flatten().any(|n| n.num() == skill as f64);
    if has(&c.primary_skills) {
        1
    } else if has(&c.major_skills) {
        2
    } else if has(&c.minor_skills) {
        3
    } else {
        4
    }
}

/// The Player view from the save's entity, its name and race and the book's rows given.
pub fn player_of(save: &Value, me: &Character, name: String, race: String, female: bool, face: u8) -> Player {
    let mut p = Player {
        name,
        race,
        female,
        face,
        class: me.career.as_ref().and_then(|c| c.name.clone()).unwrap_or_default(),
        level: me.level.num() as i32,
        gold: save["goldPieces"].as_f64().unwrap_or(0.0) as i64,
        ..Player::default()
    };
    for (k, s) in Stat::ALL.iter().enumerate() {
        let permanent = me.stats.as_ref().map_or(0.0, |st| st.or0(*s));
        p.stats[k] = (live_stat(me, *s) as i32, permanent as i32);
    }
    let mut skills: Vec<Skill> = (0..SKILL_COUNT)
        .map(|s| Skill {
            name: SKILL_NAMES_EN[s].into(),
            value: display_skill_value(me, s) as i32,
            page: page_of(me, s),
        })
        .collect();
    skills.sort_by_key(|s| s.page);
    p.skills = skills;
    let items = items_of(save);
    p.items = items.iter().enumerate().map(|(i, it)| line_of(i, it, &p)).collect();
    let carried = p.items.iter().map(|i| i.weight).sum::<f32>();
    p.encumbrance = (carried.round() as i32, dfo_sheet::derived::entity_max_encumbrance(me) as i32);
    p
}

/// The pack's templates a tool test finds (foragingInstall.js `foragingToolIn`: any template not worn to nothing).
pub fn pack_tools(save: &Value) -> Vec<i64> {
    let whole = |it: &dfo_items::Item| it.num_or("currentCondition", 1.0) > 0.0;
    items_of(save).iter().filter(|it| whole(it)).filter_map(|it| it.template_index()).map(|t| t as i64).collect()
}

/// `gsSheetOf(entity)` as the hello claims it: the weapon in the right hand (Hand Wraps strike bare), as JSON.
pub fn gs_sheet_json(save: &Value, me: &Character) -> Option<Value> {
    let hand = items_of(save)
        .into_iter()
        .find(|it| it.num("equipSlot") == Some(slot::RIGHT_HAND as f64))
        .filter(|it| it.in_group("Weapons") && !it.is_template(HAND_WRAPS_TEMPLATE))
        .and_then(|it| {
            let t = it.template_index().filter(|t| t.fract() == 0.0)?;
            let skill = weapon_skill_used(Some(t), &rules().rri).map(|s| s as usize);
            Some(HandWeapon { template: t, material: it.num_or("material", 0.0), skill })
        });
    let s = gs_sheet_of(me, hand)?;
    let mut v = json!({ "sk": s.sk, "st": s.st });
    if let Some((t, m)) = s.w {
        v["w"] = json!([t, m]);
    }
    Some(v)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn save() -> Value {
        json!({
            "level": 7,
            "goldPieces": 1240,
            "stats": { "strength": 60, "intelligence": 50, "willpower": 50, "agility": 55,
                "endurance": 50, "personality": 50, "speed": 50, "luck": 45 },
            "skills": (0..35).map(|i| 10 + i).collect::<Vec<_>>(),
            "career": { "name": "Spellsword", "primarySkills": [22, 20, 6], "majorSkills": [], "minorSkills": [] },
            "items": [
                { "group": "Weapons", "templateIndex": 120, "material": 3, "equipSlot": 19, "stackCount": 1,
                  "currentCondition": 3000, "maxCondition": 3200 },
                { "group": "Gems", "templateIndex": 0, "stackCount": 2 },
                7,
            ],
        })
    }

    #[test]
    fn the_sheet_reads_the_save() {
        let s = save();
        let me: Character = serde_json::from_value(s.clone()).unwrap();
        let p = player_of(&s, &me, "Tester".into(), "Breton".into(), false, 0);
        assert_eq!((p.class.as_str(), p.level, p.gold), ("Spellsword", 7, 1240));
        assert_eq!(p.stats[0], (60, 60));
        assert_eq!(p.skills.len(), SKILL_COUNT);
        assert_eq!(p.skills.iter().filter(|s| s.page == 1).count(), 3);
        assert_eq!(p.skills[0].page, 1);
        assert_eq!(p.items.len(), 2);
        assert_eq!((p.items[0].tab, p.items[0].worn, p.items[0].condition), (0, Some(19), Some((3000, 3200))));
        assert!(p.items[0].name.contains("Longsword"), "{}", p.items[0].name);
        assert_eq!((p.items[1].tab, p.items[1].stack), (2, 2));
        assert_eq!(p.encumbrance.1, 90);
    }

    #[test]
    fn the_claim_names_the_weapon_in_hand() {
        let s = save();
        let me: Character = serde_json::from_value(s.clone()).unwrap();
        let v = gs_sheet_json(&s, &me).unwrap();
        assert_eq!(v["w"], json!([120.0, 3.0]));
        assert_eq!(v["st"], json!([60.0, 55.0, 45.0]));
        assert!(dfo_sheet::gs_sheet::read_gs_sheet(&v).is_some());
        // a bare hand claims no weapon
        let mut bare = save();
        bare["items"] = json!([]);
        assert!(gs_sheet_json(&bare, &me).unwrap().get("w").is_none());
    }
}
