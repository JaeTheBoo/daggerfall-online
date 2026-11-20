//! The quest resources (`src/systems/quest/{clock,item,person,foe,place,questResource}.js`): the names a script's
//! QBN section declares and the state the actions move on them.
//!
//! The parse here is the script's half. The world's half - which NPC a Person is, which town a Place is, what item an
//! Item is - is bound by the host (the server's answer online) through the public fields; with none bound the quest
//! runs as the JS engine's headless run does.

use regex::Captures;

use crate::regexes::{compile, match_first};
use crate::table::QuestTables;
use crate::text::{custom_parse_int, err, parse_int, QResult, Symbol};
use crate::{Dice, World};

/// A resource and the state every kind shares.
#[derive(Clone, Debug, PartialEq)]
pub struct Resource {
    /// The resource's name in the script.
    pub symbol: Symbol,
    /// The `anyInfo` message (talk about this resource), or -1.
    pub info_message_id: i32,
    /// The `used` message (an item used), or -1.
    pub used_message_id: i32,
    /// The `rumors` message, or -1.
    pub rumors_message_id: i32,
    /// Hidden by `hide npc` / `remove foe`.
    pub hidden: bool,
    /// Clicked this quest tick (the click lives one tick unless an action takes it).
    pub player_clicked: bool,
    /// What kind of resource, with its own state.
    pub kind: ResourceKind,
}

/// The five kinds of resource.
#[derive(Clone, Debug, PartialEq)]
pub enum ResourceKind {
    /// A countdown.
    Clock(Clock),
    /// A quest item.
    Item(Item),
    /// An NPC.
    Person(Person),
    /// A monster or enemy (one resource, many spawned instances).
    Foe(Foe),
    /// A site in the world.
    Place(Place),
}

/// A countdown (`clock.js`). Times are game seconds.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Clock {
    /// The script's flag bits (16: a travel clock).
    pub flag: i32,
    /// `range a b`'s first number.
    pub min_range: i32,
    /// `range a b`'s second number.
    pub max_range: i32,
    /// The length the clock was set to.
    pub starting_seconds: i64,
    /// What is left.
    pub remaining_seconds: i64,
    /// Running.
    pub enabled: bool,
    /// Ran out (and started its task).
    pub finished: bool,
    /// Its length waits on a travel time the world has not given.
    pub travel_pending: bool,
    /// `Clock _x_ 00:00`: "at once", never a deadline.
    pub declared_at_once: bool,
    /// Started after the quest was already a success.
    pub started_after_success: bool,
    /// Armed by its trip (flag 16, or the flag-1 hack).
    pub travel_arm: bool,
    /// The world seconds at the last tick.
    pub last_sample: i64,
    /// The session's raised seconds at the last tick, where the host counts them.
    pub last_raised: Option<f64>,
}

/// A quest item (`item.js`). The item itself (its look, its worth) is the item system's; the quest keeps its words.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Item {
    /// The item name the script used (`letter`, `gold`), or empty.
    pub item_name: String,
    /// The made item's name, once the item system made it (a talk topic names it).
    pub display_name: String,
    /// `item class N`, or -1.
    pub item_class: i32,
    /// `subclass N`, or -1.
    pub item_sub_class: i32,
    /// `template N`, or -1.
    pub item_template: i32,
    /// `artifact`.
    pub artifact: bool,
    /// `key N`, or -1.
    pub item_key: i32,
    /// A gold reward.
    pub is_gold: bool,
    /// `range a to b`'s numbers, or -1.
    pub range_low: i32,
    /// See `range_low`.
    pub range_high: i32,
    /// The gold pieces a gold reward holds (CLIENT-DECIDES: rolled at the parse, item.js `_createGold`).
    pub gold: Option<i32>,
    /// The item is tied to the quest (taken from the player when the quest ends); the template form is not.
    pub quest_linked: bool,
    /// `make _x_ permanent` ran.
    pub made_permanent: bool,
    /// An action watches for its use or its drop.
    pub action_watching: bool,
    /// The player used it from the pack.
    pub use_clicked: bool,
    /// The player dropped it.
    pub player_dropped: bool,
    /// It may be dropped here (`dropped _x_ at _place_`).
    pub allow_drop: bool,
    /// Its gold has been paid once.
    pub gold_paid: bool,
    /// The item the world made for it, `None` for gold or where the world makes no items.
    pub minted: Option<crate::MintedItem>,
    /// The item as a save writes it (`daggerfallUnityItem`): the world's for a minted item, the gold stack for gold.
    pub data: Option<serde_json::Value>,
}

/// An NPC (`person.js`). Who the NPC is (name, faction, home) is the world's to bind.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Person {
    /// `named X`.
    pub individual_name: String,
    /// `faction X`.
    pub faction_name: String,
    /// `factionType X`.
    pub faction_type_name: String,
    /// `group X` (Questor, Spellcaster ...).
    pub group_name: String,
    /// `male` / `female`, or empty.
    pub gender_name: String,
    /// `local` / `remote`, or empty.
    pub scope_name: String,
    /// `atHome`.
    pub at_home: bool,
    /// `face N`, or -1.
    pub face_index: i32,
    /// A questor of the quest.
    pub is_questor: bool,
    /// `mute npc`: clicks are refused.
    pub muted: bool,
    /// `destroy npc`.
    pub destroyed: bool,
    /// The NPC's faction id, once the world bound the NPC.
    pub faction_id: Option<i32>,
    /// A named NPC of the world.
    pub is_individual: bool,
    /// A named NPC who stays at home.
    pub individual_at_home: bool,
    /// The NPC's name, once bound.
    pub display_name: String,
    /// The Place it stands at.
    pub assigned_place: Option<Symbol>,
    /// Its home Place, once bound.
    pub home_place: Option<Symbol>,
    /// Placed at home by `create npc`.
    pub assigned_to_home: bool,
    /// The faction record the binding read (`factionData`), `None` while unbound.
    pub faction: Option<crate::bind::Faction>,
    /// The Quests-Factions key it was bound by, or empty.
    pub faction_table_key: String,
    /// Its race (a `RACES` value), -1 for none.
    pub race: i32,
    /// Its race as FACTION.TXT numbers it, -1 for none.
    pub faction_race: i32,
    /// The name bank of the region it was bound in.
    pub name_bank: Option<i32>,
    /// 0 male, 1 female.
    pub gender: i32,
    /// The seed its name was drawn from, -1 before.
    pub name_seed: i64,
    /// The clicked NPC a questor is (`questorData`); zeros for anyone else.
    pub questor_data: crate::bind::NpcData,
    /// Talk revealed it (`discoveredThroughTalkManager`).
    pub discovered_through_talk: bool,
}

/// A spell queued on a Foe: a classic spell id, or a custom spell's key.
#[derive(Clone, Debug, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QueuedSpell {
    /// The classic spell id (Quests-Spells), 0 for a custom spell or a name the table lacks.
    pub classic_id: i32,
    /// A custom spell's key, or empty.
    pub custom_key: String,
}

/// A foe (`foe.js`): one resource, `spawn_count` instances.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Foe {
    /// The foe name the script used (Quests-Foes).
    pub foe_name: String,
    /// Its monster id.
    pub foe_type: i32,
    /// How many stand per wave (1..8).
    pub spawn_count: i32,
    /// Hurt this wave.
    pub injured: bool,
    /// `restrain foe`.
    pub restrained: bool,
    /// Kills counted.
    pub kill_count: i32,
    /// `kill foe`: every instance dies.
    pub death_trigger: bool,
    /// Spells to cast on each instance.
    pub spell_queue: Vec<QueuedSpell>,
    /// Items each instance carries (`give item _x_ to _foe_`).
    pub item_queue: Vec<Symbol>,
    /// Items a restored save queued: copies, written before `item_queue`'s.
    pub item_queue_saved: Vec<serde_json::Value>,
    /// Its type's name (`_foe_`), once a world named it.
    pub type_name: String,
    /// Its own name (`=foe_`): a monster's drawn name, a humanoid's person name.
    pub display_name: String,
    /// 0 male, 1 female (a humanoid's draw; monsters are male).
    pub humanoid_gender: i32,
    /// A party member's kills an envelope brought, not yet credited, by whose envelope (`learnedKills`).
    pub learned_kills: Vec<(String, i32)>,
}

/// Where a Place may be.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scope {
    /// Made where the player stands (a questor's hall), not declared.
    None,
    /// In the player's town.
    Local,
    /// Elsewhere in the region.
    Remote,
    /// A fixed site of the world.
    Fixed,
}

/// A quest site's marker; its targets live in the quest's marker lists (C#'s markers are structs whose list is
/// shared by copies, which the handle keeps).
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Marker {
    /// The handle of the list of resources assigned to it (`Quest::marker_targets`), if it has one.
    pub targets: Option<usize>,
    /// Where it stands in its interior or dungeon block (`flatPosition`, scene units).
    pub pos: [f64; 3],
    /// A dungeon marker's block X.
    pub dungeon_x: i32,
    /// A dungeon marker's block Z.
    pub dungeon_z: i32,
    /// A dungeon marker's classic identity (block position + object position), 0 in a building.
    pub marker_id: i64,
    /// The marker as the JS wrote it (a restored save's): its fields other than the targets are written back as read.
    pub raw: Option<Box<serde_json::Map<String, serde_json::Value>>>,
}

/// The world's answer to where a Place is (`siteDetails`).
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Site {
    /// 1 town, 2 dungeon, 3 building.
    pub site_type: i32,
    /// The location's map id.
    pub map_id: i64,
    /// The building's key, or 0.
    pub building_key: i64,
    /// The magic number index, or 0.
    pub magic_number_index: i64,
    /// The building's name, if the world gave one.
    pub building_name: Option<String>,
    /// The spawn markers.
    pub spawn_markers: Vec<Marker>,
    /// The item markers.
    pub item_markers: Vec<Marker>,
    /// The marker last chosen.
    pub selected: Marker,
    /// The location's id (`locationId`), where it has an exterior record.
    pub location_id: Option<i64>,
    /// The location's region.
    pub region_index: i32,
    /// The region's name, as the site keeps it.
    pub region_name: String,
    /// The location's name.
    pub location_name: String,
    /// A site past the Iliac Bay keeps its own map pixel (`worldPixel`).
    pub world_pixel: Option<(f64, f64)>,
    /// Taken in another town or slice than the one asked (`nearSite`).
    pub near_site: bool,
    /// The town layout a building site was chosen in, where it is not the classic one.
    pub layout: Option<String>,
    /// The player has stood inside it (`reached`): it is never chosen again.
    pub reached: bool,
    /// The site as the JS wrote it (a restored save's or a host's): its fields this crate does not model are written
    /// back as read.
    pub raw: Option<serde_json::Map<String, serde_json::Value>>,
}

/// A site (`place.js`). The site itself is the world's to bind (`site`).
#[derive(Clone, Debug, PartialEq)]
pub struct Place {
    /// Local, remote or fixed.
    pub scope: Scope,
    /// The Quests-Places name.
    pub name: String,
    /// The table's three numbers.
    pub p1: i64,
    /// See `p1`.
    pub p2: i64,
    /// See `p1`.
    pub p3: i64,
    /// Where it is, once the world said.
    pub site: Option<Site>,
}

impl Resource {
    /// The Clock, if this is one.
    pub fn clock(&self) -> Option<&Clock> {
        match &self.kind {
            ResourceKind::Clock(c) => Some(c),
            _ => None,
        }
    }
    /// The Item, if this is one.
    pub fn item(&self) -> Option<&Item> {
        match &self.kind {
            ResourceKind::Item(i) => Some(i),
            _ => None,
        }
    }
    /// The Person, if this is one.
    pub fn person(&self) -> Option<&Person> {
        match &self.kind {
            ResourceKind::Person(p) => Some(p),
            _ => None,
        }
    }
    /// The Foe, if this is one.
    pub fn foe(&self) -> Option<&Foe> {
        match &self.kind {
            ResourceKind::Foe(f) => Some(f),
            _ => None,
        }
    }
    /// The Place, if this is one.
    pub fn place(&self) -> Option<&Place> {
        match &self.kind {
            ResourceKind::Place(p) => Some(p),
            _ => None,
        }
    }
    /// The Clock, mutably.
    pub fn clock_mut(&mut self) -> Option<&mut Clock> {
        match &mut self.kind {
            ResourceKind::Clock(c) => Some(c),
            _ => None,
        }
    }
    /// The Item, mutably.
    pub fn item_mut(&mut self) -> Option<&mut Item> {
        match &mut self.kind {
            ResourceKind::Item(i) => Some(i),
            _ => None,
        }
    }
    /// The Person, mutably.
    pub fn person_mut(&mut self) -> Option<&mut Person> {
        match &mut self.kind {
            ResourceKind::Person(p) => Some(p),
            _ => None,
        }
    }
    /// The Foe, mutably.
    pub fn foe_mut(&mut self) -> Option<&mut Foe> {
        match &mut self.kind {
            ResourceKind::Foe(f) => Some(f),
            _ => None,
        }
    }
    /// The Place, mutably.
    pub fn place_mut(&mut self) -> Option<&mut Place> {
        match &mut self.kind {
            ResourceKind::Place(p) => Some(p),
            _ => None,
        }
    }

    /// `setPlayerClicked`: a muted or destroyed Person refuses the click.
    pub fn set_player_clicked(&mut self) {
        if let Some(p) = self.person() {
            if p.muted || p.destroyed {
                return;
            }
        }
        self.player_clicked = true;
    }

    /// The kind's name, as a save names it.
    pub fn kind_name(&self) -> &'static str {
        match self.kind {
            ResourceKind::Clock(_) => "Clock",
            ResourceKind::Item(_) => "Item",
            ResourceKind::Person(_) => "Person",
            ResourceKind::Foe(_) => "Foe",
            ResourceKind::Place(_) => "Place",
        }
    }
}

/// The context a resource parse reads.
pub(crate) struct ParseCtx<'a> {
    pub uid: u64,
    pub tables: &'a QuestTables,
    pub world: &'a mut dyn World,
    pub dice: &'a mut dyn Dice,
    pub faction_id: i32,
    /// The sites other quests hold, kept off by the binding.
    pub active_sites: &'a [crate::bind::SiteKey],
    /// The NPC the player last clicked (a `group Questor` Person is that NPC).
    pub last_npc: Option<&'a crate::bind::NpcData>,
    /// No world is bound (`headless`): Places and Persons stay unbound.
    pub headless: bool,
}

fn g<'a>(c: &'a Captures, name: &str) -> Option<&'a str> {
    c.name(name).map(|m| m.as_str())
}

/// The `anyInfo` / `used` / `rumors` tags a declaration may carry (questResource.js `_parseMessageTags`).
fn parse_message_tags(line: &str, tables: &QuestTables) -> QResult<(i32, i32, i32)> {
    let re = compile!(
        r"anyInfo (?<info>\d+)|used (?<used>\d+)|rumors (?<rumors>\d+)|anyInfo (?<infoName>\w+)|used (?<usedName>\w+)|rumors (?<rumorsName>\w+)"
    );
    let (mut info, mut used, mut rumors) = (-1, -1, -1);
    for c in re.captures_iter(line) {
        if let Some(v) = g(&c, "info") {
            info = parse_int(Some(v))?;
        }
        if info == -1 {
            if let Some(n) = g(&c, "infoName") {
                info = tables.static_message_id(n)?;
            }
        }
        if let Some(v) = g(&c, "used") {
            used = parse_int(Some(v))?;
        }
        if used == -1 {
            if let Some(n) = g(&c, "usedName") {
                used = tables.static_message_id(n)?;
            }
        }
        if let Some(v) = g(&c, "rumors") {
            rumors = parse_int(Some(v))?;
        }
        if rumors == -1 {
            if let Some(n) = g(&c, "rumorsName") {
                rumors = tables.static_message_id(n)?;
            }
        }
    }
    Ok((info, used, rumors))
}

const SECONDS_PER_DAY: i64 = 86400;

fn time_seconds(days: i64, hours: i64, minutes: i64) -> i64 {
    days * SECONDS_PER_DAY + hours * 3600 + minutes * 60
}

/// `matchTimeValue`: `d.hh:mm`, `hh:mm` or `mm` as seconds (the `.` is any character, C#'s own pattern).
fn match_time_value(text: &str) -> QResult<i64> {
    let pats = [
        compile!(r"(?<days>\d+).(?<hours>\d+):(?<minutes>\d+)"),
        compile!(r"(?<h2>\d+):(?<m2>\d+)"),
        compile!(r"(?<m3>\d+)"),
    ];
    let Some(c) = match_first(text, &pats) else {
        return Ok(0);
    };
    let days = parse_int(g(&c, "days"))?;
    let hours = parse_int(g(&c, "hours").or(g(&c, "h2")))?;
    let minutes = parse_int(g(&c, "minutes").or(g(&c, "m2")).or(g(&c, "m3")))?;
    Ok(time_seconds(days.into(), hours.into(), minutes.into()))
}

/// Flag 16, or flag 1 with a range and no time: the clock's length is a trip's.
pub(crate) fn travel_armed(flag: i32, max_range: i32, seconds: i64) -> bool {
    flag & 16 == 16 || (flag & 1 == 1 && max_range > 0 && seconds == 0)
}

fn parse_clock(line: &str, ctx: &mut ParseCtx) -> QResult<Option<(Symbol, Clock)>> {
    let decl = compile!(r"(Clock|clock) (?<symbol>[a-zA-Z0-9_.-]+)");
    let Some(m) = decl.captures(line) else {
        return Ok(None);
    };
    let symbol = Symbol::new(g(&m, "symbol").unwrap_or(""));
    let options = &line[m.get(0).map_or(0, |x| x.end())..];
    let mut clock = Clock::default();
    let opts = compile!(
        r"(?<ddhhmm>\d+.\d+:\d+)|(?<hhmm>\d+:\d+)|(?<mm>\d+)|flag (?<flag>\d+)|range (?<minRange>\d+) (?<maxRange>\d+)"
    );
    let (mut t0, mut t1, mut count) = (-1i64, -1i64, 0);
    for o in opts.captures_iter(options) {
        if g(&o, "ddhhmm").is_some() || g(&o, "hhmm").is_some() || g(&o, "mm").is_some() {
            let t = match_time_value(o.get(0).map_or("", |x| x.as_str()))?;
            match count {
                0 => t0 = t,
                1 => t1 = t,
                _ => return err("Clock cannot specify more than 2 time values."),
            }
            count += 1;
        }
        if let Some(v) = g(&o, "flag") {
            clock.flag = parse_int(Some(v))?;
        }
        if let Some(v) = g(&o, "minRange") {
            clock.min_range = parse_int(Some(v))?;
        }
        if let Some(v) = g(&o, "maxRange") {
            clock.max_range = parse_int(Some(v))?;
        }
    }
    let mut from_range = |min: i64, max: i64| {
        min + (ctx.dice.draw("clock.fromRange") * (max + 1 - min) as f64).floor() as i64
    };
    clock.declared_at_once = (count == 1 && t0 == 0) || (count == 2 && t0 == 0 && t1 <= 0);
    let mut seconds = match count {
        0 => from_range(time_seconds(0, 0, 1), time_seconds(7, 0, 0)),
        1 => t0,
        _ if t1 > t0 => from_range(t0, t1),
        _ => t0,
    };
    if travel_armed(clock.flag, clock.max_range, seconds) {
        clock.declared_at_once = false;
        clock.travel_arm = true;
        match ctx.world.quest_travel_seconds(ctx.uid, None, false) {
            Some(t) => seconds = t,
            None => {
                clock.travel_pending = true;
                seconds = 0;
            }
        }
    }
    clock.starting_seconds = seconds;
    clock.remaining_seconds = seconds;
    Ok(Some((symbol, clock)))
}

fn parse_item(line: &str, ctx: &mut ParseCtx) -> QResult<Option<(Symbol, Item)>> {
    let decls = [
        compile!(
            r"(Item|item) (?<s1>[a-zA-Z0-9_.-]+) item class (?<itemClass>\d+) subclass (?<itemSubClass>\d+)"
        ),
        compile!(
            r"(Item|item) (?<s2>[a-zA-Z0-9_.-]+) item class (?<c2>\d+) template (?<itemTemplate>\d+)"
        ),
        compile!(
            r"(Item|item) (?<s3>[a-zA-Z0-9_.-]+) (?<artifact>artifact) (?<n3>[a-zA-Z0-9_.-]+)"
        ),
        compile!(r"(Item|item) (?<s4>[a-zA-Z0-9_.-]+) (?<n4>[a-zA-Z0-9_.-]+) key (?<itemKey>\d+)"),
        compile!(r"(Item|item) (?<s5>[a-zA-Z0-9_.-]+) (?<n5>[a-zA-Z0-9_.-]+)"),
    ];
    let Some(c) = match_first(line, &decls) else {
        return Ok(None);
    };
    let sym = ["s1", "s2", "s3", "s4", "s5"]
        .iter()
        .find_map(|n| g(&c, n))
        .unwrap_or("");
    let mut item = Item {
        item_name: ["n3", "n4", "n5"]
            .iter()
            .find_map(|n| g(&c, n))
            .unwrap_or("")
            .to_string(),
        item_class: -1,
        item_sub_class: -1,
        item_template: -1,
        item_key: -1,
        range_low: -1,
        range_high: -1,
        ..Item::default()
    };
    if let Some(v) = g(&c, "itemClass").or(g(&c, "c2")) {
        item.item_class = parse_int(Some(v))?;
    }
    if let Some(v) = g(&c, "itemSubClass") {
        item.item_sub_class = parse_int(Some(v))?;
    }
    if let Some(v) = g(&c, "itemTemplate") {
        item.item_template = parse_int(Some(v))?;
    }
    item.artifact = g(&c, "artifact").is_some();
    if let Some(v) = g(&c, "itemKey") {
        item.item_key = parse_int(Some(v))?;
    }
    item.is_gold = item.item_name == "gold";
    let options = &line[c.get(0).map_or(0, |x| x.end())..];
    for o in compile!(r"range (?<rangeLow>\d+) to (?<rangeHigh>\d+)").captures_iter(options) {
        item.range_low = parse_int(g(&o, "rangeLow"))?;
        item.range_high = parse_int(g(&o, "rangeHigh"))?;
    }
    // The create ladder (Item.cs:220-231). The item itself is the item system's to make; the quest keeps the gold.
    let mut mint = crate::ItemMint {
        item_class: item.item_class,
        item_sub_class: item.item_sub_class,
        item_template: item.item_template,
        item_key: -1,
        artifact: item.artifact,
    };
    if item.item_class != -1 && item.item_sub_class != -1 && !item.is_gold {
        item.quest_linked = true;
    } else if item.item_class != -1 && item.item_template > 0 && !item.is_gold {
        mint.item_sub_class = -1;
        item.quest_linked = false;
    } else if !item.item_name.is_empty() && !item.is_gold {
        let table = ctx.tables.items()?;
        if !table.has_value(&item.item_name) {
            return err(format!(
                "Could not find Item name {} in items table",
                item.item_name
            ));
        }
        mint.item_class = parse_int(Some(table.value("p1", &item.item_name)?))?;
        mint.item_sub_class = parse_int(Some(table.value("p2", &item.item_name)?))?;
        mint.item_template = -1;
        mint.item_key = item.item_key;
        item.quest_linked = true;
    } else if item.is_gold {
        item.gold = Some(create_gold(item.range_low, item.range_high, ctx));
        item.quest_linked = true;
    } else {
        return err(format!("Could not create Item from line {line}"));
    }
    let symbol = Symbol::new(sym);
    if !item.is_gold {
        item.minted = ctx.world.mint_item(ctx.uid, sym, &mint, &mut *ctx.dice);
        item.data = item.minted.as_ref().and_then(|m| m.data.clone());
        if item.quest_linked {
            if let Some(d) = &mut item.data {
                crate::save::link_item(d, ctx.uid, &symbol);
            }
        }
    } else if let Some(gold) = item.gold {
        item.data = Some(crate::save::gold_stack(gold, ctx.uid, &symbol));
    }
    Ok(Some((symbol, item)))
}

/// `_createGold` (CLIENT-DECIDES, item.js): the classic reward formula, with C#'s integer division at every step.
fn create_gold(low: i32, high: i32, ctx: &mut ParseCtx) -> i32 {
    let amount: i64 = if low == -1 || high == -1 {
        let mut player_mod = i64::from(ctx.world.player_level()) / 2 + 1;
        let mut faction_mod = 50i64;
        let mut guild = None;
        if ctx.faction_id != 0 {
            guild = ctx.world.guild(ctx.faction_id).filter(|g| !g.is_non_member);
            if let Some(g) = &guild {
                player_mod = i64::from(g.rank) + 1;
                faction_mod = i64::from(g.power);
            }
        }
        player_mod = player_mod.min(10);
        let region_price_mod = i64::from(ctx.world.region_price_adjustment()) / 2;
        let (lo, hi) = (150 * player_mod, 200 * player_mod + 1);
        let draw = lo + (ctx.dice.draw("item._createGold") * (hi - lo) as f64).floor() as i64;
        let mut amount = draw * (region_price_mod + 500) / 1000 * (faction_mod + 50) / 100;
        if let Some(g) = guild {
            if g.fighters_guild {
                // guilds.js alterReward: the Fighters Guild's rank bonus
                amount = ((((10 + i64::from(g.rank)) << 8) / 10) * amount) >> 8;
            }
        }
        amount
    } else {
        let (low, high) = (i64::from(low), i64::from(high));
        low + (ctx.dice.draw("item._createGold") * (high + 1 - low) as f64).floor() as i64
    };
    i32::try_from(amount.max(1)).unwrap_or(i32::MAX)
}

fn parse_person(line: &str) -> QResult<Option<(Symbol, Person)>> {
    let decl = compile!(r"(Person|person) (?<symbol>[a-zA-Z0-9'_.-]+)");
    let Some(m) = decl.captures(line) else {
        return Ok(None);
    };
    let mut p = Person {
        face_index: -1,
        race: -1,
        faction_race: -1,
        name_seed: -1,
        ..Person::default()
    };
    let opts = compile!(
        r"named (?<individualNPCName>[a-zA-Z0-9'_.-]+)|face (?<faceIndex>\d+)|(factionType|factiontype) (?<factionType>[a-zA-Z0-9'_.-]+)|faction (?<factionAlliance>[a-zA-Z0-9'_.-]+)|group (?<careerAlliance>[a-zA-Z0-9'_.-]+)|(?<gender>female|male)|(?<locationScope>local|remote)|(?<atHome>atHome|athome)"
    );
    for o in opts.captures_iter(line) {
        if let Some(v) = g(&o, "individualNPCName") {
            p.individual_name = v.to_string();
        }
        if let Some(v) = g(&o, "faceIndex") {
            p.face_index = parse_int(Some(v))?;
        }
        if let Some(v) = g(&o, "factionType") {
            p.faction_type_name = v.to_string();
        }
        if let Some(v) = g(&o, "factionAlliance") {
            p.faction_name = v.to_string();
        }
        if let Some(v) = g(&o, "careerAlliance") {
            p.group_name = v.to_string();
        }
        if let Some(v) = g(&o, "gender") {
            p.gender_name = v.to_string();
        }
        if let Some(v) = g(&o, "locationScope") {
            p.scope_name = v.to_string();
        }
        p.at_home = g(&o, "atHome").is_some();
    }
    if p.individual_name.is_empty()
        && p.group_name.is_empty()
        && p.faction_type_name.is_empty()
        && p.faction_name.is_empty()
    {
        return err(format!(
            "Person resource could not identify NPC from line {line}"
        ));
    }
    Ok(Some((Symbol::new(g(&m, "symbol").unwrap_or("")), p)))
}

fn parse_foe(line: &str, tables: &QuestTables) -> QResult<Option<(Symbol, Foe)>> {
    let decls = [
        compile!(r"(Foe|foe) (?<symbol>[a-zA-Z0-9_.-]+) is (?<count>\d+) (?<aFoe>\w+)"),
        compile!(r"(Foe|foe) (?<sym2>[a-zA-Z0-9_.-]+) is (?<aFoe2>\w+)"),
    ];
    let Some(c) = match_first(line, &decls) else {
        return Ok(None);
    };
    let symbol = Symbol::new(g(&c, "symbol").or(g(&c, "sym2")).unwrap_or(""));
    let foe_name = g(&c, "aFoe").or(g(&c, "aFoe2")).unwrap_or("").to_string();
    let count = match g(&c, "count") {
        Some(v) => parse_int(Some(v))?,
        None => 0,
    };
    let table = tables.foes()?;
    if !table.has_value(&foe_name) {
        return err(format!(
            "Foes data table does not contain an entry for {foe_name}"
        ));
    }
    let foe_type = parse_int(Some(table.value("id", &foe_name)?))?;
    Ok(Some((
        symbol,
        Foe {
            foe_name,
            foe_type,
            spawn_count: count.clamp(1, 8),
            ..Foe::default()
        },
    )))
}

fn parse_place(line: &str, ctx: &mut ParseCtx) -> QResult<Option<(Symbol, Place)>> {
    let decls = [
        compile!(
            r"(Place|place) (?<symbol>[a-zA-Z0-9_.-]+) (?<siteType>local|remote|permanent) (?<siteName>\w+)"
        ),
        compile!(
            r"(Place|place) (?<sym2>[a-zA-Z0-9_.-]+) (?<siteType2>randompermanent) (?<siteList>[a-zA-Z0-9_.,]+)"
        ),
    ];
    let Some(c) = match_first(line, &decls) else {
        return Ok(None);
    };
    let symbol = Symbol::new(g(&c, "symbol").or(g(&c, "sym2")).unwrap_or(""));
    let site_type = g(&c, "siteType")
        .or(g(&c, "siteType2"))
        .unwrap_or("")
        .to_ascii_lowercase();
    let (scope, random_list) = match site_type.as_str() {
        "local" => (Scope::Local, false),
        "remote" => (Scope::Remote, false),
        "permanent" => (Scope::Fixed, false),
        "randompermanent" => (Scope::Fixed, true),
        _ => return err(format!("Place found no site type match found for source: '{line}'. Must be local|remote|permanent.")),
    };
    let mut name = g(&c, "siteName").unwrap_or("").to_string();
    if name.is_empty() && !random_list {
        return err(format!("Place site name empty for source: '{line}'"));
    }
    if random_list {
        let names: Vec<&str> = g(&c, "siteList").unwrap_or("").split(',').collect();
        let i = (ctx.dice.draw("place.setResource") * names.len() as f64).floor() as usize;
        name = names.get(i).copied().unwrap_or("").to_string();
    }
    let table = ctx.tables.places()?;
    if !table.has_value(&name) {
        return err(format!("Could not find place name in data table: '{name}'"));
    }
    let p1 = custom_parse_int(table.value("p1", &name)?)?;
    let p2 = custom_parse_int(table.value("p2", &name)?)?;
    let p3 = custom_parse_int(table.value("p3", &name)?)?;
    let valid =
        matches!(scope, Scope::Local | Scope::Remote) || (scope == Scope::Fixed && p1 > 0x300);
    if !valid {
        return err(format!("Invalid placeType in line: {line}"));
    }
    Ok(Some((
        symbol,
        Place {
            scope,
            name,
            p1,
            p2,
            p3,
            site: None,
        },
    )))
}

/// Which resource a QBN line declares, by its raw leading word (Parser.cs dispatches on the raw line).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DeclKind {
    Clock,
    Item,
    Person,
    Foe,
    Place,
}

/// Reads one resource declaration. A line whose declaration does not match leaves no symbol: an error, as
/// Quest.AddResource's "must have a named symbol".
pub(crate) fn parse_resource(kind: DeclKind, line: &str, ctx: &mut ParseCtx) -> QResult<Resource> {
    let (info, used, rumors) = parse_message_tags(line, ctx.tables)?;
    let parsed = match kind {
        DeclKind::Clock => parse_clock(line, ctx)?.map(|(s, c)| (s, ResourceKind::Clock(c))),
        DeclKind::Item => parse_item(line, ctx)?.map(|(s, i)| (s, ResourceKind::Item(i))),
        DeclKind::Person => parse_person(line)?.map(|(s, p)| (s, ResourceKind::Person(p))),
        DeclKind::Foe => parse_foe(line, ctx.tables)?.map(|(s, f)| (s, ResourceKind::Foe(f))),
        DeclKind::Place => parse_place(line, ctx)?.map(|(s, p)| (s, ResourceKind::Place(p))),
    };
    match parsed {
        Some((symbol, kind)) if !symbol.name.is_empty() => Ok(Resource {
            symbol,
            info_message_id: info,
            used_message_id: used,
            rumors_message_id: rumors,
            hidden: false,
            player_clicked: false,
            kind,
        }),
        _ => err("QuestResource must have a named symbol."),
    }
}
