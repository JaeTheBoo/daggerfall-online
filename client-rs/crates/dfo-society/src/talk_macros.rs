//! The talk window's macros (`src/systems/talk/talkMacros.js`, DFU's TalkManagerMCP and MacroHelper.GetValue): what
//! each `%symbol` of a talk record says. The walk over the tokens is [`crate::talk_text::expand_talk_macros`]; this
//! module answers it.
//!
//! MacroHelper's table has 217 rows. A row reads a macro source (the talk partner here, the stats on a character
//! sheet box), the player and world around it (the "global" rows, which the caller answers through
//! [`MacroGlobals`]), or nothing (a C# row with no handler). The talk partner is [`TalkContext`] and its
//! [`TalkPipeline`], which the talk window fills. DFU's four error shapes are kept: `%x[undefined]`,
//! `%x[unhandled]`, `%x[nullMCP]` and `%x[srcDataUnknown]`.

use crate::talk_text::{expand_talk_macros, speakable, tokens_to_string, TextRecords, TextToken};
use dfo_sheet::js::number_to_string;
use Row::{Null, Source, Title, World};

/// How one row of MacroHelper's table reads its answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Row {
    /// A macro source method, its answer capitalised when the flag is set (`%G` is `%g` capitalised).
    Source(&'static str, bool),
    /// `%pct` and `%lev`: the source's guild title, else the global answer (the player's name).
    Title,
    /// A global row: the player, the world, the clock, the talk window's own fields.
    World,
    /// A row C# carries with no handler: it answers `[unhandled]`.
    Null,
}

/// MacroHelper's table, every row in the JS's order (`MACRO_SYMBOLS`): the handled rows, then the null ones.
pub const MACRO_TABLE: [(&str, Row); 217] = [
    ("%pcn", World),
    ("%pcf", World),
    ("%pct", Title),
    ("%ra", World),
    ("%reg", World),
    ("%crn", World),
    ("%rn", World),
    ("%rt", World),
    ("%t", World),
    ("%nrn", World),
    ("%vam", World),
    ("%jok", World),
    ("%cn", World),
    ("%dat", World),
    ("%pg3", World),
    ("%G", Source("pronoun", true)),
    ("%G1", Source("pronoun", true)),
    ("%G2", Source("pronoun2", true)),
    ("%G2self", Source("pronoun2self", true)),
    ("%G3", Source("pronoun3", true)),
    ("%G4", Source("pronoun4", true)),
    ("%g", Source("pronoun", false)),
    ("%g1", Source("pronoun", false)),
    ("%g2", Source("pronoun2", false)),
    ("%g2self", Source("pronoun2self", false)),
    ("%g3", Source("pronoun3", false)),
    ("%g4", Source("pronoun4", false)),
    ("%n", Source("name", false)),
    ("%nam", Source("name", false)),
    ("%fn", Source("femaleName", false)),
    ("%mn", Source("maleName", false)),
    ("%kno", Source("factionOrderName", false)),
    ("%oth", Source("oath", false)),
    ("%god", Source("god", false)),
    ("%di", Source("direction", false)),
    ("%qdt", Source("questDate", false)),
    ("%qdat", Source("questDate", false)),
    ("%vcn", Source("vampireNpcClan", false)),
    ("%hrn", Source("homeRegion", false)),
    ("%str", Source("str", false)),
    ("%int", Source("int", false)),
    ("%wil", Source("wil", false)),
    ("%agi", Source("agi", false)),
    ("%end", Source("end", false)),
    ("%per", Source("per", false)),
    ("%spd", Source("spd", false)),
    ("%luc", Source("luck", false)),
    ("%ark", Source("attributeRating", false)),
    ("%spc", World),
    ("%spt", World),
    ("%enc", World),
    ("%mad", World),
    ("%thd", World),
    ("%dam", World),
    ("%hea", World),
    ("%hmd", World),
    ("%ski", World),
    ("%hour", World),
    ("%min", World),
    ("%tim", World),
    ("%day", World),
    ("%dayn", World),
    ("%days", World),
    ("%mon", World),
    ("%monn", World),
    ("%year", World),
    ("%sea", World),
    ("%sign", World),
    ("%pcl", World),
    ("%pg", World),
    ("%pg1", World),
    ("%pg2", World),
    ("%pg2self", World),
    ("%pg4", World),
    ("%ln", World),
    ("%bn", Source("name", false)),
    ("%fn2", Source("femaleName", false)),
    ("%mn2", Source("maleName", false)),
    ("%imp", Source("imperialName", false)),
    ("%ml", Source("maxLoan", false)),
    ("%r2", Source("merchantsRep", false)),
    ("%r3", Source("scholarsRep", false)),
    ("%r1", Source("commonersRep", false)),
    ("%r4", Source("nobilityRep", false)),
    ("%r5", Source("underworldRep", false)),
    ("%ltn", World),
    ("%lp", World),
    ("%ct", World),
    ("%cn2", World),
    ("%cbd", World),
    ("%nt", World),
    ("%fa", World),
    ("%fae", World),
    ("%fe", World),
    ("%fea", World),
    ("%fnpc", World),
    ("%fpa", World),
    ("%fpc", World),
    ("%fon", Source("factionOrderName", false)),
    ("%fx1", World),
    ("%fx2", World),
    ("%fl1", World),
    ("%fl2", World),
    ("%lt1", World),
    ("%ol1", World),
    ("%olf", World),
    ("%gdd", Source("godDesc", false)),
    ("%dae", Source("daedra", false)),
    ("%dng", Source("dungeon", false)),
    ("%hpn", Source("homeProvinceName", false)),
    ("%hpw", Source("geographicalFeature", false)),
    ("%lev", Title),
    ("%1am", Source("magnitudePlusMin", false)),
    ("%1bm", Source("magnitudeBaseMin", false)),
    ("%2am", Source("magnitudePlusMax", false)),
    ("%2bm", Source("magnitudeBaseMax", false)),
    ("%ach", Source("chancePlus", false)),
    ("%adr", Source("durationPlus", false)),
    ("%bch", Source("chanceBase", false)),
    ("%bdr", Source("durationBase", false)),
    ("%clc", Source("chancePerLevel", false)),
    ("%cld", Source("durationPerLevel", false)),
    ("%clm", Source("magnitudePerLevel", false)),
    ("%mpw", Source("magicPowers", false)),
    ("%", World),
    ("%it", Source("itemName", false)),
    ("%wep", Source("itemName", false)),
    ("%arm", Source("itemName", false)),
    ("%bt", Source("itemName", false)),
    ("%ba", Source("bookAuthor", false)),
    ("%mat", Source("material", false)),
    ("%qua", Source("condition", false)),
    ("%kg", Source("weight", false)),
    ("%wdm", Source("weaponDamage", false)),
    ("%mod", Source("armourMod", false)),
    ("%wth", Source("worth", false)),
    ("%hs", Source("heldSoul", false)),
    ("%po", Source("potion", false)),
    ("%adj", Source("paintingAdjective", false)),
    ("%an", Source("artistName", false)),
    ("%pp1", Source("paintingPrefix1", false)),
    ("%pp2", Source("paintingPrefix2", false)),
    ("%sub", Source("paintingSubject", false)),
    ("%a", Source("amount", false)),
    ("%cpn", Source("shopName", false)),
    ("%dwr", Source("roomHoursLeft", false)),
    ("%hnt", Source("dialogHint", false)),
    ("%hnt2", Source("dialogHint2", false)),
    ("%pqn", Source("potentialQuestorName", false)),
    ("%pqp", Source("potentialQuestorLocation", false)),
    ("%gii", World),
    ("%map", World),
    ("%1com", World),
    ("%hnr", World),
    ("%fcn", World),
    ("%key", World),
    ("%loc", World),
    ("%cri", World),
    ("%pen", World),
    ("%gtp", World),
    ("%dip", World),
    ("%q1", Source("q1", false)),
    ("%q1a", Source("q1a", false)),
    ("%q1b", Source("q1b", false)),
    ("%q2", Source("q2", false)),
    ("%q2a", Source("q2a", false)),
    ("%q2b", Source("q2b", false)),
    ("%q3", Source("q3", false)),
    ("%q3a", Source("q3a", false)),
    ("%q3b", Source("q3b", false)),
    ("%q4", Source("q4", false)),
    ("%q4a", Source("q4a", false)),
    ("%q4b", Source("q4b", false)),
    ("%q5", Source("q5", false)),
    ("%q5a", Source("q5a", false)),
    ("%q5b", Source("q5b", false)),
    ("%q6", Source("q6", false)),
    ("%q6a", Source("q6a", false)),
    ("%q6b", Source("q6b", false)),
    ("%q7", Source("q7", false)),
    ("%q7a", Source("q7a", false)),
    ("%q7b", Source("q7b", false)),
    ("%q8", Source("q8", false)),
    ("%q8a", Source("q8a", false)),
    ("%q8b", Source("q8b", false)),
    ("%q9", Source("q9", false)),
    ("%q9a", Source("q9a", false)),
    ("%q9b", Source("q9b", false)),
    ("%q10", Source("q10", false)),
    ("%q10a", Source("q10a", false)),
    ("%q10b", Source("q10b", false)),
    ("%q11", Source("q11", false)),
    ("%q11a", Source("q11a", false)),
    ("%q11b", Source("q11b", false)),
    ("%q12", Source("q12", false)),
    ("%q12a", Source("q12a", false)),
    ("%q12b", Source("q12b", false)),
    ("%1hn", Null),
    ("%2hn", Null),
    ("%3hn", Null),
    ("%cbl", Null),
    ("%dts", Null),
    ("%ef", Null),
    ("%hol", Null),
    ("%hrg", Null),
    ("%htwn", Null),
    ("%key2", Null),
    ("%mit", Null),
    ("%on", Null),
    ("%pdg", Null),
    ("%plq", Null),
    ("%pnq", Null),
    ("%ptm", Null),
    ("%qot", Null),
    ("%vn", Null),
    ("%wpn", Null),
    ("%tcn", Null),
];

/// The table's row for a symbol (`None`: the table does not carry it).
pub fn macro_row(symbol: &str) -> Option<Row> {
    MACRO_TABLE.iter().find(|(s, _)| *s == symbol).map(|(_, r)| *r)
}

/// `TALK_MACROS`: the symbols a talk record answers through the talk partner's own source.
pub const TALK_MACROS: [&str; 23] = [
    "%n", "%nam", "%bn", "%fn", "%fn2", "%mn", "%mn2", "%di", "%hnt", "%hnt2", "%oth", "%g", "%g1", "%G", "%G1", "%g2",
    "%G2", "%g3", "%G3", "%g4", "%G4", "%pqn", "%pqp",
];

/// `TALK_SOURCE_METHODS`: the thirteen methods the talk partner's source has (TalkManagerMCP's overrides).
pub const TALK_SOURCE_METHODS: [&str; 13] = [
    "name",
    "femaleName",
    "maleName",
    "direction",
    "dialogHint",
    "dialogHint2",
    "oath",
    "pronoun",
    "pronoun2",
    "pronoun3",
    "pronoun4",
    "potentialQuestorName",
    "potentialQuestorLocation",
];

/// `OATH_BASE_TEXT_ID`: an oath is TEXT.RSC 201 plus the faction race.
pub const OATH_BASE_TEXT_ID: i64 = 201;

/// `QUESTION_TYPE.LocalBuilding`, `Person`, `QuestLocation`, `QuestPerson`, `QuestItem`, `OrganizationInfo`.
pub mod question_type {
    pub const ORGANIZATION_INFO: i64 = 3;
    pub const LOCAL_BUILDING: i64 = 5;
    pub const PERSON: i64 = 7;
    pub const QUEST_LOCATION: i64 = 9;
    pub const QUEST_PERSON: i64 = 10;
    pub const QUEST_ITEM: i64 = 11;
}

/// `GENDERS.Female`: the Genders enum value of a woman.
pub const GENDER_FEMALE: i64 = 1;

/// One source method's answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SourceAnswer {
    /// There is no source at all (a message box's expansion).
    NoSource,
    /// The source has no such method (C#'s NotImplementedException).
    NotImplemented,
    /// The method's answer (`None`: it has nothing to say).
    Answer(Option<String>),
}

/// The global rows' answers: the player, the region, the clock (the quest machine's macro hooks).
pub trait MacroGlobals {
    /// A global row's answer with no source in hand (`None`: nothing to say, which reads `[nullMCP]`).
    fn global(&mut self, symbol: &str) -> Option<String>;
}

/// No global answers at all.
pub struct NoGlobals;
impl MacroGlobals for NoGlobals {
    fn global(&mut self, _symbol: &str) -> Option<String> {
        None
    }
}

/// What a row reads: its source and the globals.
pub trait MacroContext {
    fn source(&mut self, method: &str) -> SourceAnswer;
    fn global(&mut self, symbol: &str) -> Option<String>;
}

/// `capFirst`.
fn cap_first(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().chain(c).collect(),
        None => String::new(),
    }
}

/// `getMacroValue(symbol, mcp, hooks)`: one symbol's words, or DFU's error shape for it.
pub fn macro_value(symbol: &str, cx: &mut dyn MacroContext) -> String {
    let err = |tag: &str| format!("{symbol}[{tag}]");
    match macro_row(symbol) {
        None => err("undefined"),
        Some(Row::Null) => err("unhandled"),
        Some(Row::World) => cx.global(symbol).unwrap_or_else(|| err("nullMCP")),
        Some(Row::Source(method, cap)) => match cx.source(method) {
            SourceAnswer::NotImplemented => err("srcDataUnknown"),
            SourceAnswer::NoSource | SourceAnswer::Answer(None) => err("nullMCP"),
            SourceAnswer::Answer(Some(v)) => {
                if cap {
                    cap_first(&v)
                } else {
                    v
                }
            }
        },
        // the second try runs the same handler with no source: its no-source arm is the global answer
        Some(Row::Title) => match cx.source("guildTitle") {
            SourceAnswer::NoSource => cx.global(symbol).unwrap_or_else(|| err("nullMCP")),
            SourceAnswer::Answer(v) => v.unwrap_or_else(|| err("nullMCP")),
            SourceAnswer::NotImplemented => cx.global(symbol).unwrap_or_else(|| err("srcDataUnknown")),
        },
    }
}

// ---- the talk partner ----

/// The talk window's current question (`currentQuestionListItem`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct QuestionItem {
    /// `questionType` ([`question_type`]); `None` when the item has none.
    pub question_type: Option<i64>,
    /// `caption`.
    pub caption: Option<String>,
}

/// The talk window's answer pipeline (`AnswerPipeline`): the fields DFU reads off TalkManager while one record is
/// expanded, and the answers it computes. `None` from any of them is a JS `null`.
pub trait TalkPipeline {
    /// `currentQuestionListItem` (`None`: no question in hand).
    fn current_item(&self) -> Option<QuestionItem>;
    /// `greetingNameNPC`: the name a greeting addresses, live for one expansion.
    fn greeting_name_npc(&self) -> Option<String>;
    /// `getKeySubjectLocationCompassDirection()`.
    fn key_subject_location_compass_direction(&mut self) -> Option<String>;
    /// `getKeySubjectBuildingHint()`.
    fn key_subject_building_hint(&mut self) -> Option<String>;
    /// `getKeySubjectPersonHint()`.
    fn key_subject_person_hint(&mut self) -> Option<String>;
    /// `getDialogHint(currentQuestionListItem)`.
    fn dialog_hint(&mut self) -> Option<String>;
    /// `getDialogHint2(currentQuestionListItem)`.
    fn dialog_hint2(&mut self) -> Option<String>;
    /// `getOrganizationInfo(currentQuestionListItem)`.
    fn organization_info(&mut self) -> Option<String>;
    /// `currentKeySubjectType` ("Building", "Person", "Thing", "Organization", "Work", "QuestTopic", ...).
    fn key_subject_type(&self) -> Option<String>;
    /// `currentKeySubject`.
    fn key_subject(&self) -> Option<String>;
    /// `getWorkString()`.
    fn work_string(&mut self) -> Option<String>;
    /// `markLocationOnMap`: the answer being expanded is the map-reveal record.
    fn mark_location_on_map(&self) -> bool;
    /// `markKeySubjectLocationOnMap()`: reveal the key subject on the map.
    fn mark_key_subject_location_on_map(&mut self);
    /// `locationOfRegionalBuilding`.
    fn location_of_regional_building(&self) -> Option<String>;
    /// `getHonoric(playerGender)`.
    fn honoric(&mut self, player_gender: &str) -> Option<String>;
    /// `getPCGreetingOrFollowUpText(toneIndex, reactionToPlayer, nameNPC)`.
    fn pc_greeting_or_follow_up_text(&mut self, tone_index: f64, reaction: f64, name_npc: &str) -> Option<String>;
}

/// The talk session the window holds (`NPCSession`), as the macros read it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TalkSessionView {
    /// `npcData.race`: the partner's race key (empty or `None`: the region's race speaks).
    pub npc_race: Option<String>,
    /// `getQuestorName()`.
    pub questor_name: Option<String>,
    /// `getQuestorLocation()`.
    pub questor_location: Option<String>,
    /// `reactionToPlayer` (`None`: 0).
    pub reaction_to_player: Option<f64>,
    /// `nameNPC` (`None`: empty).
    pub name_npc: Option<String>,
}

/// The talk partner and the seams the talk window hands the macros (`talkMacroSource(ctx)`'s `ctx`). Every seam
/// defaults to absent, as a JS host that leaves it out.
pub trait TalkContext {
    /// The answer pipeline (`None`: none mounted; the talk rows then fall to the globals).
    fn pipeline(&mut self) -> Option<&mut dyn TalkPipeline> {
        None
    }
    /// The talk session.
    fn session(&self) -> Option<&TalkSessionView> {
        None
    }
    /// `fullName(gender)`: a full name from the region's bank, "female" or "male".
    fn full_name(&mut self, _gender: &str) -> Option<String> {
        None
    }
    /// `randomFullName()`.
    fn random_full_name(&mut self) -> Option<String> {
        None
    }
    /// `randomText(id)`: one random variant of a TEXT.RSC record.
    fn random_text(&mut self, _id: i64) -> Option<String> {
        None
    }
    /// `localizedText(key)` (`None`: the English below).
    fn localized_text(&self, _key: &str) -> Option<String> {
        None
    }
    /// `raceOfCurrentRegion()`.
    fn race_of_current_region(&self) -> Option<String> {
        None
    }
    /// `factionRaceId(race)` (`None`: 0).
    fn faction_race_id(&mut self, _race: Option<&str>) -> Option<i64> {
        None
    }
    /// `bumpSeed(delta)`: DFRandom's seed moved by `delta`.
    fn bump_seed(&mut self, _delta: i64) {}
    /// `questorGender()`: the Genders enum of the potential questor.
    fn questor_gender(&self) -> Option<i64> {
        None
    }
    /// The player's gender as the honorific reads it (`ctx.playerGender`, else the hooks', else empty).
    fn player_gender(&self) -> Option<String> {
        None
    }
    /// `toneIndex()` (`None`: 1, Normal).
    fn tone_index(&self) -> Option<f64> {
        None
    }
}

/// `TALK_STRINGS`' English for the keys the talk source reads.
fn talk_string(key: &str) -> &'static str {
    match key {
        "resolvingError" => "...never mind...",
        "pronounHe" => "he",
        "pronounShe" => "she",
        "pronounHim" => "him",
        "pronounHer" => "her",
        "pronounHis" => "his",
        "pronounHer2" => "her",
        "pronounHis2" => "his",
        "pronounHers" => "hers",
        _ => "",
    }
}

/// `talkMacroSource(ctx)[method]()`: the talk partner's thirteen answers.
pub fn talk_source(ctx: &mut dyn TalkContext, method: &str) -> SourceAnswer {
    use question_type as qt;
    let text = |ctx: &dyn TalkContext, key: &str| ctx.localized_text(key).unwrap_or_else(|| talk_string(key).into());
    let item_type =
        |ctx: &mut dyn TalkContext| ctx.pipeline().and_then(|p| p.current_item()).and_then(|i| i.question_type);
    let female = ctx.questor_gender() == Some(GENDER_FEMALE);
    let pronoun = |ctx: &dyn TalkContext, f: &str, m: &str| Some(text(ctx, if female { f } else { m }));
    let answer = match method {
        "name" => {
            let greeting = ctx.pipeline().and_then(|p| p.greeting_name_npc()).unwrap_or_default();
            if !greeting.is_empty() {
                Some(greeting)
            } else {
                ctx.random_full_name()
            }
        }
        "femaleName" => ctx.full_name("female"),
        // the seed nudge leaves the stream where it was, and a male name drawn beside a female one differs
        "maleName" => {
            ctx.bump_seed(3547);
            let name = ctx.full_name("male");
            ctx.bump_seed(-3547);
            name
        }
        "direction" => match item_type(ctx) {
            Some(qt::LOCAL_BUILDING) | Some(qt::PERSON) => {
                ctx.pipeline().and_then(|p| p.key_subject_location_compass_direction())
            }
            _ => Some(text(ctx, "resolvingError")),
        },
        "dialogHint" | "dialogHint2" => {
            let t = item_type(ctx);
            let never_mind = text(ctx, "resolvingError");
            match (t, ctx.pipeline()) {
                (Some(qt::LOCAL_BUILDING), Some(p)) => p.key_subject_building_hint(),
                (Some(qt::PERSON), Some(p)) => p.key_subject_person_hint(),
                (Some(qt::QUEST_LOCATION | qt::QUEST_PERSON | qt::QUEST_ITEM), Some(p)) => {
                    if method == "dialogHint" {
                        p.dialog_hint()
                    } else {
                        p.dialog_hint2()
                    }
                }
                (Some(qt::ORGANIZATION_INFO), Some(p)) => p.organization_info(),
                _ => Some(never_mind),
            }
        }
        // the partner's own race, else the region's, picks the oath by its faction race
        "oath" => {
            // an empty partner race falls to the region's, whose own answer stands even when empty
            let race = ctx.session().and_then(|s| s.npc_race.clone()).filter(|r| !r.is_empty());
            let race = race.or_else(|| ctx.race_of_current_region());
            let oath_id = ctx.faction_race_id(race.as_deref()).unwrap_or(0);
            ctx.random_text(OATH_BASE_TEXT_ID + oath_id)
        }
        "pronoun" => pronoun(ctx, "pronounShe", "pronounHe"),
        "pronoun2" => pronoun(ctx, "pronounHer", "pronounHim"),
        "pronoun3" => pronoun(ctx, "pronounHer2", "pronounHis"),
        "pronoun4" => pronoun(ctx, "pronounHers", "pronounHis2"),
        "potentialQuestorName" => ctx.session().and_then(|s| s.questor_name.clone()),
        "potentialQuestorLocation" => ctx.session().and_then(|s| s.questor_location.clone()),
        _ => return SourceAnswer::NotImplemented,
    };
    SourceAnswer::Answer(answer)
}

/// The talk rows a mounted pipeline answers (`talkMacroHooks`): `None` for any other symbol.
fn talk_hook(ctx: &mut dyn TalkContext, symbol: &str) -> Option<Option<String>> {
    if !matches!(symbol, "%1com" | "%hnr" | "%fcn" | "%key" | "%loc") {
        return None;
    }
    let gender = ctx.player_gender().unwrap_or_default();
    let tone = ctx.tone_index().unwrap_or(1.0);
    let reaction = ctx.session().and_then(|s| s.reaction_to_player).unwrap_or(0.0);
    let name_npc = ctx.session().and_then(|s| s.name_npc.clone()).unwrap_or_default();
    let p = ctx.pipeline()?;
    Some(match symbol {
        "%1com" => p.pc_greeting_or_follow_up_text(tone, reaction, &name_npc),
        "%hnr" => p.honoric(&gender),
        "%fcn" => p.location_of_regional_building(),
        "%key" => match p.key_subject_type().as_deref() {
            Some("Building" | "Person" | "Thing" | "Organization") => p.key_subject(),
            Some("Work") => p.work_string(),
            Some("QuestTopic") => match p.current_item() {
                Some(item) => item.caption,
                None => p.key_subject(),
            },
            _ => Some(String::new()),
        },
        // the map reveal rides the macro: only the map-reveal record marks it
        _ => {
            if p.mark_location_on_map() {
                p.mark_key_subject_location_on_map();
            }
            p.key_subject()
        }
    })
}

/// One talk expansion's macro context: the partner's source (absent for a message box) and the globals.
pub struct TalkMacros<'a> {
    pub ctx: &'a mut dyn TalkContext,
    pub globals: &'a mut dyn MacroGlobals,
    /// Whether the partner's source answers (false: `talkMacroHandlers(ctx, null)`).
    pub with_source: bool,
}

impl MacroContext for TalkMacros<'_> {
    fn source(&mut self, method: &str) -> SourceAnswer {
        if self.with_source {
            talk_source(self.ctx, method)
        } else {
            SourceAnswer::NoSource
        }
    }
    fn global(&mut self, symbol: &str) -> Option<String> {
        match talk_hook(self.ctx, symbol) {
            Some(v) => v,
            None => self.globals.global(symbol),
        }
    }
}

/// `talkMacroHandlers(ctx)[symbol]()`: one symbol in a talk record.
pub fn talk_macro_value(symbol: &str, ctx: &mut dyn TalkContext, globals: &mut dyn MacroGlobals) -> String {
    macro_value(symbol, &mut TalkMacros { ctx, globals, with_source: true })
}

/// `expandTalkMacros(tokens, talkMacroHandlers(ctx))`: a talk record's tokens expanded in place.
pub fn expand_talk_tokens(tokens: &mut [TextToken], ctx: &mut dyn TalkContext, globals: &mut dyn MacroGlobals) {
    let mut cx = TalkMacros { ctx, globals, with_source: true };
    expand_talk_macros(tokens, |s| Some(macro_value(s, &mut cx)));
}

/// `expandRandomTextRecord(recordIndex, ctx)`: a record's random variant expanded through the talk partner.
pub fn expand_talk_record(
    records: &impl TextRecords,
    record: i64,
    ctx: &mut dyn TalkContext,
    globals: &mut dyn MacroGlobals,
) -> String {
    let mut tokens = records.random_tokens(record).unwrap_or_default();
    expand_talk_tokens(&mut tokens, ctx, globals);
    speakable(&tokens_to_string(&tokens, false))
}

/// `expandMessageBoxTokens(tokens, ctx)`: a message box's tokens, expanded with no source (a source row reads
/// `[nullMCP]`; the global and talk rows still answer), then made speakable.
pub fn expand_message_box_tokens(
    tokens: &[TextToken],
    ctx: &mut dyn TalkContext,
    globals: &mut dyn MacroGlobals,
) -> Vec<TextToken> {
    let mut copy = tokens.to_vec();
    let mut cx = TalkMacros { ctx, globals, with_source: false };
    expand_talk_macros(&mut copy, |s| Some(macro_value(s, &mut cx)));
    for t in &mut copy {
        if let Some(text) = &t.text {
            t.text = Some(speakable(text));
        }
    }
    copy
}

// ---- the character sheet's attribute boxes ----

/// The words of `%str` .. `%luc` and `%ark` (DaggerfallStatsMCP), by stat and band.
pub const STAT_RATINGS: [(&str, [&str; 10]); 8] = [
    (
        "strength",
        [
            "pathetic",
            "frail",
            "weak",
            "below average",
            "about average",
            "fairly strong",
            "athletic",
            "very strong",
            "powerful",
            "superhuman",
        ],
    ),
    (
        "intelligence",
        [
            "vegetable-like",
            "idiotic",
            "half-witted",
            "dim",
            "about average",
            "cunning",
            "fairly clever",
            "very intelligent",
            "brilliant",
            "genius",
        ],
    ),
    (
        "willpower",
        [
            "inane",
            "submissive",
            "passive",
            "distracted",
            "unassertive",
            "stable",
            "confident",
            "strong-willed",
            "very focused",
            "enlightened",
        ],
    ),
    (
        "agility",
        [
            "oafish",
            "bumbling",
            "clumsy",
            "awkward",
            "about average",
            "spry",
            "nimble",
            "dexterous",
            "very agile",
            "acrobatic",
        ],
    ),
    (
        "endurance",
        [
            "sickly",
            "pitiable",
            "unsteady",
            "erratic",
            "about average",
            "above average",
            "very healthy",
            "hardy",
            "titanic",
            "immortal",
        ],
    ),
    (
        "personality",
        [
            "abhorrent",
            "unpopular",
            "anonymous",
            "unassuming",
            "unremarkable",
            "interesting",
            "charming",
            "arresting",
            "authoritative",
            "charismatic",
        ],
    ),
    (
        "speed",
        [
            "inactive",
            "sluggish",
            "very slow",
            "slow",
            "about average",
            "above average",
            "fast",
            "fleet-footed",
            "lightning-fast",
            "meteoric",
        ],
    ),
    (
        "luck",
        [
            "cursed",
            "hopeless",
            "ill-favored",
            "unfortunate",
            "about average",
            "fairly lucky",
            "lucky",
            "fortunate",
            "very auspicious",
            "divinely favored",
        ],
    ),
];
const STAT_RATING_THRESHOLDS: [f64; 10] = [10.0, 20.0, 30.0, 40.0, 50.0, 60.0, 70.0, 80.0, 90.0, 1000.0];

/// `statsMacroSource(entity)`: the character sheet's source. `%ark` rates the stat the last `%str` .. `%luc` read
/// (Strength and 0 before any), so one source serves one box. `live` reads a live stat by name.
pub struct StatsMacroSource<F: FnMut(&str) -> f64> {
    live: F,
    last_stat: &'static str,
    last_value: f64,
}

impl<F: FnMut(&str) -> f64> StatsMacroSource<F> {
    pub fn new(live: F) -> Self {
        StatsMacroSource { live, last_stat: "strength", last_value: 0.0 }
    }

    /// One method's answer.
    pub fn call(&mut self, method: &str) -> SourceAnswer {
        let stat = match method {
            "str" => "strength",
            "int" => "intelligence",
            "wil" => "willpower",
            "agi" => "agility",
            "end" => "endurance",
            "per" => "personality",
            "spd" => "speed",
            "luck" => "luck",
            "attributeRating" => {
                let i = STAT_RATING_THRESHOLDS.iter().take_while(|&&t| self.last_value >= t).count();
                let words = STAT_RATINGS.iter().find(|(s, _)| *s == self.last_stat);
                return SourceAnswer::Answer(words.and_then(|w| w.1.get(i)).map(|w| w.to_string()));
            }
            _ => return SourceAnswer::NotImplemented,
        };
        self.last_stat = stat;
        self.last_value = (self.live)(stat);
        SourceAnswer::Answer(Some(number_to_string(self.last_value)))
    }
}

struct StatsMacros<'a, F: FnMut(&str) -> f64> {
    source: StatsMacroSource<F>,
    globals: &'a mut dyn MacroGlobals,
}

impl<F: FnMut(&str) -> f64> MacroContext for StatsMacros<'_, F> {
    fn source(&mut self, method: &str) -> SourceAnswer {
        self.source.call(method)
    }
    fn global(&mut self, symbol: &str) -> Option<String> {
        self.globals.global(symbol)
    }
}

/// `statDescriptionRows(rows, entity)`: an attribute box's TEXT.RSC rows expanded against the character's stats
/// (`live`) and the player's globals (`%dam`, `%enc` ...). Each box gets a fresh source, so `%ark` rates its own
/// stat. No character (`live` of `None`): the rows as they were.
pub fn stat_description_rows<F: FnMut(&str) -> f64>(
    rows: &[String],
    live: Option<F>,
    globals: &mut dyn MacroGlobals,
) -> Vec<String> {
    let Some(live) = live else { return rows.to_vec() };
    let mut tokens: Vec<TextToken> = rows.iter().map(|r| TextToken { text: Some(r.clone()) }).collect();
    let mut cx = StatsMacros { source: StatsMacroSource::new(live), globals };
    expand_talk_macros(&mut tokens, |s| Some(macro_value(s, &mut cx)));
    tokens.into_iter().map(|t| t.text.unwrap_or_default()).collect()
}
