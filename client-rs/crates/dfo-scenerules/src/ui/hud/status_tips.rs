//! The status tiles' hover cards (`src/ui/hud/statusTips.js`): what each effect, need, boon, disease, zone and made
//! level's rule says. The card's box is the drawing thread's; the words are read from the same tables the JS reads,
//! each ported in its own crate (diseases, survival, the wild zone, the made levels, the mentor's text).

use dfo_arena::wild::text::{zone_safe_text, CHIP as WILD_CHIP};
use dfo_combat::damage::pvp::PVP_POTION_MS;
use dfo_events::elite::run::EG_DOWN_MS;
use dfo_events::super_dungeon::law::SD_REZ_MS;
use dfo_events::super_dungeon::slots::SD_REZ_PAGE_SLACK_MS;
use dfo_sysa::court_rules::REGEN_HELD_HURT_MS;
use dfo_sysa::diseases::{DISEASE_DATA, DISEASE_NAMES};
use dfo_sysa::made_level::{made_level_rule, Rule};
use dfo_sysa::mentor_text::mentor_tip_card;
use dfo_travel::survival::boon_mods;
use serde_json::{json, Value};

use crate::js::{
    max, num_v, number_to_string, round, str_or_empty, strict_eq, t, template_string, truthy, value_to_string,
};

/// `STAT_WORDS`.
pub fn stat_word_of(k: &str) -> Option<&'static str> {
    Some(match k {
        "strength" => "Strength",
        "intelligence" => "Intelligence",
        "willpower" => "Willpower",
        "agility" => "Agility",
        "endurance" => "Endurance",
        "personality" => "Personality",
        "speed" => "Speed",
        "luck" => "Luck",
        _ => return None,
    })
}

/// `statWord(k)`: the attribute's word, else the key itself as text.
fn stat_word(k: Option<&Value>) -> String {
    match k {
        Some(Value::String(s)) => stat_word_of(s).map_or_else(|| s.clone(), str::to_string),
        other => str_or_empty(other),
    }
}

const RESIST_WORDS: [&str; 5] = ["fire", "frost", "poison", "shock", "magic"];

/// `TIP_KIND_WORDS`: a tile kind's word over its card.
pub fn tip_kind_word(kind: &str) -> &'static str {
    match kind {
        "buff" => "Buff",
        "debuff" => "Debuff",
        "set" => "Set power",
        "warn" | "danger" => "Need",
        "more" => "More effects",
        _ => "",
    }
}

/// A set tile's own line (`extra.setLine`).
pub type SetLine<'a> = &'a dyn Fn(&Value) -> Option<String>;

/// What the cards read of the game beyond the tile: the place's regeneration rule, the zone the player stands in,
/// the ground's own chip tip (`zoneWord('chipTip')`), a set tile's line, and the "end it" hint.
pub struct TipEnv<'a> {
    pub regen_held: bool,
    pub zone_safe: bool,
    pub zone_chip_tip: String,
    pub set_line: Option<SetLine<'a>>,
    pub end_hint: Option<String>,
}

fn finite(v: Option<&Value>) -> Option<f64> {
    num_v(v).filter(|x| x.is_finite())
}

/// `ENTRY_WORDS[kind](a)`: Some(said) for a kind the table holds (said None where it says nothing), None otherwise.
fn entry_words(kind: &str, a: &Value, regen_held: bool) -> Option<Option<String>> {
    let stat = || stat_word(a.get("stat"));
    let by = |verb: &str| match finite(a.get("magnitude")) {
        Some(m) => format!("{verb} {} by {}.", stat(), number_to_string(m)),
        None => format!("{verb} {}.", stat()),
    };
    let s = |x: &str| Some(Some(x.to_string()));
    match kind {
        "fortifyAttribute" => Some(Some(by("Raises"))),
        "drainAttribute" => Some(Some(by("Lowers"))),
        "transferAttribute" => Some(Some(format!("Takes {} from you.", stat()))),
        "continuousDamage" => s("Damages your health every round."),
        "continuousDamageFatigue" => s("Drains your fatigue every round."),
        "continuousDamageSpellPoints" => s("Drains your magicka every round."),
        "regenerate" if regen_held => Some(Some(t(
            "madeRules.regenTip",
            "Restores health every round - held here: half, and none for {s} seconds after you are hurt.",
            &json!({ "s": REGEN_HELD_HURT_MS / 1000.0 }),
        ))),
        "regenerate" => s("Restores health every round."),
        "paralyze" => s("You cannot move."),
        "shield" => match finite(a.get("shieldRemaining")) {
            Some(r) => Some(Some(format!("Absorbs {} more damage.", number_to_string(max(0.0, round(r)))))),
            None => s("Absorbs damage."),
        },
        "elementalResistance" => {
            let word = match a.get("element") {
                Some(Value::Number(n)) => n.as_f64().and_then(crate::js::index_of),
                Some(Value::String(e)) => e.parse::<i64>().ok().filter(|i| i.to_string() == *e),
                _ => None,
            }
            .and_then(|i| usize::try_from(i).ok())
            .and_then(|i| RESIST_WORDS.get(i).copied())
            .unwrap_or("the element");
            let chance =
                finite(a.get("chance")).map_or(String::new(), |c| format!(" ({}% chance)", number_to_string(c)));
            Some(Some(format!("Resists {word}{chance}.")))
        }
        "slowfall" => s("You fall slowly and take no damage from a fall."),
        "waterWalking" => s("You can walk on water."),
        "waterBreathing" => s("You can breathe under water."),
        "levitate" => s("You float and can move through the air."),
        "chameleonNormal" | "chameleonTrue" => s("You blend in: enemies find it harder to see you."),
        "invisNormal" | "invisTrue" => s("You are invisible."),
        "shadeNormal" | "shadeTrue" => s("You are a shade: enemies find it harder to see you."),
        "freeAction" => s("You cannot be paralyzed."),
        "jumping" => s("You jump higher."),
        "climbing" => s("You climb more easily."),
        "detectMagic" => s("Shows magic items nearby on your compass."),
        "detectEnemy" => s("Shows enemies nearby on your compass."),
        "detectTreasure" => s("Shows treasure nearby on your compass."),
        "silenced" => s("You cannot cast spells."),
        "light" => s("A light follows you."),
        "soulTrap" => s("A creature that dies under it gives up its soul to an empty soul gem."),
        "openArmed" | "lockArmed" => Some(None),
        _ => None,
    }
}

/// `kindSaid(kind)`: an effect kind's camelCase id as a sentence ("waterWalking" says "Water walking."); None for none.
pub fn kind_said(kind: Option<&Value>) -> Option<String> {
    let raw: Vec<char> = str_or_empty(kind).chars().collect();
    let mut spaced = String::new();
    let mut i = 0;
    while i < raw.len() {
        spaced.push(raw[i]);
        if raw[i].is_ascii_lowercase() && raw.get(i + 1).is_some_and(char::is_ascii_uppercase) {
            spaced.push(' ');
            spaced.push(raw[i + 1]);
            i += 1;
        }
        i += 1;
    }
    let s = crate::js::trim(&spaced.to_lowercase()).to_string();
    let mut c = s.chars();
    let first = c.next()?;
    Some(format!("{}{}.", first.to_uppercase(), c.as_str()))
}

/// `spellTipLines(entity, bundleId)`: what each live effect of one spell bundle on the entity does, each said once.
pub fn spell_tip_lines(entity: &Value, bundle_id: Option<&Value>, regen_held: bool) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let Some(bundle) = bundle_id.filter(|b| !b.is_null()) else { return out };
    for a in entity.get("activeEffects").and_then(Value::as_array).into_iter().flatten() {
        if !truthy(Some(a))
            || truthy(a.get("ended"))
            || !strict_eq(a.get("bundleId"), Some(bundle))
            || truthy(a.get("instant"))
        {
            continue;
        }
        let say = match a.get("kind").and_then(Value::as_str).and_then(|k| entry_words(k, a, regen_held)) {
            Some(said) => said,
            None => kind_said(a.get("kind")),
        };
        if let Some(s) = say.filter(|s| !s.is_empty()) {
            if !out.contains(&s) {
                out.push(s);
            }
        }
    }
    out
}

/// `diseaseLines(id)`: what a disease wears down each day, and its cures; none for an unknown id.
pub fn disease_lines(id: f64) -> Vec<String> {
    let Some(d) = crate::js::index_of(id).and_then(|i| usize::try_from(i).ok()).and_then(|i| DISEASE_DATA.get(i))
    else {
        return Vec::new();
    };
    let keys = ["strength", "intelligence", "willpower", "agility", "endurance", "personality", "speed", "luck"];
    let mut all: Vec<String> =
        keys.iter().zip(d.stats).filter(|(_, v)| *v != 0.0).map(|(k, _)| stat_word_of(k).unwrap_or(k).into()).collect();
    for (v, w) in [(d.hea, "health"), (d.fat, "fatigue"), (d.spl, "magicka")] {
        if v != 0.0 {
            all.push(w.into());
        }
    }
    let list = match all.len() {
        0 => String::new(),
        1 => all[0].clone(),
        n => format!("{} and {}", all[..n - 1].join(", "), all[n - 1]),
    };
    vec![
        if list.is_empty() {
            "It wears you down each day.".into()
        } else {
            format!("Each day it wears down your {list}.")
        },
        "A temple healer, a potion or a Cure Disease spell cures it.".into(),
    ]
}

/// `NEED_LINES[k]`.
fn need_line(k: &str) -> Option<&'static str> {
    Some(match k {
        "hunger" => "Your body needs food. Eat something to ease it.",
        "thirst" => "Your body needs water. Drink to ease it.",
        "sleep" => "You need sleep. Rest in a bed or by a fire.",
        "wet" => "Your clothes are wet. A fire or dry weather dries them, and wet clothes let the cold in.",
        "temp" => "How hot or cold you feel. Clothing, shelter and a fire change it.",
        "stiff" => "A rough night left you stiff: Speed and Agility are 5 lower until it wears off.",
        "drunk" => "Lowers Agility, Intelligence, Willpower and Speed, and makes you a little friendlier.",
        _ => return None,
    })
}

/// `boonLines(id)`: what a survival boon gives.
pub fn boon_lines(id: &str) -> Vec<String> {
    match id {
        "hearth" => vec!["A lit fire close by gives back fatigue while you are awake.".into()],
        "meal" => vec![t(
            "survival.boon.mealTip",
            "A hearty tavern meal: you stay fed and your thirst is held while it lasts.",
            &json!({}),
        )],
        _ => {
            let mods = boon_mods(id);
            if mods.is_empty() {
                return Vec::new();
            }
            let parts: Vec<String> = mods
                .iter()
                .map(|(k, n)| {
                    format!(
                        "{}{} {}",
                        if *n > 0.0 { "+" } else { "" },
                        number_to_string(*n),
                        stat_word_of(k).unwrap_or(k)
                    )
                })
                .collect();
            vec![format!("{}.", parts.join(", "))]
        }
    }
}

/// `needCostLine(entity)`: the survival effect's attribute costs now, None where it has none.
pub fn need_cost_line(entity: &Value) -> Option<String> {
    let e = entity
        .get("activeEffects")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .find(|a| a.get("kind").and_then(Value::as_str) == Some("survival"))?;
    let mods: Vec<String> = e
        .get("statMods")
        .and_then(Value::as_object)
        .into_iter()
        .flatten()
        .filter(|(_, n)| truthy(Some(n)))
        .map(|(k, n)| {
            let plus = if num_v(Some(n)).is_some_and(|x| x > 0.0) { "+" } else { "" };
            format!("{} {plus}{}", stat_word(Some(&Value::String(k.clone()))), value_to_string(n))
        })
        .collect();
    (!mods.is_empty()).then(|| format!("Your needs now: {}.", mods.join(", ")))
}

/// A tile's hover card: its title, the word over it, its lines and its foot (a JS value, null for none).
#[derive(Clone, Debug, PartialEq)]
pub struct StatusTip {
    pub title: String,
    pub meta: String,
    pub lines: Vec<String>,
    pub foot: Value,
}

fn foot_or_null(v: Option<&Value>) -> Value {
    v.cloned().unwrap_or(Value::Null)
}

fn foot_if(tile: &Value, f: impl FnOnce(String) -> String) -> Value {
    let foot = tile.get("foot");
    if truthy(foot) {
        Value::String(f(template_string(foot)))
    } else {
        Value::Null
    }
}

fn cap(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or_else(String::new, |f| f.to_uppercase().collect::<String>() + c.as_str())
}

/// `statusTip(tile, entity, extra)`: a status tile's hover card; None without a tile.
pub fn status_tip(tile: &Value, entity: &Value, env: &TipEnv) -> Option<StatusTip> {
    if !truthy(Some(tile)) {
        return None;
    }
    let meta = tile.get("kind").and_then(Value::as_str).map_or("", tip_kind_word).to_string();
    let title = str_or_empty(tile.get("name"));
    let key = template_string(tile.get("key"));
    let key_is = |k: &str| tile.get("key").and_then(Value::as_str) == Some(k);
    let card =
        |title: String, meta: String, lines: Vec<String>, foot: Value| Some(StatusTip { title, meta, lines, foot });
    if key_is("more") {
        let more = "Not every effect fits on the screen. Make room or open your character sheet to see them all.";
        return card(title, meta, vec![more.into()], Value::Null);
    }
    if key_is("wild") {
        let safe = |k| zone_safe_text(k).unwrap_or("").to_string();
        let title = if env.zone_safe { safe("chip") } else { WILD_CHIP.into() };
        let lines =
            vec![title_of(tile), env.zone_chip_tip.clone(), if env.zone_safe { safe("enter") } else { safe("rule") }];
        return card(title, "Zone".into(), lines, foot_if(tile, |f| format!("Ring {f}")));
    }
    if key_is("mentor") {
        let (m, lines) = mentor_tip_card(Some(entity));
        return card(title, m, lines, foot_or_null(tile.get("foot")));
    }
    if key_is("rules") {
        let level = tile.get("level").and_then(Value::as_str);
        let foot = if truthy(tile.get("foot")) {
            Value::String(t("madeRules.foot", "Regeneration resumes in {foot}", &json!({ "foot": tile.get("foot") })))
        } else {
            Value::Null
        };
        return card(title, t("madeRules.meta", "Event rules", &json!({})), made_rules_lines(level), foot);
    }
    if key_is("rested") {
        let line = "You have slept through a night. This is how long until another night of sleep counts.";
        return card(title, meta, vec![line.into()], foot_if(tile, |f| format!("{f} left")));
    }
    if key_is("poison") {
        let lines = vec![
            "Poison is in your blood and works on you over time.".into(),
            "A Cure Poison spell or potion stops it.".into(),
        ];
        return card(title, meta, lines, Value::Null);
    }
    if key_is("bleed") {
        let line = "An open wound: you lose health with each tick.";
        return card(title, meta, vec![line.into()], foot_if(tile, |f| format!("{f} ticks left")));
    }
    if let Some(rest) = key.strip_prefix("disease:") {
        let id = crate::js::string_to_number(rest);
        let name = crate::js::index_of(id).and_then(|i| usize::try_from(i).ok()).and_then(|i| DISEASE_NAMES.get(i));
        return card(name.map_or(title, |n| n.to_string()), "Disease".into(), disease_lines(id), Value::Null);
    }
    if let Some(k) = key.strip_prefix("need:") {
        if let Some(b) = k.strip_prefix("boon:") {
            return card(title, "Boon".into(), boon_lines(b), foot_if(tile, |f| format!("{f} left")));
        }
        let mut lines: Vec<String> = need_line(k).into_iter().map(str::to_string).collect();
        let level = if tile.get("kind").and_then(Value::as_str) == Some("danger") {
            "it costs you"
        } else {
            "no cost to you yet"
        };
        lines.push(format!("{}.", cap(level)));
        lines.extend(need_cost_line(entity));
        let foot = if truthy(tile.get("foot")) && template_string(tile.get("foot")).contains('/') {
            Value::String(format!("Stage {}", template_string(tile.get("foot"))))
        } else {
            Value::Null
        };
        return card(title, meta, lines, foot);
    }
    if key.starts_with("set:") {
        let mut lines: Vec<String> = env.set_line.and_then(|f| f(tile)).filter(|s| !s.is_empty()).into_iter().collect();
        let recovering = truthy(tile.get("recovering"));
        lines.push(if recovering { "Recovering." } else { "Active." }.into());
        let meta = match tile.get("set").and_then(Value::as_str) {
            Some("technique") => "Weapon technique".into(),
            Some("martial") => "Specialization".into(),
            _ => meta,
        };
        let foot = foot_if(tile, |f| if recovering { format!("Ready in {f}") } else { f });
        return card(title, meta, lines, foot);
    }
    if key.starts_with("spell") {
        let mut lines = spell_tip_lines(entity, tile.get("bundle"), env.regen_held);
        if lines.is_empty() {
            let buff = tile.get("kind").and_then(Value::as_str) == Some("buff");
            lines.push(if buff { "A spell on you." } else { "A spell cast on you." }.into());
        }
        let foot = if truthy(tile.get("item")) {
            Value::String("Lasts while you wear the item.".into())
        } else {
            foot_if(tile, |f| {
                format!("{f} {} left", if tile.get("foot") == Some(&json!("1")) { "round" } else { "rounds" })
            })
        };
        if truthy(tile.get("endable")) {
            if let Some(h) = env.end_hint.as_ref().filter(|h| !h.is_empty()) {
                lines.push(h.clone());
            }
        }
        return card(title, meta, lines, foot);
    }
    card(title, meta, Vec::new(), foot_or_null(tile.get("foot")))
}

fn title_of(tile: &Value) -> String {
    str_or_empty(tile.get("name"))
}

/// `MADE_LEVEL_PLACE[level]()`: a made level's place name.
pub fn made_level_place(level: &str) -> Option<String> {
    let (k, en) = match level {
        "court" => ("court", "The Burning Court"),
        "hour" => ("hour", "The Shattered Hour"),
        "spire" => ("spire", "The Spire"),
        "ketch" => ("ketch", "The Sky-Ketch"),
        _ => return None,
    };
    Some(t(&format!("madeRules.place.{k}"), en, &json!({})))
}

/// `madeRulesLines(level)`: every rule a made level holds that the game does not, in the player's words.
pub fn made_rules_lines(level: Option<&str>) -> Vec<String> {
    let Some(lv) = level.filter(|l| made_level_place(l).is_some()) else { return Vec::new() };
    let is = |k: &str, w: &str| matches!(made_level_rule(Some(lv), k), Rule::Word(x) if x == w);
    let s = |k: &str, en: &str| t(k, en, &json!({}));
    let mut out = Vec::new();
    if is("regen", "held") {
        out.push(t(
            "madeRules.regen",
            "Regeneration heals at half strength, and not at all for {s} seconds after you are hurt.",
            &json!({ "s": REGEN_HELD_HURT_MS / 1000.0 }),
        ));
    }
    if is("save", "refused") && is("rest", "refused") {
        out.push(s("madeRules.noSaveRest", "No saving and no resting."));
    }
    if is("automap", "off") {
        out.push(s("madeRules.noMap", "No map."));
    }
    if is("mark", "refused") {
        out.push(if is("recall", "refused") {
            s("madeRules.noMarkRecall", "Mark and Recall do not work here.")
        } else {
            s("madeRules.noMark", "Mark does not work here.")
        });
    }
    if is("portalStone", "refused") {
        out.push(s("madeRules.noPortal", "No Portal Stone."));
    }
    if is("companions", "out") {
        out.push(s("madeRules.companions", "Companions wait outside."));
    }
    if is("potions", "timed") {
        out.push(t(
            "madeRules.potionClock",
            "Each kind of potion waits {s} seconds after the last one.",
            &json!({ "s": PVP_POTION_MS / 1000.0 }),
        ));
    }
    if is("levitate", "banned") {
        out.push(if is("slowfall", "banned") {
            s("madeRules.noFlightFall", "No Levitate and no Slowfall.")
        } else {
            s("madeRules.noFlight", "No Levitate.")
        });
    }
    if is("techFlight", "refused") {
        out.push(s("madeRules.techFlight", "A weapon technique cannot carry you over a gap."));
    }
    if is("runLeap", "refused") {
        out.push(s("madeRules.runLeap", "No running leap: every gap is a plain jump."));
    }
    if is("avoidDeath", "refused") {
        out.push(s("madeRules.avoidDeath", "Stendarr's mercy does not reach here."));
    }
    if is("unstuck", "refused") {
        out.push(s("madeRules.noUnstuck", "No /unstuck."));
    }
    if is("unstuck", "wayHome") {
        out.push(s("madeRules.unstuckHome", "/unstuck takes you out by the way home."));
    }
    if is("death", "castOut") {
        out.push(s("madeRules.castOut", "A death casts you out before the gate."));
    }
    if is("death", "final") {
        out.push(t(
            "madeRules.finalIn",
            "A death is final for this Abyss Dungeon - unless a party member raises you within {s} seconds.",
            &json!({ "s": (SD_REZ_MS - SD_REZ_PAGE_SLACK_MS) / 1000.0 }),
        ));
    }
    if is("death", "fall") {
        out.push(t(
            "madeRules.fallDown",
            "A death lays you down for {s} seconds: a party member can raise you there. Past it, you fall.",
            &json!({ "s": EG_DOWN_MS / 1000.0 }),
        ));
    }
    if is("deathPenalty", "none") {
        out.push(s("madeRules.noPenalty", "A death costs you no gold."));
    }
    out
}

/// `madeRulesTile(level, pausedMs)`: the made level's tile (level, place name, the regeneration pause's seconds).
pub fn made_rules_tile(level: Option<&str>, paused_ms: f64) -> Option<(String, String, Option<String>)> {
    let lv = level?;
    let name = made_level_place(lv)?;
    let foot = (paused_ms > 0.0).then(|| format!("{}s", number_to_string((paused_ms / 1000.0).ceil())));
    Some((lv.to_string(), name, foot))
}
