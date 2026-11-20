//! The actions and trigger conditions a task's lines make (`src/systems/quest/actions.js`).
//!
//! A line becomes the action of the first pattern in [`create`]'s list that matches it, in the order of
//! `defaultActionTemplates`; a line that pattern's reader refuses becomes a pending line, never the next pattern's.
//! Each action's save data is its serialisation, field for field the JS `getSaveData`.

use regex::Captures;
use serde::Serialize;
use serde_json::Value;

use crate::quest::{Ctx, Quest, QUEST_COMPLETE_MESSAGE};
use crate::regexes::compile;
use crate::resource::{ParseCtx, QueuedSpell, Resource};
use crate::text::{custom_parse_int, err, js_trim, js_trim_end, parse_int, QResult, Symbol};
use crate::{Lesson, ReadySpell};

/// `SKILLS` (skills.js), in enum order.
pub const SKILLS: [&str; 35] = [
    "Medical",
    "Etiquette",
    "Streetwise",
    "Jumping",
    "Orcish",
    "Harpy",
    "Giantish",
    "Dragonish",
    "Nymph",
    "Daedric",
    "Spriggan",
    "Centaurian",
    "Impish",
    "Lockpicking",
    "Mercantile",
    "Pickpocket",
    "Stealth",
    "Swimming",
    "Climbing",
    "Backstabbing",
    "Dodging",
    "Running",
    "Destruction",
    "Restoration",
    "Illusion",
    "Alteration",
    "Thaumaturgy",
    "Mysticism",
    "ShortBlade",
    "LongBlade",
    "HandToHand",
    "Axe",
    "BluntWeapon",
    "Archery",
    "CriticalStrike",
];

/// `CRIMES` (court.js), in enum order.
pub const CRIMES: [&str; 16] = [
    "None",
    "Attempted_Breaking_And_Entering",
    "Trespassing",
    "Breaking_And_Entering",
    "Assault",
    "Murder",
    "Tax_Evasion",
    "Criminal_Conspiracy",
    "Vagrancy",
    "Smuggling",
    "Piracy",
    "High_Treason",
    "Pickpocketing",
    "Theft",
    "Treason",
    "LoanDefault",
];

/// `MOBILE_TEAMS` (enemyTargets.js), in enum order.
pub const MOBILE_TEAMS: [&str; 22] = [
    "PlayerEnemy",
    "PlayerAlly",
    "Vermin",
    "Spriggans",
    "Bears",
    "Tigers",
    "Spiders",
    "Orcs",
    "Centaurs",
    "Werecreatures",
    "Nymphs",
    "Aquatic",
    "Harpies",
    "Undead",
    "Giants",
    "Scorpions",
    "Magic",
    "Daedra",
    "Dragonlings",
    "KnightsAndMages",
    "Criminals",
    "CityWatch",
];

/// The songs of MIDI.BSA a quest may name (songFiles.js `SONG_FILES`).
pub const SONG_FILES: [&str; 133] = [
    "song_none",
    "song_02",
    "song_02fm",
    "song_03",
    "song_03fm",
    "song_04",
    "song_04fm",
    "song_05",
    "song_05fm",
    "song_5strong",
    "song_06",
    "song_06fm",
    "song_07",
    "song_07fm",
    "song_08",
    "song_08fm",
    "song_09",
    "song_09fm",
    "song_10",
    "song_11",
    "song_11fm",
    "song_12",
    "song_12fm",
    "song_13",
    "song_13fm",
    "song_15",
    "song_15fm",
    "song_16",
    "song_16fm",
    "song_17",
    "song_17fm",
    "song_18",
    "song_18fm",
    "song_20",
    "song_20fm",
    "song_21",
    "song_21fm",
    "song_22",
    "song_22fm",
    "song_23",
    "song_23fm",
    "song_25",
    "song_25fm",
    "song_28",
    "song_29",
    "song_29fm",
    "song_30",
    "song_30fm",
    "song_d1",
    "song_d10",
    "song_d10fm",
    "song_d1fm",
    "song_d2",
    "song_d2fm",
    "song_d3",
    "song_d3fm",
    "song_d4",
    "song_d4fm",
    "song_d5",
    "song_d5fm",
    "song_d6",
    "song_d6fm",
    "song_d7",
    "song_d7fm",
    "song_d8",
    "song_d8fm",
    "song_d9",
    "song_d9fm",
    "song_dungeon",
    "song_dungeon5",
    "song_dungeon6",
    "song_dungeon7",
    "song_dungeon8",
    "song_dungeon9",
    "song_fbad",
    "song_fcurse",
    "song_fday___d",
    "song_fdngn10",
    "song_fdngn11",
    "song_fdungn4",
    "song_fdungn9",
    "song_feerie",
    "song_fgood",
    "song_fm_dngn1",
    "song_fm_dngn2",
    "song_fm_dngn3",
    "song_fm_dngn4",
    "song_fm_dngn5",
    "song_fm_nite3",
    "song_fm_rain",
    "song_fm_sqr_2",
    "song_fm_sunny",
    "song_fm_swim2",
    "song_fmover_c",
    "song_fmover_s",
    "song_fmsneak2",
    "song_fneut",
    "song_folk1",
    "song_folk2",
    "song_folk3",
    "song_fpalac",
    "song_fruins",
    "song_fsneak2",
    "song_fsnow__b",
    "song_gbad",
    "song_gcurse",
    "song_gday___d",
    "song_gdngn10",
    "song_gdngn11",
    "song_gdungn4",
    "song_gdungn9",
    "song_geerie",
    "song_ggood",
    "song_gmage_3",
    "song_gneut",
    "song_gpalac",
    "song_gruins",
    "song_gshop",
    "song_gsneak2",
    "song_gsnow__b",
    "song_gsunny2",
    "song_magic_2",
    "song_overcast",
    "song_overlong",
    "song_oversnow",
    "song_raining",
    "song_sneaking",
    "song_sneakng2",
    "song_snowing",
    "song_square_2",
    "song_sunnyday",
    "song_swimming",
    "song_tavern",
];

const STATS: [(&str, &str); 8] = [
    ("Strength", "strength"),
    ("Intelligence", "intelligence"),
    ("Willpower", "willpower"),
    ("Agility", "agility"),
    ("Endurance", "endurance"),
    ("Personality", "personality"),
    ("Speed", "speed"),
    ("Luck", "luck"),
];

const QUEST_CLIMATES: [(&str, i32); 10] = [
    ("ocean", 223),
    ("desert", 224),
    ("desert2", 225),
    ("mountain", 226),
    ("rainforest", 227),
    ("swamp", 228),
    ("subtropical", 229),
    ("mountainwoods", 230),
    ("woodlands", 231),
    ("hauntedwoodlands", 232),
];

fn climate_base_of(climate: i32) -> Option<&'static str> {
    Some(match climate {
        223 | 231 | 232 => "temperate",
        224 | 225 | 229 => "desert",
        226 | 230 => "mountain",
        227 | 228 => "swamp",
        _ => return None,
    })
}

/// The HUD line for paid gold.
pub const YOU_RECEIVE_GOLD_PIECES: &str = "You receive %s gold pieces.";
const LOCATION_TYPE_NONE: i32 = 0xffff;
const SECONDS_PER_DAY: i64 = 86400;

/// The hour, minute and month of a game time (gameDate.js `dateFromSeconds`: 30-day months, 360-day years).
fn hour_minute_month(seconds: f64) -> (i64, i64, i64) {
    let t = seconds.floor() as i64;
    let clock = t.rem_euclid(SECONDS_PER_DAY);
    let day_of_year = t.div_euclid(SECONDS_PER_DAY).rem_euclid(360);
    (clock / 3600, (clock % 3600) / 60, day_of_year / 30)
}

fn season_of(month: i64) -> &'static str {
    match month {
        11 | 0 | 1 => "winter",
        2..=4 => "spring",
        8..=10 => "fall",
        _ => "summer",
    }
}

/// The operators a `when` term may have.
const EVALUATION_OPS: [&str; 6] = ["when", "whenNot", "and", "andNot", "or", "orNot"];

impl<'de> serde::Deserialize<'de> for Evaluation {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        #[derive(serde::Deserialize)]
        struct Raw {
            op: String,
            task: String,
        }
        let raw = Raw::deserialize(d)?;
        let op = EVALUATION_OPS
            .iter()
            .find(|o| **o == raw.op)
            .ok_or_else(|| serde::de::Error::custom(format!("unknown op {}", raw.op)))?;
        Ok(Evaluation { op, task: raw.task })
    }
}

/// One `when` term of a `WhenTask`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Evaluation {
    /// `when`, `whenNot`, `and`, `andNot`, `or`, `orNot`.
    pub op: &'static str,
    /// The task's name as written.
    pub task: String,
}

macro_rules! action_kinds {
    ($($(#[$doc:meta])* $name:ident { $($(#[$fa:meta])* $field:ident : $ty:ty),* $(,)? })*) => {
        $(
            $(#[$doc])*
            #[derive(Clone, Debug, PartialEq, Serialize, serde::Deserialize)]
            #[serde(rename_all = "camelCase")]
            pub struct $name { $($(#[$fa])* pub $field: $ty),* }
        )*
        /// Every kind of action, holding its own state.
        #[derive(Clone, Debug, PartialEq, Serialize)]
        #[serde(untagged)]
        pub enum Kind { $($(#[$doc])* $name($name)),* }
        impl Kind {
            /// The action's type name, as a save writes it.
            pub fn type_name(&self) -> &'static str {
                match self { $(Kind::$name(_) => stringify!($name)),* }
            }
            /// The action a save names, from its own save data (`restoreSaveData` on a bare action).
            pub fn from_save(type_name: &str, data: &Value) -> QResult<Kind> {
                match type_name {
                    $(stringify!($name) => serde_json::from_value::<$name>(data.clone())
                        .map(Kind::$name)
                        .or_else(|e| err(format!("Could not restore action {type_name}: {e}"))),)*
                    _ => err(format!("Could not restore action type {type_name}")),
                }
            }
        }
    };
}

action_kinds! {
    /// `when pc enters|exits <type>`.
    WhenPcEntersExits { on_enter: bool, source_exterior_type: String, index_exterior_type: i32, current_location_type: i32, previous_location_type: i32, #[serde(skip)] was_in_rect: bool }
    /// `when <npc> is available`.
    WhenNpcIsAvailable { npc_name: String, #[serde(rename = "npcFactionID")] npc_faction_id: i32, #[serde(skip)] click_memory: Option<(i32, u64)> }
    /// `when repute with <npc> is at least N`.
    WhenReputeWith { npc_name: String, #[serde(rename = "npcFactionID")] npc_faction_id: i32, min_rep_value: i32 }
    /// `when skill <skill> is at least N`.
    WhenSkillLevel { skill: i32, min_skill_value: i32 }
    /// `when attribute <stat> is at least N`.
    WhenAttributeLevel { attribute: String, min_attribute_value: i32 }
    /// `when _a_ and not _b_ or _c_`.
    WhenTask { evaluations: Vec<Evaluation> }
    /// `clicked npc _x_ [say N]`, `clicked _x_ and at least N gold otherwise do _t_`.
    ClickedNpc { npc_symbol: Symbol, id: i32, gold_amount: i32, task_symbol: Symbol }
    /// `clicked item _x_ [say N]`.
    ClickedItem { item_symbol: Symbol, id: i32 }
    /// `level N completed`.
    LevelCompleted { min_level_value: i32 }
    /// `injured _foe_ [saying N]`.
    InjuredFoe { foe_symbol: Symbol, #[serde(rename = "textID")] text_id: i32 }
    /// `killed N _foe_ [saying N]`.
    KilledFoe { foe_symbol: Symbol, kills_required: i32, #[serde(rename = "sayingID")] saying_id: i32 }
    /// `toting _item_ and _npc_ clicked [saying N]`.
    TotingItemAndClickedNpc { item_symbol: Symbol, npc_symbol: Symbol, id: i32 }
    /// `daily from hh:mm to hh:mm`.
    DailyFrom { min_daily_seconds: i64, max_daily_seconds: i64, guard_anchor: Option<i64>, guard_away: bool }
    /// `dropped _item_ at _place_ [saying N]`.
    DroppedItemAtPlace { item_symbol: Symbol, place_symbol: Symbol, text_id: i32, text_shown: bool }
    /// `season <season>`.
    Season { season: String }
    /// `weather <weather>`.
    Weather { weather: String }
    /// `climate <climate>`, `climate base <base>`.
    Climate { climate: i32, climate_base: String }
    /// `end quest [saying N]`.
    EndQuest { text_id: i32 }
    /// `prompt N yes _a_ no _b_`.
    Prompt { id: i32, yes_task_symbol: Symbol, no_task_symbol: Symbol }
    /// `say N`.
    Say { id: i32 }
    /// `play sound <name> every N minutes N times`.
    PlaySound { sound_name: String, #[serde(rename = "soundIndex")] sound_id: i32, interval: i32, count: i32, unknown: i32, last_time_played: i64, #[serde(skip)] times_played: i32 }
    /// `start task _t_`, `setvar _t_`.
    StartTask { task_symbol: Symbol }
    /// `clear _a_ _b_`.
    ClearTask { task_symbols: Vec<Symbol> }
    /// `log N step N`.
    LogMessage { #[serde(rename = "messageID")] message_id: i32, #[serde(rename = "stepID")] step_id: i32 }
    /// `pick one of _a_ _b_`.
    PickOneOf { task_symbols: Vec<Symbol> }
    /// `remove log step N`.
    RemoveLogMessage { #[serde(rename = "stepID")] step_id: i32 }
    /// `play video N`.
    PlayVideo { video_name: String }
    /// `pc at _place_ set|do _t_ [saying N]`, `pc at any <type> ...`.
    PcAt { place_symbol: Option<Symbol>, task_symbol: Symbol, text_id: i32, text_shown: bool, #[serde(skip_serializing_if = "Option::is_none")] p1: Option<i64>, #[serde(skip_serializing_if = "Option::is_none")] p2: Option<i64>, #[serde(skip_serializing_if = "Option::is_none")] p3: Option<i64> }
    /// `create npc at _place_`.
    CreateNpcAt { place_symbol: Symbol }
    /// `create npc _npc_`.
    CreateNpc { npc_symbol: Symbol }
    /// `place npc _npc_ at _place_ [marker N]`.
    PlaceNpc { npc_symbol: Symbol, place_symbol: Symbol, marker: i32 }
    /// `place item _item_ at _place_ [marker N|questmarker N|anymarker]`.
    PlaceItem { item_symbol: Symbol, place_symbol: Symbol, marker: i32, marker_preference: i32 }
    /// `give pc _item_ [notify N|silently]`, `give pc nothing`.
    GivePc { item_symbol: Symbol, text_id: i32, is_nothing: bool, silently: bool, #[serde(skip)] offer_immediately: bool, #[serde(skip)] waiting_for_town: bool, #[serde(skip)] ticks_until_fire: i32 }
    /// `give item _item_ to _resource_`.
    GiveItem { item_symbol: Symbol, target_symbol: Symbol }
    /// `start timer _clock_`, `stop timer _clock_`.
    StartStopTimer { is_start_timer: bool, target_symbol: Symbol }
    /// `create foe _foe_ every N minutes N times with N% success`, `send _foe_ ...`.
    CreateFoe { foe_symbol: Symbol, last_spawn_time: i64, spawn_interval: i32, spawn_max_times: i32, spawn_chance: i32, spawn_counter: i32, is_send_action: bool, #[serde(rename = "msgMessageID")] msg_message_id: i32, #[serde(skip)] last_tick: Option<i64>, #[serde(skip)] spawn_in_progress: bool, #[serde(skip)] pending_foes: usize, #[serde(skip)] pending_spawned: usize }
    /// `place foe _foe_ at _place_ [marker N]`.
    PlaceFoe { foe_symbol: Symbol, place_symbol: Symbol, marker: i32 }
    /// `hide npc _npc_`.
    HideNpc { npc_symbol: Symbol }
    /// `restore npc _npc_`.
    RestoreNpc { npc_symbol: Symbol }
    /// `add _npc_ face [saying N]`, `add foe _foe_ face [saying N]`.
    AddFace { person_symbol: Symbol, foe_symbol: Symbol, #[serde(rename = "sayingID")] saying_id: i32 }
    /// `drop _npc_ face`, `drop foe _foe_ face`.
    DropFace { person_symbol: Symbol, foe_symbol: Symbol }
    /// `get item _item_ [saying N]`.
    GetItem { item_symbol: Symbol, text_id: i32, #[serde(skip)] the_reward: bool }
    /// `start quest N N`, `start quest <name>`.
    StartQuest { quest_index1: i32, quest_index2: i32, quest_name: String }
    /// `run quest <name> then _a_ or _b_`.
    RunQuest { quest_name: String, success_symbol: Symbol, failure_symbol: Symbol, quest_started: bool, #[serde(rename = "questUId")] quest_uid: Option<u64>, #[serde(skip)] live: bool }
    /// `unset _a_ _b_`.
    UnsetTask { task_symbols: Vec<Symbol> }
    /// `change repute with _npc_ by +N`.
    ChangeReputeWith { target: Symbol, amount: i32 }
    /// `repute with _npc_ exceeds N do _t_`.
    ReputeExceedsDo { npc_symbol: Symbol, task_symbol: Symbol, min_reputation: i32 }
    /// `reveal _place_ [readmap]`.
    RevealLocation { place_symbol: Symbol, read_map: bool }
    /// `restrain foe _foe_`.
    RestrainFoe { foe_symbol: Symbol }
    /// `make _item_ permanent`.
    MakePermanent { target: Symbol }
    /// `have _item_ set _t_`.
    HaveItem { target_item: Symbol, target_task: Symbol }
    /// `add _npc_ as questor`.
    AddAsQuestor { target: Symbol }
    /// `drop _npc_ as questor`.
    DropAsQuestor { target: Symbol }
    /// `_item_ used [saying N] do _t_`.
    ItemUsedDo { item_symbol: Symbol, task_symbol: Symbol, #[serde(rename = "textID")] text_id: i32 }
    /// `take _item_ from pc [saying N]`.
    TakeItem { item_symbol: Symbol, text_id: i32 }
    /// `teleport pc to _place_`, `transfer pc inside _place_ marker N`.
    TeleportPc { target_place: Symbol, target_marker: i32, #[serde(skip)] resume_marker: Option<usize> }
    /// `dialog link for location _p_ person _n_ item _i_` (any of the three).
    DialogLink { place_symbol: Option<Symbol>, npc_symbol: Option<Symbol>, item_symbol: Option<Symbol> }
    /// `add dialog for location _p_ person _n_ item _i_` (any of the three).
    AddDialog { place_symbol: Option<Symbol>, npc_symbol: Option<Symbol>, item_symbol: Option<Symbol> }
    /// `rumor mill N`.
    RumorMill { id: i32 }
    /// `make pc ill with <disease> [saying N]`.
    MakePcDiseased { disease_type: i32, #[serde(default, skip_serializing_if = "is_zero")] text_id: i32 }
    /// `cure <disease>`, `cure vampirism`, `cure lycanthropy`.
    CurePcDisease { disease_type: i32, is_cure_vampirism: bool, is_cure_lycanthropy: bool }
    /// `cast <spell> spell do _t_`.
    CastSpellDo { #[serde(rename = "spellID")] spell_id: i32, classic_effects: Option<Value>, task_symbol: Symbol, #[serde(skip)] last_ready_spell: Option<ReadySpell>, #[serde(skip)] events_bound: bool }
    /// `cast <effect> effect do _t_`.
    CastEffectDo { effect_key: String, task_symbol: Symbol, #[serde(skip)] last_ready_spell: Option<ReadySpell>, #[serde(skip)] events_bound: bool }
    /// `cast <spell> spell on _foe_`, `cast <key> custom spell on _foe_`.
    CastSpellOnFoe { spell: QueuedSpell, foe_symbol: Symbol }
    /// `remove foe _foe_`.
    RemoveFoe { foe_symbol: Symbol }
    /// `legal repute N`.
    LegalRepute { amount: i32 }
    /// `mute npc _npc_`.
    MuteNpc { npc_symbol: Symbol }
    /// `destroy npc _npc_`.
    DestroyNpc { npc_symbol: Symbol }
    /// `worldupdate ...`.
    WorldUpdate { #[serde(rename = "type")] kind: String, region_index: i32, location_index: i32, location_name: String, block_name: String, record_index: i32, variant: String }
    /// `enemies makehostile|clear`.
    Enemies { clear: bool }
    /// `clicked foe _foe_ ...`.
    ClickedFoe { npc_symbol: Symbol, id: i32, gold_amount: i32, task_symbol: Symbol }
    /// `kill foe _foe_`.
    KillFoe { foe_symbol: Symbol }
    /// `pay N money|gold do _a_ otherwise do _b_`.
    PayMoney { paid_task_symbol: Symbol, not_task_symbol: Symbol, amount: i32, gold_only: bool }
    /// `journal note N`.
    JournalNote { id: i32 }
    /// `change foe _foe_ infighting true|false`.
    ChangeFoeInfighting { npc_symbol: Symbol, #[serde(rename = "isAttackableByAI")] is_attackable_by_ai: bool }
    /// `change foe _foe_ team N|<team>`.
    ChangeFoeTeam { npc_symbol: Symbol, team_number: i32 }
    /// `play song <song>`.
    PlaySong { #[serde(rename = "song")] song_file: String }
    /// `setplayercrime <crime>`.
    SetPlayerCrime { player_crime: i32 }
    /// `spawncityguards [immediate]`.
    SpawnCityGuards { immediate_spawn: bool }
    /// `unrestrain foe _foe_`.
    UnrestrainFoe { foe_symbol: Symbol }
    /// `train pc <skill>`.
    TrainPc { skill: i32 }
    /// `ask N choices N _a_ N _b_ ...` (the questlines'): a choice in the player's own words.
    QlAsk { id: i32, choice_ids: Vec<i32>, choice_tasks: Vec<Symbol> }
    /// `outcome _name_`: the outcome a stamped quest reached, where the script says it.
    QlOutcome { outcome_symbol: Symbol }
    /// `ql act <kind> <n>`: true once n acts of a kind were heard since the task was first asked.
    QlAct { kind: String, count: i64, from: Option<i64> }
    /// `ql paid`: the quest paid, quietly.
    QlPaid {}
    /// `ql name _person_ <Name> [female|male]`.
    QlName { person_symbol: Symbol, given: String, gender: String }
    /// `ql gone _foe_ ...`: the foes named stood, and none stands now.
    QlGone { foe_symbols: Vec<Symbol>, seen: bool }
    /// `promptmulti N 1:a _a_ 2:b _b_ ...`.
    PromptMulti { id: i32, #[serde(rename = "opt1button")] opt1_button: i32, #[serde(rename = "opt2button")] opt2_button: i32, #[serde(rename = "opt3button")] opt3_button: i32, #[serde(rename = "opt4button")] opt4_button: i32, #[serde(rename = "opt1TaskSymbol")] opt1_task: Option<Symbol>, #[serde(rename = "opt2TaskSymbol")] opt2_task: Option<Symbol>, #[serde(rename = "opt3TaskSymbol")] opt3_task: Option<Symbol>, #[serde(rename = "opt4TaskSymbol")] opt4_task: Option<Symbol> }
}

fn is_zero(v: &i32) -> bool {
    *v == 0
}

/// An action of a task: its kind and whether it has run its course.
#[derive(Clone, Debug, PartialEq)]
pub struct Action {
    /// What it does, with its state.
    pub kind: Kind,
    /// Done (until a rearm).
    pub is_complete: bool,
}

/// A captured group: the first of `names` that took part in the match.
fn g<'a>(c: &'a Captures, names: &[&str]) -> Option<&'a str> {
    names.iter().find_map(|n| c.name(n).map(|m| m.as_str()))
}

fn sym(c: &Captures, names: &[&str]) -> Symbol {
    Symbol::new(g(c, names).unwrap_or(""))
}

/// `questParseInt(g.x ?? '')`: a missing group reads 0.
fn int(c: &Captures, names: &[&str]) -> QResult<i32> {
    parse_int(Some(g(c, names).unwrap_or("")))
}

/// An id, or its Quests-StaticMessages name where the number is 0.
fn id_or_name(c: &Captures, ids: &[&str], name: &str, ctx: &ParseCtx) -> QResult<i32> {
    let id = int(c, ids)?;
    match c.name(name) {
        Some(n) if id == 0 => ctx.tables.static_message_id(n.as_str()),
        _ => Ok(id),
    }
}

/// `source.trimEnd().split(/\s+/)`: a leading space gives a leading empty word, as in JS.
fn js_split_words(text: &str) -> Vec<&str> {
    compile!(r"\s+").split(text).collect()
}

/// Reads a task line into an action: the first matching pattern's reader decides. `Ok(None)` leaves it pending; an
/// error fails the quest's parse.
pub(crate) fn create(line: &str, ctx: &mut ParseCtx) -> QResult<Option<Action>> {
    macro_rules! template {
        ($re:literal, |$c:ident| $body:expr) => {
            if let Some($c) = compile!($re).captures(line) {
                let kind: QResult<Option<Kind>> = $body;
                return Ok(kind?.map(|kind| Action {
                    kind,
                    is_complete: false,
                }));
            }
        };
    }
    template!(
        r"when pc (?<enters>enters) (?<exteriorType>\w+)|when pc (?<exits>exits) (?<exteriorType2>\w+)",
        |c| {
            let source = g(&c, &["exteriorType", "exteriorType2"])
                .unwrap_or("")
                .to_string();
            let places = ctx.tables.places()?;
            if places.int("p1", &source)? != 2 {
                return err("WhenPcEntersExits: This trigger condition can only be used with exterior types of p1=2 in Quests-Places table.");
            }
            let index = places.int("p2", &source)?;
            let was_in_rect = ctx.world.player_in_location_rect();
            let current = if was_in_rect {
                ctx.world.current_location_type()
            } else {
                None
            };
            Ok(Some(Kind::WhenPcEntersExits(WhenPcEntersExits {
                on_enter: c.name("enters").is_some(),
                source_exterior_type: source,
                index_exterior_type: index,
                current_location_type: current.unwrap_or(LOCATION_TYPE_NONE),
                previous_location_type: LOCATION_TYPE_NONE,
                was_in_rect,
            })))
        }
    );
    template!(
        r"when (?<individualNPCName>[a-zA-Z0-9_.-]+) is available",
        |c| {
            let name = g(&c, &["individualNPCName"]).unwrap_or("").to_string();
            let npc_faction_id = individual_faction_id(&name, ctx)?;
            Ok(Some(Kind::WhenNpcIsAvailable(WhenNpcIsAvailable {
                npc_name: name,
                npc_faction_id,
                click_memory: None,
            })))
        }
    );
    template!(
        r"when repute with (?<individualNPCName>[a-zA-Z0-9_.-]+) is at least (?<minRepValue>\d+)",
        |c| {
            let name = g(&c, &["individualNPCName"]).unwrap_or("").to_string();
            let npc_faction_id = individual_faction_id(&name, ctx)?;
            Ok(Some(Kind::WhenReputeWith(WhenReputeWith {
                npc_name: name,
                npc_faction_id,
                min_rep_value: int(&c, &["minRepValue"])?,
            })))
        }
    );
    template!(
        r"when skill (?<skillName>\w+) is at least (?<minSkillValue>\d+)",
        |c| {
            let skill = skill_index(g(&c, &["skillName"]).unwrap_or(""), "SkillLevel")?;
            Ok(Some(Kind::WhenSkillLevel(WhenSkillLevel {
                skill,
                min_skill_value: int(&c, &["minSkillValue"])?,
            })))
        }
    );
    template!(
        r"when attribute (?<attributeName>\w+) is at least (?<minAttributeValue>\d+)",
        |c| {
            let name = g(&c, &["attributeName"]).unwrap_or("");
            let Some((_, key)) = STATS.iter().find(|(n, _)| *n == name) else {
                return err(format!(
                    "WhenAttributeLevel: Attribute name {name} is not a known Daggerfall attribute"
                ));
            };
            Ok(Some(Kind::WhenAttributeLevel(WhenAttributeLevel {
                attribute: key.to_string(),
                min_attribute_value: int(&c, &["minAttributeValue"])?,
            })))
        }
    );
    template!(
        r"when not (?<notName>[a-zA-Z0-9_.]+)|when (?<taskName>[a-zA-Z0-9_.]+)",
        |_c| {
            let full = compile!(
                r"when not (?<n1>[a-zA-Z0-9_.]+)|when (?<n2>[a-zA-Z0-9_.]+)|and not (?<n3>[a-zA-Z0-9_.]+)|and (?<n4>[a-zA-Z0-9_.]+)|or not (?<n5>[a-zA-Z0-9_.]+)|or (?<n6>[a-zA-Z0-9_.]+)"
            );
            let mut evaluations = Vec::new();
            for m in full.captures_iter(line) {
                let v = m.get(0).map_or("", |x| x.as_str());
                let op = if v.contains("when not") {
                    "whenNot"
                } else if v.contains("and not") {
                    "andNot"
                } else if v.contains("or not") {
                    "orNot"
                } else if v.contains("when") {
                    "when"
                } else if v.contains("and") {
                    "and"
                } else {
                    "or"
                };
                evaluations.push(Evaluation {
                    op,
                    task: g(&m, &["n1", "n2", "n3", "n4", "n5", "n6"])
                        .unwrap_or("")
                        .to_string(),
                });
            }
            Ok((!evaluations.is_empty()).then_some(Kind::WhenTask(WhenTask { evaluations })))
        }
    );
    template!(
        r"clicked (?<anNPC>[a-zA-Z0-9_.-]+) and at least (?<goldAmount>\d+) gold otherwise do (?<taskName>[a-zA-Z0-9_.]+)|clicked npc (?<anNPC2>[a-zA-Z0-9_.-]+) say (?<id>\d+)|clicked npc (?<anNPC3>[a-zA-Z0-9_.-]+) say (?<idName>\w+)|clicked npc (?<anNPC4>[a-zA-Z0-9_.-]+)",
        |c| {
            Ok(Some(Kind::ClickedNpc(ClickedNpc {
                npc_symbol: sym(&c, &["anNPC", "anNPC2", "anNPC3", "anNPC4"]),
                id: id_or_name(&c, &["id"], "idName", ctx)?,
                gold_amount: int(&c, &["goldAmount"])?,
                task_symbol: sym(&c, &["taskName"]),
            })))
        }
    );
    template!(
        r"clicked item (?<anItem>[a-zA-Z0-9_.-]+) say (?<id>\d+)|clicked item (?<anItem2>[a-zA-Z0-9_.-]+) say (?<idName>\w+)|clicked item (?<anItem3>[a-zA-Z0-9_.-]+)",
        |c| {
            Ok(Some(Kind::ClickedItem(ClickedItem {
                item_symbol: sym(&c, &["anItem", "anItem2", "anItem3"]),
                id: id_or_name(&c, &["id"], "idName", ctx)?,
            })))
        }
    );
    template!(r"level (?<minLevelValue>\d+) completed", |c| {
        Ok(Some(Kind::LevelCompleted(LevelCompleted {
            min_level_value: int(&c, &["minLevelValue"])?,
        })))
    });
    template!(
        r"injured (?<aFoe>[a-zA-Z0-9_.-]+) saying (?<textID>\d+)|injured (?<aFoe2>[a-zA-Z0-9_.-]+)",
        |c| {
            Ok(Some(Kind::InjuredFoe(InjuredFoe {
                foe_symbol: sym(&c, &["aFoe", "aFoe2"]),
                text_id: int(&c, &["textID"])?,
            })))
        }
    );
    template!(
        r"killed (?<kills>\d+) (?<aFoe>[a-zA-Z0-9_.-]+) (saying (?<sayingID>\d+))|killed (?<kills2>\d+) (?<aFoe2>[a-zA-Z0-9_.-]+)|killed (?<aFoe3>[a-zA-Z0-9_.-]+)",
        |c| {
            Ok(Some(Kind::KilledFoe(KilledFoe {
                foe_symbol: sym(&c, &["aFoe", "aFoe2", "aFoe3"]),
                kills_required: int(&c, &["kills", "kills2"])?.max(1),
                saying_id: int(&c, &["sayingID"])?,
            })))
        }
    );
    template!(
        r"toting (?<anItem>[a-zA-Z0-9_.]+) and (?<anNPC>[a-zA-Z0-9_.-]+) clicked saying (?<id>\d+)|toting (?<anItem2>[a-zA-Z0-9_.]+) and (?<anNPC2>[a-zA-Z0-9_.-]+) clicked saying (?<idName>\w+)|toting (?<anItem3>[a-zA-Z0-9_.]+) and (?<anNPC3>[a-zA-Z0-9_.-]+) clicked",
        |c| {
            Ok(Some(Kind::TotingItemAndClickedNpc(
                TotingItemAndClickedNpc {
                    item_symbol: sym(&c, &["anItem", "anItem2", "anItem3"]),
                    npc_symbol: sym(&c, &["anNPC", "anNPC2", "anNPC3"]),
                    id: id_or_name(&c, &["id"], "idName", ctx)?,
                },
            )))
        }
    );
    template!(
        r"daily from (?<hours1>\d+):(?<minutes1>\d+) to (?<hours2>\d+):(?<minutes2>\d+)",
        |c| {
            let at = |h: &str, m: &str| -> QResult<i64> {
                Ok(i64::from(int(&c, &[h])?) * 3600 + i64::from(int(&c, &[m])?) * 60)
            };
            Ok(Some(Kind::DailyFrom(DailyFrom {
                min_daily_seconds: at("hours1", "minutes1")?,
                max_daily_seconds: at("hours2", "minutes2")?,
                guard_anchor: None,
                guard_away: false,
            })))
        }
    );
    template!(
        r"dropped (?<anItem>[a-zA-Z0-9_.-]+) at (?<aPlace>[a-zA-Z0-9_.-]+) saying (?<id>\d+)|dropped (?<anItem2>[a-zA-Z0-9_.-]+) at (?<aPlace2>[a-zA-Z0-9_.-]+)",
        |c| {
            Ok(Some(Kind::DroppedItemAtPlace(DroppedItemAtPlace {
                item_symbol: sym(&c, &["anItem", "anItem2"]),
                place_symbol: sym(&c, &["aPlace", "aPlace2"]),
                text_id: int(&c, &["id"])?,
                text_shown: false,
            })))
        }
    );
    template!(r"season (?<season>fall|summer|spring|winter)", |c| {
        Ok(Some(Kind::Season(Season {
            season: g(&c, &["season"]).unwrap_or("").to_string(),
        })))
    });
    template!(
        r"weather (?<weather>sunny|cloudy|overcast|fog|rain|thunder|snow)",
        |c| {
            Ok(Some(Kind::Weather(Weather {
                weather: g(&c, &["weather"]).unwrap_or("").to_string(),
            })))
        }
    );
    template!(
        r"climate (?<climate>desert2|desert|mountainwoods|mountain|rainforest|ocean|swamp|subtropical|hauntedwoodlands|woodlands)|climate (?<base>base) (?<climatebase>desert|mountain|temperate|swamp)",
        |c| {
            let mut climate = Climate {
                climate: -1,
                climate_base: String::new(),
            };
            if c.name("base").is_some() {
                climate.climate_base = g(&c, &["climatebase"]).unwrap_or("").to_string();
            } else {
                let name = g(&c, &["climate"]).unwrap_or("");
                climate.climate = QUEST_CLIMATES
                    .iter()
                    .find(|(n, _)| *n == name)
                    .map_or(-1, |(_, v)| *v);
            }
            Ok(Some(Kind::Climate(climate)))
        }
    );
    template!(r"end quest saying (?<id>\d+)|end quest", |c| Ok(Some(
        Kind::EndQuest(EndQuest {
            text_id: int(&c, &["id"])?
        })
    )));
    template!(
        r"prompt (?<id>\d+) yes (?<yesTaskName>[a-zA-Z0-9_.]+) no (?<noTaskName>[a-zA-Z0-9_.]+)|prompt (?<idName>\w+) yes (?<yesTaskName2>[a-zA-Z0-9_.]+) no (?<noTaskName2>[a-zA-Z0-9_.]+)",
        |c| {
            Ok(Some(Kind::Prompt(Prompt {
                id: id_or_name(&c, &["id"], "idName", ctx)?,
                yes_task_symbol: sym(&c, &["yesTaskName", "yesTaskName2"]),
                no_task_symbol: sym(&c, &["noTaskName", "noTaskName2"]),
            })))
        }
    );
    template!(r"say (?<id>\d+)|say (?<idName>\w+)", |c| Ok(Some(
        Kind::Say(Say {
            id: id_or_name(&c, &["id"], "idName", ctx)?
        })
    )));
    template!(
        r"play sound (?<sound>\w+) every (?<n1>\d+) minutes (?<count>\d+) times|play sound (?<sound2>\w+) (?<n1b>\d+) (?<n2>\d+)",
        |c| {
            // PlaySound.Create's catch: any failure leaves the line pending
            let made = (|| -> QResult<Kind> {
                let sound_name = g(&c, &["sound", "sound2"]).unwrap_or("").to_string();
                Ok(Kind::PlaySound(PlaySound {
                    interval: int(&c, &["n1", "n1b"])? * 60,
                    unknown: int(&c, &["n2"])?,
                    count: int(&c, &["count"])?,
                    last_time_played: ctx.world.now_seconds().floor() as i64,
                    sound_id: ctx.tables.sounds()?.int("id", &sound_name)?,
                    sound_name,
                    times_played: 0,
                }))
            })();
            Ok(made.ok())
        }
    );
    template!(
        r"start task (?<taskName>[a-zA-Z0-9_.]+)|setvar (?<setvarName>[a-zA-Z0-9_.]+)",
        |c| {
            Ok(Some(Kind::StartTask(StartTask {
                task_symbol: sym(&c, &["taskName", "setvarName"]),
            })))
        }
    );
    template!(r"clear [a-zA-Z0-9_.]+", |_c| {
        let task_symbols = js_split_words(js_trim_end(line))
            .into_iter()
            .skip(1)
            .map(Symbol::new)
            .collect();
        Ok(Some(Kind::ClearTask(ClearTask { task_symbols })))
    });
    template!(r"log (?<id>\d+)( step)? (?<step>\d+)", |c| {
        Ok(Some(Kind::LogMessage(LogMessage {
            message_id: int(&c, &["id"])?,
            step_id: int(&c, &["step"])?,
        })))
    });
    template!(r"pick one of [a-zA-Z0-9_.]+", |_c| {
        let words = js_split_words(js_trim(line));
        let task_symbols: Vec<Symbol> = words
            .iter()
            .skip(3)
            .filter(|s| !s.is_empty())
            .map(|s| Symbol::new(s))
            .collect();
        Ok((words.len() >= 4 && !task_symbols.is_empty())
            .then_some(Kind::PickOneOf(PickOneOf { task_symbols })))
    });
    template!(r"remove log step (?<step>\d+)", |c| Ok(Some(
        Kind::RemoveLogMessage(RemoveLogMessage {
            step_id: int(&c, &["step"])?
        })
    )));
    template!(r"play video (?<vidNum>\d+)", |c| {
        let num = g(&c, &["vidNum"]).unwrap_or("");
        Ok((!num.is_empty() && num.len() <= 4).then(|| {
            Kind::PlayVideo(PlayVideo {
                video_name: format!("ANIM{num:0>4}.VID"),
            })
        }))
    });
    template!(
        r"pc at (?<aPlace>[a-zA-Z0-9_.-]+) set (?<aTask>[a-zA-Z0-9_.]+) saying (?<id>\d+)|pc at (?<aPlace2>[a-zA-Z0-9_.-]+) set (?<aTask2>[a-zA-Z0-9_.]+)|pc at (?<aPlace3>[a-zA-Z0-9_.-]+) do (?<aTask3>[a-zA-Z0-9_.]+) saying (?<id2>\d+)|pc at (?<aPlace4>[a-zA-Z0-9_.-]+) do (?<aTask4>[a-zA-Z0-9_.]+)|pc at any (?<placeType>\w+) set (?<aTask5>[a-zA-Z0-9_.]+) saying (?<id3>\d+)|pc at any (?<placeType2>\w+) set (?<aTask6>[a-zA-Z0-9_.]+)|pc at any (?<placeType3>\w+) do (?<aTask7>[a-zA-Z0-9_.]+) saying (?<id4>\d+)|pc at any (?<placeType4>\w+) do (?<aTask8>[a-zA-Z0-9_.]+)",
        |c| {
            let mut pc = PcAt {
                place_symbol: None,
                task_symbol: sym(
                    &c,
                    &[
                        "aTask", "aTask2", "aTask3", "aTask4", "aTask5", "aTask6", "aTask7",
                        "aTask8",
                    ],
                ),
                text_id: int(&c, &["id", "id2", "id3", "id4"])?,
                text_shown: false,
                p1: None,
                p2: None,
                p3: None,
            };
            match g(&c, &["placeType", "placeType2", "placeType3", "placeType4"]) {
                None => {
                    pc.place_symbol = Some(sym(&c, &["aPlace", "aPlace2", "aPlace3", "aPlace4"]))
                }
                Some(place_type) => {
                    let table = ctx.tables.places()?;
                    if !table.has_value(place_type) {
                        return err(format!(
                            "PcAt: Could not find place type name in data table: '{place_type}'"
                        ));
                    }
                    let p1 = custom_parse_int(table.value("p1", place_type)?)?;
                    if p1 != 0 && p1 != 1 {
                        return err("PcAt: This trigger condition can only be used with building types (p1=0) and dungeon types (p1=1) in Quests-Places table.");
                    }
                    pc.p1 = Some(p1);
                    pc.p2 = Some(custom_parse_int(table.value("p2", place_type)?)?);
                    pc.p3 = Some(custom_parse_int(table.value("p3", place_type)?)?);
                }
            }
            Ok(Some(Kind::PcAt(pc)))
        }
    );
    template!(r"create npc at (?<aPlace>[a-zA-Z0-9_.-]+)", |c| Ok(Some(
        Kind::CreateNpcAt(CreateNpcAt {
            place_symbol: sym(&c, &["aPlace"])
        })
    )));
    template!(r"create npc (?<anNPC>[a-zA-Z0-9_.-]+)", |c| Ok(Some(
        Kind::CreateNpc(CreateNpc {
            npc_symbol: sym(&c, &["anNPC"])
        })
    )));
    template!(
        r"place npc (?<anNPC>[a-zA-Z0-9_.-]+) at (?<aPlace>[a-zA-Z0-9_.-]+) marker (?<marker>\d+)|place npc (?<anNPC2>[a-zA-Z0-9_.-]+) at (?<aPlace2>[a-zA-Z0-9_.-]+)",
        |c| {
            Ok(Some(Kind::PlaceNpc(PlaceNpc {
                npc_symbol: sym(&c, &["anNPC", "anNPC2"]),
                place_symbol: sym(&c, &["aPlace", "aPlace2"]),
                marker: marker_of(&c, "marker")?,
            })))
        }
    );
    template!(
        r"place item (?<anItem>[a-zA-Z0-9_.-]+) at (?<aPlace>[a-zA-Z0-9_.-]+) marker (?<marker>\d+)|place item (?<anItem2>[a-zA-Z0-9_.-]+) at (?<aPlace2>[a-zA-Z0-9_.-]+) questmarker (?<questmarker>\d+)|place item (?<anItem3>[a-zA-Z0-9_.-]+) at (?<aPlace3>[a-zA-Z0-9_.-]+) (?<anymarker>anymarker)|place item (?<anItem4>[a-zA-Z0-9_.-]+) at (?<aPlace4>[a-zA-Z0-9_.-]+)",
        |c| {
            let mut item = PlaceItem {
                item_symbol: sym(&c, &["anItem", "anItem2", "anItem3", "anItem4"]),
                place_symbol: sym(&c, &["aPlace", "aPlace2", "aPlace3", "aPlace4"]),
                marker: marker_of(&c, "marker")?,
                marker_preference: 0,
            };
            if c.name("questmarker").is_some() {
                item.marker = int(&c, &["questmarker"])?;
                item.marker_preference = 1;
            }
            if c.name("anymarker").is_some() {
                item.marker_preference = 2;
            }
            Ok(Some(Kind::PlaceItem(item)))
        }
    );
    template!(
        r"give pc (?<nothing>nothing)|give pc (?<anItem>[a-zA-Z0-9_.]+) notify (?<id>\d+)|give pc (?<anItem2>[a-zA-Z0-9_.]+) (?<silently>silently)|give pc (?<anItem3>[a-zA-Z0-9_.]+)",
        |c| {
            Ok(Some(Kind::GivePc(GivePc {
                item_symbol: sym(&c, &["anItem", "anItem2", "anItem3"]),
                text_id: int(&c, &["id"])?,
                is_nothing: c.name("nothing").is_some(),
                silently: c.name("silently").is_some(),
                offer_immediately: false,
                waiting_for_town: false,
                ticks_until_fire: 0,
            })))
        }
    );
    template!(
        r"give item (?<anItem>[a-zA-Z0-9_.]+) to (?<aResource>[a-zA-Z0-9_.]+)",
        |c| {
            Ok(Some(Kind::GiveItem(GiveItem {
                item_symbol: sym(&c, &["anItem"]),
                target_symbol: sym(&c, &["aResource"]),
            })))
        }
    );
    template!(
        r"(?<start>start) timer (?<symbol>[a-zA-Z0-9_.-]+)|stop timer (?<sym2>[a-zA-Z0-9_.-]+)",
        |c| {
            Ok(Some(Kind::StartStopTimer(StartStopTimer {
                is_start_timer: c.name("start").is_some(),
                target_symbol: sym(&c, &["symbol", "sym2"]),
            })))
        }
    );
    template!(
        r"create foe (?<symbol>[a-zA-Z0-9_.-]+) every (?<minutes>\d+) minutes (?<infinite>indefinitely) with (?<percent>\d+)% success|create foe (?<symbol2>[a-zA-Z0-9_.-]+) every (?<minutes2>\d+) minutes (?<count>\d+) times with (?<percent2>\d+)% success|(?<send>send) (?<symbol3>[a-zA-Z0-9_.-]+) every (?<minutes3>\d+) minutes (?<count2>\d+) times with (?<percent3>\d+)% success|(?<send2>send) (?<symbol4>[a-zA-Z0-9_.-]+) every (?<minutes4>\d+) minutes with (?<percent4>\d+)% success",
        |c| {
            let mut spawn_max_times = match g(&c, &["count", "count2"]) {
                Some(n) => parse_int(Some(n))?,
                None => 0,
            };
            if c.name("infinite").is_some() {
                spawn_max_times = -1;
            }
            let is_send_action = c.name("send").is_some() || c.name("send2").is_some();
            if is_send_action && spawn_max_times == 0 {
                spawn_max_times = -1;
            }
            let mut msg_message_id = -1;
            let rest = &line[c.get(0).map_or(0, |m| m.end())..];
            for m in compile!(r"msg (?<msgId>\d+)").captures_iter(rest) {
                msg_message_id = int(&m, &["msgId"])?;
            }
            Ok(Some(Kind::CreateFoe(CreateFoe {
                foe_symbol: sym(&c, &["symbol", "symbol2", "symbol3", "symbol4"]),
                last_spawn_time: 0,
                spawn_interval: int(&c, &["minutes", "minutes2", "minutes3", "minutes4"])? * 60,
                spawn_max_times,
                spawn_chance: int(&c, &["percent", "percent2", "percent3", "percent4"])?,
                spawn_counter: 0,
                is_send_action,
                msg_message_id,
                last_tick: None,
                spawn_in_progress: false,
                pending_foes: 0,
                pending_spawned: 0,
            })))
        }
    );
    template!(
        r"place foe (?<aFoe>[a-zA-Z0-9_.-]+) at (?<aPlace>[a-zA-Z0-9_.-]+) marker (?<marker>\d+)|place foe (?<aFoe2>[a-zA-Z0-9_.-]+) at (?<aPlace2>[a-zA-Z0-9_.-]+)",
        |c| {
            Ok(Some(Kind::PlaceFoe(PlaceFoe {
                foe_symbol: sym(&c, &["aFoe", "aFoe2"]),
                place_symbol: sym(&c, &["aPlace", "aPlace2"]),
                marker: marker_of(&c, "marker")?,
            })))
        }
    );
    template!(
        r"hide npc (?<anNPC>[a-zA-Z0-9_.-]+)|hide (?<anNPC2>[a-zA-Z0-9_.-]+)",
        |c| Ok(Some(Kind::HideNpc(HideNpc {
            npc_symbol: sym(&c, &["anNPC", "anNPC2"])
        })))
    );
    template!(
        r"restore npc (?<anNPC>[a-zA-Z0-9_.-]+)|restore (?<anNPC2>[a-zA-Z0-9_.-]+)",
        |c| Ok(Some(Kind::RestoreNpc(RestoreNpc {
            npc_symbol: sym(&c, &["anNPC", "anNPC2"])
        })))
    );
    template!(
        r"add (?<anNPC>[a-zA-Z0-9_.-]+) face saying (?<sayingID>\d+)|add (?<anNPC2>[a-zA-Z0-9_.-]+) face|add foe (?<aFoe>[a-zA-Z0-9_.-]+) face saying (?<sayingID2>\d+)|add foe (?<aFoe2>[a-zA-Z0-9_.-]+) face",
        |c| {
            Ok(Some(Kind::AddFace(AddFace {
                person_symbol: sym(&c, &["anNPC", "anNPC2"]),
                foe_symbol: sym(&c, &["aFoe", "aFoe2"]),
                saying_id: int(&c, &["sayingID", "sayingID2"])?,
            })))
        }
    );
    template!(
        r"drop (?<anNPC>[a-zA-Z0-9_.-]+) face|drop foe (?<aFoe>[a-zA-Z0-9_.-]+) face",
        |c| {
            Ok(Some(Kind::DropFace(DropFace {
                person_symbol: sym(&c, &["anNPC"]),
                foe_symbol: sym(&c, &["aFoe"]),
            })))
        }
    );
    template!(
        r"get item (?<anItem>[a-zA-Z0-9_.]+) saying (?<id>\d+)|get item (?<anItem2>[a-zA-Z0-9_.]+)",
        |c| {
            Ok(Some(Kind::GetItem(GetItem {
                item_symbol: sym(&c, &["anItem", "anItem2"]),
                text_id: int(&c, &["id"])?,
                the_reward: false,
            })))
        }
    );
    template!(
        r"start quest (?<questIndex1>\d+) (?<questIndex2>\d+)|start quest (?<questName>\w+)",
        |c| {
            Ok(Some(Kind::StartQuest(StartQuest {
                quest_index1: int(&c, &["questIndex1"])?,
                quest_index2: int(&c, &["questIndex2"])?,
                quest_name: g(&c, &["questName"]).unwrap_or("").to_string(),
            })))
        }
    );
    template!(
        r"run quest (?<questName>\w+) then (?<successTask>[a-zA-Z0-9_.]+) or (?<failureTask>[a-zA-Z0-9_.]+)",
        |c| {
            Ok(Some(Kind::RunQuest(RunQuest {
                quest_name: g(&c, &["questName"]).unwrap_or("").to_string(),
                success_symbol: sym(&c, &["successTask"]),
                failure_symbol: sym(&c, &["failureTask"]),
                quest_started: false,
                quest_uid: None,
                live: false,
            })))
        }
    );
    template!(r"unset [a-zA-Z0-9_.]+", |_c| {
        let task_symbols = js_split_words(js_trim_end(line))
            .into_iter()
            .skip(1)
            .map(Symbol::new)
            .collect();
        Ok(Some(Kind::UnsetTask(UnsetTask { task_symbols })))
    });
    template!(
        r"change repute with (?<target>[a-zA-Z0-9_.-]+) by (?<sign>[+-])(?<amount>\d+)",
        |c| {
            let sign = if g(&c, &["sign"]) == Some("-") { -1 } else { 1 };
            Ok(Some(Kind::ChangeReputeWith(ChangeReputeWith {
                target: sym(&c, &["target"]),
                amount: sign * int(&c, &["amount"])?,
            })))
        }
    );
    template!(
        r"repute with (?<npcSymbol>[a-zA-Z0-9_.-]+) exceeds (?<minReputation>\d+) do (?<taskSymbol>[a-zA-Z0-9_.]+)",
        |c| {
            Ok(Some(Kind::ReputeExceedsDo(ReputeExceedsDo {
                npc_symbol: sym(&c, &["npcSymbol"]),
                task_symbol: sym(&c, &["taskSymbol"]),
                min_reputation: int(&c, &["minReputation"])?,
            })))
        }
    );
    template!(
        r"reveal (?<aPlace>[a-zA-Z0-9_.-]+) (?<readMap>readmap)|reveal (?<aPlace2>[a-zA-Z0-9_.-]+)",
        |c| {
            Ok(Some(Kind::RevealLocation(RevealLocation {
                place_symbol: sym(&c, &["aPlace", "aPlace2"]),
                read_map: c.name("readMap").is_some(),
            })))
        }
    );
    template!(r"restrain foe (?<aFoe>[a-zA-Z0-9_.-]+)", |c| Ok(Some(
        Kind::RestrainFoe(RestrainFoe {
            foe_symbol: sym(&c, &["aFoe"])
        })
    )));
    template!(r"make (?<target>[a-zA-Z0-9_.-]+) permanent", |c| Ok(Some(
        Kind::MakePermanent(MakePermanent {
            target: sym(&c, &["target"])
        })
    )));
    template!(
        r"have (?<targetItem>[a-zA-Z0-9_.-]+) set (?<targetTask>[a-zA-Z0-9_.-]+)",
        |c| {
            Ok(Some(Kind::HaveItem(HaveItem {
                target_item: sym(&c, &["targetItem"]),
                target_task: sym(&c, &["targetTask"]),
            })))
        }
    );
    template!(r"add (?<target>[a-zA-Z0-9_.-]+) as questor", |c| Ok(Some(
        Kind::AddAsQuestor(AddAsQuestor {
            target: sym(&c, &["target"])
        })
    )));
    template!(r"drop (?<target>[a-zA-Z0-9_.-]+) as questor", |c| Ok(Some(
        Kind::DropAsQuestor(DropAsQuestor {
            target: sym(&c, &["target"])
        })
    )));
    template!(
        r"(?<anItem>[a-zA-Z0-9_.-]+) used do (?<aTask>[a-zA-Z0-9_.-]+)|(?<anItem2>[a-zA-Z0-9_.-]+) used saying (?<textID>\d+) do (?<aTask2>[a-zA-Z0-9_.-]+)",
        |c| {
            Ok(Some(Kind::ItemUsedDo(ItemUsedDo {
                item_symbol: sym(&c, &["anItem", "anItem2"]),
                task_symbol: sym(&c, &["aTask", "aTask2"]),
                text_id: int(&c, &["textID"])?,
            })))
        }
    );
    template!(
        r"take (?<anItem>[a-zA-Z0-9_.]+) from pc saying (?<id>\d+)|take (?<anItem2>[a-zA-Z0-9_.]+) from pc",
        |c| {
            Ok(Some(Kind::TakeItem(TakeItem {
                item_symbol: sym(&c, &["anItem", "anItem2"]),
                text_id: int(&c, &["id"])?,
            })))
        }
    );
    template!(
        r"teleport pc to (?<aPlace>[a-zA-Z0-9_.-]+)|transfer pc inside (?<aPlace2>[a-zA-Z0-9_.-]+) marker (?<marker>\d+)",
        |c| {
            Ok(Some(Kind::TeleportPc(TeleportPc {
                target_place: sym(&c, &["aPlace", "aPlace2"]),
                target_marker: marker_of(&c, "marker")?,
                resume_marker: None,
            })))
        }
    );
    template!(
        r"dialog link for location (?<aSite>[a-zA-Z0-9_.-]+) person (?<anNPC>[a-zA-Z0-9_.-]+) item (?<anItem>[a-zA-Z0-9_.-]+)|dialog link for location (?<aSite2>[a-zA-Z0-9_.-]+) person (?<anNPC2>[a-zA-Z0-9_.-]+)|dialog link for location (?<aSite3>[a-zA-Z0-9_.-]+) item (?<anItem3>[a-zA-Z0-9_.-]+)|dialog link for location (?<aSite4>[a-zA-Z0-9_.-]+)|dialog link for person (?<anNPC5>[a-zA-Z0-9_.-]+) item (?<anItem5>[a-zA-Z0-9_.-]+)|dialog link for person (?<anNPC6>[a-zA-Z0-9_.-]+)|dialog link for item (?<anItem7>[a-zA-Z0-9_.-]+)",
        |c| {
            Ok(Some(Kind::DialogLink(DialogLink {
                place_symbol: g(&c, &["aSite", "aSite2", "aSite3", "aSite4"]).map(Symbol::new),
                npc_symbol: g(&c, &["anNPC", "anNPC2", "anNPC5", "anNPC6"]).map(Symbol::new),
                item_symbol: g(&c, &["anItem", "anItem3", "anItem5", "anItem7"]).map(Symbol::new),
            })))
        }
    );
    template!(
        r"add dialog for location (?<aPlace>[a-zA-Z0-9_.-]+) person (?<anNPC>[a-zA-Z0-9_.-]+) item (?<anItem>[a-zA-Z0-9_.-]+)|add dialog for person (?<anNPC2>[a-zA-Z0-9_.-]+) item (?<anItem2>[a-zA-Z0-9_.-]+)|add dialog for location (?<aPlace3>[a-zA-Z0-9_.-]+) person (?<anNPC3>[a-zA-Z0-9_.-]+)|add dialog for location (?<aPlace4>[a-zA-Z0-9_.-]+) item (?<anItem4>[a-zA-Z0-9_.-]+)|add dialog for location (?<aPlace5>[a-zA-Z0-9_.-]+)|add dialog for person (?<anNPC6>[a-zA-Z0-9_.-]+)|add dialog for item (?<anItem7>[a-zA-Z0-9_.-]+)",
        |c| {
            Ok(Some(Kind::AddDialog(AddDialog {
                place_symbol: g(&c, &["aPlace", "aPlace3", "aPlace4", "aPlace5"]).map(Symbol::new),
                npc_symbol: g(&c, &["anNPC", "anNPC2", "anNPC3", "anNPC6"]).map(Symbol::new),
                item_symbol: g(&c, &["anItem", "anItem2", "anItem4", "anItem7"]).map(Symbol::new),
            })))
        }
    );
    template!(r"rumor mill (?<id>\d+)", |c| Ok(Some(Kind::RumorMill(
        RumorMill {
            id: int(&c, &["id"])?
        }
    ))));
    template!(
        r"make pc ill with (?<aDisease>[a-zA-Z0-9_.']+)(?: saying (?<id>\d+))?",
        |c| {
            let name = g(&c, &["aDisease"]).unwrap_or("");
            let disease_type = disease_id(name, "make pc ill with <aDisease>", ctx)?;
            Ok(Some(Kind::MakePcDiseased(MakePcDiseased {
                disease_type,
                text_id: int(&c, &["id"])?,
            })))
        }
    );
    template!(
        r"cure vampirism|cure lycanthropy|cure (?<aDisease>[a-zA-Z0-9_.']+)",
        |c| {
            let matched = c.get(0).map_or("", |m| m.as_str()).to_lowercase();
            let mut cure = CurePcDisease {
                disease_type: -1,
                is_cure_vampirism: false,
                is_cure_lycanthropy: false,
            };
            match matched.as_str() {
                "cure vampirism" => cure.is_cure_vampirism = true,
                "cure lycanthropy" => cure.is_cure_lycanthropy = true,
                _ => {
                    cure.disease_type =
                        disease_id(g(&c, &["aDisease"]).unwrap_or(""), "cure <aDisease>", ctx)?
                }
            }
            Ok(Some(Kind::CurePcDisease(cure)))
        }
    );
    template!(
        r"cast (?<aSpell>[a-zA-Z0-9'_.-]+) spell do (?<aTask>[a-zA-Z0-9_.-]+)",
        |c| {
            let name = g(&c, &["aSpell"]).unwrap_or("");
            let table = ctx.tables.spells()?;
            let mut spell_id = -1;
            let mut classic_effects = None;
            if table.has_value(name) {
                spell_id = parse_int(Some(table.value("id", name)?))?;
                classic_effects = ctx.world.classic_spell_effects(spell_id);
            }
            Ok(Some(Kind::CastSpellDo(CastSpellDo {
                spell_id,
                classic_effects,
                task_symbol: sym(&c, &["aTask"]),
                last_ready_spell: None,
                events_bound: true,
            })))
        }
    );
    template!(
        r"cast (?<effectKey>[a-zA-Z0-9_.-]+) effect do (?<aTask>[a-zA-Z0-9_.-]+)",
        |c| {
            Ok(Some(Kind::CastEffectDo(CastEffectDo {
                effect_key: g(&c, &["effectKey"]).unwrap_or("").to_string(),
                task_symbol: sym(&c, &["aTask"]),
                last_ready_spell: None,
                events_bound: true,
            })))
        }
    );
    template!(
        r"cast (?<aSpell>[a-zA-Z0-9'_.-]+) spell on (?<aFoe>[a-zA-Z0-9_.-]+)|cast (?<aCustomSpell>[a-zA-Z0-9_.-]+) custom spell on (?<aFoe2>[a-zA-Z0-9_.-]+)",
        |c| {
            let mut spell = QueuedSpell {
                classic_id: 0,
                custom_key: g(&c, &["aCustomSpell"]).unwrap_or("").to_string(),
            };
            if spell.custom_key.is_empty() {
                let table = ctx.tables.spells()?;
                let name = g(&c, &["aSpell"]).unwrap_or("");
                if table.has_value(name) {
                    spell.classic_id = parse_int(Some(table.value("id", name)?))?;
                }
            }
            Ok(Some(Kind::CastSpellOnFoe(CastSpellOnFoe {
                spell,
                foe_symbol: sym(&c, &["aFoe", "aFoe2"]),
            })))
        }
    );
    template!(r"remove foe (?<aFoe>[a-zA-Z0-9_.-]+)", |c| Ok(Some(
        Kind::RemoveFoe(RemoveFoe {
            foe_symbol: sym(&c, &["aFoe"])
        })
    )));
    template!(r"legal repute (?<amount>[+-]?\d+)", |c| Ok(Some(
        Kind::LegalRepute(LegalRepute {
            amount: int(&c, &["amount"])?
        })
    )));
    template!(r"mute npc (?<anNPC>[a-zA-Z0-9_.-]+)", |c| Ok(Some(
        Kind::MuteNpc(MuteNpc {
            npc_symbol: sym(&c, &["anNPC"])
        })
    )));
    template!(
        r"destroy npc (?<anNPC>[a-zA-Z0-9_.-]+)|destroy (?<anNPC2>[a-zA-Z0-9_.-]+)",
        |c| Ok(Some(Kind::DestroyNpc(DestroyNpc {
            npc_symbol: sym(&c, &["anNPC", "anNPC2"])
        })))
    );
    template!(
        r"worldupdate (?<type1>location) at (?<locationIndex1>\d+) in region (?<regionIndex1>\d+) variant (?<variant1>[a-zA-Z0-9_.-]+)|worldupdate (?<type2>locationnew) named (?<locationName2>.+) in region (?<regionIndex2>\d+) variant (?<variant2>[a-zA-Z0-9_.-]+)|worldupdate (?<type3>block) (?<blockName3>[a-zA-Z0-9_.-]+) at (?<locationIndex3>\d+) in region (?<regionIndex3>\d+) variant (?<variant3>[a-zA-Z0-9_.-]+)|worldupdate (?<type4>blockAll) (?<blockName4>[a-zA-Z0-9_.-]+) variant (?<variant4>[a-zA-Z0-9_.-]+)|worldupdate (?<type5>building) (?<blockName5>[a-zA-Z0-9_.-]+) (?<recordIndex5>\d+) at (?<locationIndex5>\d+) in region (?<regionIndex5>\d+) variant (?<variant5>[a-zA-Z0-9_.-]+)|worldupdate (?<type6>buildingAll) (?<blockName6>[a-zA-Z0-9_.-]+) (?<recordIndex6>\d+) variant (?<variant6>[a-zA-Z0-9_.-]+)",
        |c| {
            let pick = |stem: &str| {
                (1..=6).find_map(|i| c.name(&format!("{stem}{i}")).map(|m| m.as_str()))
            };
            let num =
                |stem: &str| -> QResult<i32> { pick(stem).map_or(Ok(0), |v| parse_int(Some(v))) };
            Ok(Some(Kind::WorldUpdate(WorldUpdate {
                kind: pick("type").unwrap_or("").to_string(),
                region_index: num("regionIndex")?,
                location_index: num("locationIndex")?,
                location_name: pick("locationName").unwrap_or("").to_string(),
                block_name: pick("blockName").unwrap_or("").to_string(),
                record_index: num("recordIndex")?,
                variant: pick("variant").unwrap_or("").to_string(),
            })))
        }
    );
    template!(r"enemies (?<op>makehostile|clear)", |c| Ok(Some(
        Kind::Enemies(Enemies {
            clear: g(&c, &["op"]) == Some("clear")
        })
    )));
    template!(
        r"clicked foe (?<aFoe>[a-zA-Z0-9_.-]+) and at least (?<goldAmount>\d+) gold otherwise do (?<taskName>[a-zA-Z0-9_.]+)|clicked foe (?<aFoe2>[a-zA-Z0-9_.-]+) say (?<id>\d+)|clicked foe (?<aFoe3>[a-zA-Z0-9_.-]+) say (?<idName>\w+)|clicked foe (?<aFoe4>[a-zA-Z0-9_.-]+)",
        |c| {
            Ok(Some(Kind::ClickedFoe(ClickedFoe {
                npc_symbol: sym(&c, &["aFoe", "aFoe2", "aFoe3", "aFoe4"]),
                id: id_or_name(&c, &["id"], "idName", ctx)?,
                gold_amount: int(&c, &["goldAmount"])?,
                task_symbol: sym(&c, &["taskName"]),
            })))
        }
    );
    template!(r"kill foe (?<aFoe>[a-zA-Z0-9_.-]+)", |c| Ok(Some(
        Kind::KillFoe(KillFoe {
            foe_symbol: sym(&c, &["aFoe"])
        })
    )));
    template!(
        r"pay (?<amount>\d+) (?<type>money|gold) do (?<paidTaskName>[a-zA-Z0-9_.]+) otherwise do (?<notTaskName>[a-zA-Z0-9_.]+)",
        |c| {
            Ok(Some(Kind::PayMoney(PayMoney {
                paid_task_symbol: sym(&c, &["paidTaskName"]),
                not_task_symbol: sym(&c, &["notTaskName"]),
                amount: int(&c, &["amount"])?,
                gold_only: g(&c, &["type"]) == Some("gold"),
            })))
        }
    );
    template!(r"journal note (?<id>\d+)", |c| Ok(Some(Kind::JournalNote(
        JournalNote {
            id: int(&c, &["id"])?
        }
    ))));
    template!(
        r"change foe (?<anNPC>[a-zA-Z0-9_.-]+) infighting (?<isAttackableByAI>[a-zA-Z]+)",
        |c| {
            let text = g(&c, &["isAttackableByAI"]).unwrap_or("");
            let is_attackable_by_ai = match js_trim(text).to_lowercase().as_str() {
                "true" => true,
                "false" => false,
                _ => {
                    return err(format!(
                        "ChangeFoeInfighting: '{text}' was not recognized as a valid Boolean"
                    ))
                }
            };
            Ok(Some(Kind::ChangeFoeInfighting(ChangeFoeInfighting {
                npc_symbol: sym(&c, &["anNPC"]),
                is_attackable_by_ai,
            })))
        }
    );
    template!(
        r"change foe (?<anNPC>[a-zA-Z0-9_.-]+) team (?<teamNumber>\d+)|change foe (?<anNPC2>[a-zA-Z0-9_.-]+) team (?<teamName>\w+)",
        |c| {
            let team_number = match c.name("teamNumber") {
                Some(n) => parse_int(Some(n.as_str()))?,
                None => {
                    let name = g(&c, &["teamName"]).unwrap_or("");
                    match MOBILE_TEAMS.iter().position(|t| *t == name) {
                        Some(i) => i as i32,
                        None => {
                            return err(format!(
                            "ChangeFoeTeam: Team {name} is not a known team from MobileTeams enum."
                        ))
                        }
                    }
                }
            };
            Ok(Some(Kind::ChangeFoeTeam(ChangeFoeTeam {
                npc_symbol: sym(&c, &["anNPC", "anNPC2"]),
                team_number,
            })))
        }
    );
    template!(r"play song (?<song>[a-zA-Z0-9_-]+)", |c| {
        let song = g(&c, &["song"]).unwrap_or("");
        if !SONG_FILES.contains(&song) {
            return err(format!(
                "PlaySong: Song file {song} is not a known song from MIDI.BSA"
            ));
        }
        Ok(Some(Kind::PlaySong(PlaySong {
            song_file: song.to_string(),
        })))
    });
    template!(r"setplayercrime (?<crime>[a-zA-Z_]+)", |c| {
        let crime = g(&c, &["crime"]).unwrap_or("");
        match CRIMES.iter().position(|n| *n == crime) {
            Some(i) => Ok(Some(Kind::SetPlayerCrime(SetPlayerCrime {
                player_crime: i as i32,
            }))),
            None => err(format!(
                "SetPlayerCrime: Crime {crime} is not a known crime from PlayerEntity.Crimes enum."
            )),
        }
    });
    // the reader sets `immediate` whatever the line says, as the JS reader does
    template!(r"spawncityguards (immediate)?", |_c| Ok(Some(
        Kind::SpawnCityGuards(SpawnCityGuards {
            immediate_spawn: true
        })
    )));
    template!(r"unrestrain foe (?<aFoe>[a-zA-Z0-9_.-]+)", |c| Ok(Some(
        Kind::UnrestrainFoe(UnrestrainFoe {
            foe_symbol: sym(&c, &["aFoe"])
        })
    )));
    template!(r"train pc (?<skillName>\w+)", |c| Ok(Some(Kind::TrainPc(
        TrainPc {
            skill: skill_index(g(&c, &["skillName"]).unwrap_or(""), "TrainPc")?
        }
    ))));
    template!(
        r"promptmulti (?<id>\d+) (?<opt1>[0-9]+)(:[a-zA-Z0-9]+)? (?<opt1TaskName>[a-zA-Z0-9_.]+) (?<opt2>[0-9]+)(:[a-zA-Z0-9]+)? (?<opt2TaskName>[a-zA-Z0-9_.]+) (?<opt3>[0-9]+)(:[a-zA-Z0-9]+)? (?<opt3TaskName>[a-zA-Z0-9_.]+) (?<opt4>[0-9]+)(:[a-zA-Z0-9]+)? (?<opt4TaskName>[a-zA-Z0-9_.]+)|promptmulti (?<id2>\d+) (?<opt1b>[0-9]+)(:[a-zA-Z0-9]+)? (?<opt1TaskName2>[a-zA-Z0-9_.]+) (?<opt2b>[0-9]+)(:[a-zA-Z0-9]+)? (?<opt2TaskName2>[a-zA-Z0-9_.]+) (?<opt3b>[0-9]+)(:[a-zA-Z0-9]+)? (?<opt3TaskName2>[a-zA-Z0-9_.]+)|promptmulti (?<id3>\d+) (?<opt1c>[0-9]+)(:[a-zA-Z0-9]+)? (?<opt1TaskName3>[a-zA-Z0-9_.]+) (?<opt2c>[0-9]+)(:[a-zA-Z0-9]+)? (?<opt2TaskName3>[a-zA-Z0-9_.]+)",
        |c| {
            let mut p = PromptMulti {
                id: int(&c, &["id", "id2", "id3"])?,
                opt1_button: int(&c, &["opt1", "opt1b", "opt1c"])?,
                opt2_button: int(&c, &["opt2", "opt2b", "opt2c"])?,
                opt3_button: 0,
                opt4_button: 0,
                opt1_task: Some(sym(&c, &["opt1TaskName", "opt1TaskName2", "opt1TaskName3"])),
                opt2_task: Some(sym(&c, &["opt2TaskName", "opt2TaskName2", "opt2TaskName3"])),
                opt3_task: None,
                opt4_task: None,
            };
            if let Some(name) = g(&c, &["opt3TaskName", "opt3TaskName2"]) {
                p.opt3_button = int(&c, &["opt3", "opt3b"])?;
                p.opt3_task = Some(Symbol::new(name));
            }
            if let Some(name) = g(&c, &["opt4TaskName"]) {
                p.opt4_button = int(&c, &["opt4"])?;
                p.opt4_task = Some(Symbol::new(name));
            }
            Ok(Some(Kind::PromptMulti(p)))
        }
    );
    // the questlines' six, after DFU's (a first-match scan; no DFU pattern claims these lines)
    template!(
        r"^\s*ask (?<id>\d+) choices (?<rest>(?:\d+ [a-zA-Z0-9_.]+\s*){2,4})$",
        |c| {
            let words = js_split_words(g(&c, &["rest"]).unwrap_or("").trim());
            if !words.len().is_multiple_of(2) {
                return Ok(None);
            }
            let mut a = QlAsk {
                id: int(&c, &["id"])?,
                choice_ids: Vec::new(),
                choice_tasks: Vec::new(),
            };
            for w in words.chunks(2) {
                a.choice_ids.push(w[0].parse().unwrap_or(0));
                a.choice_tasks.push(Symbol::new(w[1]));
            }
            Ok(Some(Kind::QlAsk(a)))
        }
    );
    template!(r"^\s*outcome (?<name>[a-zA-Z0-9_.]+)\s*$", |c| {
        Ok(Some(Kind::QlOutcome(QlOutcome {
            outcome_symbol: sym(&c, &["name"]),
        })))
    });
    template!(
        r"^\s*ql act (?<kind>[a-z][a-z0-9-]{0,39}) (?<n>\d+)\s*$",
        |c| {
            let count = g(&c, &["n"])
                .and_then(|n| n.parse::<f64>().ok())
                .unwrap_or(1.0)
                .max(1.0) as i64;
            Ok(Some(Kind::QlAct(QlAct {
                kind: g(&c, &["kind"]).unwrap_or("").into(),
                count,
                from: None,
            })))
        }
    );
    template!(r"^\s*ql paid\s*$", |_c| Ok(Some(Kind::QlPaid(QlPaid {}))));
    template!(
        r"^\s*ql name (?<sym>_[a-zA-Z0-9_.]+_) (?<given>[A-Za-z][A-Za-z'_-]{0,47})(?: (?<gender>female|male))?\s*$",
        |c| {
            Ok(Some(Kind::QlName(QlName {
                person_symbol: sym(&c, &["sym"]),
                given: g(&c, &["given"]).unwrap_or("").replace('_', " "),
                gender: g(&c, &["gender"]).unwrap_or("").into(),
            })))
        }
    );
    template!(r"^\s*ql gone((?: _[a-zA-Z0-9_.]+_){1,4})\s*$", |c| {
        let foes = c
            .get(1)
            .map_or("", |m| m.as_str())
            .split_whitespace()
            .map(Symbol::new)
            .collect();
        Ok(Some(Kind::QlGone(QlGone {
            foe_symbols: foes,
            seen: false,
        })))
    });
    Ok(None)
}

/// A `marker N` group: -1 where the line names none.
fn marker_of(c: &Captures, name: &str) -> QResult<i32> {
    match c.name(name) {
        Some(m) => parse_int(Some(m.as_str())),
        None => Ok(-1),
    }
}

fn skill_index(name: &str, who: &str) -> QResult<i32> {
    match SKILLS.iter().position(|s| *s == name) {
        Some(i) => Ok(i as i32),
        None => err(format!(
            "{who}: Skill name {name} is not a known Daggerfall skill"
        )),
    }
}

fn disease_id(name: &str, who: &str, ctx: &ParseCtx) -> QResult<i32> {
    let table = ctx.tables.diseases()?;
    if !table.has_value(name) {
        return err(format!("{who} could not find disease matching '{name}'. See 'Quests-Diseases' table for valid disease names."));
    }
    parse_int(Some(table.value("id", name)?))
}

/// `getIndividualFactionID`: the Quests-Factions row's `p3`, -1 where it has none.
fn individual_faction_id(name: &str, ctx: &ParseCtx) -> QResult<i32> {
    let table = ctx.tables.factions()?;
    if !table.has_value(name) {
        return Ok(-1);
    }
    parse_int(Some(table.value("p3", name)?))
}

fn person<'q>(q: &'q mut Quest, s: &Symbol) -> Option<&'q mut crate::resource::Person> {
    q.resource_mut(&s.name).and_then(Resource::person_mut)
}

fn foe<'q>(q: &'q mut Quest, s: &Symbol) -> Option<&'q mut crate::resource::Foe> {
    q.resource_mut(&s.name).and_then(Resource::foe_mut)
}

fn item<'q>(q: &'q mut Quest, s: &Symbol) -> Option<&'q mut crate::resource::Item> {
    q.resource_mut(&s.name).and_then(Resource::item_mut)
}

fn is_place(q: &Quest, s: &Symbol) -> bool {
    q.resource(&s.name).and_then(Resource::place).is_some()
}

fn missing<T>(what: &str, s: &Symbol) -> QResult<T> {
    err(format!("Could not find {what} resource symbol {}", s.name))
}

impl Action {
    /// The type name a save writes.
    pub fn type_name(&self) -> &'static str {
        self.kind.type_name()
    }

    /// The action's own save data (`getSaveData`).
    pub fn save_data(&self) -> Value {
        serde_json::to_value(&self.kind).unwrap_or(Value::Null)
    }

    /// A condition the task waits on.
    pub fn is_trigger_condition(&self) -> bool {
        use Kind::*;
        matches!(
            self.kind,
            WhenPcEntersExits(_)
                | WhenNpcIsAvailable(_)
                | WhenReputeWith(_)
                | WhenSkillLevel(_)
                | WhenAttributeLevel(_)
                | WhenTask(_)
                | ClickedNpc(_)
                | ClickedItem(_)
                | ClickedFoe(_)
                | LevelCompleted(_)
                | InjuredFoe(_)
                | KilledFoe(_)
                | TotingItemAndClickedNpc(_)
                | DailyFrom(_)
                | DroppedItemAtPlace(_)
                | Season(_)
                | Weather(_)
                | Climate(_)
                | QlAct(_)
                | QlGone(_)
        )
    }

    /// A condition read every tick, set or not, that can clear its task as well as set it.
    pub fn is_always_on(&self) -> bool {
        use Kind::*;
        matches!(
            self.kind,
            WhenTask(_)
                | DailyFrom(_)
                | DroppedItemAtPlace(_)
                | Season(_)
                | Weather(_)
                | Climate(_)
                | WhenNpcIsAvailable(_)
                | WhenReputeWith(_)
        )
    }

    fn allow_rearm(&self) -> bool {
        use Kind::*;
        !matches!(
            self.kind,
            EndQuest(_)
                | Say(_)
                | Prompt(_)
                | PromptMulti(_)
                | AddFace(_)
                | GivePc(_)
                | StartQuest(_)
                | ChangeReputeWith(_)
                | JournalNote(_)
                | TrainPc(_)
                | RunQuest(_)
                | QlAsk(_)
        )
    }

    fn set_complete(&mut self) {
        self.is_complete = true;
        match &mut self.kind {
            Kind::CastSpellDo(a) => a.events_bound = false,
            Kind::CastEffectDo(a) => a.events_bound = false,
            _ => {}
        }
    }

    /// The task a prompt's answer sets.
    pub(crate) fn prompt_choice(&self, button: i32) -> Option<Symbol> {
        match &self.kind {
            Kind::Prompt(p) => Some(if button != 0 {
                p.yes_task_symbol.clone()
            } else {
                p.no_task_symbol.clone()
            }),
            Kind::PromptMulti(p) => [
                (p.opt1_button, &p.opt1_task),
                (p.opt2_button, &p.opt2_task),
                (p.opt3_button, &p.opt3_task),
                (p.opt4_button, &p.opt4_task),
            ]
            .into_iter()
            .find(|(b, _)| *b == button)
            .and_then(|(_, t)| t.clone()),
            _ => None,
        }
    }

    /// `initialiseOnSet`: the action's task was just set.
    pub(crate) fn initialise_on_set(&mut self) {
        if let Kind::CreateFoe(a) = &mut self.kind {
            a.last_spawn_time = 0;
            a.spawn_counter = 0;
        }
    }

    /// A readied spell, for `cast ... do`.
    pub(crate) fn ready_spell(&mut self, spell: Option<&ReadySpell>) {
        match &mut self.kind {
            Kind::CastSpellDo(a) if a.events_bound => a.last_ready_spell = spell.cloned(),
            Kind::CastEffectDo(a) if a.events_bound => a.last_ready_spell = spell.cloned(),
            _ => {}
        }
    }

    /// `rearmAction`: a cleared task's actions may run again; `persist` is a `PersistUntil` task's own rearm.
    pub(crate) fn rearm(&mut self, q: &mut Quest, persist: bool, ctx: &mut Ctx) {
        if self.is_complete && self.allow_rearm() {
            self.is_complete = false;
        }
        match &mut self.kind {
            Kind::PlaySound(a) => {
                a.times_played = 0;
                a.last_time_played = ctx.world.now_seconds().floor() as i64;
            }
            Kind::MuteNpc(a) => match person(q, &a.npc_symbol) {
                None => self.is_complete = true,
                Some(p) if !persist => p.muted = false,
                Some(_) => {}
            },
            Kind::TeleportPc(a) => a.resume_marker = None,
            _ => {}
        }
    }

    /// `dispose`: the quest ended.
    pub(crate) fn dispose(&mut self, ctx: &mut Ctx) {
        if let Kind::WhenNpcIsAvailable(a) = &self.kind {
            ctx.host.remove_faction_listener(a.npc_faction_id);
        }
        if let Kind::RunQuest(a) = &mut self.kind {
            // a child held (`_quest`) and still running ends with its parent; the uid stays, as a save writes it
            if let Some(uid) = a.quest_uid.filter(|_| std::mem::take(&mut a.live)) {
                if ctx
                    .host
                    .quest_outcome(uid)
                    .is_some_and(|(complete, _)| !complete)
                {
                    ctx.host.tombstone(uid, ctx.world);
                }
            }
        }
    }

    /// `checkTrigger`: whether the condition holds this tick. `ti` and `i` are the task and the action's place.
    pub(crate) fn check_trigger(
        &mut self,
        q: &mut Quest,
        ti: usize,
        ctx: &mut Ctx,
    ) -> QResult<bool> {
        let uid = q.uid;
        let foe_click = self.kind.type_name() == "ClickedFoe";
        Ok(match &mut self.kind {
            Kind::WhenTask(a) => check_evaluations(&a.evaluations, q, ctx)?,
            Kind::ClickedNpc(ClickedNpc {
                npc_symbol,
                id,
                gold_amount,
                task_symbol,
            })
            | Kind::ClickedFoe(ClickedFoe {
                npc_symbol,
                id,
                gold_amount,
                task_symbol,
            }) => {
                if q.trigger_value(ti, ctx.globals) {
                    return Ok(true);
                }
                let Some(r) = q.resource(&npc_symbol.name) else {
                    return Ok(false);
                };
                let right_kind = if foe_click {
                    r.foe().is_some()
                } else {
                    r.person().is_some()
                };
                if !right_kind || !r.player_clicked {
                    return Ok(false);
                }
                if *gold_amount > 0 && !task_symbol.name.is_empty() {
                    if ctx.world.gold_pieces() >= i64::from(*gold_amount) {
                        ctx.world.deduct_gold_pieces(*gold_amount);
                    } else {
                        q.start_task(task_symbol, ctx);
                        return Ok(false);
                    }
                }
                if *id != 0 {
                    q.show_message_popup(*id, false, false, ctx.world)?;
                }
                q.schedule_click_rearm(&npc_symbol.name);
                true
            }
            Kind::ClickedItem(a) => {
                if q.trigger_value(ti, ctx.globals) {
                    return Ok(true);
                }
                let clicked = q
                    .resource(&a.item_symbol.name)
                    .filter(|r| r.item().is_some())
                    .is_some_and(|r| r.player_clicked);
                if clicked && a.id != 0 {
                    q.show_message_popup(a.id, false, false, ctx.world)?;
                }
                clicked
            }
            Kind::KilledFoe(a) => {
                let kills = q
                    .resource(&a.foe_symbol.name)
                    .and_then(Resource::foe)
                    .map(|f| f.kill_count);
                let done = kills.is_some_and(|k| k >= a.kills_required);
                if done && a.saying_id != 0 {
                    q.show_message_popup(a.saying_id, false, false, ctx.world)?;
                }
                done
            }
            Kind::InjuredFoe(a) => {
                let hurt = q
                    .resource(&a.foe_symbol.name)
                    .and_then(Resource::foe)
                    .is_some_and(|f| f.injured);
                if hurt && a.text_id != 0 {
                    q.show_message_popup(a.text_id, false, false, ctx.world)?;
                }
                hurt
            }
            Kind::LevelCompleted(a) => ctx.world.player_level() >= a.min_level_value,
            Kind::DailyFrom(a) => {
                let (hour, minute, _) = hour_minute_month(ctx.world.sky_seconds());
                let now = hour * 3600 + minute * 60;
                now >= a.min_daily_seconds && now <= a.max_daily_seconds
            }
            Kind::TotingItemAndClickedNpc(a) => {
                if q.trigger_value(ti, ctx.globals) {
                    return Ok(true);
                }
                let clicked = q
                    .resource(&a.npc_symbol.name)
                    .and_then(|r| r.person().map(|_| r.player_clicked));
                if q.resource(&a.item_symbol.name)
                    .and_then(Resource::item)
                    .is_none()
                    || clicked != Some(true)
                {
                    return Ok(false);
                }
                if !ctx.world.carries_quest_item(uid, &a.item_symbol.name) {
                    return Ok(false);
                }
                q.schedule_click_rearm(&a.npc_symbol.name);
                q.show_message_popup(a.id, false, false, ctx.world)?;
                ctx.world.release_quest_item(uid, &a.item_symbol.name);
                true
            }
            Kind::DroppedItemAtPlace(a) => {
                if q.trigger_value(ti, ctx.globals) {
                    return Ok(true);
                }
                if !is_place(q, &a.place_symbol) {
                    return Ok(false);
                }
                let here = ctx.world.player_at_place(uid, &a.place_symbol.name);
                let Some(it) = item(q, &a.item_symbol) else {
                    return Ok(false);
                };
                it.action_watching = true;
                it.allow_drop = here;
                if !here || !it.player_dropped {
                    return Ok(false);
                }
                if a.text_id != 0 && !a.text_shown {
                    q.show_message_popup(a.text_id, false, false, ctx.world)?;
                    a.text_shown = true;
                }
                self.is_complete = true;
                true
            }
            Kind::Season(a) => season_of(hour_minute_month(ctx.world.sky_seconds()).2) == a.season,
            Kind::Weather(a) => ctx.world.current_weather().is_some_and(|w| w == a.weather),
            Kind::Climate(a) => match ctx.world.current_climate() {
                None => false,
                Some(idx) if a.climate != -1 => idx == a.climate,
                Some(idx) => climate_base_of(idx) == Some(a.climate_base.as_str()),
            },
            Kind::WhenPcEntersExits(a) => {
                let in_rect = ctx.world.player_in_location_rect();
                if in_rect != a.was_in_rect {
                    a.was_in_rect = in_rect;
                    a.previous_location_type = a.current_location_type;
                    a.current_location_type = if in_rect {
                        ctx.world
                            .current_location_type()
                            .unwrap_or(LOCATION_TYPE_NONE)
                    } else {
                        LOCATION_TYPE_NONE
                    };
                }
                let entered = a.on_enter
                    && a.current_location_type != LOCATION_TYPE_NONE
                    && (a.index_exterior_type == -1
                        || a.index_exterior_type == a.current_location_type);
                let exited = !a.on_enter
                    && a.previous_location_type != LOCATION_TYPE_NONE
                    && (a.index_exterior_type == -1
                        || a.index_exterior_type == a.previous_location_type);
                entered || exited
            }
            Kind::WhenNpcIsAvailable(a) => {
                ctx.host.add_faction_listener(a.npc_faction_id, uid);
                let Some(clicked) = ctx.world.last_npc_clicked() else {
                    return Ok(false);
                };
                if a.click_memory == Some(clicked) {
                    return Ok(false);
                }
                a.click_memory = None;
                if clicked.0 != a.npc_faction_id {
                    return Ok(false);
                }
                let available = ctx.world.active_faction_persons(a.npc_faction_id) == 0;
                if available {
                    a.click_memory = Some(clicked);
                }
                available
            }
            Kind::WhenReputeWith(a) => ctx
                .world
                .faction_reputation(a.npc_faction_id)
                .is_some_and(|rep| rep >= a.min_rep_value),
            Kind::WhenSkillLevel(a) => ctx
                .world
                .skill(a.skill)
                .is_some_and(|v| v >= a.min_skill_value),
            Kind::WhenAttributeLevel(a) => ctx
                .world
                .stat(&a.attribute)
                .is_some_and(|v| v >= a.min_attribute_value),
            Kind::QlAct(a) => match q.ql.as_ref() {
                None => false,
                Some(st) => {
                    let heard = st.acts.get(&a.kind).copied().unwrap_or(0);
                    let from = *a.from.get_or_insert(heard);
                    heard - from >= a.count
                }
            },
            Kind::QlGone(a) => {
                let foes: Vec<&crate::resource::Resource> = a
                    .foe_symbols
                    .iter()
                    .filter_map(|s| q.resource(&s.name).filter(|r| r.foe().is_some()))
                    .collect();
                if foes.is_empty() {
                    return Ok(false);
                }
                let mut stands = false;
                for r in &foes {
                    match ctx.world.quest_foe_stands(uid, &r.symbol.name) {
                        None => return Ok(false),
                        Some(true) => stands = true,
                        Some(false) => {}
                    }
                }
                if stands {
                    a.seen = true;
                    return Ok(false);
                }
                let killed = foes[0]
                    .foe()
                    .is_some_and(|f| f.kill_count >= f.spawn_count.max(1));
                if !a.seen || killed {
                    return Ok(false);
                }
                a.seen = false;
                true
            }
            _ => false,
        })
    }

    /// `update`: the action's work while its task is set. An error ends the quest (the machine's catch).
    pub(crate) fn update(
        &mut self,
        q: &mut Quest,
        ti: usize,
        i: usize,
        ctx: &mut Ctx,
    ) -> QResult<()> {
        let uid = q.uid;
        let kind_name = self.kind.type_name();
        let done = match &mut self.kind {
            Kind::StartTask(a) => {
                q.start_task(&a.task_symbol, ctx);
                true
            }
            Kind::ClearTask(a) => {
                self.is_complete = true;
                for s in &a.task_symbols {
                    q.clear_task(s, ctx);
                }
                true
            }
            Kind::UnsetTask(a) => {
                self.is_complete = true;
                for s in &a.task_symbols {
                    if let Some(t) = q.task_index(&s.name) {
                        q.drop_task(t, ctx);
                    }
                }
                true
            }
            Kind::EndQuest(a) => {
                if a.text_id != 0 {
                    q.show_message_popup(a.text_id, false, false, ctx.world)?;
                }
                q.quest_break = true;
                if q.ticks_to_end <= 0 {
                    if let Some((layer, tables)) = ctx.host.questlines() {
                        layer.ending(q, ctx.world, ctx.globals, tables);
                    }
                }
                q.end_quest(ctx.world);
                true
            }
            Kind::StartStopTimer(a) => {
                let Some(ri) = q
                    .resource_index(&a.target_symbol.name)
                    .filter(|&r| q.resources[r].clock().is_some())
                else {
                    return Ok(());
                };
                if a.is_start_timer {
                    q.start_timer(ri, ctx.world, ctx.globals);
                } else {
                    q.stop_timer(ri);
                }
                true
            }
            Kind::Say(a) => {
                q.show_message_popup(a.id, true, false, ctx.world)?;
                true
            }
            Kind::LogMessage(a) => {
                q.add_log_step(a.step_id, a.message_id, ctx.world.world_seconds());
                true
            }
            Kind::RemoveLogMessage(a) => {
                q.remove_log_step(a.step_id);
                true
            }
            Kind::PickOneOf(a) => {
                // a copy kept in step with the party draws the share's one die, so both copies pick alike
                let u = match q.share_id.clone().filter(|_| ctx.host.shared_copy()) {
                    Some(id) => crate::share::shared_pick_roll(&id, &q.tasks[ti].symbol.name, i),
                    None => q.draw("actions.update"),
                };
                let n = a.task_symbols.len();
                let pick = ((u * n as f64).floor() as usize).min(n.saturating_sub(1));
                if let Some(s) = a.task_symbols.get(pick) {
                    q.start_task(s, ctx);
                }
                true
            }
            Kind::Prompt(p) => prompt(q, ti, i, p.id, None, ctx),
            Kind::PromptMulti(p) => {
                let mut buttons = vec![p.opt1_button, p.opt2_button];
                if p.opt3_task.is_some() {
                    buttons.push(p.opt3_button);
                }
                if p.opt4_task.is_some() {
                    buttons.push(p.opt4_button);
                }
                prompt(q, ti, i, p.id, Some(&buttons), ctx)
            }
            Kind::PlaySound(a) => {
                let now = ctx.world.now_seconds().floor() as i64;
                if a.last_time_played + i64::from(a.interval) <= now {
                    a.times_played += 1;
                    if (a.count == 0 || a.times_played <= a.count)
                        && ctx.world.play_sound(a.sound_id)
                    {
                        a.last_time_played = now;
                    }
                }
                false
            }
            Kind::PlayVideo(a) => {
                ctx.world.play_video(&a.video_name);
                true
            }
            Kind::PlaySong(a) => {
                let name = a.song_file.strip_prefix("song_").unwrap_or(&a.song_file);
                ctx.world.play_song(&format!("{}.HMI", name.to_uppercase()));
                true
            }
            Kind::HideNpc(HideNpc { npc_symbol }) | Kind::RestoreNpc(RestoreNpc { npc_symbol }) => {
                let hide = kind_name == "HideNpc";
                let Some(r) = q
                    .resource_mut(&npc_symbol.name)
                    .filter(|r| r.person().is_some())
                else {
                    return Ok(());
                };
                r.hidden = hide;
                true
            }
            Kind::MuteNpc(a) => {
                if let Some(p) = person(q, &a.npc_symbol) {
                    p.muted = true;
                }
                true
            }
            Kind::DestroyNpc(a) => {
                if let Some(p) = person(q, &a.npc_symbol) {
                    p.destroyed = true;
                }
                true
            }
            Kind::RestrainFoe(a) => {
                let Some(f) = foe(q, &a.foe_symbol) else {
                    return Ok(());
                };
                f.restrained = true;
                true
            }
            Kind::UnrestrainFoe(a) => {
                let Some(f) = foe(q, &a.foe_symbol) else {
                    return Ok(());
                };
                f.restrained = false;
                true
            }
            Kind::RemoveFoe(a) => {
                let Some(r) = q
                    .resource_mut(&a.foe_symbol.name)
                    .filter(|r| r.foe().is_some())
                else {
                    self.is_complete = true;
                    return missing("Foe", &a.foe_symbol);
                };
                r.hidden = true;
                true
            }
            Kind::KillFoe(a) => {
                let Some(f) = foe(q, &a.foe_symbol) else {
                    self.is_complete = true;
                    return missing("Foe", &a.foe_symbol);
                };
                f.death_trigger = true;
                true
            }
            Kind::AddAsQuestor(a) => {
                q.add_questor(&a.target)?;
                true
            }
            Kind::DropAsQuestor(a) => {
                if a.target.name.is_empty() {
                    return err("DropQuestor() must receive a named symbol.");
                }
                q.drop_questor(&a.target.name);
                true
            }
            Kind::AddFace(a) => {
                if a.saying_id != 0 {
                    q.show_message_popup(a.saying_id, true, false, ctx.world)?;
                }
                if let Some(name) = face_of(q, &a.person_symbol, &a.foe_symbol) {
                    ctx.world.add_face(uid, &name);
                }
                true
            }
            Kind::DropFace(a) => {
                if let Some(name) = face_of(q, &a.person_symbol, &a.foe_symbol) {
                    ctx.world.drop_face(uid, &name);
                }
                true
            }
            Kind::ItemUsedDo(a) => {
                let Some(it) = item(q, &a.item_symbol) else {
                    return Ok(());
                };
                it.action_watching = true;
                if !it.use_clicked {
                    return Ok(());
                }
                if a.text_id != 0 {
                    q.show_message_popup(a.text_id, false, false, ctx.world)?;
                }
                q.start_task(&a.task_symbol, ctx);
                if let Some(it) = item(q, &a.item_symbol) {
                    it.action_watching = false;
                }
                true
            }
            Kind::DialogLink(a) => {
                dialog_link(
                    q,
                    a.place_symbol.as_ref(),
                    a.npc_symbol.as_ref(),
                    a.item_symbol.as_ref(),
                    ctx,
                );
                true
            }
            Kind::AddDialog(a) => {
                let found = topics(
                    q,
                    a.place_symbol.as_ref(),
                    a.npc_symbol.as_ref(),
                    a.item_symbol.as_ref(),
                );
                for (name, kind) in found.into_iter().flatten() {
                    ctx.world.add_dialog(uid, &name, kind);
                }
                true
            }
            Kind::RumorMill(a) => {
                let id = q.message(a.id).map(|m| m.id);
                ctx.world.add_quest_rumor(uid, id);
                true
            }
            Kind::LegalRepute(a) => {
                ctx.world.change_legal_rep(a.amount);
                true
            }
            Kind::StartQuest(a) => {
                if a.quest_name.is_empty() && a.quest_index1 > 0 {
                    a.quest_name = format!("S{:07}", a.quest_index1);
                }
                ctx.host.start_quest(&a.quest_name, ctx.world);
                true
            }
            Kind::GivePc(a) => give_pc(a, q, ctx)?,
            Kind::GetItem(a) => {
                let Some(it) = item(q, &a.item_symbol) else {
                    return Ok(());
                };
                let (is_gold, gold_paid) = (it.is_gold, it.gold_paid);
                if is_gold && !gold_paid {
                    it.gold_paid = true;
                }
                ctx.world.release_quest_item(uid, &a.item_symbol.name);
                if is_gold {
                    if !gold_paid {
                        if a.the_reward {
                            quest_reward(q, Some(&a.item_symbol.name), ctx);
                        }
                        // read after the reward: a stamped quest's outcome scales it
                        let gold = item(q, &a.item_symbol).and_then(|i| i.gold).unwrap_or(0);
                        ctx.world.add_gold(gold);
                        ctx.world.add_hud_text(
                            &YOU_RECEIVE_GOLD_PIECES.replace("%s", &gold.to_string()),
                        );
                    }
                } else {
                    ctx.world
                        .give_item_to_player(uid, &a.item_symbol.name, true);
                }
                if a.text_id != 0 {
                    q.show_message_popup(a.text_id, false, false, ctx.world)?;
                }
                true
            }
            Kind::TakeItem(a) => {
                if item(q, &a.item_symbol).is_none() {
                    return Ok(());
                }
                ctx.world.release_quest_item(uid, &a.item_symbol.name);
                if a.text_id != 0 {
                    q.show_message_popup(a.text_id, false, false, ctx.world)?;
                }
                true
            }
            Kind::HaveItem(a) => {
                if item(q, &a.target_item).is_none() {
                    self.is_complete = true;
                    return missing("Item", &a.target_item);
                }
                if ctx.world.carries_quest_item(uid, &a.target_item.name) {
                    q.start_task(&a.target_task, ctx);
                }
                false
            }
            Kind::GiveItem(a) => {
                if item(q, &a.item_symbol).is_none() {
                    self.is_complete = true;
                    return missing("Item", &a.item_symbol);
                }
                let Some(target) = q.resource_mut(&a.target_symbol.name) else {
                    self.is_complete = true;
                    return err(format!(
                        "Could not find target resource symbol {}",
                        a.target_symbol.name
                    ));
                };
                let Some(f) = target.foe_mut() else {
                    // shortcut: a Person's copy waits for the scene's behaviour, which the host stands; headless it never comes
                    return Ok(());
                };
                if !f.item_queue.contains(&a.item_symbol) {
                    f.item_queue.push(a.item_symbol.clone());
                }
                if ctx.world.player_has_item(uid, &a.item_symbol.name) {
                    ctx.world.remove_item_from_player(uid, &a.item_symbol.name);
                }
                true
            }
            Kind::MakePermanent(a) => {
                let Some(it) = item(q, &a.target) else {
                    self.is_complete = true;
                    return missing("Item", &a.target);
                };
                it.made_permanent = true;
                if let Some(d) = &mut it.data {
                    crate::save::make_item_permanent(d);
                }
                ctx.world.make_held_items_permanent(uid, &a.target.name);
                true
            }
            Kind::PlaceNpc(a) => {
                q.ensure_site_link(&a.place_symbol)?;
                let Some(p) = person(q, &a.npc_symbol) else {
                    self.is_complete = true;
                    return missing("Person", &a.npc_symbol);
                };
                if p.destroyed || (p.is_individual && p.individual_at_home) {
                    self.is_complete = true;
                    return Ok(());
                }
                q.assign_quest_resource(&a.place_symbol, &a.npc_symbol, a.marker, 0)?;
                if let Some(p) = person(q, &a.npc_symbol) {
                    p.assigned_place = Some(a.place_symbol.clone());
                }
                if let Some(r) = q.resource_mut(&a.npc_symbol.name) {
                    r.hidden = false;
                }
                true
            }
            Kind::PlaceItem(a) => {
                q.ensure_site_link(&a.place_symbol)?;
                if item(q, &a.item_symbol).is_none() {
                    self.is_complete = true;
                    return missing("Item", &a.item_symbol);
                }
                q.assign_quest_resource(
                    &a.place_symbol,
                    &a.item_symbol,
                    a.marker,
                    a.marker_preference,
                )?;
                true
            }
            Kind::PlaceFoe(a) => {
                q.ensure_site_link(&a.place_symbol)?;
                if foe(q, &a.foe_symbol).is_none() {
                    self.is_complete = true;
                    return missing("Foe", &a.foe_symbol);
                }
                q.assign_quest_resource(&a.place_symbol, &a.foe_symbol, a.marker, 0)?;
                true
            }
            Kind::PcAt(a) => {
                let here = match &a.place_symbol {
                    Some(place) => {
                        if !is_place(q, place) {
                            return Ok(());
                        }
                        ctx.world.player_at_place(uid, &place.name)
                    }
                    None if a.p1 == Some(1) => ctx.world.player_at_dungeon_type(a.p2.unwrap_or(0)),
                    None => ctx
                        .world
                        .player_at_building_type(a.p2.unwrap_or(0), a.p3.unwrap_or(0)),
                };
                if here {
                    if a.text_id != 0 && !a.text_shown {
                        q.show_message_popup(a.text_id, false, false, ctx.world)?;
                        a.text_shown = true;
                    }
                    q.start_task(&a.task_symbol, ctx);
                } else {
                    q.clear_task(&a.task_symbol, ctx);
                }
                false
            }
            Kind::RevealLocation(a) => {
                if !is_place(q, &a.place_symbol) {
                    return Ok(());
                }
                ctx.world
                    .discover_location(uid, &a.place_symbol.name, a.read_map);
                true
            }
            Kind::TeleportPc(a) => {
                if ctx.world.is_respawning() {
                    return Ok(());
                }
                if let Some(marker) = a.resume_marker.take() {
                    ctx.world
                        .set_player_at_marker(uid, &a.target_place.name, marker);
                    self.is_complete = true;
                    return Ok(());
                }
                q.ensure_site_link(&a.target_place)?;
                let spawns = q
                    .resource(&a.target_place.name)
                    .and_then(Resource::place)
                    .and_then(|p| p.site.as_ref())
                    .map_or(0, |s| s.spawn_markers.len());
                if !ctx.world.respawn_player_at_site(uid, &a.target_place.name) {
                    return Ok(());
                }
                let at = usize::try_from(a.target_marker)
                    .ok()
                    .filter(|&m| m < spawns)
                    .unwrap_or(0);
                a.resume_marker = Some(at);
                false
            }
            Kind::ChangeReputeWith(a) => {
                if let Some(p) = person(q, &a.target) {
                    // ChangeReputeWith also tells the character's home online (questHome.js questRegardTold): the host's
                    ctx.world
                        .change_reputation(p.faction_id.unwrap_or(0), a.amount, true);
                }
                true
            }
            Kind::ReputeExceedsDo(a) => {
                let Some(p) = person(q, &a.npc_symbol) else {
                    return Ok(());
                };
                if ctx.world.reputation(p.faction_id.unwrap_or(0)) < a.min_reputation {
                    return Ok(());
                }
                q.start_task(&a.task_symbol, ctx);
                true
            }
            Kind::CreateNpc(a) => {
                if person(q, &a.npc_symbol).is_none() {
                    self.is_complete = true;
                    return missing("Person", &a.npc_symbol);
                }
                // `placeAtHome`: a Person with a home the world gave stands there; the home is the host's to bind
                true
            }
            Kind::CreateNpcAt(_) => true,
            Kind::CreateFoe(a) => return create_foe(a, &mut self.is_complete, q, ctx),
            Kind::CastSpellOnFoe(a) => {
                let Some(f) = foe(q, &a.foe_symbol) else {
                    self.is_complete = true;
                    return err(format!(
                        "CastSpellOnFoe could not find Foe with symbol name {}",
                        a.foe_symbol.name
                    ));
                };
                f.spell_queue.push(a.spell.clone());
                true
            }
            Kind::MakePcDiseased(a) => {
                if a.disease_type != -1 {
                    ctx.world.make_pc_diseased(a.disease_type);
                }
                if a.text_id != 0 {
                    q.show_message_popup(a.text_id, false, false, ctx.world)?;
                }
                true
            }
            Kind::CurePcDisease(a) => {
                if a.disease_type != -1 {
                    ctx.world.cure_disease(a.disease_type);
                } else if a.is_cure_vampirism {
                    ctx.world.end_vampirism();
                } else if a.is_cure_lycanthropy {
                    ctx.world.end_lycanthropy();
                }
                true
            }
            Kind::CastSpellDo(a) => {
                if a.spell_id != -1 && a.classic_effects.is_none() {
                    a.classic_effects = ctx.world.classic_spell_effects(a.spell_id);
                }
                let ready = a.last_ready_spell.take();
                match (&a.classic_effects, ready) {
                    (Some(effects), Some(ready))
                        if a.spell_id != -1
                            && effects.as_array().is_some_and(|e| !e.is_empty()) =>
                    {
                        if !ctx.world.ready_spell_matches(&ready, effects) {
                            return Ok(());
                        }
                        q.start_task(&a.task_symbol, ctx);
                        true
                    }
                    _ => return Ok(()),
                }
            }
            Kind::CastEffectDo(a) => {
                let Some(ready) = a.last_ready_spell.take() else {
                    return Ok(());
                };
                if a.effect_key.is_empty() || !ready.effect_keys.contains(&a.effect_key) {
                    return Ok(());
                }
                q.start_task(&a.task_symbol, ctx);
                true
            }
            Kind::SetPlayerCrime(a) => {
                ctx.world.set_player_crime(a.player_crime);
                true
            }
            Kind::PayMoney(a) => {
                if a.amount > 0 {
                    let held = if a.gold_only {
                        ctx.world.gold_pieces()
                    } else {
                        ctx.world.total_gold()
                    };
                    if held >= i64::from(a.amount) {
                        if a.gold_only {
                            ctx.world.deduct_gold_pieces(a.amount);
                        } else {
                            ctx.world.deduct_gold(a.amount);
                        }
                        q.start_task(&a.paid_task_symbol, ctx);
                    } else {
                        q.start_task(&a.not_task_symbol, ctx);
                    }
                }
                true
            }
            Kind::JournalNote(a) => {
                if ctx.world.takes_notes() && q.message(a.id).is_some() {
                    let u = q.draw("message.getTextTokens");
                    let variant = q.message(a.id).map_or(0, |m| m.variant_of(u));
                    let tokens = q.expanded_tokens(a.id, variant, ctx.world)?;
                    ctx.world.add_note_tokens(&tokens);
                }
                true
            }
            Kind::TrainPc(a) => {
                q.success = true;
                q.show_message_popup(QUEST_COMPLETE_MESSAGE, false, false, ctx.world)?;
                match ctx.world.train_skill(a.skill) {
                    Lesson::NoPlayer => {}
                    Lesson::ThroughHome => ctx.world.raise_time(3 * 3600),
                    Lesson::Local => {
                        ctx.world.raise_time(3 * 3600);
                        let base = 10 + (q.draw("actions.update") * 11.0).floor() as i32;
                        ctx.world.tally_skill(a.skill, base);
                    }
                }
                true
            }
            Kind::RunQuest(a) => {
                if !a.quest_started {
                    a.quest_uid = ctx.host.start_quest(&a.quest_name, ctx.world);
                    a.quest_started = true;
                    a.live = a.quest_uid.is_some();
                }
                // `_quest`: the child held while it runs; a restore holds none and finds it again by its uid
                match a.quest_uid.and_then(|uid| ctx.host.quest_outcome(uid)) {
                    None => {
                        q.start_task(&a.failure_symbol, ctx);
                        a.live = false;
                        true
                    }
                    Some((true, success)) => {
                        q.start_task(
                            if success {
                                &a.success_symbol
                            } else {
                                &a.failure_symbol
                            },
                            ctx,
                        );
                        a.live = false;
                        true
                    }
                    Some((false, _)) => {
                        a.live = true;
                        false
                    }
                }
            }
            Kind::SpawnCityGuards(a) => {
                ctx.world.spawn_city_guards(a.immediate_spawn);
                true
            }
            Kind::Enemies(a) => {
                if a.clear {
                    ctx.world.clear_enemies();
                } else {
                    ctx.world.make_enemies_hostile();
                }
                true
            }
            Kind::ChangeFoeInfighting(a) => {
                if foe(q, &a.npc_symbol).is_none() {
                    return Ok(());
                }
                ctx.world
                    .set_foe_infighting(uid, &a.npc_symbol.name, a.is_attackable_by_ai)
                    > 0
            }
            Kind::ChangeFoeTeam(a) => {
                if foe(q, &a.npc_symbol).is_none() {
                    return Ok(());
                }
                ctx.world
                    .set_foe_team(uid, &a.npc_symbol.name, a.team_number)
                    > 0
            }
            Kind::WorldUpdate(a) => {
                if a.variant == "-" {
                    a.variant = String::new();
                }
                ctx.world.world_update(
                    &a.kind,
                    a.region_index,
                    a.location_index,
                    &a.location_name,
                    &a.block_name,
                    a.record_index,
                    &a.variant,
                );
                true
            }
            Kind::QlAsk(a) => {
                ql_ask(a, q, ti, i, ctx);
                false
            }
            Kind::QlOutcome(a) => {
                let name = a.outcome_symbol.name.clone();
                let sheet = crate::questlines::sheets::sheet_for(&q.name);
                if let Some(st) =
                    q.ql.as_mut()
                        .filter(|s| s.outcome.is_none() && !name.is_empty())
                {
                    if sheet.is_none_or(|s| s.outcomes.iter().any(|o| o.id == name)) {
                        st.outcome = Some(name);
                    }
                }
                true
            }
            Kind::QlPaid(_) => {
                let shares = ctx.host.reward_shares();
                if let Some((layer, _)) = ctx.host.questlines() {
                    layer.reward(q, None, shares, ctx.world, ctx.globals);
                }
                q.success = true;
                true
            }
            Kind::QlName(a) => {
                let given = a.given.clone();
                let female = match a.gender.as_str() {
                    "female" => Some(1),
                    "male" => Some(0),
                    _ => None,
                };
                if let Some(p) = person(q, &a.person_symbol) {
                    p.display_name = given;
                } else if let Some(f) = foe(q, &a.person_symbol) {
                    f.display_name = given;
                    if let Some(g) = female.filter(|_| f.foe_type & 128 != 0) {
                        f.humanoid_gender = g;
                    }
                }
                true
            }
            // the conditions do their work in check_trigger
            _ => false,
        };
        if done {
            self.set_complete();
        }
        Ok(())
    }
}

/// `WhenTask._checkEvals`: DFU's left-to-right reading of `and` and `or`.
fn check_evaluations(evaluations: &[Evaluation], q: &mut Quest, ctx: &mut Ctx) -> QResult<bool> {
    eval_terms(evaluations, |name| {
        q.task_index(name)
            .is_some_and(|t| q.trigger_value(t, ctx.globals))
    })
}

/// `WhenTask._checkEvals` over any reading of which tasks are set (the deadline reading asks a what-if).
pub(crate) fn eval_terms(
    evaluations: &[Evaluation],
    mut is_set: impl FnMut(&str) -> bool,
) -> QResult<bool> {
    if evaluations.is_empty() {
        return err("WhenTask condition has no evaluations.");
    }
    let (mut left, n) = (false, evaluations.len());
    for (i, e) in evaluations.iter().enumerate() {
        let set = is_set(&Symbol::new(&e.task).name);
        let mut right = if matches!(e.op, "when" | "and" | "or") {
            set
        } else {
            !set
        };
        match e.op {
            "when" | "whenNot" => {
                if n == 1 && !right {
                    return Ok(false);
                }
            }
            "and" | "andNot" => {
                if !left || !right {
                    if i < n - 1 {
                        right = false;
                    } else {
                        return Ok(false);
                    }
                } else {
                    right = true;
                }
                if right && i < n - 1 && matches!(evaluations[i + 1].op, "or" | "orNot") {
                    return Ok(true);
                }
            }
            _ => {
                if !left && !right {
                    if i < n - 1 {
                        right = false;
                    } else {
                        return Ok(false);
                    }
                } else {
                    right = true;
                }
            }
        }
        left = right;
    }
    Ok(true)
}

/// `Prompt.update`: shows the box and holds the prompt until it is answered; with no box shown, or no message, the
/// prompt is spent and no task is set.
fn prompt(
    q: &mut Quest,
    ti: usize,
    i: usize,
    id: i32,
    buttons: Option<&[i32]>,
    ctx: &mut Ctx,
) -> bool {
    let at = (q.tasks[ti].symbol.name.clone(), i);
    if q.prompts_up.contains(&at) {
        return false;
    }
    if q.message(id).is_none() {
        return true;
    }
    q.prompts_up.insert(at.clone());
    let shown = match buttons {
        Some(b) => ctx.world.show_prompt_multi(q.uid, id, b, &at.0, i),
        None => ctx.world.show_prompt(q.uid, id, &at.0, i),
    };
    if !shown {
        q.prompts_up.remove(&at);
    }
    !shown
}

/// A question up, by its place: held while its box is up (`UP`).
pub(crate) const ASK_UP: i32 = -1;
/// A question answered with no pick is asked again this many ticks later (`ASK_AGAIN_TICKS`).
pub const ASK_AGAIN_TICKS: i32 = 300;

/// `QlAsk.update`: the question shown once at a time; a received copy kept in step with its sharer asks nothing.
fn ql_ask(a: &QlAsk, q: &mut Quest, ti: usize, i: usize, ctx: &mut Ctx) {
    let at = (q.tasks[ti].symbol.name.clone(), i);
    match q.asks_held.get(&at).copied() {
        Some(ASK_UP) => return,
        Some(n) if n > 0 => {
            q.asks_held.insert(at, n - 1);
            return;
        }
        _ => {}
    }
    let awaits_sharer = q.ql.as_ref().is_some_and(|s| s.received)
        && ctx.host.shared_copy()
        && ctx.world.party_size().max(1) > 1
        && q.sent_by.as_deref().is_none_or(|s| ctx.world.party_has(s));
    if awaits_sharer {
        return;
    }
    let choices: Vec<i32> = a
        .choice_ids
        .iter()
        .copied()
        .filter(|&id| q.message(id).is_some())
        .collect();
    if choices.is_empty() {
        return;
    }
    let message = q.message(a.id).is_some().then_some(a.id);
    q.asks_held.insert(at.clone(), ASK_UP);
    if !ctx.world.show_choice(q.uid, message, &choices, &at.0, i) {
        q.asks_held.insert(at, ASK_AGAIN_TICKS);
    }
}

/// The face an `add face` / `drop face` names: the Person's, else the Foe's.
fn face_of(q: &Quest, person: &Symbol, foe: &Symbol) -> Option<String> {
    if !person.name.is_empty() {
        q.resource(&person.name)
            .filter(|r| r.person().is_some())
            .map(|r| r.symbol.name.clone())
    } else if !foe.name.is_empty() {
        q.resource(&foe.name)
            .filter(|r| r.foe().is_some())
            .map(|r| r.symbol.name.clone())
    } else {
        None
    }
}

type Topic = Option<(String, i32)>;

/// The place, person and thing a talk action names, with their topic kinds (1, 2, 3).
fn topics(
    q: &Quest,
    place: Option<&Symbol>,
    npc: Option<&Symbol>,
    item: Option<&Symbol>,
) -> [Topic; 3] {
    let find = |s: Option<&Symbol>, ok: fn(&Resource) -> bool, kind: i32| {
        s.and_then(|s| q.resource(&s.name))
            .filter(|r| ok(r))
            .map(|r| (r.symbol.name.clone(), kind))
    };
    [
        find(place, |r| r.place().is_some(), 1),
        find(npc, |r| r.person().is_some(), 2),
        find(item, |r| r.item().is_some(), 3),
    ]
}

/// `DialogLink.update`: each topic, then each pair both ways under their names (a place's name is empty, DFU's).
fn dialog_link(
    q: &Quest,
    place: Option<&Symbol>,
    npc: Option<&Symbol>,
    item: Option<&Symbol>,
    ctx: &mut Ctx,
) {
    let uid = q.uid;
    let [p, n, i] = topics(q, place, npc, item);
    let person_name = n
        .as_ref()
        .and_then(|(s, _)| q.resource(s))
        .and_then(Resource::person)
        .map(|p| p.display_name.clone())
        .unwrap_or_default();
    let item_name = i
        .as_ref()
        .and_then(|(s, _)| q.resource(s))
        .and_then(Resource::item)
        .map(|i| i.display_name.clone())
        .unwrap_or_default();
    for (name, kind) in [&p, &n, &i].into_iter().flatten() {
        ctx.world.dialog_link(uid, name, *kind, None);
    }
    let named = [
        p.map(|_| (String::new(), 1)),
        n.map(|_| (person_name, 2)),
        i.map(|_| (item_name, 3)),
    ];
    for (x, y) in [(0, 1), (0, 2), (1, 2)] {
        if let (Some(a), Some(b)) = (&named[x], &named[y]) {
            ctx.world.dialog_link(uid, &a.0, a.1, Some((&b.0, b.1)));
            ctx.world.dialog_link(uid, &b.0, b.1, Some((&a.0, a.1)));
        }
    }
}

/// `hooks.questReward`: the layer's reward at the script's own moment, then the world's word of it.
fn quest_reward(q: &mut Quest, item: Option<&str>, ctx: &mut Ctx) {
    let shares = ctx.host.reward_shares();
    if let Some((layer, _)) = ctx.host.questlines() {
        layer.reward(q, item, shares, ctx.world, ctx.globals);
    }
    ctx.world.quest_reward(q.uid, item);
}

/// `GivePc.update`; answers whether it is done. A reward with words waits for a town in the day.
fn give_pc(a: &mut GivePc, q: &mut Quest, ctx: &mut Ctx) -> QResult<bool> {
    let uid = q.uid;
    if (a.text_id != 0 || a.silently) && !a.offer_immediately {
        let hour = hour_minute_month(ctx.world.sky_seconds()).0;
        if !ctx.world.is_player_in_town() || !(7..=18).contains(&hour) {
            a.waiting_for_town = true;
            a.ticks_until_fire = 0;
            return Ok(false);
        }
        if a.waiting_for_town {
            a.ticks_until_fire = 40 + (q.draw("actions.update") * 461.0).floor() as i32;
            a.waiting_for_town = false;
            ctx.world.offer_pending(uid, &a.item_symbol.name);
        }
    }
    if a.ticks_until_fire > 0 {
        a.ticks_until_fire -= 1;
        return Ok(false);
    }
    if a.is_nothing {
        quest_reward(q, None, ctx);
        offer_with_quest_complete(q, None, ctx)?;
        return Ok(true);
    }
    let Some(it) = item(q, &a.item_symbol) else {
        return Ok(false);
    };
    if it.gold_paid && it.is_gold {
        quest_reward(q, None, ctx);
        offer_with_quest_complete(q, None, ctx)?;
        a.offer_immediately = false;
        return Ok(true);
    }
    if it.is_gold {
        it.gold_paid = true;
    }
    let name = a.item_symbol.name.clone();
    quest_reward(q, Some(&name), ctx);
    share_quest_gold(q, &name, ctx);
    if a.text_id != 0 {
        ctx.world.give_item_to_player(uid, &name, true);
        q.show_message_popup(a.text_id, false, false, ctx.world)?;
    } else if a.silently {
        ctx.world.give_item_to_player(uid, &name, true);
    } else {
        offer_with_quest_complete(q, Some(&name), ctx)?;
    }
    a.offer_immediately = false;
    Ok(true)
}

/// `shareQuestGold`: a party's quest pays one reward - a shared copy's gold in the party's shares, never under one
/// piece, and the HUD says so.
fn share_quest_gold(q: &mut Quest, symbol: &str, ctx: &mut Ctx) -> bool {
    let shares = ctx.host.reward_shares();
    let Some(d) = q
        .resource_mut(symbol)
        .and_then(Resource::item_mut)
        .and_then(|i| i.data.as_mut())
    else {
        return false;
    };
    if shares <= 1 || !crate::save::is_gold_pieces(d) {
        return false;
    }
    let count = d
        .get("stackCount")
        .and_then(serde_json::Value::as_f64)
        .unwrap_or(0.0);
    let share = ((count / f64::from(shares)).floor() as i64).max(1);
    d["stackCount"] = serde_json::json!(share);
    ctx.world
        .add_hud_text(&format!("Your share of the party's reward: {share} gold."));
    true
}

/// The quest is a success; the reward window offers the item, which is the player's from now on.
fn offer_with_quest_complete(q: &mut Quest, item: Option<&str>, ctx: &mut Ctx) -> QResult<()> {
    q.success = true;
    q.show_message_popup(QUEST_COMPLETE_MESSAGE, false, false, ctx.world)?;
    if let Some(name) = item {
        // The reward is the player's for good: the quest's end must not take it back (makeItemPermanent).
        if let Some(it) = q.resource_mut(name).and_then(Resource::item_mut) {
            it.quest_linked = false;
            if let Some(d) = &mut it.data {
                crate::save::make_item_permanent(d);
            }
        }
        ctx.world.release_quest_item(q.uid, name);
        ctx.world.offer_reward(q.uid, name);
    }
    Ok(())
}

/// `CreateFoe.update`, offline: a wave every interval, by chance, until its count is spent.
fn create_foe(a: &mut CreateFoe, complete: &mut bool, q: &mut Quest, ctx: &mut Ctx) -> QResult<()> {
    if !ctx.world.spawns_foes() {
        return Ok(());
    }
    let uid = q.uid;
    let now = ctx.world.now_seconds().floor() as i64;
    let interval = i64::from(a.spawn_interval);
    if a.last_spawn_time == 0 {
        let jitter = (q.draw("actions._range") * interval as f64).floor() as i64;
        a.last_spawn_time = now - jitter;
    }
    a.last_tick = Some(now);
    if a.spawn_counter >= a.spawn_max_times && a.spawn_max_times != -1 {
        return Ok(());
    }
    if a.spawn_in_progress && a.pending_spawned >= a.pending_foes {
        a.spawn_in_progress = false;
        a.spawn_counter += 1;
        return Ok(());
    }
    if now >= a.last_spawn_time + interval && !a.spawn_in_progress {
        a.last_spawn_time = now;
        if (q.draw("actions._range") * 100.0).floor() as i32 >= a.spawn_chance {
            return Ok(());
        }
        let Some((hidden, count)) = q
            .resource(&a.foe_symbol.name)
            .and_then(|r| r.foe().map(|f| (r.hidden, f.spawn_count)))
        else {
            *complete = true;
            return err(format!(
                "create foe could not find Foe with symbol name {}",
                a.foe_symbol.name
            ));
        };
        if hidden || ctx.world.foe_kept_off(uid, &a.foe_symbol.name) {
            return Ok(());
        }
        if !ctx.world.create_foes(uid, &a.foe_symbol.name, count) {
            *complete = true;
            return err(format!(
                "create foe attempted to create {count} GameObjects and failed."
            ));
        }
        a.spawn_in_progress = true;
        a.pending_foes = usize::try_from(count).unwrap_or(0);
        a.pending_spawned = 0;
    }
    if a.spawn_in_progress {
        if a.is_send_action && !ctx.world.player_in_location_rect() {
            return Ok(());
        }
        if ctx
            .world
            .try_place_foe(uid, &a.foe_symbol.name, a.pending_spawned)
        {
            if a.msg_message_id != -1 {
                q.show_message_popup(a.msg_message_id, false, true, ctx.world)?;
                a.msg_message_id = -1;
            }
            a.pending_spawned += 1;
        }
        ctx.world.raise_encounter();
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_and_seasons() {
        assert_eq!(
            hour_minute_month(86400.0 * 31.0 + 3600.0 * 7.0 + 60.0),
            (7, 1, 1)
        );
        assert_eq!(season_of(0), "winter");
        assert_eq!(season_of(9), "fall");
    }
}
