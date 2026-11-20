//! The game server's wire: every frame between the game client and the game server, both directions.
//!
//! The client opens one WebSocket to `<gs>/play` (src/scenes/gsShadowHost.js `connect`), says `hello` with a token
//! the session minted for room `gs`, and from the server's `welcome` on sends its input batch every 50 ms (`in`)
//! and the frames of the hosts the shadow host wires (foes, magic, loot, vitals, led foes, wear, deeds). The server
//! (game-server/src/gameServer.js, seats.js `readFrame`) closes the socket on any frame its reader refuses.
//!
//! - [`up`]: what the client sends ([`up::Up`]), and [`up::read_up`], the server's verdict on a frame.
//! - [`down`]: what the server sends ([`down::Down`]), and [`down::read_down`], the client's verdict.
//! - [`pure`]: the pure functions both ends compute (a door's roll, a spell's key, a motor frame, a pick's frame).
//! - [`js`]: JavaScript's tests on a value, which the readers are written in.
//! - [`room`]: a claim's room word, its pieces held to an item law; [`grant`]: a stand's grant.
//!
//! The limits below carry the JS names; `tests/gs.rs` holds each to `conformance/fixtures/gs/constants.json`.

pub mod down;
pub mod grant;
pub mod js;
pub mod pure;
mod read;
pub mod room;
pub mod up;

/// The most frames one input batch carries; a batch goes up every 50 ms (src/net/gsWire.js `IN_FRAMES_MAX`).
pub const IN_FRAMES_MAX: usize = 64;
/// The longest frame the server replays, in seconds; a longer one is cut to it.
pub const IN_DT_MAX: f64 = 0.25;
/// No coordinate in a room is this far out.
pub const COORD_MAX: f64 = 1e7;
/// The most door and platform records one `act` frame carries.
pub const ACT_RECORDS_MAX: usize = 64;
/// The most snapped picks one `pick` frame names.
pub const GS_PICK_SNAPS_MAX: f64 = 255.0;
/// The highest jump boost a hello may claim.
pub const JUMP_BOOST_MAX: f64 = 3.0;
/// How often a server that runs a dungeon's foes sends what changed, ms.
pub const GS_FOES_MS: u32 = 100;
/// The owner the client names the server's foes stream by.
pub const GS_FOE_OWNER: &str = "gs";
/// No dungeon's layout holds more foes than this.
pub const GS_FOES_MAX: f64 = 4096.0;
/// The most damage a blow the server does not roll itself may claim.
pub const GS_HIT_DMG_MAX: f64 = 10000.0;
/// The kinds of blow a `hit` frame names.
pub const GS_HIT_KINDS: [&str; 3] = ["melee", "arrow", "spell"];
/// The most monster hits one foe's blow carries.
pub const GS_HARM_HITS_MAX: usize = 3;
/// The most held foes one cast says its missile or blast reached.
pub const GS_CAST_ON_MAX: usize = 16;
/// A cast's number wraps past this.
pub const GS_CAST_N_MAX: f64 = 65535.0;
/// No spellbook holds this many spells.
pub const GS_BOOK_MAX: f64 = 1024.0;
/// The most players one `gift` frame names.
pub const GS_GIFT_MATES_MAX: usize = 16;
/// No spell's index is this high.
pub const GS_SPELL_INDEX_MAX: f64 = 4096.0;
/// The highest number a client gives its shots.
pub const GS_SHOT_ID_MAX: f64 = 65535.0;
/// The longest draw a shot may claim, ms.
pub const GS_SHOT_DRAW_MS_MAX: f64 = 60_000.0;
/// The most shafts one loose carries (a Volley's).
pub const GS_SHOT_SHAFTS_MAX: f64 = 12.0;
/// The least time between two `vit` reports, ms.
pub const GS_VIT_REPORT_MS: u32 = 250;
/// How long a page that rose where it fell says so in its reports, ms.
pub const GS_RISE_SAY_MS: u32 = 5000;
/// No health, magicka or fatigue a report carries reaches this.
pub const GS_VIT_MOST: f64 = 1_000_000.0;
/// The guards' registries a report's claims name, coded from 1 by their place here.
pub const GS_GUARD_REGISTRIES: [&str; 5] = ["lootPowers", "sigilSets", "martialPowers", "firmament", "arcanePowers"];
/// The codes of a claim's other steps (src/net/gsWire.js `GS_DOOR_STEP`).
pub mod door_step {
    /// Shield, and the points its pool took.
    pub const SHIELD: f64 = 6.0;
    /// An evasion, and the registry that evaded.
    pub const EVADE: f64 = 7.0;
    /// A death save, and its registry.
    pub const SAVE: f64 = 8.0;
    /// The guild's mercy (n 0).
    pub const MERCY: f64 = 9.0;
}
/// The most claims one report carries.
pub const GS_VIT_CLAIMS_MAX: usize = 32;
/// The ways a swing strikes, a `hit` frame's `sw` by place.
pub const GS_SWING_WAYS: [&str; 6] =
    ["StrikeLeft", "StrikeRight", "StrikeDown", "StrikeUp", "StrikeDownLeft", "StrikeDownRight"];
/// A technique's press number wraps here.
pub const GS_PRESS_MAX: f64 = 65535.0;
/// Why a page tells its own number for a held foe, a `hit` frame's `wy` by place.
pub const GS_TOLD_WHY: [&str; 5] = ["round", "mate", "foe", "world", "other"];
/// The highest number an ask to stand a foe carries.
pub const GS_STAND_NUMBER_MAX: f64 = 65535.0;
/// The highest species an ask names.
pub const GS_STAND_SPECIES_MAX: f64 = 65535.0;
/// The highest champion's trait and elite traits' mask an ask names.
pub const GS_STAND_MARK_MAX: f64 = 65535.0;
/// How many sides an ask may name a foe on.
pub const GS_STAND_SIDES: f64 = 22.0;
/// The side of the players' ally.
pub const GS_STAND_SIDE_ALLY: f64 = 1.0;
/// The most health an ask names for a staff event's mini boss.
pub const GS_STAND_BOSS_HP_MAX: f64 = 1_000_000.0;
/// A revenant's longest record id.
pub const GS_REV_ID_MAX: usize = 64;
/// A revenant's highest rank.
pub const GS_REV_RANK_MAX: f64 = 5.0;
/// A revenant's highest wrath.
pub const GS_REV_WRATH_MAX: f64 = 3.0;
/// The bits a revenant's wounds are told in.
pub const GS_REV_WOUNDS_MASK: f64 = 511.0;
/// The bits a revenant's lessons are told in.
pub const GS_REV_LESSONS_MASK: f64 = 65535.0;
/// The most wounds or lessons a revenant carries.
pub const GS_REV_KEPT_MAX: u32 = 3;
/// A revenant's highest weakness.
pub const GS_REV_WEAK_MAX: f64 = 13.0;
/// The most led foes one `led` report names.
pub const GS_LED_MAX: usize = 16;
/// The longest name a staff pull names its player by.
pub const GS_PULL_NAME_MAX: usize = 64;
/// The longest power name a follow-up's number is told with.
pub const GS_FOLLOW_UP_WORD_MAX: usize = 40;
/// The game files the server marks for a page to check.
pub const GS_MARKED_FILES: [&str; 5] = ["MAPS.BSA", "BLOCKS.BSA", "ARCH3D.BSA", "MAGIC.DEF", "SPELLS.STD"];
/// The skills' ids run below this.
pub const GS_SKILL_IDS: f64 = 35.0;
/// The most held foes one held foe's spell names.
pub const GS_FOE_CAST_ON_MAX: usize = 16;
/// The numbers of an effect a spell's key reads, in a carried effect's order.
pub const SPELL_EFFECT_KEYS: [&str; 13] = [
    "type",
    "subType",
    "durationBase",
    "durationMod",
    "durationPerLevel",
    "chanceBase",
    "chanceMod",
    "chancePerLevel",
    "magnitudeBaseLow",
    "magnitudeBaseHigh",
    "magnitudeLevelBase",
    "magnitudeLevelHigh",
    "magnitudePerLevel",
];
/// The most real effects a carried spell holds.
pub const GS_CARRIED_EFFECTS_MAX: usize = 3;
/// The most a carried effect's number may read (src/net/gsWire.js `CARRIED_NUMBER_MAX`).
pub const CARRIED_NUMBER_MAX: f64 = 65535.0;
/// The most a `gain` frame gives back.
pub const GS_GAIN_MAX: f64 = 1_000_000.0;
/// What a foe's spell leaves on a seat, by code (`GS_LINGER`): paralyze, silenced, continuousDamageFatigue.
pub const GS_LINGER: [f64; 3] = [1.0, 2.0, 3.0];
/// The bits of a landed spell's word (`GS_SPELL_WORD`): saved, resisted, absorbed, reflected, failed, held.
pub const GS_SPELL_WORD: [u32; 6] = [1, 2, 4, 8, 16, 32];
/// The most rounds a frame says an effect has left.
pub const GS_FX_ROUNDS_MAX: f64 = 100_000.0;
/// The most magicka or fatigue one landing or round takes.
pub const GS_FX_POOL_MAX: f64 = 1_000_000.0;
/// No pack holds this many pieces.
pub const GS_PACK_MAX: f64 = 65535.0;
/// The paths whose signature rider lands a bundle on its caster.
pub const GS_RIDERS: [&str; 3] = ["battlemage", "trickster", "shadowcaster"];
/// The most a loot container's number may be.
pub const GS_LOOT_NUMBER_MAX: f64 = 99_999.0;
/// The most words, bonus lists, ids and refusals one `loot` frame carries.
pub const GS_LOOT_WORDS_MAX: usize = 64;
/// The most containers' own lists one `loot` frame carries.
pub const GS_LOOT_BASES_A_FRAME: usize = 16;
/// A report's number and a count's word wrap at this (src/net/gsWire.js `VIT_WORD_MAX`).
pub const VIT_WORD_MAX: f64 = 2_147_483_648.0;
/// The highest weapon template a shot or a hand names (`SHOT_TEMPLATE_MAX`).
pub const SHOT_TEMPLATE_MAX: f64 = 1000.0;
/// The highest material a shot's bow names (`SHOT_MATERIAL_MAX`).
pub const SHOT_MATERIAL_MAX: f64 = 15.0;
/// How far an aim may stand from unit length (`AIM_LENGTH_SLACK`).
pub const AIM_LENGTH_SLACK: f64 = 0.25;
/// The longest technique id (`SHOT_TECHNIQUE_ID_MAX`).
pub const SHOT_TECHNIQUE_ID_MAX: usize = 32;

/// The laws src/net/gsWire.js reads from other files: src/net/wire.js, src/net/wild/pvpVitals.js, src/systems/roomLoot.js, loot.js and the rest.
pub mod other {
    /// src/net/wire.js `FOE_SEQ_MAX`: a room's encounter numbers.
    pub const FOE_SEQ_MAX: f64 = 1e9;
    /// src/net/wire.js `FOE_LEVEL_MAX`.
    pub const FOE_LEVEL_MAX: f64 = 100.0;
    /// src/net/wire.js `FOE_TYPE_MAX`.
    pub const FOE_TYPE_MAX: f64 = 65535.0;
    /// src/net/wire.js `HIT_POISON_MIN`.
    pub const HIT_POISON_MIN: f64 = 128.0;
    /// src/net/wire.js `HIT_POISON_MAX`.
    pub const HIT_POISON_MAX: f64 = 139.0;
    /// src/net/wire.js `DUEL_TEMPLATE_MAX`.
    pub const DUEL_TEMPLATE_MAX: f64 = 65535.0;
    /// src/net/wire.js `MAX_LOOK_ITEMS`.
    pub const MAX_LOOK_ITEMS: usize = 27;
    /// src/net/wild/pvpVitals.js `DECLARE` potions: health, magicka, other.
    pub const DECLARE_POTIONS: [f64; 3] = [1.0, 2.0, 3.0];
    /// src/net/wild/pvpVitals.js `DECLARES_PER_REPORT`.
    pub const DECLARES_PER_REPORT: usize = 8;
    /// src/systems/armorMaterials.js `NUMBER_BODY_PARTS`.
    pub const NUMBER_BODY_PARTS: f64 = 7.0;
    /// src/systems/roomLoot.js `ROOM_CLAIMS_MAX`.
    pub const ROOM_CLAIMS_MAX: usize = 32;
    /// loot.js `LOOT_LIST_MAX`.
    pub const LOOT_LIST_MAX: f64 = 64.0;
    /// loot.js `LOOT_STACK_MAX`.
    pub const LOOT_STACK_MAX: f64 = 65535.0;
    /// src/systems/createItemRows.js `CREATE_ITEM_ROWS.length`.
    pub const CREATE_ITEM_ROWS_LEN: f64 = 29.0;
    /// src/systems/travel/travelPace.js `PACE_STEPS`.
    pub const PACE_STEPS: [f64; 7] = [5.0, 10.0, 20.0, 30.0, 40.0, 60.0, 100.0];
    /// src/systems/travel/travelThreat.js `JOURNEY_FOE_PACE`.
    pub const JOURNEY_FOE_PACE: f64 = 5.0;
    /// src/systems/dungeon/roomEncounters.js `REST_ASK_BAND_MAX`.
    pub const REST_ASK_BAND_MAX: f64 = 64.0;
    /// src/systems/dungeon/roomEncounters.js `REST_ASK_POS_MAX`.
    pub const REST_ASK_POS_MAX: f64 = 1e6;
    /// src/net/realm/sheetSlice.js `SHEET_WORN_MAX`.
    pub const SHEET_WORN_MAX: usize = 64;
    /// src/net/realm/sheetSlice.js `SLOT_MAX`.
    pub const SLOT_MAX: f64 = 63.0;
    /// src/systems/skillSoftcap.js `SKILL_HARD_CAP`.
    pub const SKILL_HARD_CAP: f64 = 200.0;
    /// src/systems/statMods.js `MAX_STAT_VALUE`.
    pub const MAX_STAT_VALUE: f64 = 100.0;
    /// src/net/gsItemUses.js `GS_VIT_ITEMS`: the templates a report may name as used.
    pub const GS_VIT_ITEMS: [f64; 8] = [1703.0, 1704.0, 1605.0, 1608.0, 1609.0, 1610.0, 1611.0, 573.0];
    /// src/net/gsPlaceUses.js `GS_VIT_PLACES`: heal, drink, recharge.
    pub const GS_VIT_PLACES: [f64; 3] = [1.0, 2.0, 3.0];
}

/// src/net/gsDeedLaw.js, src/net/gsBashLaw.js, src/net/gsTripLaw.js, src/net/gsWear.js, src/net/gsSheet.js, src/net/gsAddress.js, src/net/gsPass.js limits.
pub mod laws {
    /// The most pieces one Identify pass names.
    pub const DEED_IDENTIFY_MOST: usize = 256;
    /// The tones a question or a plea counts a skill in.
    pub const DEED_TONES: [f64; 2] = [0.0, 2.0];
    /// The most picks a front door's snaps may name.
    pub const DEED_SNAPS_MAX: f64 = 255.0;
    /// The skill slots a tongue's answer may name.
    pub const DEED_SKILL_SLOTS: f64 = 35.0;
    /// The longest mark a deed names.
    pub const DEED_MARK_MAX: usize = 96;
    /// The highest lock a bash may name.
    pub const DEED_LOCK_MOST: f64 = 25.0;
    /// The deeds of the common shape.
    pub const DEED_KINDS: [&str; 5] = ["pp", "tk", "pl", "dr", "tg"];
    /// The most points one `trip` names.
    pub const TRIP_POINTS_MAX: usize = 16;
    /// The farthest a trip's point may stand from the origin, m.
    pub const TRIP_POINT_MAX_M: f64 = 1e7;
    /// Why a worn set was refused, a `worn` frame's `why` by place.
    pub const GS_WEAR_WHY: [&str; 4] = ["unheld", "slot", "hands", "forbidden"];
    /// A wear's number wraps here.
    pub const GS_WEAR_N_MAX: f64 = 65535.0;
    /// The most characters one `kit` frame tells of.
    pub const GS_KITS_MAX: usize = 64;
    /// How many skills a hello's sheet carries.
    pub const GS_SHEET_SKILLS: usize = 4;
    /// The highest material a hello's sheet names.
    pub const GS_SHEET_MATERIAL_MAX: f64 = 9.0;
    /// The longest game server address the relay names.
    pub const GS_ADDRESS_MAX: usize = 200;
    /// The reaches, the narrowest first.
    pub const GS_REACHES: [&str; 4] = ["bay", "dungeons", "indoors", "all"];
    /// The relay welcome's field that carries the pass.
    pub const GS_PASS_FIELD: &str = "gp";
    /// The longest pass a reader takes.
    pub const GS_PASS_MAX: usize = 512;
    /// How long a pass stands, s.
    pub const GS_PASS_TTL_S: u32 = 7200;
    /// How long before the pass runs out the page asks for the next, s.
    pub const GS_PASS_RENEW_S: u32 = 3600;
    /// How long the page waits between two asks for a pass, ms.
    pub const GS_PASS_ASK_MS: u32 = 30_000;
}

/// The game server's door: its socket's limits and its closes.
pub mod door {
    /// The longest frame the server reads, bytes (gameServer.js `FRAME_BYTES_MAX`).
    pub const FRAME_BYTES_MAX: usize = 16 * 1024;
    /// How long a socket has to say hello, ms.
    pub const HELLO_DEADLINE_MS: u32 = 5000;
    /// How a renown frame begins (seatRenown.js `RENOWN_HEAD`): the frame's text is read before it is parsed.
    pub const RENOWN_HEAD: &str = "{\"t\":\"renown\",";
    /// The longest renown frame.
    pub const RENOWN_FRAME_MAX: usize = 1100;
    /// A hello that is no hello, a bad token, a spent token, not a frame.
    pub const CLOSE_BAD_HELLO: u16 = 4001;
    /// A frame its reader refused (reason `bad <kind>`, `bad input` for `in`).
    pub const CLOSE_BAD_FRAME: u16 = 4002;
    /// A room the server's reach does not hold (src/scenes/gsShadowHost.js `CLOSE_ROOM_SHUT`).
    pub const CLOSE_BAD_ROOM: u16 = 4003;
    /// A room the server has no walls for: the client does not ask again (src/net/gsWire.js `CLOSE_NO_WALLS`).
    pub const CLOSE_NO_WALLS: u16 = 4004;
    /// A page of another build than the server's (src/net/pageBuild.js `CLOSE_OLD_PAGE`).
    pub const CLOSE_OLD_PAGE: u16 = 4005;
    /// The reason that close carries (src/net/pageBuild.js `OLD_PAGE_WORD`).
    pub const OLD_PAGE_WORD: &str = "this game is out of date: a new version is loading";
    /// A newer socket took this character's seat (rooms.js `CLOSE_REPLACED`).
    pub const CLOSE_REPLACED: u16 = 4100;
    /// A hello or a frame whose handling threw (threadFaults.js `CLOSE_FAULT`).
    pub const CLOSE_FAULT: u16 = 1011;
    /// A room that failed, or its worker lost (rooms.js `CLOSE_ROOM_FAILED`, pool.js `CLOSE_WORKER_LOST`).
    pub const CLOSE_ROOM_FAILED: u16 = 1012;
    /// The client leaving a room (src/scenes/gsShadowHost.js `ws.close(1000, 'leaving')`).
    pub const CLOSE_LEAVING: u16 = 1000;
}
