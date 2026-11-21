//! The Player view's sheet from a realm save (the entity save.js restores): class, level, gold, the attributes,
//! the skills by the career's groups, the pack, and the game server hello's `sheet` claim (src/net/gsSheet.js).

use dfo_intent::{Item, LevelRow, LevelUp, Look, Player, Skill};
use dfo_items::equip::{slot, Hands};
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

/// A save item's doll fields (paperDoll.js `paperdollItemImage` reads them): the group, the template's player
/// picture, draw order and variants, and the item's own material, variant, dye, slot and artifact record. None for a
/// group the doll does not wear or a template the book lacks.
pub(crate) fn look_of(it: &dfo_items::Item) -> Option<Look> {
    let groups = ["MensClothing", "WomensClothing", "Armor", "Weapons", "Jewellery"];
    let group = groups.iter().position(|g| it.in_group(g))? as u8;
    let ti = it.template_index()?;
    let t = rules().book.by_index(ti)?;
    let n = |v: Option<f64>| v.unwrap_or(0.0) as i32;
    Some(Look {
        group,
        template: ti as i32,
        archive: n(t.player_texture_archive),
        record: n(t.player_texture_record),
        variants: n(t.variants),
        draw_order: n(t.draw_order_or_effect),
        material: n(it.num("material")),
        variant: n(it.num("variant")),
        dye: it.num("dye").map(|d| d as u8),
        slot: it.num("equipSlot").map_or(-1, |s| s as i32),
        either_hand: group == 3 && rules().item_hands(it, false) == Hands::Either,
        artifact_record: it.is_true("artifact").then(|| it.num("playerTextureRecord")).flatten().map(|r| r as i32),
        hand_wraps: it.is_template(HAND_WRAPS_TEMPLATE),
    })
}

/// useMagicItemWindow.js `usableMagicItems`' test for one piece: enchanted with a CastWhenUsed power (the first arm,
/// a potion's included), else a potion.
fn usable_magic(it: &dfo_items::Item) -> bool {
    if dfo_items::inventory::is_enchanted(it) {
        if let Some(serde_json::Value::Array(es)) = it.get("enchantments") {
            return es.iter().any(|e| e["type"].as_i64() == Some(dfo_items::powers::kind::CAST_WHEN_USED));
        }
    }
    dfo_rulesc::systems::item::marks::is_potion(&serde_json::Value::Object(it.0.clone()))
}

/// One pack line from a save item. Its picture is the law's for the player's body; a worn piece carries its look.
pub(crate) fn line_of(i: usize, it: &dfo_items::Item, p: &Player) -> Item {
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
        usable: usable_magic(it),
        condition,
        look: look_of(it),
        ..Item::default()
    }
}

/// pkg-worldhosts: a stock list's pieces (stockLists.js stockPile's `ls[0]`, each a save item) as a pile's loot lines.
pub fn pile_lines(list: &[Value], p: &Player) -> Vec<Item> {
    list.iter().filter_map(dfo_items::Item::from_value).enumerate().map(|(i, it)| line_of(i, &it, p)).collect()
}

/// The Enhanced pack's page (src/ui/packPages.js `pageOf`), as its index in `PACK_PAGES`.
fn pack_page(v: &Value) -> u8 {
    use dfo_scenerules::ui::top::pack_pages::{page_of, PACK_PAGES};
    let id = page_of(v);
    PACK_PAGES.iter().position(|(k, _)| *k == id).unwrap_or(PACK_PAGES.len() - 1) as u8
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

/// The level-up rollout the screens offer while a level is owed (src/systems/levelUpAct.js:levelOwed,
/// levelHealthPreview; src/systems/levelEven.js ONLINE_BONUS_POOL): the eight attributes with `spread` placed on
/// them, the pool's points left, and the level and health it lands at. None with no level owed, or for a character
/// that levels another way (levelUpRefusal's virtue arm).
pub fn level_up_of(me: &Character, spread: &[i32; 8]) -> Option<LevelUp> {
    use dfo_sheet::level::{level_health_preview, level_owed, uses_virtue_leveling, ONLINE_BONUS_POOL};
    // a realm character plays online (`entity._online`), so its level climbs the online way
    let me = &Character { online: true, ..me.clone() };
    if uses_virtue_leveling(me) || !level_owed(me) {
        return None;
    }
    let pool = ONLINE_BONUS_POOL as i32 - spread.iter().sum::<i32>();
    let rows = Stat::ALL
        .iter()
        .enumerate()
        .map(|(i, s)| {
            let base = me.stats.as_ref().map_or(0.0, |st| st.or0(*s)) as i32;
            let value = base + spread[i];
            LevelRow {
                label: STAT_NAMES[i].into(),
                value,
                live: live_stat(me, *s) as i32 + spread[i],
                delta: spread[i],
                can_raise: pool > 0 && value < 100,
                can_lower: spread[i] > 0,
                capped: value >= 100,
            }
        })
        .collect::<Vec<_>>();
    let all_maxed = rows.iter().all(|r| r.capped);
    let s: Vec<f64> = spread.iter().map(|&n| f64::from(n)).collect();
    let (level, max, gain) = level_health_preview(me, Some(&s));
    let ribbon = rise_ribbon(me);
    Some(LevelUp {
        crown: format!("You have risen to level {level}"),
        rows,
        pool,
        all_maxed,
        vitals: vec![
            ("Level".into(), format!("{} -> {level}", me.level_or1())),
            ("Health".into(), format!("{max} (+{gain})")),
        ],
        ribbon: ribbon.iter().map(|r| r.0.clone()).collect(),
        progress: Some(level_progress(me)),
        ribbon_facts: ribbon.into_iter().map(|r| (r.1, r.2, r.3)).collect(),
    })
}

/// levelUpView.js `levelProgress` for an online character: the cap's full bar, else the climb in the sheet's points.
fn level_progress(me: &Character) -> (String, f64, f64, bool) {
    use dfo_sheet::level::{at_level_cap, online_level_raw_points};
    if at_level_cap(me) {
        return ("Highest level reached".into(), 1.0, 1.0, true);
    }
    let (now, max) = online_level_raw_points(me);
    ("Skill progress to next level".into(), now, max, false)
}

/// levelUpView.js `riseRibbon`: the career's skills, primary, major then minor, each with its shown value and group.
// shortcut: no skill reads as risen (`skillRecentlyIncreased` reads the HUD's rise book, not in the save) and no
// role note is worded; upgrade when the rises reach the sheet.
fn rise_ribbon(me: &Character) -> Vec<(String, i32, bool, String)> {
    let Some(c) = me.career.as_ref() else { return Vec::new() };
    let mut out: Vec<(String, i32, bool, String)> = Vec::new();
    for (list, group) in [(&c.primary_skills, "Primary"), (&c.major_skills, "Major"), (&c.minor_skills, "Minor")] {
        for id in list.iter().flatten().map(|n| n.num()) {
            let Some(name) = (id >= 0.0).then(|| SKILL_NAMES_EN.get(id as usize)).flatten() else { continue };
            // a later group's claim on a skill wins, as the JS Map's set does
            out.retain(|r| r.0 != *name);
            out.push((name.to_string(), display_skill_value(me, id as usize) as i32, false, group.into()));
        }
    }
    out
}

/// The attributes' names as the rollout labels them, in STAT_KEYS_ORDER.
const STAT_NAMES: [&str; 8] =
    ["Strength", "Intelligence", "Willpower", "Agility", "Endurance", "Personality", "Speed", "Luck"];

/// The Player view from the save's entity, its name and race and the book's rows given.
pub fn player_of(save: &Value, me: &Character, name: String, race: String, female: bool, face: u8) -> Player {
    let mut p = Player {
        name,
        race,
        female,
        face,
        class: me.career.as_ref().and_then(|c| c.name.clone()).unwrap_or_default(),
        level: me.level.num() as i32,
        level_up: level_up_of(me, &[0; 8]),
        gold: save["goldPieces"].as_f64().unwrap_or(0.0) as i64,
        // playerHistory.js `lines`: the entity's backStory, each line as a string
        history: save["backStory"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|l| l.as_str().map_or_else(|| l.to_string(), str::to_string))
            .collect(),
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
            mastered: dfo_sheet::master::master_skills_active(me) && dfo_sheet::master::is_mastered_skill(me, s),
        })
        .collect();
    skills.sort_by_key(|s| s.page);
    p.skills = skills;
    p.master_rows = master_rows(me);
    p.master_picks = master_picks(me);
    let raw = save["items"].as_array().into_iter().flatten();
    let lines: Vec<Item> = raw
        .filter_map(|v| dfo_items::Item::from_value(v).map(|it| (v, it)))
        .enumerate()
        .map(|(i, (v, it))| Item { page: Some(pack_page(v)), ..line_of(i, &it, &p) })
        .collect();
    p.items = lines;
    let carried = p.items.iter().map(|i| i.weight).sum::<f32>();
    p.encumbrance = (carried.round() as i32, dfo_sheet::derived::entity_max_encumbrance(me) as i32);
    p.notes = notes_of(save);
    p.finished = finished_of(save);
    p.discovered = Some(discovered_of(save));
    p
}

/// charsheet.js's Master Skills row per skill page, online (where it is always on): a career page counts its group's
/// masteries, the others say the switch; M's OK box says the group's count and the rule, or what Master Skills is.
fn master_rows(me: &Character) -> Vec<(String, Vec<String>)> {
    use dfo_sheet::master::{mastery_slots, CareerGroup};
    const INFO: [&str; 12] = [
        "Master Skills",
        "",
        "You can now master 3 primary, 2 major and",
        "1 minor skill once each reaches 100. A mastered",
        "skill can climb past 100, up to 200.",
        "Each point past 100 is much slower to earn",
        "and gives a smaller boost.",
        "Past 100 a skill only learns from tough foes;",
        "weak ones and repeating it will not help.",
        "Below 100, skills rise as before.",
        "Dangerous dungeons send stronger enemies.",
        "Values may change during development.",
    ];
    let groups = [(CareerGroup::Primary, "Primary"), (CareerGroup::Major, "Major"), (CareerGroup::Minor, "Minor")];
    (0..4)
        .map(|page| match groups.get(page) {
            Some((g, name)) => {
                let sl = mastery_slots(me, *g);
                let rows = vec![
                    format!("{name} skills: {} of {} mastered.", sl.used, sl.max),
                    String::new(),
                    "A skill can be mastered once it reaches 100.".into(),
                    "A mastered skill can climb past 100,".into(),
                    "up to 200. This cannot be undone.".into(),
                ];
                (format!("Mastered {}/{}  (M)", sl.used, sl.max), rows)
            }
            None => ("Master Skills: On  (M)".into(), INFO.iter().map(|r| r.to_string()).collect()),
        })
        .collect()
}

/// masteryCandidates by career page, each with masteryChoiceRows' words (a realm character is online: Master Skills on).
fn master_picks(me: &Character) -> Vec<Vec<(u32, Vec<String>)>> {
    use dfo_sheet::master::{career_group_of, mastery_refusal, mastery_slots, CareerGroup};
    let me = &Character { online: true, ..me.clone() };
    let groups = [
        (CareerGroup::Primary, "Primary", "primary"),
        (CareerGroup::Major, "Major", "major"),
        (CareerGroup::Minor, "Minor", "minor"),
    ];
    groups
        .iter()
        .map(|(g, title, word)| {
            (0..SKILL_COUNT)
                .filter(|s| career_group_of(me, *s) == Some(*g) && mastery_refusal(me, *s).is_none())
                .map(|s| {
                    let sl = mastery_slots(me, *g);
                    let name = SKILL_NAMES_EN[s];
                    let after = sl.left.saturating_sub(1);
                    let last = if after > 0 {
                        format!("After this: {after} {word} {} left.", if after == 1 { "mastery" } else { "masteries" })
                    } else {
                        format!("This would be your last {word} mastery.")
                    };
                    let rows = vec![
                        format!("Master {name}?"),
                        String::new(),
                        format!("{name} has reached 100. If you master it,"),
                        "it can climb past 100, up to 200.".into(),
                        String::new(),
                        "This decision cannot be undone.".into(),
                        format!("{title} skills: you can master {}.", sl.max),
                        last,
                    ];
                    (s as u32, rows)
                })
                .collect()
        })
        .collect()
}

/// The wagon's pieces as the inventory's right-hand list shows them (`wagonItems`), in the save's order.
pub(crate) fn wagon_of(save: &Value, p: &Player) -> Vec<Item> {
    let raw = save["wagonItems"].as_array().into_iter().flatten();
    raw.filter_map(dfo_items::Item::from_value).enumerate().map(|(i, it)| line_of(i, &it, p)).collect()
}

/// The discovered places' keys as the save keeps them (src/systems/discovery.js `snapshotDiscovery`'s `locations`,
/// keyed by `discoveryKeyOf(mapId)`); a save from before the split (`restoreDiscovery`'s legacy shape) holds none.
fn discovered_of(save: &Value) -> Vec<u32> {
    let locations = save["discovery"]["locations"].as_object();
    locations.into_iter().flatten().filter_map(|(k, _)| k.parse::<u32>().ok()).collect()
}

/// The notebook's notes as the save keeps them (questBridge snapshot's `notebook.notebookEntries`, each entry its
/// lines with the header and talk prefixes), as the journal prints them: the prefixes off, the blank lines out.
pub(crate) fn notes_of(save: &Value) -> Vec<Vec<String>> {
    entries_of(save, "notebookEntries")
}

/// The finished quests' entries as the save keeps them (questBridge snapshot's `notebook.finishedQuestEntries`).
pub(crate) fn finished_of(save: &Value) -> Vec<Vec<String>> {
    entries_of(save, "finishedQuestEntries")
}

fn entries_of(save: &Value, list: &str) -> Vec<Vec<String>> {
    let entries = save["quest"]["notebook"][list].as_array();
    let words = |e: &Value| {
        let tokens = dfo_sysb::nr::notebook::convert_lines(e);
        tokens.into_iter().filter(|t| !t.text.is_empty()).map(|t| t.text).collect()
    };
    entries.into_iter().flatten().map(words).collect()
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
    fn a_level_owed_offers_the_online_pool_and_its_spread() {
        let mut s = save();
        s["level"] = json!(1);
        s["startingLevelUpSkillSum"] = json!(10);
        s["currentLevelUpSkillSum"] = json!(400);
        s["career"]["hitPointsPerLevel"] = json!(20);
        s["career"]["primarySkills"] = json!([18, 19]);
        s["career"]["majorSkills"] = json!([19]);
        let me: Character = serde_json::from_value(s.clone()).unwrap();
        let lv = level_up_of(&me, &[0; 8]).expect("a level is owed");
        let (label, _, max, cap) = lv.progress.clone().expect("the bar's progress");
        assert!(label == "Skill progress to next level" && max >= 1.0 && !cap);
        assert_eq!(lv.ribbon.len(), lv.ribbon_facts.len());
        assert_eq!(
            lv.ribbon_facts.iter().map(|f| f.2.as_str()).collect::<Vec<_>>(),
            ["Primary", "Major"],
            "a later group wins"
        );
        assert_eq!((lv.pool, lv.rows.len(), lv.rows[0].value), (5, 8, 60));
        assert!(lv.rows.iter().all(|r| r.can_raise && !r.can_lower));
        let lv = level_up_of(&me, &[2, 0, 0, 0, 3, 0, 0, 0]).unwrap();
        assert_eq!((lv.pool, lv.rows[0].value, lv.rows[4].delta), (0, 62, 3));
        assert!(lv.rows.iter().all(|r| !r.can_raise) && lv.rows[4].can_lower);
        assert_eq!(player_of(&s, &me, String::new(), String::new(), false, 0).level_up.map(|l| l.pool), Some(5));
    }

    #[test]
    fn each_skill_page_has_its_master_skills_row() {
        let s = save();
        let me: Character = serde_json::from_value(s.clone()).unwrap();
        let rows = player_of(&s, &me, String::new(), String::new(), false, 0).master_rows;
        assert_eq!(rows.len(), 4);
        assert_eq!(rows[0].0, "Mastered 0/3  (M)");
        assert_eq!(rows[2].1[0], "Minor skills: 0 of 1 mastered.");
        assert_eq!(rows[3].0, "Master Skills: On  (M)");
    }

    #[test]
    fn a_skill_at_100_is_offered_for_mastery_on_its_page() {
        let mut s = save();
        s["skills"][22] = json!(100);
        let me: Character = serde_json::from_value(s.clone()).unwrap();
        let picks = player_of(&s, &me, String::new(), String::new(), false, 0).master_picks;
        assert_eq!(picks[0].len(), 1);
        assert_eq!(picks[0][0].0, 22);
        assert!(picks[0][0].1[0].starts_with("Master "));
        assert_eq!(picks[0][0].1.last().unwrap(), "After this: 2 primary masteries left.");
        assert!(picks[1].is_empty() && picks[2].is_empty());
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
        // packPages.js pageOf: the longsword on weapons (0), the gems on valuables (7)
        assert_eq!((p.items[0].page, p.items[1].page), (Some(0), Some(7)));
        assert_eq!(p.encumbrance.1, 90);
    }

    #[test]
    fn worn_pieces_carry_their_doll_look() {
        let mut s = save();
        s["items"]
            .as_array_mut()
            .unwrap()
            .push(json!({ "group": "Armor", "templateIndex": 102, "material": 0x0203, "variant": 2, "equipSlot": 18 }));
        let me: Character = serde_json::from_value(s.clone()).unwrap();
        let p = player_of(&s, &me, "Tester".into(), "Breton".into(), false, 0);
        let sword = p.items[0].look.clone().expect("the worn longsword's look");
        assert_eq!((sword.group, sword.template, sword.slot, sword.material), (3, 120, 19, 3));
        assert!(sword.record > 0 && sword.archive > 0, "{sword:?}");
        let cuirass = p.items[2].look.clone().expect("the cuirass's look");
        assert_eq!((cuirass.group, cuirass.material, cuirass.variant, cuirass.slot), (2, 0x0203, 2, 18));
        // the doll draws both, a gem has no look
        assert_eq!(crate::doll::doll_key(&p).3.len(), 2);
        assert!(p.items[1].look.is_none());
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

    #[test]
    fn a_cast_when_used_piece_and_a_potion_are_usable() {
        let it = |v: serde_json::Value| dfo_items::Item(v.as_object().unwrap().clone());
        assert!(usable_magic(&it(json!({ "enchantments": [{ "type": 1 }, { "type": 0 }] }))));
        assert!(!usable_magic(&it(json!({ "enchantments": [{ "type": 1 }] }))));
        assert!(!usable_magic(&it(json!({ "group": "Weapons", "templateIndex": 113 }))));
    }

    #[test]
    fn the_notebook_reads_the_saves_entries_without_their_prefixes() {
        let mut s = save();
        s["quest"] = json!({ "notebook": { "notebookEntries": [
            ["D:4th of Morning Star", "Buy a better shield.", ""],
            ["Q:Where is Lysandus?", "A:Ask at the palace."]
        ] } });
        let me: Character = serde_json::from_value(s.clone()).unwrap();
        let p = player_of(&s, &me, "Hero".into(), "Breton".into(), false, 0);
        assert_eq!(
            p.notes,
            vec![
                vec!["4th of Morning Star".to_string(), "Buy a better shield.".into()],
                vec!["Where is Lysandus?".into(), "Ask at the palace.".into()],
            ]
        );
        assert_eq!(p.discovered, Some(Vec::new()));
        let mut d = save();
        d["discovery"] =
            json!({ "buildings": {}, "locations": { "12345": { "regionName": "R", "locationName": "L" } } });
        assert_eq!(player_of(&d, &me, String::new(), String::new(), false, 0).discovered, Some(vec![12345]));
        // a save with no quest envelope has an empty notebook
        assert!(player_of(&save(), &me, String::new(), String::new(), false, 0).notes.is_empty());
    }
}
