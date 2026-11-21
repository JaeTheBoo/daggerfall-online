//! World Tooltips 1.1 (jefetienne, MIT), the namer ladder: src/systems/worldTooltips.js.
//!
//! The words the plaque under the crosshair says for a static NPC, an action object, a house container, a pile, a
//! corpse, a living entity, a quest stand, a door and a placed decoration. An item's long name is the item rules'
//! (src/systems/item/itemInfo.js itemLongName, dfo-items' `ItemRules::item_long_name`): the caller hands it in. `liveEntityName`
//! (src/systems/foeTitle.js) is not here: it is the foe title's rule.

use serde_json::Value;

use crate::js::{number_to_string, template_string, to_number, truthy};

/// `INTERACT_TEXT`: the mod's default label for a thing it knows is interactive.
pub const INTERACT_TEXT: &str = "<Interact>";
/// `DAEDRA_BY_RECORD`: the summoning billboards' Daedra, by record.
pub const DAEDRA_BY_RECORD: [&str; 16] = [
    "Azura",
    "Boethiah",
    "Clavicus Vile",
    "Hircine",
    "Hermaeus Mora",
    "Malacath",
    "Mehrunes Dagon",
    "Mephala",
    "Meridia",
    "Molag Bal",
    "Namira",
    "Nocturnal",
    "Peryite",
    "Sanguine",
    "Sheogorath",
    "Vaermina",
];
pub const DAEDRA_ARCHIVE: f64 = 175.0;
/// TRIGGER_FLAGS (src/world/rdbLayout.js) the action band names: Direct, Direct6, MultiTrigger.
pub const TRIGGER_DIRECT: f64 = 2.0;
pub const TRIGGER_DIRECT6: f64 = 6.0;
pub const TRIGGER_MULTI: f64 = 8.0;
/// `MULTI_TRIGGER_NAMED_OK`: MultiTrigger models let through without a name.
pub const MULTI_TRIGGER_NAMED_OK: [f64; 4] = [62323.0, 72019.0, 74215.0, 74225.0];
pub const PRIVATE_PROPERTY_SUB: &str = "Private property";
pub const SEARCHED_SUB: &str = "Searched";
pub const PRIVATE_TONE: &str = "private";
pub const SHOP_SHELF_TEXT: &str = "Shop Shelf";
pub const LOOT_PILE_TEXT: &str = "Loot Pile";
pub const LADDER_TEXT: &str = "Ladder";
pub const BOOKSHELF_TEXT: &str = "Bookshelf";
pub const TOTEM_ARCHIVE: f64 = 211.0;
pub const TOTEM_RECORD: f64 = 54.0;
pub const TOTEM_TEXT: &str = "The Totem of Tiber Septim";
/// BUILDING_TYPES (src/world/buildingNames.js) the door band reads.
pub const BUILDING_NONE: f64 = -1.0;
pub const BUILDING_HOUSE_FOR_SALE: f64 = 1.0;
pub const BUILDING_GUILD_HALL: f64 = 11.0;
pub const BUILDING_PALACE: f64 = 16.0;
pub const BUILDING_TOWN23: f64 = 23.0;
/// src/systems/buildingLocks.js OPEN_HOURS / CLOSE_HOURS, by building type.
const OPEN_HOURS: [f64; 25] =
    [7., 8., 9., 8., 0., 9., 10., 10., 9., 6., 9., 11., 9., 9., 0., 0., 10., 0., 6., 6., 6., 6., 6., 6., 0.];
const CLOSE_HOURS: [f64; 25] = [
    22., 16., 19., 15., 25., 21., 19., 20., 18., 23., 23., 23., 20., 20., 25., 25., 16., 0., 18., 18., 18., 18., 18.,
    18., 25.,
];
const CONTAINER_NAME_GROUPS: [(&str, &[u32]); 7] = [
    ("Wardrobe", &[41003, 41004, 41800, 41801]),
    ("Cabinets", &[41007, 41008, 41033, 41038, 41805, 41810, 41802]),
    ("Shelf", &[41027]),
    ("Dresser", &[41034, 41050, 41803, 41806]),
    ("Cupboard", &[41032, 41035, 41037, 41051, 41807, 41804, 41808, 41809, 41814]),
    (
        "Crate",
        &[
            41815, 41816, 41817, 41818, 41819, 41820, 41821, 41822, 41823, 41824, 41825, 41826, 41827, 41828, 41829,
            41830, 41831, 41832, 41833, 41834,
        ],
    ),
    ("Chest", &[41811, 41812, 41813]),
];

/// A namer's word: a title and its sub-lines, and how the title is coloured.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Word {
    pub title: String,
    pub subs: Option<Vec<String>>,
    pub tone: Option<String>,
}

impl Word {
    fn title(t: impl Into<String>) -> Self {
        Word { title: t.into(), ..Word::default() }
    }
}

/// `npcHoverName`: the Daedra table on a summoning billboard, else the NPC's display name.
pub fn npc_hover_name(display_name: &str, archive: f64, record: f64) -> Option<String> {
    if archive == DAEDRA_ARCHIVE && record >= 0.0 && record.fract() == 0.0 {
        if let Some(d) = DAEDRA_BY_RECORD.get(record as usize) {
            return Some((*d).to_string());
        }
    }
    (!display_name.is_empty()).then(|| display_name.to_string())
}

fn action_model_name(model: f64) -> Option<&'static str> {
    match model {
        74037.0 => Some("Wheel"),
        61027.0 | 61028.0 => Some("Lever"),
        74143.0 => Some("The Mantella"),
        _ => None,
    }
}

/// `actionName`: an action object's word by trigger flag and model, or None for silence.
pub fn action_name(trigger_flag: f64, model: f64, hide_interact: bool) -> Option<String> {
    if ![TRIGGER_DIRECT, TRIGGER_DIRECT6, TRIGGER_MULTI].contains(&trigger_flag) {
        return None;
    }
    let multi_ok = [74037.0, 61027.0, 61028.0].contains(&model) || MULTI_TRIGGER_NAMED_OK.contains(&model);
    if trigger_flag == TRIGGER_MULTI && !multi_ok {
        return None;
    }
    if let Some(n) = action_model_name(model) {
        return Some(n.into());
    }
    (!hide_interact).then(|| INTERACT_TEXT.into())
}

/// `houseContainerName`: the furniture model's word, else `<Interact>` (the knob never hides this one).
pub fn house_container_name(model: f64) -> &'static str {
    CONTAINER_NAME_GROUPS
        .iter()
        .find(|(_, ids)| ids.iter().any(|i| f64::from(*i) == model))
        .map_or(INTERACT_TEXT, |(n, _)| n)
}

/// `houseContainerHover`: a container that is not the player's is private property, and says when searched.
pub fn house_container_hover(title: &str, owned: bool, searched: bool) -> Option<Word> {
    if title.is_empty() {
        return None;
    }
    if owned {
        return Some(Word::title(title));
    }
    let mut subs = vec![PRIVATE_PROPERTY_SUB.to_string()];
    if searched {
        subs.push(SEARCHED_SUB.into());
    }
    Some(Word { title: title.into(), subs: Some(subs), tone: Some(PRIVATE_TONE.into()) })
}

/// `lootPileName`: a pile of exactly one item is that item's long name (with its stack), else "Loot Pile".
/// `long_name` is the item rules' itemLongName.
pub fn loot_pile_name(items: Option<&[Value]>, long_name: &dyn Fn(&Value) -> String) -> String {
    let list: Vec<&Value> = items.unwrap_or_default().iter().filter(|v| truthy(Some(v))).collect();
    let [it] = list.as_slice() else { return LOOT_PILE_TEXT.into() };
    let n = Some(long_name(it)).filter(|n| !n.is_empty()).unwrap_or_else(|| LOOT_PILE_TEXT.into());
    let stack = it.get("stackCount").filter(|v| !v.is_null());
    if stack.is_some_and(|s| to_number(Some(s)) > 1.0) {
        format!("{n} ({})", template_string(stack))
    } else {
        n
    }
}

/// `corpseName`: the entity's name and "(dead)", and nothing else.
pub fn corpse_name(entity_name: Option<&str>) -> String {
    format!("{} (dead)", entity_name.unwrap_or(""))
}

/// `mobilePersonName`.
pub fn mobile_person_name(name: &str) -> Option<String> {
    (!name.is_empty()).then(|| name.to_string())
}

/// `mobileEntityName`: a live entity's name, never a hostile one's.
pub fn mobile_entity_name(name: &str, hostile: bool) -> Option<String> {
    (!hostile && !name.is_empty()).then(|| name.to_string())
}

/// `questResourceName`: the Totem by its billboard, else a quest item's long name (plant ingredients not told
/// apart), or None for a person or foe. `long_name` is the item rules' itemLongName with those options.
pub fn quest_resource_name(
    item: Option<&Value>,
    archive: f64,
    record: f64,
    long_name: &dyn Fn(&Value) -> String,
) -> Option<String> {
    if archive == TOTEM_ARCHIVE && record == TOTEM_RECORD {
        return Some(TOTEM_TEXT.into());
    }
    let item = item.filter(|v| truthy(Some(v)))?;
    Some(long_name(item)).filter(|n| !n.is_empty())
}

/// `actionDoorName`: "Door", and its lock level when locked.
pub fn action_door_name(locked: bool, lock_value: f64) -> Word {
    if locked {
        Word {
            title: "Door".into(),
            subs: Some(vec![format!("Lock Level: {}", number_to_string(lock_value))]),
            tone: None,
        }
    } else {
        Word::title("Door")
    }
}

/// An action system's object, as the namer reads it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ActionObject {
    pub trigger_flag: f64,
    pub model_id_num: f64,
    pub kind: String,
    pub special: bool,
    pub current_lock_value: Option<f64>,
}

/// `actionObjectName`: the action band first, then (only when it said nothing) the door band.
pub fn action_object_name(o: Option<&ActionObject>, hide_interact: bool) -> Option<Word> {
    let o = o?;
    if let Some(t) = action_name(o.trigger_flag, o.model_id_num, hide_interact) {
        return Some(Word::title(t));
    }
    if o.kind == "door" && !o.special {
        let lock = o.current_lock_value.unwrap_or(0.0);
        return Some(action_door_name(lock > 0.0, lock));
    }
    None
}

/// `buildingLockValue` (src/systems/buildingLocks.js).
pub fn building_lock_value(quality: f64) -> f64 {
    (quality / 2.0).trunc()
}

/// `buildingClosedText` (src/systems/buildingLocks.js), in English: the shop's hours; `subject` replaces the word "Store".
pub fn building_closed_text(building_type: f64, subject: Option<&str>) -> String {
    let lead = match subject {
        Some(s) => s,
        None if building_type == BUILDING_GUILD_HALL => "Guild",
        None => "Store",
    };
    let hour = |t: &[f64; 25]| {
        if building_type >= 0.0 && building_type.fract() == 0.0 {
            t.get(building_type as usize).map_or("undefined".into(), |h| number_to_string(*h))
        } else {
            "undefined".into()
        }
    };
    format!("{lead} is closed. Open from {}:00 to {}:00.", hour(&OPEN_HOURS), hour(&CLOSE_HOURS))
}

/// Which static door, from which side (`GetStaticDoorText`'s four cases).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DoorKind {
    Building,
    BuildingExit,
    DungeonEntrance,
    DungeonExit,
    Other,
}

/// What a static door's word reads.
#[derive(Debug, Clone, PartialEq)]
pub struct StaticDoor {
    pub display_name: String,
    pub location_name: String,
    pub region_name: String,
    pub building_type: f64,
    pub unlocked: bool,
    pub quality: f64,
    pub in_town: bool,
    /// The dungeon's tier ('regular', 'elite', 'super'), when the surfaces show tiers.
    pub tier: Option<String>,
    pub size: Option<String>,
}

impl Default for StaticDoor {
    fn default() -> Self {
        StaticDoor {
            display_name: String::new(),
            location_name: String::new(),
            region_name: String::new(),
            building_type: BUILDING_NONE,
            unlocked: true,
            quality: 0.0,
            in_town: false,
            tier: None,
            size: None,
        }
    }
}

/// `DUNGEON_TIER_TEXT` (src/systems/dungeon/dungeonTier.js).
pub fn dungeon_tier_text(tier: &str) -> Option<&'static str> {
    match tier {
        "regular" => Some("Regular Dungeon"),
        "elite" => Some("Elite Dungeon"),
        "super" => Some("Abyss Dungeon"),
        _ => None,
    }
}

/// `staticDoorName`: a town building's, a dungeon's or an exit's word.
pub fn static_door_name(kind: DoorKind, d: &StaticDoor) -> Option<Word> {
    let tier = d.tier.as_deref().unwrap_or("");
    if let (DoorKind::DungeonEntrance, Some(title)) = (kind, dungeon_tier_text(tier)) {
        let name = d.location_name.strip_prefix("Elite ").unwrap_or(&d.location_name);
        let mut subs = Vec::new();
        if !name.is_empty() {
            let shown = match name.strip_prefix("The ") {
                Some(rest) if tier == "super" => format!("the {rest}"),
                _ => name.to_string(),
            };
            subs.push(format!("To {shown}"));
        }
        if let Some(s) = d.size.as_deref().filter(|s| !s.is_empty()) {
            subs.push(s.to_string());
        }
        return Some(Word { title: title.into(), subs: Some(subs), tone: None });
    }
    let to = |s: &str| Some(Word::title(format!("To\n{s}")));
    match kind {
        DoorKind::BuildingExit | DoorKind::DungeonEntrance => {
            if d.location_name.is_empty() {
                None
            } else {
                to(&d.location_name)
            }
        }
        DoorKind::DungeonExit => {
            let dest = if d.in_town {
                d.location_name.clone()
            } else if !d.region_name.is_empty() {
                format!("{} Region", d.region_name)
            } else {
                String::new()
            };
            if dest.is_empty() {
                None
            } else {
                to(&dest)
            }
        }
        DoorKind::Other => None,
        DoorKind::Building => {
            let dest = if d.building_type == BUILDING_TOWN23 {
                if d.location_name.is_empty() {
                    String::new()
                } else {
                    format!("{} City Walls", d.location_name)
                }
            } else if !d.display_name.is_empty() {
                d.display_name.clone()
            } else {
                d.location_name.clone()
            };
            if dest.is_empty() {
                return None;
            }
            let mut subs = Vec::new();
            if !d.unlocked {
                subs.push(format!("Lock Level: {}", number_to_string(building_lock_value(d.quality))));
                if d.building_type <= BUILDING_PALACE && d.building_type != BUILDING_HOUSE_FOR_SALE {
                    let subject = (d.building_type == BUILDING_PALACE).then_some("Palace");
                    subs.push(building_closed_text(d.building_type, subject));
                }
            }
            Some(Word { title: format!("To\n{dest}"), subs: Some(subs), tone: None })
        }
    }
}

/// A placed decoration, as the indoor namer reads it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct DecorPiece {
    /// The piece is one's own item.
    pub item: bool,
    pub storage: bool,
    pub station: bool,
    pub has_model: bool,
}

/// The words the host has for a placed piece (`indoorDecorHover`'s options).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct DecorWords {
    pub item_title: Option<String>,
    pub board_title: Option<String>,
    pub catalogue_name: Option<String>,
    pub container_name: Option<String>,
    pub station_name: Option<String>,
}

/// `indoorDecorHover`: a piece that does nothing stays unnamed; one's own thing, a container, a station and a
/// hall's board keep the word the press acts on.
pub fn indoor_decor_hover(piece: Option<&DecorPiece>, w: &DecorWords) -> Option<Word> {
    let piece = piece?;
    let some = |s: &Option<String>| s.clone().filter(|s| !s.is_empty());
    if piece.item {
        return some(&w.item_title).map(Word::title);
    }
    if let Some(b) = some(&w.board_title) {
        return Some(Word::title(b));
    }
    if !piece.storage && !piece.station {
        return None;
    }
    let t = match &w.catalogue_name {
        Some(c) => Some(c.clone()),
        None if piece.storage && piece.has_model => w.container_name.clone(),
        None => None,
    }
    .filter(|t| !t.is_empty());
    let craft = if piece.station { some(&w.station_name) } else { None };
    match (t, craft) {
        (Some(t), Some(c)) => Some(Word::title(format!("{t} ({c})"))),
        (Some(t), None) => Some(Word::title(t)),
        (None, Some(c)) => Some(Word::title(c)),
        (None, None) => None,
    }
}
