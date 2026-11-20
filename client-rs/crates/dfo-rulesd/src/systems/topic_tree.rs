//! `src/systems/topicTree.js`: the talk window's topic lists (DFU's TalkManager topic core) - the quest topics a quest
//! adds, links and hides, the four lists the window shows (Tell me about, Where is a location, a person, a thing), the
//! building lookups and the conversation save's quest half.
//!
//! The quest resources a topic names are read through [`TopicHost`] as views (`TopicResource`), so the tree keeps
//! names, never the live objects; the captions arrive already in the player's language (the host's text tables). The
//! JS throws where C# does: those answers are `Err` with C#'s own words.

use serde::Serialize;
use serde_json::{json, Value};

/// `LIST_ITEM_TYPE`.
pub mod list_item_type {
    pub const ITEM: i32 = 0;
    pub const ITEM_GROUP: i32 = 1;
    pub const NAVIGATION_BACK: i32 = 2;
}

/// `QUESTION_TYPE`.
pub mod question_type {
    pub const NO_QUESTION: i32 = 0;
    pub const NEWS: i32 = 1;
    pub const WHERE_AM_I: i32 = 2;
    pub const ORGANIZATION_INFO: i32 = 3;
    pub const WORK: i32 = 4;
    pub const LOCAL_BUILDING: i32 = 5;
    pub const REGIONAL: i32 = 6;
    pub const PERSON: i32 = 7;
    pub const THING: i32 = 8;
    pub const QUEST_LOCATION: i32 = 9;
    pub const QUEST_PERSON: i32 = 10;
    pub const QUEST_ITEM: i32 = 11;
}

/// `NPC_KNOWLEDGE.NotSet`.
pub const NPC_KNOWLEDGE_NOT_SET: i32 = 0;

/// `QUEST_INFO_RESOURCE_TYPE`.
pub mod info_type {
    pub const NOT_SET: i32 = 0;
    pub const LOCATION: i32 = 1;
    pub const PERSON: i32 = 2;
    pub const THING: i32 = 3;
}

/// `BUILDING_HINT_TYPE`.
pub mod hint_type {
    pub const NONE: i32 = 0;
    pub const RECEIVED_DIRECTIONAL_HINTS: i32 = 1;
    pub const LOCATION_WAS_MARKED_ON_MAP: i32 = 2;
}

/// `INFO_FACTION_IDS`: the 34 "tell me about" organizations.
pub const INFO_FACTION_IDS: [i32; 34] = [
    42, 40, 108, 129, 306, 353, 41, 67, 82, 84, 88, 92, 94, 106, 36, 83, 85, 89, 93, 95, 99, 107, 37, 368, 408, 409,
    410, 411, 413, 414, 415, 416, 417, 98,
];

/// `FACTIONS_AND_BUILDINGS`: 8 temples, 10 knightly orders, the two guilds, 10 store building types.
pub const FACTIONS_AND_BUILDINGS: [i32; 30] = [
    0x1a, 0x15, 0x1d, 0x1b, 0x23, 0x18, 0x21, 0x16, 0x19e, 0x170, 0x19d, 0x198, 0x19a, 0x19b, 0x199, 0x19f, 0x1a0,
    0x1a1, 0x28, 0x29, 0x0f, 0x0a, 0x0d, 0x2, 0x0, 0x3, 0x5, 0x6, 0x8, 0xc,
];

/// `KNIGHTLY_ORDER_REGIONS`.
pub const KNIGHTLY_ORDER_REGIONS: [i32; 10] = [0x05, 0x11, 0x12, 0x14, 0x15, 0x16, 0x17, 0x2b, 0x33, 0x37];

/// `regionalBuildingNames()` in English: one caption per `FACTIONS_AND_BUILDINGS` row.
pub const REGIONAL_BUILDING_NAMES: [&str; 30] = [
    "Temple of Akatosh",
    "Temple of Arkay",
    "Temple of Dibella",
    "Temple of Julianos",
    "Temple of Kynareth",
    "Temple of Mara",
    "Temple of Stendarr",
    "Temple of Zen",
    "Order of the Raven",
    "Knights of the Dragon",
    "Knights of the Owl",
    "Order of the Candle",
    "Knights of the Flame",
    "Host of the Horn",
    "Knights of the Rose",
    "Knights of the Wheel",
    "Order of the Scarab",
    "Knights of the Hawk",
    "Mages Guild",
    "Fighters Guild",
    "Tavern",
    "Library",
    "Weapon Smith",
    "Armorer",
    "Alchemist",
    "Bank",
    "Bookstore",
    "Clothing store",
    "Gem store",
    "Pawn shop",
];

/// The topic captions (`EN`).
pub const ANY_NEWS: &str = "Any news?";
pub const WHERE_AM_I: &str = "Where am I?";
pub const PREVIOUS_LIST: &str = "Previous List";
pub const GENERAL: &str = "General";
pub const REGIONAL: &str = "Regional";
pub const ANY: &str = "Any %s";

/// `BUILDING_TYPES` in its declaration order (the location list's group walk).
pub const BUILDING_TYPES: [i32; 33] = [
    -1, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 0x74, 0xdf, 0xf9,
    0xfa, 0xfffd, 0xfffe, 0xffff,
];
const PALACE: i32 = 16;
const FURNITURE_STORE: i32 = 7;

/// `buildingTypeToGroupString` (English).
pub fn building_type_to_group_string(t: i32) -> &'static str {
    match t {
        0 => "Alchemists",
        2 => "Armorers",
        3 => "Banks",
        5 => "Bookstores",
        6 => "Clothing stores",
        8 => "Gem stores",
        9 => "General stores",
        11 => "Guilds",
        10 => "Libraries",
        12 => "Pawn shops",
        15 => "Taverns",
        13 => "Weapon smiths",
        14 => "Local temples",
        _ => "",
    }
}

/// `checkBuildingTypeInSkipList`: the 17 types the Where-is page never groups.
pub fn check_building_type_in_skip_list(t: i32) -> bool {
    [0xffff, 7, 17, 18, 19, 20, 21, 22, 1, 16, 24, 0x74, 0xdf, 0xf9, 0xfa, 23, 4].contains(&t)
}

/// `isResidence`: House1 to House4.
pub fn is_residence(t: i32) -> bool {
    (17..=20).contains(&t)
}

/// The shops the port opened that the skip list keeps off (`OPENED_SHOP_TYPES`, `OPENED_SHOP_GROUPS`).
pub const OPENED_SHOPS: [(i32, &str); 1] = [(FURNITURE_STORE, "Furniture stores")];

/// The port's found places, in the page's order, with their groups (`FOUND_KIND_ORDER`, `FOUND_TALK_GROUPS`).
pub const FOUND_KINDS: [(&str, &str); 7] = [
    ("stable", "Stables"),
    ("transport", "Wagon yards"),
    ("shipyard", "Shipyards"),
    ("crewhall", "Crew halls"),
    ("lighthouse", "Lighthouses"),
    ("docks", "Docks"),
    ("carpenter", "Carpenters"),
];

/// A topic (`ListItem`). `has_parent` stands for `listParentItems` (always the location list).
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ListItem {
    #[serde(rename = "type")]
    pub kind: i32,
    /// `null` for a quest residence the world named nothing.
    pub caption: Option<String>,
    pub key: String,
    #[serde(rename = "factionID")]
    pub faction_id: i32,
    pub question_type: i32,
    pub npc_knowledge_about_item: i32,
    pub building_key: i64,
    pub npc_in_same_building_as_topic: bool,
    #[serde(rename = "questID")]
    pub quest_id: u64,
    pub index: i32,
    pub list_child_items: Option<Vec<ListItem>>,
    #[serde(rename = "listParentItems")]
    pub has_parent: bool,
}

impl Default for ListItem {
    fn default() -> Self {
        ListItem {
            kind: list_item_type::ITEM,
            caption: Some("undefined".into()),
            key: String::new(),
            faction_id: -1,
            question_type: question_type::NO_QUESTION,
            npc_knowledge_about_item: NPC_KNOWLEDGE_NOT_SET,
            building_key: -1,
            npc_in_same_building_as_topic: false,
            quest_id: 0,
            index: -1,
            list_child_items: None,
            has_parent: false,
        }
    }
}

fn back_item() -> ListItem {
    ListItem {
        kind: list_item_type::NAVIGATION_BACK,
        caption: Some(PREVIOUS_LIST.into()),
        has_parent: true,
        ..ListItem::default()
    }
}

fn local_building(caption: &str, building_key: i64) -> ListItem {
    ListItem {
        question_type: question_type::LOCAL_BUILDING,
        caption: Some(caption.into()),
        building_key,
        ..ListItem::default()
    }
}

fn group(caption: &str) -> ListItem {
    ListItem {
        kind: list_item_type::ITEM_GROUP,
        caption: Some(caption.into()),
        list_child_items: Some(vec![]),
        ..ListItem::default()
    }
}

/// A quest Place's site as the topics read it (`siteDetails`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SiteView {
    pub map_id: i64,
    pub building_key: i64,
    /// `null` where the world gave none (the caption's null test: an empty name is still the caption).
    pub building_name: Option<String>,
    pub location_name: String,
    pub region_name: String,
}

/// A quest Person as the topics read it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PersonView {
    pub is_questor: bool,
    /// `questorData`: its building key, map id and context (1: a dungeon).
    pub questor_building_key: i64,
    pub questor_map_id: i64,
    pub questor_context: i32,
    pub home_building_name: String,
    /// The Place symbol it is assigned to, if any.
    pub assigned_place: Option<String>,
    /// Its home Place's site, if any (`getHomePlace`).
    pub home_place: Option<SiteView>,
    pub home_region_index: i32,
    pub home_region_name: String,
    /// The canonical name (`displayName`), which the talk partner's is compared to.
    pub display_name: String,
}

/// What a quest resource is, for the topics.
#[derive(Clone, Debug, PartialEq)]
pub enum ResourceView {
    Place(SiteView),
    Person(PersonView),
    /// An item and its shown name, `None` where it has no item yet.
    Item(Option<String>),
    Other,
}

/// A quest resource: its symbol name, what it is and its caption as shown (a person's, in the player's language).
#[derive(Clone, Debug, PartialEq)]
pub struct TopicResource {
    pub name: String,
    pub view: ResourceView,
    pub shown_name: String,
}

impl TopicResource {
    /// `getQuestInfoResourceType`.
    pub fn info_type(&self) -> i32 {
        match self.view {
            ResourceView::Person(_) => info_type::PERSON,
            ResourceView::Place(_) => info_type::LOCATION,
            ResourceView::Item(_) => info_type::THING,
            ResourceView::Other => info_type::NOT_SET,
        }
    }
}

/// A building of the current location (`BuildingInfo`); `yard` names a port's found place.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BuildingInfo {
    pub name: String,
    pub building_type: i32,
    pub building_key: i64,
    pub yard: Option<String>,
}

/// The NPC the player talks to.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TalkPartner {
    pub is_static: bool,
    pub name_npc: String,
    pub building_key: i64,
}

/// The game around the tree (`deps`): every member has the JS's answer with nothing wired.
#[allow(unused_variables)]
pub trait TopicHost {
    /// The live quest exists (`getQuest`).
    fn quest_exists(&self, quest_id: u64) -> bool {
        false
    }
    /// The quest is set aside (`isShelved`).
    fn quest_shelved(&self, quest_id: u64) -> bool {
        false
    }
    /// The quest's resources, in its order.
    fn resources(&self, quest_id: u64) -> Vec<TopicResource> {
        Vec::new()
    }
    /// The quest's Place of that symbol name (`getPlace`).
    fn place(&self, quest_id: u64, name: &str) -> Option<SiteView> {
        self.resources(quest_id).into_iter().find(|r| r.name == name).and_then(|r| match r.view {
            ResourceView::Place(s) => Some(s),
            _ => None,
        })
    }
    /// `getAllActiveQuestIds`.
    fn active_quest_ids(&self) -> Vec<u64> {
        Vec::new()
    }
    fn current_region_index(&self) -> i32 {
        -1
    }
    fn current_region_name(&self) -> String {
        String::new()
    }
    fn current_location_name(&self) -> String {
        String::new()
    }
    fn current_map_id(&self) -> i64 {
        0
    }
    fn is_player_inside(&self) -> bool {
        false
    }
    fn is_player_inside_castle(&self) -> bool {
        false
    }
    fn is_player_inside_building(&self) -> bool {
        false
    }
    fn current_building_key(&self) -> i64 {
        -1
    }
    /// The current location's buildings.
    fn building_list(&self) -> Vec<BuildingInfo> {
        Vec::new()
    }
    /// The exterior's buildings as `(faction id, building type)`; `None` where the location is not loaded.
    fn exterior_buildings(&self) -> Option<Vec<(i32, i32)>> {
        None
    }
    /// An organization's caption, as shown.
    fn faction_caption(&self, faction_id: i32) -> String {
        String::new()
    }
    fn talk_partner(&self) -> Option<TalkPartner> {
        None
    }
    /// The progress rumor into the mill.
    fn add_or_replace_quest_progress_rumor(&mut self, quest_id: u64, message: &Value) {}
    fn undiscover_building(&mut self, building_key: i64, building_name: Option<&str>) {}
    /// The window's instant rebuild tail.
    fn on_topic_lists_updated(&mut self) {}
}

/// `QuestResourceInfo`. `linked` stands for its `questResource` reference: the resource of the same name.
#[derive(Clone, Debug, PartialEq)]
pub struct ResourceInfo {
    pub resource_type: i32,
    pub any_info_answers: Value,
    pub rumors_answers: Value,
    pub available_for_dialog: bool,
    pub has_entry_in_tell_me_about: bool,
    pub has_entry_in_where_is: bool,
    pub hint: i32,
    pub dialog_linked_locations: Vec<String>,
    pub dialog_linked_persons: Vec<String>,
    pub dialog_linked_things: Vec<String>,
    pub linked: bool,
}

impl Default for ResourceInfo {
    fn default() -> Self {
        ResourceInfo {
            resource_type: info_type::NOT_SET,
            any_info_answers: Value::Null,
            rumors_answers: Value::Null,
            available_for_dialog: true,
            has_entry_in_tell_me_about: false,
            has_entry_in_where_is: false,
            hint: hint_type::NONE,
            dialog_linked_locations: vec![],
            dialog_linked_persons: vec![],
            dialog_linked_things: vec![],
            linked: false,
        }
    }
}

/// What `isBuildingQuestResource` answers.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BuildingQuestResource {
    pub is_quest_resource: bool,
    pub override_building_name: Option<String>,
    #[serde(rename = "pcLearnedAboutExistence")]
    pub pc_learned_about_existence: bool,
    pub received_directional_hints: bool,
    #[serde(rename = "locationWasMarkedOnMapByNPC")]
    pub location_was_marked_on_map_by_npc: bool,
}

/// The tree (`TopicTree`). `dict_quest_info` keeps the JS Map's order: quests, and each quest's resources, in insertion
/// order.
#[derive(Clone, Debug)]
pub struct TopicTree {
    pub dict_quest_info: Vec<(u64, Vec<(String, ResourceInfo)>)>,
    pub list_tell_me_about: Vec<ListItem>,
    pub list_location: Vec<ListItem>,
    pub list_person: Vec<ListItem>,
    pub list_thing: Vec<ListItem>,
    pub list_buildings: Option<Vec<BuildingInfo>>,
    pub rebuild_topic_lists: bool,
    pub instant_tell_me_about: bool,
    pub instant_location: bool,
    pub instant_person: bool,
    pub instant_thing: bool,
}

impl Default for TopicTree {
    fn default() -> Self {
        TopicTree {
            dict_quest_info: Vec::new(),
            list_tell_me_about: Vec::new(),
            list_location: Vec::new(),
            list_person: Vec::new(),
            list_thing: Vec::new(),
            list_buildings: None,
            rebuild_topic_lists: true,
            instant_tell_me_about: false,
            instant_location: false,
            instant_person: false,
            instant_thing: false,
        }
    }
}

fn find<'a>(list: &'a [(String, ResourceInfo)], name: &str) -> Option<&'a ResourceInfo> {
    list.iter().find(|(n, _)| n == name).map(|(_, i)| i)
}

fn find_mut<'a>(list: &'a mut [(String, ResourceInfo)], name: &str) -> Option<&'a mut ResourceInfo> {
    list.iter_mut().find(|(n, _)| n == name).map(|(_, i)| i)
}

fn resource_of(host: &dyn TopicHost, quest_id: u64, name: &str) -> Option<TopicResource> {
    host.resources(quest_id).into_iter().find(|r| r.name == name)
}

impl TopicTree {
    fn quest(&self, quest_id: u64) -> Option<&Vec<(String, ResourceInfo)>> {
        self.dict_quest_info.iter().find(|(q, _)| *q == quest_id).map(|(_, r)| r)
    }

    fn quest_mut(&mut self, quest_id: u64) -> Option<&mut Vec<(String, ResourceInfo)>> {
        self.dict_quest_info.iter_mut().find(|(q, _)| *q == quest_id).map(|(_, r)| r)
    }

    /// `forceTopicListsUpdate`.
    pub fn force_topic_lists_update(&mut self, host: &mut dyn TopicHost) {
        self.assemble_topic_lists(false, host);
    }

    /// `addQuestTopicsForQuest`: the progress rumor (message 1005) into the mill, then a topic per resource, each
    /// with its info and rumors messages' tokens.
    pub fn add_quest_topics_for_quest(
        &mut self,
        quest_id: u64,
        rumor: Option<&Value>,
        resources: &[(TopicResource, Value, Value)],
        host: &mut dyn TopicHost,
    ) {
        if let Some(m) = rumor {
            host.add_or_replace_quest_progress_rumor(quest_id, m);
        }
        for (r, info, rumors) in resources {
            self.add_quest_topic_with_info_and_rumors(
                quest_id,
                &r.name,
                r.info_type(),
                info.clone(),
                rumors.clone(),
                host,
            );
        }
    }

    /// `addQuestTopicWithInfoAndRumors`: an empty name on a new quest leaves no entry; the Tell-me-about flag is only
    /// ever set.
    pub fn add_quest_topic_with_info_and_rumors(
        &mut self,
        quest_id: u64,
        resource_name: &str,
        resource_type: i32,
        any_info: Value,
        rumors: Value,
        host: &mut dyn TopicHost,
    ) {
        if resource_name.is_empty() {
            return;
        }
        if self.quest(quest_id).is_none() {
            self.dict_quest_info.push((quest_id, Vec::new()));
        }
        let list = self.quest_mut(quest_id).expect("just made");
        if find(list, resource_name).is_none() {
            list.push((resource_name.to_string(), ResourceInfo::default()));
        }
        let info = find_mut(list, resource_name).expect("just made");
        info.any_info_answers = any_info;
        info.rumors_answers = rumors;
        info.resource_type = resource_type;
        if !info.any_info_answers.is_null() || !info.rumors_answers.is_null() {
            info.has_entry_in_tell_me_about = true;
        }
        info.has_entry_in_where_is = resource_type == info_type::PERSON || resource_type == info_type::LOCATION;
        info.linked = true;
        let location = info.resource_type == info_type::LOCATION;
        if location {
            self.undiscover_quest_residence(quest_id, resource_name, host);
        }
        self.rebuild_topic_lists = true;
    }

    /// `dialogLinkForQuestInfoResource`: links a resource to another and hides both; only the Tell-me-about list
    /// rebuilds. An unknown linked type returns before the hide.
    pub fn dialog_link_for_quest_info_resource(
        &mut self,
        quest_id: u64,
        resource_name: &str,
        linked_name: Option<&str>,
        linked_type: i32,
        host: &mut dyn TopicHost,
    ) {
        let Some(list) = self.quest_mut(quest_id) else {
            return;
        };
        let Some(info) = find_mut(list, resource_name) else {
            return;
        };
        let linked = linked_name.unwrap_or("").to_string();
        let push = |v: &mut Vec<String>| {
            if !v.contains(&linked) {
                v.push(linked.clone());
            }
        };
        match linked_type {
            info_type::NOT_SET => {}
            info_type::LOCATION => push(&mut info.dialog_linked_locations),
            info_type::PERSON => push(&mut info.dialog_linked_persons),
            info_type::THING => push(&mut info.dialog_linked_things),
            _ => return,
        }
        info.available_for_dialog = false;
        if let Some(l) = linked_name {
            if let Some(other) = find_mut(list, l) {
                other.available_for_dialog = false;
            }
        }
        self.assemble_topiclist_tell_me_about(host);
    }

    /// `addDialogForQuestInfoResource`: shows a resource's topics again; a `None` name skips the body but still runs
    /// the rebuild tail.
    pub fn add_dialog_for_quest_info_resource(
        &mut self,
        quest_id: u64,
        resource_name: Option<&str>,
        instant: bool,
        host: &mut dyn TopicHost,
    ) {
        let Some(list) = self.quest_mut(quest_id) else {
            return;
        };
        if let Some(name) = resource_name {
            let Some(info) = find_mut(list, name) else {
                return;
            };
            info.available_for_dialog = true;
            let (tell, kind) = (info.has_entry_in_tell_me_about, info.resource_type);
            if tell {
                self.instant_tell_me_about = true;
            }
            match kind {
                info_type::LOCATION => self.instant_location = true,
                info_type::PERSON => self.instant_person = true,
                info_type::THING => self.instant_thing = true,
                _ => {}
            }
        }
        if instant {
            self.assemble_topic_lists(true, host);
        } else {
            self.rebuild_topic_lists = true;
        }
    }

    /// `removeQuestInfoTopicsForSpecificQuest`.
    pub fn remove_quest_info_topics_for_specific_quest(&mut self, quest_id: u64) {
        self.dict_quest_info.retain(|(q, _)| *q != quest_id);
        self.rebuild_topic_lists = true;
    }

    /// `getPersonResource`: the Person of that name, or C#'s (misnamed) error.
    pub fn get_person_resource(
        &self,
        quest_id: u64,
        name: &str,
        host: &dyn TopicHost,
    ) -> Result<TopicResource, String> {
        let Some(list) = self.quest(quest_id) else {
            return Err(format!("GetBuildingKeyForPersonResource(): Could not find quest with questID {quest_id}"));
        };
        if name.is_empty() {
            return Err("GetBuildingKeyForPersonResource(): No valid resourceName was provided.".into());
        }
        let Some(info) = find(list, name) else {
            return Err(format!(
                "GetBuildingKeyForPersonResource(): Could not find resource with resourceName {name} for quest with questID {quest_id}"
            ));
        };
        if info.resource_type != info_type::PERSON {
            return Err(
                "GetBuildingKeyForPersonResource(): Resource is not of type Person but was expected to be".into()
            );
        }
        resource_of(host, quest_id, name).filter(|_| info.linked).ok_or_else(|| "no resource".to_string())
    }

    /// `getPersonBuildingKey`: a questor's stored key, else its home building found by name (0 for none); anyone else
    /// through their assigned Place.
    pub fn get_person_building_key(
        &mut self,
        quest_id: u64,
        p: &PersonView,
        host: &dyn TopicHost,
    ) -> Result<i64, String> {
        if p.is_questor {
            if p.questor_building_key != 0 {
                return Ok(p.questor_building_key);
            }
            let list = self.list_buildings.as_deref().unwrap_or(&[]);
            return Ok(list.iter().find(|b| b.name == p.home_building_name).map_or(0, |b| b.building_key));
        }
        Ok(self.get_person_site_details(quest_id, p, host)?.building_key)
    }

    /// `getPersonSiteDetails`.
    pub fn get_person_site_details(
        &self,
        quest_id: u64,
        p: &PersonView,
        host: &dyn TopicHost,
    ) -> Result<SiteView, String> {
        let Some(place) = &p.assigned_place else {
            return Err(
                "GetBuildingKeyForPersonResource(): Resource is not of type Person but was expected to be".into()
            );
        };
        host.place(quest_id, place).ok_or_else(|| "no place".to_string())
    }

    fn matching(&mut self, key: i64, host: &dyn TopicHost) -> Vec<BuildingInfo> {
        if self.list_buildings.is_none() {
            self.list_buildings = Some(host.building_list());
        }
        self.list_buildings.as_deref().unwrap_or(&[]).iter().filter(|b| b.building_key == key).cloned().collect()
    }

    /// `getBuildingTypeForBuildingKey`.
    pub fn get_building_type_for_building_key(&mut self, key: i64, host: &dyn TopicHost) -> Result<i32, String> {
        match self.matching(key, host).as_slice() {
            [] => Err("GetBuildingTypeForBuildingKey(): No building with the queried key found".into()),
            [b] => Ok(b.building_type),
            _ => Err("GetBuildingTypeForBuildingKey(): More than one building with the queried key found".into()),
        }
    }

    /// `getBuildingNameForBuildingKey`.
    pub fn get_building_name_for_building_key(&mut self, key: i64, host: &dyn TopicHost) -> Result<String, String> {
        match self.matching(key, host).as_slice() {
            [] => Err("GetBuildingNameForBuildingKey(): No building with the queried key found".into()),
            [b] => Ok(b.name.clone()),
            _ => Err("GetBuildingNameForBuildingKey(): More than one building with the queried key found".into()),
        }
    }

    /// `isBuildingQuestResource`: the automap's override name and what the player knows of a quest's building.
    pub fn is_building_quest_resource(&self, map_id: i64, key: i64, host: &dyn TopicHost) -> BuildingQuestResource {
        let mut out = BuildingQuestResource { override_building_name: Some(String::new()), ..Default::default() };
        for qid in host.active_quest_ids() {
            let Some(info_list) = self.quest(qid) else {
                continue;
            };
            if !host.quest_exists(qid) {
                continue;
            }
            for r in host.resources(qid) {
                let ResourceView::Place(sd) = &r.view else {
                    continue;
                };
                if sd.map_id != map_id || sd.building_key != key {
                    continue;
                }
                if let Some(info) = find(info_list, &r.name) {
                    out.pc_learned_about_existence = info.available_for_dialog;
                    out.received_directional_hints = info.hint >= hint_type::RECEIVED_DIRECTIONAL_HINTS;
                    out.location_was_marked_on_map_by_npc = info.hint == hint_type::LOCATION_WAS_MARKED_ON_MAP;
                    out.override_building_name = sd.building_name.clone();
                    out.is_quest_resource = true;
                    return out;
                }
            }
        }
        out
    }

    /// `undiscoverQuestResidence`: every Place of the quest of that name undiscovers its building.
    fn undiscover_quest_residence(&mut self, quest_id: u64, name: &str, host: &mut dyn TopicHost) {
        if !host.quest_exists(quest_id) {
            return;
        }
        for r in host.resources(quest_id) {
            if let ResourceView::Place(sd) = &r.view {
                if r.name == name {
                    host.undiscover_building(sd.building_key, sd.building_name.as_deref());
                }
            }
        }
    }

    /// `resetNPCKnowledge`: all four lists forgotten, and a deferred rebuild asked for.
    pub fn reset_npc_knowledge(&mut self) {
        for list in [&mut self.list_location, &mut self.list_person, &mut self.list_thing, &mut self.list_tell_me_about]
        {
            reset_knowledge(list);
        }
        self.rebuild_topic_lists = true;
    }

    fn building_current_or_palace(&self, host: &dyn TopicHost) -> Option<BuildingInfo> {
        let list = self.list_buildings.as_deref().unwrap_or(&[]);
        if host.is_player_inside_building() {
            let key = host.current_building_key();
            return list.iter().find(|b| b.building_key == key).cloned();
        }
        list.iter().find(|b| b.building_type == PALACE).cloned()
    }

    /// `checkNPCcanKnowAboutTellMeAboutTopic`: a quest place or person of another region is unknown here.
    pub fn check_npc_can_know_about_tell_me_about_topic(&self, item: &ListItem, host: &dyn TopicHost) -> bool {
        let here = host.current_region_name();
        let r = resource_of(host, item.quest_id, &item.key);
        match (item.question_type, r.map(|r| r.view)) {
            (question_type::QUEST_LOCATION, Some(ResourceView::Place(sd))) => sd.region_name == here,
            (question_type::QUEST_PERSON, Some(ResourceView::Person(p))) => {
                p.home_region_index == -1 || p.home_region_name == here
            }
            _ => true,
        }
    }

    /// `checkNPCisInSameBuildingAsTopic`: marks and answers whether the topic stands in the building the player is in.
    pub fn check_npc_is_in_same_building_as_topic(&self, item: &mut ListItem, host: &dyn TopicHost) -> bool {
        use question_type::*;
        if !host.is_player_inside()
            || ![LOCAL_BUILDING, PERSON, QUEST_PERSON, QUEST_LOCATION].contains(&item.question_type)
        {
            return false;
        }
        let current = self.building_current_or_palace(host);
        if item.question_type == LOCAL_BUILDING {
            if current.is_some_and(|b| b.building_key == item.building_key) {
                item.npc_in_same_building_as_topic = true;
                return true;
            }
            return false;
        }
        let place = match resource_of(host, item.quest_id, &item.key).map(|r| r.view) {
            Some(ResourceView::Person(p)) => match &p.assigned_place {
                Some(s) => host.place(item.quest_id, s),
                None => p.home_place.clone(),
            },
            _ => None,
        };
        let Some(sd) = place else {
            return false;
        };
        if sd.region_name != host.current_region_name() || sd.location_name != host.current_location_name() {
            return false;
        }
        let ok = match &current {
            Some(b) if sd.building_key != 0 => sd.building_key == b.building_key,
            Some(b) => sd.building_name.as_deref() == Some(b.name.as_str()),
            None => false,
        };
        if ok {
            item.npc_in_same_building_as_topic = true;
        }
        ok
    }

    /// `assembleTopicLists`: all four, or (instant) the ones asked for, then the window's tail.
    pub fn assemble_topic_lists(&mut self, instant: bool, host: &mut dyn TopicHost) {
        if !instant {
            self.assemble_topiclist_tell_me_about(host);
            self.assemble_topic_list_location(host);
            self.assemble_topic_list_person(host);
            self.list_thing = Vec::new();
            return;
        }
        if self.instant_tell_me_about {
            self.assemble_topiclist_tell_me_about(host);
        }
        if self.instant_location {
            self.assemble_topic_list_location(host);
        }
        if self.instant_person {
            self.assemble_topic_list_person(host);
        }
        if self.instant_thing {
            self.list_thing = Vec::new();
        }
        self.instant_tell_me_about = false;
        self.instant_location = false;
        self.instant_person = false;
        self.instant_thing = false;
        host.on_topic_lists_updated();
    }

    /// The dialog partner is this person: in the same building, or a castle questor whose context is the dungeon.
    fn partner_is(&self, p: &PersonView, host: &dyn TopicHost) -> bool {
        let Some(partner) = host.talk_partner() else {
            return false;
        };
        if !partner.is_static || partner.name_npc != p.display_name {
            return false;
        }
        let (inside, castle) = (host.is_player_inside(), host.is_player_inside_castle());
        (inside && !castle && partner.building_key == host.current_building_key())
            || (castle && p.is_questor && p.questor_context == 1)
    }

    /// `assembleTopiclistTellMeAbout`.
    pub fn assemble_topiclist_tell_me_about(&mut self, host: &dyn TopicHost) {
        let mut list = vec![
            ListItem { question_type: question_type::NEWS, caption: Some(ANY_NEWS.into()), ..ListItem::default() },
            ListItem {
                question_type: question_type::WHERE_AM_I,
                caption: Some(WHERE_AM_I.into()),
                ..ListItem::default()
            },
        ];
        for (qid, infos) in &self.dict_quest_info {
            if host.quest_shelved(*qid) {
                continue;
            }
            for (name, info) in infos {
                let r = if info.linked { resource_of(host, *qid, name) } else { None };
                let mut item = ListItem::default();
                let mut caption = String::new();
                let mut same = false;
                match info.resource_type {
                    info_type::LOCATION => {
                        item.question_type = question_type::QUEST_LOCATION;
                        if let Some(ResourceView::Place(sd)) = r.as_ref().map(|r| &r.view) {
                            caption = sd.building_name.clone().unwrap_or_else(|| sd.location_name.clone());
                        }
                    }
                    info_type::PERSON => {
                        item.question_type = question_type::QUEST_PERSON;
                        if let Some(r) = &r {
                            caption = r.shown_name.clone();
                            if let ResourceView::Person(p) = &r.view {
                                same = self.partner_is(p, host);
                            }
                        }
                    }
                    info_type::THING => {
                        item.question_type = question_type::QUEST_ITEM;
                        if let Some(ResourceView::Item(Some(n))) = r.as_ref().map(|r| &r.view) {
                            caption = n.clone();
                        }
                    }
                    _ => item.question_type = question_type::NO_QUESTION,
                }
                item.quest_id = *qid;
                item.caption = Some(caption);
                item.key = name.clone();
                if info.available_for_dialog && info.has_entry_in_tell_me_about && !same {
                    list.push(item);
                }
            }
        }
        for (i, id) in INFO_FACTION_IDS.iter().enumerate() {
            list.push(ListItem {
                question_type: question_type::ORGANIZATION_INFO,
                faction_id: *id,
                caption: Some(host.faction_caption(*id)),
                index: i as i32,
                ..ListItem::default()
            });
        }
        self.list_tell_me_about = list;
    }

    /// `assembleTopicListLocation`: the building groups, the opened shops, the port's found places, the quest
    /// residences' General section, the palace (riding the same group), and the Regional group.
    pub fn assemble_topic_list_location(&mut self, host: &dyn TopicHost) {
        let buildings = host.building_list();
        self.list_buildings = Some(buildings.clone());
        let mut list: Vec<ListItem> = Vec::new();
        // the one group variable C# threads: an index into `list`, or a group not in it
        let mut shared: Option<usize> = None;
        for t in BUILDING_TYPES {
            let matching: Vec<&BuildingInfo> = buildings.iter().filter(|b| b.building_type == t).collect();
            if check_building_type_in_skip_list(t) || matching.is_empty() {
                continue;
            }
            let mut g = group(building_type_to_group_string(t));
            let kids = g.list_child_items.get_or_insert_with(Vec::new);
            kids.push(back_item());
            kids.extend(matching.iter().map(|b| local_building(&b.name, b.building_key)));
            list.push(g);
            shared = Some(list.len() - 1);
        }
        for (t, caption) in OPENED_SHOPS {
            let shops: Vec<&BuildingInfo> = buildings.iter().filter(|b| b.building_type == t).collect();
            if shops.is_empty() {
                continue;
            }
            let mut g = group(caption);
            let kids = g.list_child_items.get_or_insert_with(Vec::new);
            kids.push(back_item());
            kids.extend(shops.iter().map(|b| local_building(&b.name, b.building_key)));
            list.push(g);
        }
        for (kind, caption) in FOUND_KINDS {
            let yards: Vec<&BuildingInfo> = buildings.iter().filter(|b| b.yard.as_deref() == Some(kind)).collect();
            if yards.is_empty() {
                continue;
            }
            let mut g = group(caption);
            let kids = g.list_child_items.get_or_insert_with(Vec::new);
            kids.push(back_item());
            kids.extend(yards.iter().map(|b| local_building(&b.name, b.building_key)));
            list.push(g);
        }
        let mut general_made = false;
        let map_id = host.current_map_id();
        for (qid, infos) in &self.dict_quest_info.clone() {
            if host.quest_shelved(*qid) {
                continue;
            }
            for (name, info) in infos {
                if info.resource_type != info_type::LOCATION {
                    continue;
                }
                let r = if info.linked { resource_of(host, *qid, name) } else { None };
                let Some(ResourceView::Place(sd)) = r.map(|r| r.view) else {
                    continue;
                };
                if map_id != sd.map_id || sd.building_key == 0 {
                    continue;
                }
                let Ok(t) = self.get_building_type_for_building_key(sd.building_key, host) else {
                    continue;
                };
                if !is_residence(t) {
                    continue;
                }
                let item = ListItem {
                    question_type: question_type::LOCAL_BUILDING,
                    quest_id: *qid,
                    caption: sd.building_name.clone(),
                    building_key: sd.building_key,
                    key: name.clone(),
                    ..ListItem::default()
                };
                if info.available_for_dialog && info.has_entry_in_where_is {
                    if !general_made {
                        list.push(ListItem {
                            kind: list_item_type::ITEM_GROUP,
                            caption: Some(GENERAL.into()),
                            ..ListItem::default()
                        });
                        shared = Some(list.len() - 1);
                        general_made = true;
                    }
                    let g = &mut list[shared.expect("set above")];
                    g.list_child_items.get_or_insert_with(|| vec![back_item()]).push(item);
                }
            }
        }
        let palaces: Vec<&BuildingInfo> = buildings.iter().filter(|b| b.building_type == PALACE).collect();
        if !palaces.is_empty() {
            if !general_made {
                list.push(ListItem {
                    kind: list_item_type::ITEM_GROUP,
                    caption: Some(GENERAL.into()),
                    ..ListItem::default()
                });
                shared = Some(list.len() - 1);
            }
            // a group with no list here is the shared variable's last group; `shared` is always set by now
            if let Some(i) = shared {
                let kids = list[i].list_child_items.get_or_insert_with(|| vec![back_item()]);
                kids.extend(palaces.iter().map(|b| local_building(&b.name, b.building_key)));
            }
        }
        let mut regional = group(REGIONAL);
        regional.list_child_items.get_or_insert_with(Vec::new).push(back_item());
        self.add_regional_items(&mut regional, host);
        list.push(regional);
        self.list_location = list;
    }

    /// `addRegionalItems`: the knightly orders gated on their region, the stores searched by type, the rest by
    /// faction.
    fn add_regional_items(&self, g: &mut ListItem, host: &dyn TopicHost) {
        let region = host.current_region_index();
        for (i, &v) in FACTIONS_AND_BUILDINGS.iter().enumerate() {
            let add = if (8..=17).contains(&i) {
                region == KNIGHTLY_ORDER_REGIONS[i - 8] && !does_building_exist_locally(v, false, host)
            } else if i >= 20 {
                !does_building_exist_locally(v, true, host)
            } else {
                !does_building_exist_locally(v, false, host)
            };
            if add {
                g.list_child_items.get_or_insert_with(Vec::new).push(ListItem {
                    question_type: question_type::REGIONAL,
                    caption: Some(ANY.replace("%s", REGIONAL_BUILDING_NAMES[i])),
                    index: i as i32,
                    ..ListItem::default()
                });
            }
        }
    }

    /// `assembleTopicListPerson`: the quest people in the player's own location, but the one they talk to.
    pub fn assemble_topic_list_person(&mut self, host: &dyn TopicHost) {
        let mut list = Vec::new();
        let map_id = host.current_map_id();
        for (qid, infos) in &self.dict_quest_info {
            if host.quest_shelved(*qid) {
                continue;
            }
            for (name, info) in infos {
                if info.resource_type != info_type::PERSON {
                    continue;
                }
                let Some(r) = (if info.linked { resource_of(host, *qid, name) } else { None }) else {
                    continue;
                };
                let ResourceView::Person(p) = &r.view else {
                    continue;
                };
                let (mut here, mut same) = (false, false);
                if p.is_questor {
                    here = p.questor_map_id == map_id;
                    same = self.partner_is(p, host);
                } else if let Some(s) = &p.assigned_place {
                    here = host.place(*qid, s).is_some_and(|sd| sd.map_id == map_id);
                }
                if !same && info.available_for_dialog && info.has_entry_in_where_is && here {
                    list.push(ListItem {
                        question_type: question_type::PERSON,
                        quest_id: *qid,
                        caption: Some(r.shown_name.clone()),
                        key: name.clone(),
                        ..ListItem::default()
                    });
                }
            }
        }
        self.list_person = list;
    }

    /// `getSaveData`: the quest half of the conversation save, as plain data.
    pub fn save_data(&self) -> Value {
        let rows: Vec<Value> = self
            .dict_quest_info
            .iter()
            .map(|(qid, infos)| {
                let infos: Vec<Value> = infos
                    .iter()
                    .map(|(name, i)| {
                        json!({
                            "name": name,
                            "resourceType": i.resource_type,
                            "anyInfoAnswers": i.any_info_answers,
                            "rumorsAnswers": i.rumors_answers,
                            "availableForDialog": i.available_for_dialog,
                            "hasEntryInTellMeAbout": i.has_entry_in_tell_me_about,
                            "hasEntryInWhereIs": i.has_entry_in_where_is,
                            "questPlaceResourceHintTypeReceived": i.hint,
                            "dialogLinkedLocations": i.dialog_linked_locations,
                            "dialogLinkedPersons": i.dialog_linked_persons,
                            "dialogLinkedThings": i.dialog_linked_things,
                        })
                    })
                    .collect();
                json!({ "questID": qid, "resourceInfo": infos })
            })
            .collect();
        json!({ "dictQuestInfo": rows })
    }

    /// `restoreSaveData`: the rows back, the quests no longer live swept out, each quest's resources relinked, then
    /// the Tell-me-about rebuild.
    pub fn restore_save_data(&mut self, data: &Value, host: &dyn TopicHost) {
        self.dict_quest_info.clear();
        let strings = |v: &Value| -> Vec<String> {
            v.as_array().map(|a| a.iter().map(|s| s.as_str().unwrap_or("").to_string()).collect()).unwrap_or_default()
        };
        for row in data.get("dictQuestInfo").and_then(Value::as_array).into_iter().flatten() {
            let qid = row.get("questID").and_then(Value::as_u64).unwrap_or(0);
            let mut infos: Vec<(String, ResourceInfo)> = Vec::new();
            for r in row.get("resourceInfo").and_then(Value::as_array).into_iter().flatten() {
                let name = r.get("name").and_then(Value::as_str).unwrap_or("").to_string();
                let int = |k: &str| r.get(k).and_then(Value::as_i64).unwrap_or(0) as i32;
                let flag = |k: &str| r.get(k).and_then(Value::as_bool).unwrap_or(false);
                let info = ResourceInfo {
                    resource_type: int("resourceType"),
                    any_info_answers: r.get("anyInfoAnswers").cloned().unwrap_or(Value::Null),
                    rumors_answers: r.get("rumorsAnswers").cloned().unwrap_or(Value::Null),
                    available_for_dialog: flag("availableForDialog"),
                    has_entry_in_tell_me_about: flag("hasEntryInTellMeAbout"),
                    has_entry_in_where_is: flag("hasEntryInWhereIs"),
                    hint: int("questPlaceResourceHintTypeReceived"),
                    dialog_linked_locations: strings(&r["dialogLinkedLocations"]),
                    dialog_linked_persons: strings(&r["dialogLinkedPersons"]),
                    dialog_linked_things: strings(&r["dialogLinkedThings"]),
                    linked: false,
                };
                match infos.iter_mut().find(|(n, _)| *n == name) {
                    Some(slot) => slot.1 = info,
                    None => infos.push((name, info)),
                }
            }
            match self.dict_quest_info.iter_mut().find(|(q, _)| *q == qid) {
                Some(slot) => slot.1 = infos,
                None => self.dict_quest_info.push((qid, infos)),
            }
        }
        self.dict_quest_info.retain(|(q, _)| host.quest_exists(*q));
        let ids: Vec<u64> = self.dict_quest_info.iter().map(|(q, _)| *q).collect();
        for q in ids {
            self.relink_quest_resources(q, host);
        }
        self.assemble_topiclist_tell_me_about(host);
    }

    /// `relinkQuestResources`: every Person, Place and Item of the quest whose name matches is linked again.
    pub fn relink_quest_resources(&mut self, quest_id: u64, host: &dyn TopicHost) {
        let resources = host.resources(quest_id);
        let Some(infos) = self.quest_mut(quest_id) else {
            return;
        };
        for r in resources {
            if matches!(r.view, ResourceView::Other) {
                continue;
            }
            if let Some(info) = find_mut(infos, &r.name) {
                info.linked = true;
            }
        }
    }
}

fn reset_knowledge(list: &mut [ListItem]) {
    for item in list {
        item.npc_knowledge_about_item = NPC_KNOWLEDGE_NOT_SET;
        item.npc_in_same_building_as_topic = false;
        if item.kind == list_item_type::ITEM_GROUP {
            if let Some(kids) = &mut item.list_child_items {
                reset_knowledge(kids);
            }
        }
    }
}

/// `doesBuildingExistLocally`: false where the location is not loaded.
pub fn does_building_exist_locally(searched: i32, by_type: bool, host: &dyn TopicHost) -> bool {
    host.exterior_buildings().is_some_and(|bs| {
        bs.iter().any(|&(faction, kind)| if by_type { kind == searched } else { faction == searched })
    })
}
