//! The HUD's hover cards, ported from `src/ui/hud/hudTip.js` (the card and where it stands) and
//! `src/ui/hud/statusTips.js` (what a status tile says under the pointer). The words are built over a tile and the
//! entity's live entries; what the rules hold (the wild zone's words, the mentor card, a made level's law table, the
//! disease table, the set's tier line) comes in through [`TipWorld`].

use dfo_ui::text::Font;
use dfo_ui::Quads;

use crate::kit::{border, fill, rgb, text, text_shadow, wrap};

/// A hover card: title, kind word, lines and foot.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct HudTip {
    pub title: String,
    pub meta: String,
    pub lines: Vec<String>,
    pub foot: Option<String>,
}

/// `hudTipPlace`: above the anchor, centred, else below it; kept 8 px inside the view.
pub fn hud_tip_place(anchor: [f64; 4], size: (f64, f64), view: (f64, f64)) -> (f64, f64) {
    let (pad, gap) = (8.0, 8.0);
    let mut left = anchor[0] + anchor[2] / 2.0 - size.0 / 2.0;
    left = left.min(view.0 - size.0 - pad).max(pad);
    let mut top = anchor[1] - size.1 - gap;
    if top < pad {
        top = anchor[1] + anchor[3] + gap;
    }
    top = top.min(view.1 - size.1 - pad).max(pad);
    (left.round(), top.round())
}

/// The card's width (`.inv-tip.hud-tip`: min(260px, 80vw)).
pub fn tip_width(view_w: f64) -> f64 {
    260.0f64.min(view_w * 0.8)
}

const PAD_X: f64 = 16.0;
const TITLE: f64 = 17.0;
const META: f64 = 12.0;
const LINE: f64 = 13.0;

fn tip_layout(font: &Font, tip: &HudTip, w: f64) -> (f64, Vec<Vec<String>>, Vec<String>) {
    let inner = w - 2.0 * PAD_X;
    let lines: Vec<Vec<String>> =
        tip.lines.iter().filter(|l| !l.is_empty()).map(|l| wrap(font, l, LINE, inner)).collect();
    let foot = tip.foot.as_deref().map_or(Vec::new(), |f| wrap(font, f, META, inner));
    let mut h = 14.0 + TITLE + 6.0;
    if !tip.meta.is_empty() {
        h += META + 8.0;
    }
    h += dfo_js::sum(lines.iter().map(|l| l.len() as f64 * (LINE + 3.0) + 4.0));
    if !foot.is_empty() {
        h += 8.0 + foot.len() as f64 * (META + 3.0);
    }
    (h + 12.0, lines, foot)
}

/// `showHudTip`: draws `tip` beside `anchor` on `view`. Answers the card's box.
pub fn draw_hud_tip(out: &mut Quads, font: &Font, tip: &HudTip, anchor: [f64; 4], view: (f64, f64)) -> [f64; 4] {
    let w = tip_width(view.0);
    let (h, lines, foot) = tip_layout(font, tip, w);
    let (x, y) = hud_tip_place(anchor, (w, h), view);
    let r = [x, y, w, h];
    fill(out, r, rgb(0x14161a, 0.96));
    border(out, r, 2.0, rgb(0xc08a3e, 1.0));
    let mut ty = y + 14.0;
    text_shadow(out, font, &tip.title, x + PAD_X, ty, TITLE, rgb(0xefe8d6, 1.0));
    ty += TITLE + 6.0;
    if !tip.meta.is_empty() {
        text(out, font, &tip.meta, x + PAD_X, ty, META, rgb(0xa89f88, 1.0));
        ty += META + 8.0;
    }
    for l in lines {
        for s in l {
            text(out, font, &s, x + PAD_X, ty, LINE, rgb(0xd8cfae, 1.0));
            ty += LINE + 3.0;
        }
        ty += 4.0;
    }
    if !foot.is_empty() {
        fill(out, [x + PAD_X, ty + 2.0, w - 2.0 * PAD_X, 1.0], rgb(0x8b8578, 0.6));
        ty += 8.0;
        for s in foot {
            text(out, font, &s, x + PAD_X, ty, META, rgb(0xa89f88, 1.0));
            ty += META + 3.0;
        }
    }
    r
}

/// `STAT_WORDS`: an attribute as the sheet names it.
pub fn stat_word(k: &str) -> String {
    match k {
        "strength" => "Strength",
        "intelligence" => "Intelligence",
        "willpower" => "Willpower",
        "agility" => "Agility",
        "endurance" => "Endurance",
        "personality" => "Personality",
        "speed" => "Speed",
        "luck" => "Luck",
        other => return other.to_string(),
    }
    .to_string()
}

const RESIST_WORDS: [&str; 5] = ["fire", "frost", "poison", "shock", "magic"];

/// `TIP_KIND_WORDS`.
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

/// One live effect entry, as much of it as the tip reads.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Entry {
    pub kind: String,
    pub bundle: Option<u32>,
    pub ended: bool,
    pub instant: bool,
    pub stat: Option<String>,
    pub magnitude: Option<f64>,
    pub shield_remaining: Option<f64>,
    pub element: Option<usize>,
    pub chance: Option<f64>,
    /// The survival entry's attribute changes.
    pub stat_mods: Vec<(String, i64)>,
}

/// The game's held regeneration hurt pause (src/systems/courtRules.js `REGEN_HELD_HURT_MS`).
pub const REGEN_HELD_HURT_MS: f64 = 5000.0;

/// `ENTRY_WORDS`: what one live entry does, or `None` for one that says nothing; an unknown kind is said by its name.
pub fn entry_words(a: &Entry, regen_held: bool) -> Option<String> {
    let stat = || stat_word(a.stat.as_deref().unwrap_or(""));
    let fmt_mag = |m: f64| if m.fract() == 0.0 { format!("{m:.0}") } else { m.to_string() };
    Some(match a.kind.as_str() {
        "fortifyAttribute" => match a.magnitude {
            Some(m) => format!("Raises {} by {}.", stat(), fmt_mag(m)),
            None => format!("Raises {}.", stat()),
        },
        "drainAttribute" => match a.magnitude {
            Some(m) => format!("Lowers {} by {}.", stat(), fmt_mag(m)),
            None => format!("Lowers {}.", stat()),
        },
        "transferAttribute" => format!("Takes {} from you.", stat()),
        "continuousDamage" => "Damages your health every round.".into(),
        "continuousDamageFatigue" => "Drains your fatigue every round.".into(),
        "continuousDamageSpellPoints" => "Drains your magicka every round.".into(),
        "regenerate" if regen_held => format!(
            "Restores health every round - held here: half, and none for {} seconds after you are hurt.",
            REGEN_HELD_HURT_MS / 1000.0
        ),
        "regenerate" => "Restores health every round.".into(),
        "paralyze" => "You cannot move.".into(),
        "shield" => match a.shield_remaining {
            Some(s) => format!("Absorbs {} more damage.", s.round().max(0.0)),
            None => "Absorbs damage.".into(),
        },
        "elementalResistance" => format!(
            "Resists {}{}.",
            a.element.and_then(|e| RESIST_WORDS.get(e)).copied().unwrap_or("the element"),
            a.chance.map_or(String::new(), |c| format!(" ({}% chance)", fmt_mag(c)))
        ),
        "slowfall" => "You fall slowly and take no damage from a fall.".into(),
        "waterWalking" => "You can walk on water.".into(),
        "waterBreathing" => "You can breathe under water.".into(),
        "levitate" => "You float and can move through the air.".into(),
        "chameleonNormal" | "chameleonTrue" => "You blend in: enemies find it harder to see you.".into(),
        "invisNormal" | "invisTrue" => "You are invisible.".into(),
        "shadeNormal" | "shadeTrue" => "You are a shade: enemies find it harder to see you.".into(),
        "freeAction" => "You cannot be paralyzed.".into(),
        "jumping" => "You jump higher.".into(),
        "climbing" => "You climb more easily.".into(),
        "detectMagic" => "Shows magic items nearby on your compass.".into(),
        "detectEnemy" => "Shows enemies nearby on your compass.".into(),
        "detectTreasure" => "Shows treasure nearby on your compass.".into(),
        "silenced" => "You cannot cast spells.".into(),
        "light" => "A light follows you.".into(),
        "soulTrap" => "A creature that dies under it gives up its soul to an empty soul gem.".into(),
        "openArmed" | "lockArmed" => return None,
        other => return kind_said(other),
    })
}

/// `kindSaid`: "waterWalkingSilent" becomes "Water walking silent.".
pub fn kind_said(kind: &str) -> Option<String> {
    let mut s = String::new();
    let mut prev_lower = false;
    for c in kind.chars() {
        if c.is_ascii_uppercase() && prev_lower {
            s.push(' ');
        }
        prev_lower = c.is_ascii_lowercase();
        s.push(c);
    }
    let s = s.to_lowercase().trim().to_string();
    let mut cs = s.chars();
    let first = cs.next()?;
    Some(format!("{}{}.", first.to_uppercase(), cs.as_str()))
}

/// `spellTipLines`: the sentences a spell's live entries say, each once, in their order.
pub fn spell_tip_lines(entries: &[Entry], bundle: Option<u32>, regen_held: bool) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let Some(b) = bundle else { return out };
    for a in entries {
        if a.ended || a.bundle != Some(b) || a.instant {
            continue;
        }
        if let Some(say) = entry_words(a, regen_held) {
            if !out.contains(&say) {
                out.push(say);
            }
        }
    }
    out
}

/// A disease's columns (DISEASE_DATA): the attributes and pools it wears down, in the table's order.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct DiseaseCols {
    /// Of STR, INT, WIL, AGI, END, PER, SPD, LUC: which are set.
    pub stats: [bool; 8],
    /// Of HEA, FAT, SPL.
    pub pools: [bool; 3],
}

/// `diseaseLines`.
pub fn disease_lines(d: &DiseaseCols) -> Vec<String> {
    const STATS: [&str; 8] =
        ["strength", "intelligence", "willpower", "agility", "endurance", "personality", "speed", "luck"];
    const POOLS: [&str; 3] = ["health", "fatigue", "magicka"];
    let mut all: Vec<String> = STATS.iter().zip(d.stats).filter(|x| x.1).map(|x| stat_word(x.0)).collect();
    all.extend(POOLS.iter().zip(d.pools).filter(|x| x.1).map(|x| x.0.to_string()));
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

/// src/systems/survival/rest.js `STIFF_PENALTY`.
pub const STIFF_PENALTY: i64 = 5;

/// A need's own words, by its key.
pub fn need_line(k: &str) -> Option<String> {
    Some(match k {
        "hunger" => "Your body needs food. Eat something to ease it.".into(),
        "thirst" => "Your body needs water. Drink to ease it.".into(),
        "sleep" => "You need sleep. Rest in a bed or by a fire.".into(),
        "wet" => "Your clothes are wet. A fire or dry weather dries them, and wet clothes let the cold in.".into(),
        "temp" => "How hot or cold you feel. Clothing, shelter and a fire change it.".into(),
        "stiff" => {
            format!("A rough night left you stiff: Speed and Agility are {STIFF_PENALTY} lower until it wears off.")
        }
        "drunk" => "Lowers Agility, Intelligence, Willpower and Speed, and makes you a little friendlier.".into(),
        _ => return None,
    })
}

/// A boon's own words (src/systems/survival/needs.js `BOON`'s numbers, and the hearth's).
pub fn boon_lines(id: &str) -> Vec<String> {
    let b: &[(&str, i64)] = match id {
        "hearth" => return vec!["A lit fire close by gives back fatigue while you are awake.".into()],
        "meal" => return vec!["A hearty tavern meal: you stay fed and your thirst is held while it lasts.".into()],
        "fed" => &[("strength", 5), ("endurance", 5)],
        "quenched" => &[("agility", 5), ("speed", 5)],
        "rested" => &[("intelligence", 5), ("willpower", 5)],
        "thriving" => &[("luck", 5)],
        _ => return Vec::new(),
    };
    let said: Vec<String> =
        b.iter().map(|(k, n)| format!("{}{} {}", if *n > 0 { "+" } else { "" }, n, stat_word(k))).collect();
    vec![format!("{}.", said.join(", "))]
}

/// `needCostLine`: what every felt need takes from the attributes right now, or `None`.
pub fn need_cost_line(entries: &[Entry]) -> Option<String> {
    let e = entries.iter().find(|a| a.kind == "survival")?;
    let mods: Vec<String> = e
        .stat_mods
        .iter()
        .filter(|(_, n)| *n != 0)
        .map(|(k, n)| format!("{} {}{}", stat_word(k), if *n > 0 { "+" } else { "" }, n))
        .collect();
    (!mods.is_empty()).then(|| format!("Your needs now: {}.", mods.join(", ")))
}

/// A status widget tile (src/ui/hud/hudStatus.js `statusTiles`), as much as the tip reads.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Tile {
    pub key: String,
    pub kind: String,
    pub name: String,
    pub foot: Option<String>,
    pub bundle: Option<u32>,
    pub item: bool,
    pub endable: bool,
    pub recovering: bool,
    /// A set tile's family: "technique", "martial" or another.
    pub set: Option<String>,
    /// A made level's tile: its level.
    pub level: Option<String>,
}

/// What the tip reads from the rules: the zone, the mentor, a made level's law, the disease table, the set's tier.
pub trait TipWorld {
    /// In a settlement's streets (zoneSafe).
    fn zone_safe(&self) -> bool;
    /// The wild chip's title (`WILD_TEXT.chip` or `ZONE_SAFE_TEXT.chip`), its tip (`zoneWord('chipTip')`) and the
    /// line under it (`ZONE_SAFE_TEXT.enter` or `.rule`).
    fn zone_words(&self) -> (String, String, String);
    /// `mentorTipCard`: meta and lines.
    fn mentor_card(&self) -> (String, Vec<String>);
    /// `madeLevelRule(level, key)`.
    fn made_rule(&self, level: &str, key: &str) -> Option<String>;
    /// A disease's name and columns.
    fn disease(&self, id: i64) -> Option<(String, DiseaseCols)>;
    /// The regeneration is held here now (`regenHeldNow`).
    fn regen_held(&self) -> bool;
    /// A set power's tier in words (the HUD's, which knows the worn sets).
    fn set_line(&self, tile: &Tile) -> Option<String>;
    /// The right-click to end a spell, where it may be ended.
    fn end_hint(&self) -> Option<String>;
}

/// `MADE_LEVEL_PLACE`.
pub fn made_level_place(level: &str) -> Option<&'static str> {
    Some(match level {
        "court" => "The Burning Court",
        "hour" => "The Shattered Hour",
        "spire" => "The Spire",
        "ketch" => "The Sky-Ketch",
        _ => return None,
    })
}

/// src/combat/pvpPotions.js `PVP_POTION_MS`, src/net/superDungeon/sdLaw.js `SD_REZ_MS`, src/systems/superDungeon/sdSlots.js `SD_REZ_PAGE_SLACK_MS`, src/net/eliteGates/egBrain.js `EG_DOWN_MS`.
pub const PVP_POTION_MS: f64 = 15_000.0;
pub const SD_REZ_MS: f64 = 70_000.0;
pub const SD_REZ_PAGE_SLACK_MS: f64 = 10_000.0;
pub const EG_DOWN_MS: f64 = 60_000.0;

/// `madeRulesLines`: every rule a made level holds, in the law's order.
pub fn made_rules_lines(w: &dyn TipWorld, level: &str) -> Vec<String> {
    if made_level_place(level).is_none() {
        return Vec::new();
    }
    let r = |k: &str| w.made_rule(level, k);
    let is = |k: &str, v: &str| r(k).as_deref() == Some(v);
    let mut out: Vec<String> = Vec::new();
    if is("regen", "held") {
        out.push(format!(
            "Regeneration heals at half strength, and not at all for {} seconds after you are hurt.",
            REGEN_HELD_HURT_MS / 1000.0
        ));
    }
    if is("save", "refused") && is("rest", "refused") {
        out.push("No saving and no resting.".into());
    }
    if is("automap", "off") {
        out.push("No map.".into());
    }
    if is("mark", "refused") {
        out.push(
            if is("recall", "refused") { "Mark and Recall do not work here." } else { "Mark does not work here." }
                .into(),
        );
    }
    if is("portalStone", "refused") {
        out.push("No Portal Stone.".into());
    }
    if is("companions", "out") {
        out.push("Companions wait outside.".into());
    }
    if is("potions", "timed") {
        out.push(format!("Each kind of potion waits {} seconds after the last one.", PVP_POTION_MS / 1000.0));
    }
    if is("levitate", "banned") {
        out.push(if is("slowfall", "banned") { "No Levitate and no Slowfall." } else { "No Levitate." }.into());
    }
    if is("techFlight", "refused") {
        out.push("A weapon technique cannot carry you over a gap.".into());
    }
    if is("runLeap", "refused") {
        out.push("No running leap: every gap is a plain jump.".into());
    }
    if is("avoidDeath", "refused") {
        out.push("Stendarr's mercy does not reach here.".into());
    }
    if is("unstuck", "refused") {
        out.push("No /unstuck.".into());
    }
    if is("unstuck", "wayHome") {
        out.push("/unstuck takes you out by the way home.".into());
    }
    match r("death").as_deref() {
        Some("castOut") => out.push("A death casts you out before the gate.".into()),
        Some("final") => out.push(format!(
            "A death is final for this Abyss Dungeon - unless a party member raises you within {} seconds.",
            (SD_REZ_MS - SD_REZ_PAGE_SLACK_MS) / 1000.0
        )),
        Some("fall") => out.push(format!(
            "A death lays you down for {} seconds: a party member can raise you there. Past it, you fall.",
            EG_DOWN_MS / 1000.0
        )),
        _ => {}
    }
    if is("deathPenalty", "none") {
        out.push("A death costs you no gold.".into());
    }
    out
}

/// `madeRulesTile`: the made level's tile name and the regeneration's pause at its foot.
pub fn made_rules_tile(level: &str, paused_ms: f64) -> Option<(String, Option<String>)> {
    let name = made_level_place(level)?;
    Some((name.to_string(), (paused_ms > 0.0).then(|| format!("{}s", (paused_ms / 1000.0).ceil()))))
}

/// `statusTip`: the tip for one tile.
pub fn status_tip(tile: &Tile, entries: &[Entry], w: &dyn TipWorld) -> HudTip {
    let meta = tip_kind_word(&tile.kind).to_string();
    let mut lines: Vec<String> = Vec::new();
    let title = tile.name.clone();
    let tip =
        |title: String, meta: String, lines: Vec<String>, foot: Option<String>| HudTip { title, meta, lines, foot };
    let key = tile.key.as_str();
    if key == "more" {
        return tip(
            title,
            meta,
            vec!["Not every effect fits on the screen. Make room or open your character sheet to see them all.".into()],
            None,
        );
    }
    if key == "wild" {
        let (chip, chip_tip, rule) = w.zone_words();
        return tip(
            chip,
            "Zone".into(),
            vec![tile.name.clone(), chip_tip, rule],
            tile.foot.as_ref().map(|f| format!("Ring {f}")),
        );
    }
    if key == "mentor" {
        let (m, l) = w.mentor_card();
        return tip(title, m, l, tile.foot.clone());
    }
    if key == "rules" {
        let level = tile.level.as_deref().unwrap_or("");
        return tip(
            title,
            "Event rules".into(),
            made_rules_lines(w, level),
            tile.foot.as_ref().map(|f| format!("Regeneration resumes in {f}")),
        );
    }
    if key == "rested" {
        lines.push("You have slept through a night. This is how long until another night of sleep counts.".into());
        return tip(title, meta, lines, tile.foot.as_ref().map(|f| format!("{f} left")));
    }
    if key == "poison" {
        return tip(
            title,
            meta,
            vec![
                "Poison is in your blood and works on you over time.".into(),
                "A Cure Poison spell or potion stops it.".into(),
            ],
            None,
        );
    }
    if key == "bleed" {
        return tip(
            title,
            meta,
            vec!["An open wound: you lose health with each tick.".into()],
            tile.foot.as_ref().map(|f| format!("{f} ticks left")),
        );
    }
    if let Some(id) = key.strip_prefix("disease:") {
        let found = id.parse::<i64>().ok().and_then(|i| w.disease(i));
        let (name, cols) = found.map_or((title.clone(), None), |(n, c)| (n, Some(c)));
        return tip(name, "Disease".into(), cols.map_or(Vec::new(), |c| disease_lines(&c)), None);
    }
    if let Some(k) = key.strip_prefix("need:") {
        if let Some(b) = k.strip_prefix("boon:") {
            return tip(title, "Boon".into(), boon_lines(b), tile.foot.as_ref().map(|f| format!("{f} left")));
        }
        lines.extend(need_line(k));
        lines.push(if tile.kind == "danger" { "It costs you." } else { "No cost to you yet." }.into());
        lines.extend(need_cost_line(entries));
        let foot = tile.foot.as_ref().filter(|f| f.contains('/')).map(|f| format!("Stage {f}"));
        return tip(title, meta, lines, foot);
    }
    if key.starts_with("set:") {
        lines.extend(w.set_line(tile));
        lines.push(if tile.recovering { "Recovering." } else { "Active." }.into());
        let meta = match tile.set.as_deref() {
            Some("technique") => "Weapon technique".into(),
            Some("martial") => "Specialization".into(),
            _ => meta,
        };
        let foot = tile.foot.as_ref().map(|f| if tile.recovering { format!("Ready in {f}") } else { f.clone() });
        return tip(title, meta, lines, foot);
    }
    if key.starts_with("spell") {
        lines.extend(spell_tip_lines(entries, tile.bundle, w.regen_held()));
        if lines.is_empty() {
            lines.push(if tile.kind == "buff" { "A spell on you." } else { "A spell cast on you." }.into());
        }
        let foot = if tile.item {
            Some("Lasts while you wear the item.".to_string())
        } else {
            tile.foot.as_ref().map(|f| format!("{f} {} left", if f == "1" { "round" } else { "rounds" }))
        };
        if tile.endable {
            lines.extend(w.end_hint());
        }
        return tip(title, meta, lines, foot);
    }
    tip(title, meta, lines, tile.foot.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    struct W;
    impl TipWorld for W {
        fn zone_safe(&self) -> bool {
            false
        }
        fn zone_words(&self) -> (String, String, String) {
            ("Wild".into(), "tip".into(), "rule".into())
        }
        fn mentor_card(&self) -> (String, Vec<String>) {
            ("Mentor".into(), vec![])
        }
        fn made_rule(&self, _: &str, k: &str) -> Option<String> {
            match k {
                "regen" => Some("held".into()),
                "mark" | "recall" => Some("refused".into()),
                "death" => Some("final".into()),
                _ => None,
            }
        }
        fn disease(&self, _: i64) -> Option<(String, DiseaseCols)> {
            Some((
                "Witches' Pox".into(),
                DiseaseCols {
                    stats: [true, false, false, true, false, false, false, false],
                    pools: [true, false, false],
                },
            ))
        }
        fn regen_held(&self) -> bool {
            false
        }
        fn set_line(&self, _: &Tile) -> Option<String> {
            None
        }
        fn end_hint(&self) -> Option<String> {
            Some("Right-click to end this spell".into())
        }
    }

    #[test]
    fn words_as_the_js_says_them() {
        assert_eq!(kind_said("waterWalkingSilent").as_deref(), Some("Water walking silent."));
        let e = Entry {
            kind: "fortifyAttribute".into(),
            bundle: Some(4),
            stat: Some("luck".into()),
            magnitude: Some(10.0),
            ..Entry::default()
        };
        let dup = Entry {
            kind: "fortifyAttribute".into(),
            bundle: Some(4),
            stat: Some("luck".into()),
            magnitude: Some(10.0),
            ..Entry::default()
        };
        assert_eq!(spell_tip_lines(&[e, dup], Some(4), false), ["Raises Luck by 10."]);
        assert_eq!(boon_lines("fed"), ["+5 Strength, +5 Endurance."]);
    }

    #[test]
    fn a_disease_and_a_made_level() {
        let t = status_tip(&Tile { key: "disease:3".into(), ..Tile::default() }, &[], &W);
        assert_eq!(t.title, "Witches' Pox");
        assert_eq!(t.lines[0], "Each day it wears down your Strength, Agility and health.");
        let lines = made_rules_lines(&W, "hour");
        assert_eq!(lines[0], "Regeneration heals at half strength, and not at all for 5 seconds after you are hurt.");
        assert_eq!(lines[1], "Mark and Recall do not work here.");
        assert_eq!(
            lines[2],
            "A death is final for this Abyss Dungeon - unless a party member raises you within 60 seconds."
        );
    }

    #[test]
    fn the_card_goes_above_else_below() {
        assert_eq!(hud_tip_place([100.0, 300.0, 40.0, 40.0], (260.0, 100.0), (960.0, 600.0)), (8.0, 192.0));
        assert_eq!(hud_tip_place([500.0, 20.0, 40.0, 40.0], (260.0, 100.0), (960.0, 600.0)), (390.0, 68.0));
    }
}
