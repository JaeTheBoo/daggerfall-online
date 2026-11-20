//! The mints the spoils share: the Aetheric set pieces (`src/systems/aetheric.js`), the Gilded pieces (`src/systems/gilded.js`), the bosses'
//! cards (`src/systems/bossCards.js`, `src/systems/iliac/iliacItems.js mintIliacCard`), the world's and the bosses' gems (`src/systems/gems.js`), the guns and
//! their pellets (`src/systems/thunderlock.js`, `src/systems/pistolet.js`) and the Starfall Glass (`src/systems/starfall/starglass.js`).
//!
//! The records, cards and lords' arms are `data/spoils.json`, the conformance fixture's dump of the JS tables.

use std::collections::HashMap;
use std::sync::OnceLock;

use dfo_items::weapons::{PELLET_TEMPLATE, PISTOLET_TEMPLATE, THUNDERLOCK_TEMPLATE};
use dfo_items::Item;
use serde::Deserialize;
use serde_json::{Map, Value};

use super::{item_of, n, Mint};
use crate::gems::{gem_id, gem_template_of, GEM_GRADES, GEM_IDS};
use crate::generate::Gen;
use crate::rarity::affix::valid_affix;
use crate::rarity::{luck_mult, source_mult};
use crate::shared::js;

/// The embedded copy of the fixture's table.
pub const SPOILS_JSON: &str = include_str!("../../data/spoils.json");

/// An Aetheric or Gilded record as it mints: its make is already the material's id.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Record {
    pub id: String,
    pub name: String,
    pub group: String,
    pub template_index: i64,
    #[serde(default)]
    pub set: Option<String>,
    pub material: f64,
    #[serde(default)]
    pub power: Option<Value>,
    pub affixes: Vec<Value>,
}

/// The Gilded records the spoils roll.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct GildedSet {
    pub dragonfire: Record,
    pub hourlock: Record,
    pub sovereign: Record,
    pub echo: Record,
    pub word: Record,
}

/// A boss's card: its catalog id (none for a kind with no card), its chance per mille and its worth (none for an id
/// the catalog does not know).
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Card {
    pub id: Option<String>,
    pub per_mille: f64,
    pub worth: Option<f64>,
}

/// A Battlespire lord's named piece: its name and its weapon template.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct LordArm {
    pub name: String,
    pub template: i64,
}

/// The tables.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SpoilsData {
    pub regalia: Vec<Record>,
    /// Each raiding party's set, keyed by the party's number.
    pub raid: HashMap<String, Vec<Record>>,
    pub serpent: Vec<Record>,
    pub numidium: Vec<Record>,
    pub panoply: Vec<Record>,
    pub starspun: Vec<Record>,
    pub eltheric: Vec<Record>,
    pub gilded: GildedSet,
    pub cards: HashMap<String, Card>,
    pub lord_arms: HashMap<String, LordArm>,
}

impl SpoilsData {
    /// The embedded tables, read once.
    pub fn get() -> &'static SpoilsData {
        static DATA: OnceLock<SpoilsData> = OnceLock::new();
        DATA.get_or_init(|| serde_json::from_str(SPOILS_JSON).unwrap_or_else(|e| panic!("data/spoils.json: {e}")))
    }
}

/// What an Aetheric piece adds to its price.
pub const AETHERIC_WORTH: f64 = 2500.0;
/// What a Gilded piece adds to its price.
pub const GILDED_WORTH: f64 = 12500.0;
pub const REGALIA_CHANCE: f64 = 1.0 / 6.0;
pub const RAID_SET_CHANCE: f64 = 1.0 / 4.0;
pub const SERPENT_SET_CHANCE: f64 = RAID_SET_CHANCE;
pub const NUMIDIUM_SET_CHANCE: f64 = 1.0 / 3.0;
pub const STARSPUN_SET_CHANCE: f64 = RAID_SET_CHANCE;
pub const GILDED_CHANCE: f64 = 1.0 / 100.0;
pub const GATE_GILDED_CHANCE: f64 = 1.0 / 250.0;
pub const SERPENT_GILDED_CHANCE: f64 = 1.0 / 250.0;
pub const KETCH_GILDED_CHANCE: f64 = 1.0 / 100.0;
/// The Iliac card's template.
pub const ILIAC_CARD_TEMPLATE: i64 = 581;
/// The Starfall Glass's template.
pub const STARGLASS_TEMPLATE: i64 = 576;

/// A record's lines that are lines, each a copy.
fn lines_of(r: &Record) -> Vec<Value> {
    r.affixes.iter().filter(|a| valid_affix(a)).cloned().collect()
}

fn worth_of(gen: &Gen, item: &Item, lines: &[Value]) -> f64 {
    let refs: Vec<&Value> = lines.iter().collect();
    gen.rules.item_base_value(item) + dfo_items::rarity::affixes_worth(&refs, &Item::default())
}

/// `mintAetheric(r, { party })`: the record minted, known, its set's sigil fresh (a weapon's with its blow), priced.
pub fn mint_aetheric(m: Mint, r: &Record, party: f64) -> Item {
    let mut item = if r.group == "Weapons" {
        m.gen.create_weapon(r.template_index, r.material, &mut || 0.0)
    } else {
        m.minted(&item_of(&[
            ("group", "Armor".into()),
            ("templateIndex", n(r.template_index as f64)),
            ("material", n(r.material)),
            ("flags", n(0.0)),
        ]))
    };
    let lines = lines_of(r);
    item.set("name", Value::String(r.name.clone()));
    item.set("rarity", "aetheric".into());
    item.set("aetheric", Value::String(r.id.clone()));
    item.set("affixes", Value::Array(lines.clone()));
    item.set("isIdentified", Value::Bool(true));
    let mut sigil = Map::new();
    if r.group == "Weapons" {
        if let Some(p) = &r.power {
            sigil.insert("power".into(), p.clone());
        }
    }
    if let Some(s) = &r.set {
        sigil.insert("set".into(), Value::String(s.clone()));
    }
    sigil.insert("party".into(), n(party));
    sigil.insert("xp".into(), n(0.0));
    item.set("sigil", Value::Object(sigil));
    let value = worth_of(m.gen, &item, &lines) + AETHERIC_WORTH;
    item.set_num("value", value);
    item
}

/// One record of a set, the next draw choosing which.
fn pick_record<'r>(recs: &'r [Record], rolls: &mut dyn FnMut() -> f64) -> Option<&'r Record> {
    let len = recs.len();
    let i = js::min(len as f64 - 1.0, (rolls() * len as f64).floor());
    recs.get(i as usize)
}

/// A set's roll: one draw for the chance (none for `None`), one more for which piece when it drops.
fn roll_set(m: Mint, recs: &[Record], chance: Option<f64>, rolls: &mut dyn FnMut() -> f64) -> Option<Item> {
    if let Some(c) = chance {
        if !(rolls() < c) {
            return None;
        }
    }
    pick_record(recs, rolls).map(|r| mint_aetheric(m, r, 1.0))
}

/// `rollRegalia(rolls)`: a piece of Ruhn's Regalia a sixth of the time.
pub fn roll_regalia(m: Mint, rolls: &mut dyn FnMut() -> f64) -> Option<Item> {
    roll_set(m, &SpoilsData::get().regalia, Some(REGALIA_CHANCE), rolls)
}

/// `raidSetPieces(party)`: the records of a raiding party's set (none for no such party).
pub fn raid_set_pieces(party: Option<f64>) -> &'static [Record] {
    party.and_then(|p| SpoilsData::get().raid.get(&js::number_to_string(p))).map_or(&[], Vec::as_slice)
}

/// `rollRaidSetPiece(party, rolls)`: no draw at all for no such party.
pub fn roll_raid_set_piece(m: Mint, party: Option<f64>, rolls: &mut dyn FnMut() -> f64) -> Option<Item> {
    let recs = raid_set_pieces(party);
    if recs.is_empty() {
        return None;
    }
    roll_set(m, recs, Some(RAID_SET_CHANCE), rolls)
}

/// `rollSerpentSetPiece(rolls)`.
pub fn roll_serpent_set_piece(m: Mint, rolls: &mut dyn FnMut() -> f64) -> Option<Item> {
    roll_set(m, &SpoilsData::get().serpent, Some(SERPENT_SET_CHANCE), rolls)
}

/// `rollNumidiumPiece(rolls)`.
pub fn roll_numidium_piece(m: Mint, rolls: &mut dyn FnMut() -> f64) -> Option<Item> {
    roll_set(m, &SpoilsData::get().numidium, Some(NUMIDIUM_SET_CHANCE), rolls)
}

/// `rollStarspunPiece(rolls, always)`: `always` (the Heart-Star's) takes no chance.
pub fn roll_starspun_piece(m: Mint, always: bool, rolls: &mut dyn FnMut() -> f64) -> Option<Item> {
    roll_set(m, &SpoilsData::get().starspun, (!always).then_some(STARSPUN_SET_CHANCE), rolls)
}

/// `rollElthericPiece(rolls, chance)`: none for a share of 0, no chance taken for a share of 1 or more.
pub fn roll_eltheric_piece(m: Mint, chance: f64, rolls: &mut dyn FnMut() -> f64) -> Option<Item> {
    if !(chance > 0.0) || (chance < 1.0 && !(rolls() < chance)) {
        return None;
    }
    roll_set(m, &SpoilsData::get().eltheric, None, rolls)
}

/// `mintPanoplyPiece(rolls)`: one of the Panoply's pieces at even odds, off one draw.
pub fn mint_panoply_piece(m: Mint, rolls: &mut dyn FnMut() -> f64) -> Option<Item> {
    let recs = &SpoilsData::get().panoply;
    let len = recs.len() as f64;
    let f = (rolls() * len).floor();
    let i = js::max(0.0, js::min(len - 1.0, if f.is_nan() || f == 0.0 { 0.0 } else { f }));
    recs.get(i as usize).map(|r| mint_aetheric(m, r, 1.0))
}

/// `createThunderlock({ material, condition })`.
pub fn create_thunderlock(m: Mint, material: f64, condition: Option<f64>) -> Item {
    gun(m, THUNDERLOCK_TEMPLATE, material, condition)
}

/// `createPistolet({ material, condition })`.
pub fn create_pistolet(m: Mint, material: f64, condition: Option<f64>) -> Item {
    gun(m, PISTOLET_TEMPLATE, material, condition)
}

fn gun(m: Mint, template: i64, material: f64, condition: Option<f64>) -> Item {
    let mut it = m.minted(&item_of(&[
        ("group", "Weapons".into()),
        ("templateIndex", n(template as f64)),
        ("material", n(material)),
        ("flags", n(0.0)),
        ("variant", n(0.0)),
        ("message", n(0.0)),
        ("stackCount", n(1.0)),
    ]));
    if let Some(c) = condition {
        let max = it.get("maxCondition").filter(|v| !v.is_null()).map_or(c, |v| js::to_number(Some(v)));
        it.set("currentCondition", n(js::max(0.0, js::min(max, c))));
    }
    it
}

/// `createPellets(n)`: one stack of at least one.
pub fn create_pellets(gen: &Gen, count: f64) -> Item {
    let count = 1f64.max(f64::from(js::to_int32(count)));
    let mut it = gen.set_item_fields(&item_of(&[
        ("group", "Weapons".into()),
        ("templateIndex", n(PELLET_TEMPLATE as f64)),
        ("material", n(0.0)),
        ("flags", n(0.0)),
        ("variant", n(0.0)),
        ("message", n(0.0)),
        ("stackCount", n(count)),
    ]));
    gen.rules.mint_condition(&mut it);
    it
}

/// `Math.max(1, Math.trunc(Number(n) || 1))`: a stack's count.
pub fn stack_count(count: f64) -> f64 {
    let c = if count.is_nan() || count == 0.0 { 1.0 } else { count };
    js::max(1.0, c.trunc())
}

/// A stack of `count` of a template's row.
pub fn stack_of(m: Mint, group: &str, template: i64, count: f64) -> Item {
    let mut it = m.minted(&item_of(&[("group", group.into()), ("templateIndex", n(template as f64))]));
    it.set("stackCount", n(stack_count(count)));
    it
}

/// `starglass(n)`: Starfall Glass, one stack.
pub fn starglass(m: Mint, count: f64) -> Item {
    stack_of(m, "UselessItems2", STARGLASS_TEMPLATE, count)
}

/// `mintGilded(r)`: the record's own gun or DFU weapon, named, known, priced.
pub fn mint_gilded(m: Mint, r: &Record) -> Item {
    let mut item = match r.template_index {
        THUNDERLOCK_TEMPLATE => create_thunderlock(m, r.material, None),
        PISTOLET_TEMPLATE => create_pistolet(m, r.material, None),
        t => m.gen.create_weapon(t, r.material, &mut || 0.0),
    };
    let lines = lines_of(r);
    item.set("name", Value::String(r.name.clone()));
    item.set("rarity", "gilded".into());
    item.set("gilded", Value::String(r.id.clone()));
    item.set("affixes", Value::Array(lines.clone()));
    item.set("isIdentified", Value::Bool(true));
    let value = worth_of(m.gen, &item, &lines) + GILDED_WORTH;
    item.set_num("value", value);
    item
}

fn roll_gilded(m: Mint, chance: f64, r: &Record, rolls: &mut dyn FnMut() -> f64) -> Option<Item> {
    (rolls() < chance).then(|| mint_gilded(m, r))
}

/// `rollHourlock(rolls)`: one draw, always.
pub fn roll_hourlock(m: Mint, rolls: &mut dyn FnMut() -> f64) -> Option<Item> {
    roll_gilded(m, GILDED_CHANCE, &SpoilsData::get().gilded.hourlock, rolls)
}

/// `rollDragonfireOath(rolls)`: one draw, always.
pub fn roll_dragonfire_oath(m: Mint, rolls: &mut dyn FnMut() -> f64) -> Option<Item> {
    roll_gilded(m, GATE_GILDED_CHANCE, &SpoilsData::get().gilded.dragonfire, rolls)
}

/// `rollSunkenSovereign(rolls)`: one draw, always.
pub fn roll_sunken_sovereign(m: Mint, rolls: &mut dyn FnMut() -> f64) -> Option<Item> {
    roll_gilded(m, SERPENT_GILDED_CHANCE, &SpoilsData::get().gilded.sovereign, rolls)
}

/// `rollKetchGilded(rolls)`: Volendrung's Echo, then the Ketchmaster's Word; two draws, always.
pub fn roll_ketch_gilded(m: Mint, rolls: &mut dyn FnMut() -> f64) -> Vec<Item> {
    let g = &SpoilsData::get().gilded;
    let echo = roll_gilded(m, KETCH_GILDED_CHANCE, &g.echo, rolls);
    let word = roll_gilded(m, KETCH_GILDED_CHANCE, &g.word, rolls);
    echo.into_iter().chain(word).collect()
}

/// `mintIliacCard(id)` at a known worth: one card, one stack.
pub fn mint_card(m: Mint, id: &str, worth: f64) -> Item {
    let mut it =
        m.minted(&item_of(&[("group", "UselessItems2".into()), ("templateIndex", n(ILIAC_CARD_TEMPLATE as f64))]));
    it.set("card", Value::String(id.into()));
    it.set("stackCount", n(1.0));
    it.set("value", n(worth));
    it
}

/// `bossCardRoll(kind, rolls)`: one draw, always taken; the boss's card when it lands.
pub fn boss_card_roll(m: Mint, kind: &str, rolls: &mut dyn FnMut() -> f64) -> Option<Item> {
    let r = rolls();
    let card = SpoilsData::get().cards.get(kind)?;
    let id = card.id.as_deref().filter(|s| !s.is_empty())?;
    if !(r * 1000.0 < card.per_mille) {
        return None;
    }
    card.worth.map(|w| mint_card(m, id, w))
}

/// A source as the gem rolls read it.
#[derive(Clone, Debug, PartialEq)]
pub struct GemSource {
    pub kind: String,
    pub tier: f64,
    pub boss: bool,
    pub luck: f64,
}

impl Default for GemSource {
    fn default() -> Self {
        GemSource { kind: "corpse".into(), tier: 0.0, boss: false, luck: 50.0 }
    }
}

/// The world's chance at a gem, per mille: base, per tier and cap.
pub const GEM_FIND: (f64, f64, f64) = (10.0, 2.0, 50.0);
/// Each band's weights over the grades, from its tier on.
pub const GEM_GRADE_BANDS: [(i32, [f64; 5]); 5] = [
    (0, [70.0, 30.0, 0.0, 0.0, 0.0]),
    (5, [30.0, 50.0, 20.0, 0.0, 0.0]),
    (10, [0.0, 30.0, 45.0, 25.0, 0.0]),
    (15, [0.0, 0.0, 35.0, 50.0, 15.0]),
    (20, [0.0, 0.0, 0.0, 60.0, 40.0]),
];
/// How much deeper a boss reads the bands.
pub const GEM_BOSS_TIERS: i32 = 4;

/// `mintGem(id)`: a gem on its row; none for no gem.
pub fn mint_gem(gen: &Gen, id: &str) -> Option<Item> {
    let t = gem_template_of(id)?;
    let mut it = gen.set_item_fields(&item_of(&[("group", "Gems".into()), ("templateIndex", n(t as f64))]));
    gen.rules.mint_condition(&mut it);
    Some(it)
}

/// `gemFindChance(source)`: per mille; nothing with the ladder off (`on`).
pub fn gem_find_chance(on: bool, s: &GemSource) -> f64 {
    if !on {
        return 0.0;
    }
    let mult = if s.boss { source_mult("boss") } else { source_mult(&s.kind) };
    js::max(0.0, js::min(GEM_FIND.2, (GEM_FIND.0 + GEM_FIND.1 * js::max(0.0, s.tier)) * mult * luck_mult(s.luck)))
}

/// `gemGradeBand(source)`: the weights a source's tier reads.
pub fn gem_grade_band(tier: f64, boss: bool) -> [f64; 5] {
    let t = 0.max(js::to_int32(tier)).saturating_add(if boss { GEM_BOSS_TIERS } else { 0 });
    let mut band = GEM_GRADE_BANDS[0].1;
    for (from, w) in GEM_GRADE_BANDS {
        if t >= from {
            band = w;
        }
    }
    band
}

/// `rollGem(source, rolls)`: the grade by the band's weights, then the kind; two draws.
pub fn roll_gem(gen: &Gen, tier: f64, boss: bool, rolls: &mut dyn FnMut() -> f64) -> Option<Item> {
    let weights = gem_grade_band(tier, boss);
    let total: f64 = weights.iter().sum();
    let mut r = rolls() * total;
    let mut g = 0;
    while g < weights.len() - 1 && r >= weights[g] {
        r -= weights[g];
        g += 1;
    }
    let k = js::min(GEM_IDS.len() as f64 - 1.0, (rolls() * GEM_IDS.len() as f64).floor()) as usize;
    mint_gem(gen, &gem_id(GEM_IDS[k], GEM_GRADES[g]))
}

/// `rollGemFind(source, rolls)`: one draw for the chance, two more when it lands.
pub fn roll_gem_find(gen: &Gen, on: bool, s: &GemSource, rolls: &mut dyn FnMut() -> f64) -> Vec<Item> {
    let chance = gem_find_chance(on, s);
    if !(chance > 0.0) || !(rolls() * 1000.0 < chance) {
        return Vec::new();
    }
    roll_gem(gen, s.tier, s.boss, rolls).into_iter().collect()
}

/// `registerGemFind(rollGemFind)`: the world's gem find as the ladder's door calls it, for a ladder at `on`.
pub fn gem_find(gen: &Gen, on: bool) -> crate::rarity::GemFind<'_> {
    Box::new(move |s: &crate::rarity::Source, luck: f64, rolls: &mut dyn FnMut() -> f64| {
        let g = GemSource { kind: s.kind.clone(), tier: s.tier, boss: s.boss, luck };
        roll_gem_find(gen, on, &g, rolls)
    })
}

/// `BOSS_GEMS[boss]`: how many gems a boss's spoils carry.
pub fn boss_gem_count(boss: &str) -> usize {
    match boss {
        "gate" | "serpent" => 1,
        "abyss" => 2,
        _ => 0,
    }
}
/// The bosses' gems' source: the ladder's top tier, a boss.
pub const BOSS_GEM_TIER: f64 = 21.0;

/// `bossGems(boss, rolls)`: none with the ladder off; else each at a boss's grade, two draws a gem.
pub fn boss_gems(m: Mint, boss: &str, rolls: &mut dyn FnMut() -> f64) -> Vec<Item> {
    if !m.ladder.on {
        return Vec::new();
    }
    (0..boss_gem_count(boss)).filter_map(|_| roll_gem(m.gen, BOSS_GEM_TIER, true, rolls)).collect()
}
