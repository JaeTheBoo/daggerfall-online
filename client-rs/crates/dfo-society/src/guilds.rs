//! The classic guilds as the client holds them (`src/systems/guild/guilds.js` and `src/systems/guild/guildVariants.js`, DFU's Guild.cs
//! and its subclasses): the four guilds, the eight temples and the ten knightly orders; a character's memberships;
//! joining, the rank review, titles, and what the next rank asks. The rank law itself is [`crate::guild_rank`].
//!
//! Where the server holds the guilds (`guilds:server`), the hall's Join and review also send the judged acts
//! ([`guild_join_ask`], [`guild_review_ask`]) and the home's answer is what the character keeps. Offline, the
//! functions here decide joins and rank changes themselves.

use crate::guild_rank::{
    self, base_calculate_new_rank, day_since_zero, num_high_low_skills, GameDate, DAYS_BETWEEN_RANK_CHANGES,
    GUILD_EXPEL_BELOW, RANK_REQ_REPUTATION, RANK_REQ_SKILL_HIGH, RANK_REQ_SKILL_LOW,
};
use crate::guild_words::{localized_text, localized_text_list, split_text_list, Words};
use dfo_sheet::faction::{Faction, FactionRep};
use dfo_sheet::js::to_int32;
use serde_json::{json, Value};
use std::collections::BTreeMap;

/// FACTION.TXT's guild groups the guilds use (`GUILD_GROUPS`).
pub const GUILD_GROUP_NONE: i64 = -1;
pub const GUILD_GROUP_DARK_BROTHERHOOD: i64 = 3;
pub const GUILD_GROUP_GENERAL_POPULACE: i64 = 4;
pub const GUILD_GROUP_KNIGHTLY_ORDER: i64 = 9;
pub const GUILD_GROUP_MAGES_GUILD: i64 = 10;
pub const GUILD_GROUP_FIGHTERS_GUILD: i64 = 11;
pub const GUILD_GROUP_HOLY_ORDER: i64 = 17;
/// FACTION.TXT's God type.
pub const FACTION_TYPE_GOD: i64 = 1;

/// What a non-member is called where the guild says so (`NON_MEMBER_TITLE`).
pub const NON_MEMBER_TITLE: &str = "non-member";
pub const DEFAULT_TRAINING_MAX: i64 = 50;
pub const MEMBER_TRAINING_COST: i64 = 100;
pub const NON_MEMBER_TRAINING_COST: i64 = 400;
/// The demotion and expulsion messages (TEXT.RSC).
pub const DEMOTION_TEXT_ID: i64 = 667;
pub const EXPULSION_TEXT_ID: i64 = 668;
/// What a member on probation reads.
pub const PROBATION_LINES: [&str; 3] = [
    "Your standing with us has fallen below what we accept of a member.",
    "You are on probation. Mend your reputation before your next review,",
    "or you will be expelled.",
];
/// The Merchants faction: no guild group (`MERCHANTS_FACTION_ID`).
pub const MERCHANTS_FACTION_ID: i64 = 510;
/// The two guilds joined only by their initiation quest (`INVITATION_ONLY`).
pub const INVITATION_ONLY: [&str; 2] = ["ThievesGuild", "DarkBrotherhood"];
/// The divine whose temple shortens journeys (`AKATOSH_DIVINE`).
pub const AKATOSH_DIVINE: &str = "Akatosh";

/// `Temple.Divines`: each divine and its faction id, in the JS's order.
pub const DIVINES: [(&str, i64); 8] = [
    ("Akatosh", 26),
    ("Arkay", 21),
    ("Dibella", 29),
    ("Julianos", 27),
    ("Kynareth", 35),
    ("Mara", 24),
    ("Stendarr", 33),
    ("Zenithar", 22),
];
/// `KnightlyOrder.Orders`: each order and its faction id, in the JS's order.
pub const ORDERS: [(&str, i64); 10] = [
    ("Horn", 411),
    ("Dragon", 368),
    ("Flame", 410),
    ("Hawk", 417),
    ("Owl", 413),
    ("Rose", 409),
    ("Wheel", 415),
    ("Candle", 408),
    ("Raven", 414),
    ("Scarab", 416),
];

/// Which of the three kinds a guild is; a temple or order by its index in [`DIVINES`] or [`ORDERS`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuildKind {
    Classic,
    Temple(usize),
    Order(usize),
}

/// A guild's TEXT.RSC messages.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GuildText {
    pub ineligible_bad_rep: Option<i64>,
    pub ineligible_low_skill: Option<i64>,
    pub eligible: Option<i64>,
    pub welcome: i64,
    pub promotion: i64,
    pub bribes_judge: Option<i64>,
}

/// A promotion that reveals a place first (`promotionReveal`): on every promotion, or for these ranks' messages.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PromotionReveal {
    pub always: bool,
    pub map_ids: &'static [(i64, i64)],
    pub note_key: &'static str,
}

/// One guild, as the JS's guild objects are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GuildDef {
    pub name: &'static str,
    pub kind: GuildKind,
    pub guild_group: i64,
    pub faction_id: i64,
    /// The rank law's skills, in the JS's order.
    pub skills: &'static [i64],
    pub text: GuildText,
    pub never_expels: bool,
    /// `IsSatisfyQuestReqByLevel`.
    pub quest_req_by_level: bool,
    pub initiation_quest: Option<&'static str>,
    /// A non-member reads "nonMember", not their own name.
    pub non_member_title: bool,
    /// The ranks a female member reads another title at: (rank, Internal_Strings key, English).
    pub female_titles: &'static [(i64, &'static str, &'static str)],
    /// Rank-by-rank promotion messages.
    pub promotion_by_rank: &'static [(i64, i64)],
    pub promotion_reveal: Option<PromotionReveal>,
    /// The rank titles: Internal_Strings key and the English list.
    titles_key: &'static str,
    titles_en: &'static [&'static str],
}

const CLASSIC_TEXT: GuildText = GuildText {
    ineligible_bad_rep: None,
    ineligible_low_skill: None,
    eligible: None,
    welcome: 0,
    promotion: 0,
    bribes_judge: None,
};

const fn classic(name: &'static str, group: i64, i: usize) -> GuildDef {
    GuildDef {
        name,
        kind: GuildKind::Classic,
        guild_group: group,
        faction_id: guild_rank::GUILDS[i].faction_id,
        skills: guild_rank::GUILDS[i].skills,
        text: CLASSIC_TEXT,
        never_expels: guild_rank::GUILDS[i].never_expels,
        quest_req_by_level: false,
        initiation_quest: None,
        non_member_title: false,
        female_titles: &[],
        promotion_by_rank: &[],
        promotion_reveal: None,
        titles_key: "",
        titles_en: &[],
    }
}

/// `GUILDS`: the four guilds that are one guild each, in the JS's order.
pub const GUILDS: [GuildDef; 4] = [
    GuildDef {
        text: GuildText {
            ineligible_bad_rep: Some(679),
            ineligible_low_skill: Some(680),
            eligible: Some(681),
            welcome: 684,
            promotion: 686,
            bribes_judge: None,
        },
        titles_key: "fightersRanks",
        titles_en: &[
            "Apprentice",
            "Journeyman",
            "Swordsman",
            "Protector",
            "Defender",
            "Warder",
            "Guardian",
            "Champion",
            "Warrior",
            "Master",
        ],
        ..classic("FightersGuild", GUILD_GROUP_FIGHTERS_GUILD, 0)
    },
    GuildDef {
        text: GuildText {
            ineligible_bad_rep: Some(612),
            ineligible_low_skill: Some(611),
            eligible: Some(606),
            welcome: 5293,
            promotion: 5236,
            bribes_judge: None,
        },
        quest_req_by_level: true,
        promotion_by_rank: &[(2, 5230), (3, 5231), (6, 5233), (8, 5234)],
        titles_key: "magesRanks",
        titles_en: &[
            "Apprentice",
            "Journeyman",
            "Evoker",
            "Conjurer",
            "Magician",
            "Enchanter",
            "Warlock",
            "Wizard",
            "Master Wizard",
            "Archmage",
        ],
        ..classic("MagesGuild", GUILD_GROUP_MAGES_GUILD, 1)
    },
    GuildDef {
        text: GuildText { welcome: 5225, promotion: 5235, bribes_judge: Some(550), ..CLASSIC_TEXT },
        initiation_quest: Some("O0A0AL00"),
        promotion_by_rank: &[(2, 5226), (4, 5227)],
        promotion_reveal: Some(PromotionReveal {
            always: false,
            map_ids: &[(6, 5228), (8, 5229)],
            note_key: "readMapTG",
        }),
        titles_key: "thievesRanks",
        titles_en: &[
            "Apprentice",
            "Journeyman",
            "Filcher",
            "Crook",
            "Robber",
            "Bandit",
            "Thief",
            "Ringleader",
            "Mastermind",
            "Master Thief",
        ],
        ..classic("ThievesGuild", GUILD_GROUP_GENERAL_POPULACE, 2)
    },
    GuildDef {
        text: GuildText { welcome: 5292, promotion: 666, bribes_judge: Some(551), ..CLASSIC_TEXT },
        initiation_quest: Some("L0A01L00"),
        non_member_title: true,
        female_titles: &[(8, "darkSister", "Dark Sister")],
        promotion_by_rank: &[(1, 6611), (3, 6612), (5, 6613), (7, 6614)],
        promotion_reveal: Some(PromotionReveal { always: true, map_ids: &[], note_key: "readMapDB" }),
        titles_key: "darkBrotherhoodRanks",
        titles_en: &[
            "Apprentice",
            "Journeyman",
            "Operator",
            "Slayer",
            "Executioner",
            "Punisher",
            "Terminator",
            "Assassin",
            "Dark Brother",
            "Master Assassin",
        ],
        ..classic("DarkBrotherhood", GUILD_GROUP_DARK_BROTHERHOOD, 3)
    },
];

const TEMPLE_RANKS: &str = "Novice\nInitiate\nAcolyte\nAdept\nCurate\nDisciple\nBrother\nDiviner\nMaster\nPatriarch";
const KNIGHTLY_RANKS: &str =
    "Aspirant\nSquire\nGallant\nChevalier\nKeeper\nKnight Brother\nCommander\nMarshall\nSeneschal\nPaladin";

/// The temples' rank law skills, by divine (as [`DIVINES`]).
const TEMPLE_SKILLS: [&[i64]; 8] = [
    &[25, 9, 22, 7, 29, 21, 16],
    &[31, 19, 9, 22, 0, 23, 28],
    &[9, 1, 24, 13, 29, 8, 4, 23],
    &[25, 9, 12, 13, 27, 28, 26],
    &[33, 18, 9, 22, 20, 7, 5, 24, 3, 21, 16],
    &[33, 34, 9, 1, 5, 24, 0, 8, 23, 2],
    &[31, 32, 34, 9, 20, 0, 23],
    &[32, 11, 9, 1, 6, 5, 14, 4, 15, 10, 2, 26],
];
/// The knightly orders' skills.
const KNIGHTLY_SKILLS: &[i64] = &[33, 34, 7, 1, 6, 29, 0];

/// A temple's services by the rank that opens each (-1 never), and its messages (`TEMPLE_DATA`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TempleData {
    pub library: i64,
    pub healing: i64,
    pub buy_potions: i64,
    pub make_potions: i64,
    pub buy_magic: i64,
    pub make_magic: i64,
    pub buy_spells: i64,
    pub make_spells: i64,
    pub soul_gems: i64,
    pub summoning: i64,
    pub welcome: i64,
    pub promotion: i64,
    pub temple_name: i64,
    pub blessing: i64,
}

const fn td(s: [i64; 10], welcome: i64, promotion: i64, temple_name: i64, blessing: i64) -> TempleData {
    TempleData {
        library: s[0],
        healing: s[1],
        buy_potions: s[2],
        make_potions: s[3],
        buy_magic: s[4],
        make_magic: s[5],
        buy_spells: s[6],
        make_spells: s[7],
        soul_gems: s[8],
        summoning: s[9],
        welcome,
        promotion,
        temple_name,
        blessing,
    }
}

/// `TEMPLE_DATA`, by divine (as [`DIVINES`]).
pub const TEMPLE_DATA: [TempleData; 8] = [
    td([2, 1, 4, 5, -1, -1, -1, -1, -1, 7], 5290, 5245, 4058, 709),
    td([3, 0, 1, 4, -1, -1, -1, -1, 4, 7], 5287, 5242, 4055, 0),
    td([4, 2, 1, 5, -1, -1, -1, -1, -1, 7], 5290, 5247, 4059, 712),
    td([0, 2, -1, -1, 3, 5, -1, -1, -1, 6], 6610, 5246, 4060, 710),
    td([4, 1, -1, -1, -1, -1, 3, 6, -1, 7], 5290, 5249, 4062, 717),
    td([4, 1, 2, 5, -1, -1, -1, -1, -1, 7], 5289, 5244, 4057, 707),
    td([4, 0, 2, 5, -1, -1, -1, -1, -1, 7], 5289, 5248, 4061, 716),
    td([4, 1, 1, 6, -1, -1, -1, -1, -1, 8], 5288, 5243, 4056, 705),
];

/// The temples' and the orders' join messages.
pub const TEMPLE_TEXT: (i64, i64, i64) = (745, 744, 740);
pub const KNIGHTLY_TEXT: GuildText = GuildText {
    ineligible_bad_rep: Some(751),
    ineligible_low_skill: Some(750),
    eligible: Some(752),
    welcome: 5291,
    promotion: 5237,
    bribes_judge: None,
};
/// `TEMPLE_PROMOTION`: the message a promotion that opens a service reads, and the highest rank's.
pub const TEMPLE_PROMOTION_HIGHEST: i64 = 5241;

const TEMPLE_NAMES: [&str; 8] = [
    "Temple:Akatosh",
    "Temple:Arkay",
    "Temple:Dibella",
    "Temple:Julianos",
    "Temple:Kynareth",
    "Temple:Mara",
    "Temple:Stendarr",
    "Temple:Zenithar",
];
const ORDER_NAMES: [&str; 10] = [
    "Order:Horn",
    "Order:Dragon",
    "Order:Flame",
    "Order:Hawk",
    "Order:Owl",
    "Order:Rose",
    "Order:Wheel",
    "Order:Candle",
    "Order:Raven",
    "Order:Scarab",
];

/// `templePromotionId(data, rank)`: rank 9's message, else the first service the rank opens, else the temple's own.
pub fn temple_promotion_id(d: &TempleData, rank: i64) -> i64 {
    if rank == 9 {
        return TEMPLE_PROMOTION_HIGHEST;
    }
    let order = [
        (d.library, 6601),
        (d.healing, 6605),
        (d.buy_potions, 6600),
        (d.make_potions, 6602),
        (d.buy_magic, 6608),
        (d.make_magic, 6609),
        (d.buy_spells, 6606),
        (d.make_spells, 6607),
        (d.soul_gems, 6603),
        (d.summoning, 6604),
    ];
    order.iter().find(|(at, _)| *at == rank).map_or(d.promotion, |(_, id)| *id)
}

/// `templeOf(divine)`.
pub fn temple_of(divine: &str) -> Option<GuildDef> {
    let i = DIVINES.iter().position(|(d, _)| *d == divine)?;
    let d = &TEMPLE_DATA[i];
    Some(GuildDef {
        name: TEMPLE_NAMES[i],
        kind: GuildKind::Temple(i),
        guild_group: GUILD_GROUP_HOLY_ORDER,
        faction_id: DIVINES[i].1,
        skills: TEMPLE_SKILLS[i],
        text: GuildText {
            ineligible_bad_rep: Some(TEMPLE_TEXT.0),
            ineligible_low_skill: Some(TEMPLE_TEXT.1),
            eligible: Some(TEMPLE_TEXT.2),
            welcome: d.welcome,
            promotion: d.promotion,
            bribes_judge: None,
        },
        never_expels: false,
        quest_req_by_level: false,
        initiation_quest: None,
        non_member_title: true,
        female_titles: &[(9, "matriarch", "Matriarch"), (6, "sister", "Sister")],
        promotion_by_rank: &[],
        promotion_reveal: None,
        titles_key: "templeRanks",
        titles_en: &[],
    })
}

/// `orderOf(order)`.
pub fn order_of(order: &str) -> Option<GuildDef> {
    let i = ORDERS.iter().position(|(o, _)| *o == order)?;
    Some(GuildDef {
        name: ORDER_NAMES[i],
        kind: GuildKind::Order(i),
        guild_group: GUILD_GROUP_KNIGHTLY_ORDER,
        faction_id: ORDERS[i].1,
        skills: KNIGHTLY_SKILLS,
        text: KNIGHTLY_TEXT,
        never_expels: false,
        quest_req_by_level: true,
        initiation_quest: None,
        non_member_title: true,
        female_titles: &[(5, "knightSister", "Knight Sister")],
        promotion_by_rank: &[],
        promotion_reveal: None,
        titles_key: "knightlyOrderRanks",
        titles_en: &[],
    })
}

/// A guild by its `name` (the four, `Temple:<divine>` or `Order:<order>`): the guild a membership names.
pub fn guild_named(name: &str) -> Option<GuildDef> {
    if let Some(g) = GUILDS.iter().find(|g| g.name == name) {
        return Some(*g);
    }
    if let Some(d) = name.strip_prefix("Temple:") {
        return temple_of(d);
    }
    name.strip_prefix("Order:").and_then(order_of)
}

impl GuildDef {
    /// The divine, for a temple.
    pub fn divine(&self) -> Option<&'static str> {
        match self.kind {
            GuildKind::Temple(i) => Some(DIVINES[i].0),
            _ => None,
        }
    }
    /// The order, for a knightly order.
    pub fn order(&self) -> Option<&'static str> {
        match self.kind {
            GuildKind::Order(i) => Some(ORDERS[i].0),
            _ => None,
        }
    }
    /// A temple's services (`guild.services`).
    pub fn services(&self) -> Option<&'static TempleData> {
        match self.kind {
            GuildKind::Temple(i) => TEMPLE_DATA.get(i),
            _ => None,
        }
    }
    /// The guild as the rank law reads it.
    pub fn rank_guild(&self) -> guild_rank::Guild {
        guild_rank::Guild {
            name: self.name,
            faction_id: self.faction_id,
            skills: self.skills,
            never_expels: self.never_expels,
        }
    }
    /// `guild.rankTitles`, in the player's language.
    pub fn rank_titles(&self, w: &dyn Words) -> Vec<String> {
        match self.kind {
            GuildKind::Classic => localized_text_list(w, self.titles_key, self.titles_en),
            GuildKind::Temple(_) => split_text_list(&localized_text(w, self.titles_key, TEMPLE_RANKS)),
            GuildKind::Order(_) => split_text_list(&localized_text(w, self.titles_key, KNIGHTLY_RANKS)),
        }
    }
    /// `femaleRankTitles[rank]`.
    pub fn female_title(&self, rank: i64, w: &dyn Words) -> Option<String> {
        let (_, key, en) = self.female_titles.iter().find(|(r, _, _)| *r == rank)?;
        Some(localized_text(w, key, en))
    }
}

/// What the mod's underworld rule says of a guild (`underworldRuleOf`): an expelled member's lines, and the
/// reputation a joiner is raised to.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UnderworldRule {
    pub expulsion: Option<Vec<String>>,
    pub join_reputation_floor: Option<f64>,
}

/// One membership (`{ guild, rank, lastRankChange, probation }`).
#[derive(Clone, Debug, PartialEq)]
pub struct Membership {
    pub guild: String,
    pub rank: i64,
    /// `lastRankChange`, NaN where the save holds none.
    pub last_rank_change: f64,
    pub probation: bool,
}

/// A character's memberships, keyed by guild group (a JS object's integer keys iterate ascending, as here).
pub type Memberships = BTreeMap<i64, Membership>;

/// `isMember(m)`.
pub fn is_member(m: Option<&Membership>) -> bool {
    m.is_some_and(|m| m.rank >= 0)
}

/// `membershipOf(memberships, guild)`: the guild's group slot when it holds this guild.
pub fn membership_of<'a>(memberships: &'a Memberships, guild: &GuildDef) -> Option<&'a Membership> {
    memberships.get(&guild.guild_group).filter(|m| m.guild == guild.name)
}

/// `joinedGuildOfGroup(memberships, group)`.
pub fn joined_guild_of_group(memberships: &Memberships, group: i64) -> Option<&Membership> {
    memberships.get(&group)
}

/// `hasJoined(memberships, guild)`.
pub fn has_joined(memberships: &Memberships, guild: &GuildDef) -> bool {
    membership_of(memberships, guild).is_some()
}

/// `leaveGuild(memberships, guild)`.
pub fn leave_guild(memberships: &mut Memberships, guild: &GuildDef) -> bool {
    memberships.remove(&guild.guild_group).is_some()
}

/// The two books a character keeps: as a mortal, and as a vampire (`newMembershipStore`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MembershipStore {
    pub mortal: Memberships,
    pub vampire: Memberships,
}

impl MembershipStore {
    /// An old save's single book, as the mortal's (`activeMemberships`).
    pub fn from_flat(flat: Memberships) -> MembershipStore {
        MembershipStore { mortal: flat, vampire: Memberships::new() }
    }

    /// `carryInvitationOnly(store, vampire)`: the Thieves Guild and the Dark Brotherhood follow the character into
    /// the book now in use, where it holds none of its own.
    pub fn carry_invitation_only(&mut self, vampire: bool) {
        let (from, to) =
            if vampire { (&mut self.mortal, &mut self.vampire) } else { (&mut self.vampire, &mut self.mortal) };
        for name in INVITATION_ONLY {
            let Some(g) = GUILDS.iter().find(|g| g.name == name) else { continue };
            let key = g.guild_group;
            if to.contains_key(&key) {
                continue;
            }
            if let Some(m) = from.remove(&key) {
                to.insert(key, m);
            }
        }
    }

    /// `activeMemberships(entity)`: the book in use, the invitation-only guilds carried into it first.
    pub fn active(&mut self, vampire: bool) -> &mut Memberships {
        self.carry_invitation_only(vampire);
        if vampire {
            &mut self.vampire
        } else {
            &mut self.mortal
        }
    }

    /// `clearMembershipData(store)`.
    pub fn clear(&mut self) {
        self.mortal.clear();
        self.vampire.clear();
    }
}

/// The review's options (`ctx`).
#[derive(Default)]
pub struct ReviewCtx<'a> {
    /// Promote now when the next rank is earned, without the 28 days.
    pub promote_when_earned: bool,
    /// The highest rank the review gives (`rankCeiling`, an integer or none).
    pub rank_ceiling: Option<i64>,
    /// Standing already earned and on its way (`standingOwedOf`).
    pub owed: f64,
    /// `revealLocation(noteKey)`: discovers a place for a promotion's message; true when one was found.
    pub reveal_location: Option<&'a mut dyn FnMut(&str) -> bool>,
    /// `ownsHouse()`: a house in this region (the orders' rank 9).
    pub owns_house: Option<&'a dyn Fn() -> bool>,
    /// The mod's rule for this guild, if any.
    pub underworld: Option<&'a UnderworldRule>,
}

/// `calculateNewRank(entity, guild, store)` with the mod's rule: a guild that never expels answers 0 for -1 unless
/// the rule governs it.
pub fn calculate_new_rank(
    guild: &GuildDef,
    skill: &dyn Fn(i64) -> f64,
    store: &FactionRep,
    underworld: Option<&UnderworldRule>,
) -> i64 {
    let r = base_calculate_new_rank(&guild.rank_guild(), store.reputation(guild.faction_id), skill);
    if guild.never_expels && underworld.is_none() && r < 0 {
        0
    } else {
        r
    }
}

/// `reviewedRank(m, guild, entity, store, ctx)`: the rank law's rank, held under the ceiling (never below the
/// rank held).
pub fn reviewed_rank(
    m: &Membership,
    guild: &GuildDef,
    skill: &dyn Fn(i64) -> f64,
    store: &FactionRep,
    ctx: &ReviewCtx,
) -> i64 {
    let ruled = calculate_new_rank(guild, skill, store, ctx.underworld);
    match ctx.rank_ceiling {
        Some(c) if ruled > c => c.max(ruled.min(m.rank)),
        _ => ruled,
    }
}

/// What a review did (`updateRank`'s answer).
#[derive(Clone, Debug, PartialEq)]
pub struct RankChange {
    /// "probation", "promotion", "demotion" or "expulsion".
    pub outcome: &'static str,
    pub rank: i64,
    pub text_id: Option<i64>,
    pub lines: Option<Vec<String>>,
}

/// `updateRank(memberships, guild, entity, store, now, ctx)`: the review at the hall. Nothing until 28 days have
/// passed (or the next rank is earned, where `promote_when_earned`); a rank below 0 puts a member on probation
/// first, and expels on the next review below `GUILD_EXPEL_BELOW`. The caller fires the expelled hook on an
/// expulsion, and sends [`guild_review_ask`] first where the server holds the guilds.
pub fn update_rank(
    memberships: &mut Memberships,
    guild: &GuildDef,
    skill: &dyn Fn(i64) -> f64,
    store: &FactionRep,
    now: GameDate,
    ctx: &mut ReviewCtx,
) -> Option<RankChange> {
    let m = membership_of(memberships, guild)?.clone();
    let today = day_since_zero(now);
    let waited = !(today < m.last_rank_change + DAYS_BETWEEN_RANK_CHANGES);
    if !waited && !ctx.promote_when_earned {
        return None;
    }
    let new_rank = reviewed_rank(&m, guild, skill, store, ctx);
    if !waited && !(new_rank > m.rank) {
        return None;
    }
    let owed = dfo_sheet::js::max(0.0, if ctx.owed.is_nan() { 0.0 } else { ctx.owed });
    let slot = memberships.get_mut(&guild.guild_group)?;
    if new_rank < 0 && (!m.probation || store.reputation(guild.faction_id) + owed >= GUILD_EXPEL_BELOW) {
        slot.probation = true;
        slot.last_rank_change = today;
        return Some(RankChange {
            outcome: "probation",
            rank: m.rank,
            text_id: None,
            lines: Some(PROBATION_LINES.iter().map(|s| s.to_string()).collect()),
        });
    }
    if new_rank >= 0 {
        slot.probation = false;
    }
    if new_rank == m.rank {
        return None;
    }
    let outcome = if new_rank > m.rank {
        "promotion"
    } else if new_rank < 0 {
        "expulsion"
    } else {
        "demotion"
    };
    slot.rank = new_rank;
    slot.last_rank_change = today;
    if outcome == "expulsion" {
        leave_guild(memberships, guild);
    }
    let text_id = match outcome {
        "promotion" => promotion_text_id(guild, new_rank, ctx),
        "demotion" => DEMOTION_TEXT_ID,
        _ => EXPULSION_TEXT_ID,
    };
    let lines = if outcome == "expulsion" { ctx.underworld.and_then(|r| r.expulsion.clone()) } else { None };
    Some(RankChange { outcome, rank: new_rank, text_id: Some(text_id), lines })
}

/// `promotionTextId(guild, rank, ctx)`: the message a promotion to `rank` reads; a reveal runs first where the
/// guild's promotions reveal a place.
pub fn promotion_text_id(guild: &GuildDef, rank: i64, ctx: &mut ReviewCtx) -> i64 {
    if let Some(pr) = guild.promotion_reveal {
        if pr.always {
            if let Some(f) = ctx.reveal_location.as_mut() {
                f(pr.note_key);
            }
        }
        if let Some((_, id)) = pr.map_ids.iter().find(|(r, _)| *r == rank) {
            let found = ctx.reveal_location.as_mut().is_some_and(|f| f(pr.note_key));
            return if found { *id } else { guild.text.promotion };
        }
    }
    let ruled = match guild.kind {
        GuildKind::Temple(i) => TEMPLE_DATA.get(i).map(|d| temple_promotion_id(d, rank)),
        GuildKind::Order(_) => match rank {
            4 => Some(5238),
            6 => Some(5239),
            9 => Some(if ctx.owns_house.is_some_and(|f| f()) { 5241 } else { 5240 }),
            _ => None,
        },
        GuildKind::Classic => None,
    };
    if let Some(id) = ruled {
        return id;
    }
    guild.promotion_by_rank.iter().find(|(r, _)| *r == rank).map_or(guild.text.promotion, |(_, id)| *id)
}

/// What the next rank asks (`rankNeeds`). `seat` is a chapter seat the review never gives.
#[derive(Clone, Debug, PartialEq)]
pub struct RankNeeds {
    pub rank: i64,
    pub seat: bool,
    pub reputation: f64,
    pub reputation_need: f64,
    pub skill_high: f64,
    pub skill_low: f64,
    pub high: u32,
    pub low: u32,
    /// The best guild skill: (skill, value).
    pub best: Option<(i64, f64)>,
}

/// `rankNeeds(memberships, guild, entity, store, ctx)`: none for a non-member, a store-less character, or the top.
pub fn rank_needs(
    memberships: &Memberships,
    guild: &GuildDef,
    skill: &dyn Fn(i64) -> f64,
    store: Option<&FactionRep>,
    rank_ceiling: Option<i64>,
) -> Option<RankNeeds> {
    let m = membership_of(memberships, guild);
    if !is_member(m) {
        return None;
    }
    let (m, store) = (m?, store?);
    let top = rank_ceiling.unwrap_or(RANK_REQ_REPUTATION.len() as i64 - 1);
    let rank = m.rank + 1;
    let need = *RANK_REQ_REPUTATION.get(usize::try_from(rank).ok()?)?;
    let reputation = store.reputation(guild.faction_id);
    if rank > top {
        if m.rank != top {
            return None;
        }
        return Some(RankNeeds {
            rank,
            seat: true,
            reputation,
            reputation_need: need,
            skill_high: f64::NAN,
            skill_low: f64::NAN,
            high: 0,
            low: 0,
            best: None,
        });
    }
    let mut best: Option<(i64, f64)> = None;
    for &s in guild.skills {
        let v = skill(s);
        if best.is_none_or(|(_, b)| v > b) {
            best = Some((s, v));
        }
    }
    let r = rank as usize;
    let (high, low) = num_high_low_skills(&guild.rank_guild(), r, skill);
    Some(RankNeeds {
        rank,
        seat: false,
        reputation,
        reputation_need: need,
        skill_high: RANK_REQ_SKILL_HIGH[r],
        skill_low: RANK_REQ_SKILL_LOW[r],
        high,
        low,
        best,
    })
}

/// `getTitle(membership, entity, guild)`: the rank's title (a female member's own where the guild has one), or for
/// a non-member "nonMember" or the character's name.
pub fn get_title(
    rank: Option<i64>,
    name: Option<&str>,
    female: bool,
    guild: Option<&GuildDef>,
    w: &dyn Words,
) -> String {
    let rank = match rank {
        Some(r) if r >= 0 => r,
        _ => {
            return if guild.is_some_and(|g| g.non_member_title) {
                localized_text(w, "nonMember", NON_MEMBER_TITLE)
            } else {
                name.unwrap_or("").to_string()
            };
        }
    };
    if let Some(g) = guild {
        if female {
            if let Some(t) = g.female_title(rank, w).filter(|t| !t.is_empty()) {
                return t;
            }
        }
        if let Some(t) = usize::try_from(rank).ok().and_then(|r| g.rank_titles(w).get(r).cloned()) {
            return t;
        }
    }
    name.unwrap_or("").to_string()
}

/// `questRankFor(guild, rank, level)`: the Mages Guild and the orders give quests by level where it is higher.
pub fn quest_rank_for(guild: Option<&GuildDef>, rank: f64, player_level: f64) -> f64 {
    if guild.is_some_and(|g| g.quest_req_by_level) && player_level > rank {
        player_level
    } else {
        rank
    }
}

/// `guildFactionIdOfGroup(group)`: the four guilds' faction by group; 0 for the temples, orders and the rest.
pub fn guild_faction_id_of_group(group: i64) -> i64 {
    if group == GUILD_GROUP_HOLY_ORDER || group == GUILD_GROUP_KNIGHTLY_ORDER {
        return 0;
    }
    GUILDS.iter().find(|g| g.guild_group == group).map_or(0, |g| g.faction_id)
}

/// `guildGroupOfFaction(dict, id)`: a faction's guild group; a god's group is its first child's.
pub fn guild_group_of_faction(dict: Option<&BTreeMap<i64, Faction>>, faction_id: i64) -> i64 {
    if faction_id == MERCHANTS_FACTION_ID {
        return GUILD_GROUP_NONE;
    }
    let Some(f) = dict.and_then(|d| d.get(&faction_id)) else {
        return GUILD_GROUP_NONE;
    };
    if f.faction_type == FACTION_TYPE_GOD && f.ggroup == GUILD_GROUP_NONE {
        if let Some(first) = f.children.as_ref().and_then(|c| c.first()) {
            if let Some(child) = dict.and_then(|d| d.get(first)) {
                return child.ggroup;
            }
        }
    }
    f.ggroup
}

/// `getDivine(dict, id)`: a temple's divine by its faction, or by its parent's.
pub fn get_divine(dict: Option<&BTreeMap<i64, Faction>>, faction_id: i64) -> Option<&'static str> {
    let by_id = |id: i64| DIVINES.iter().find(|(_, f)| *f == id).map(|(d, _)| *d);
    if let Some(d) = by_id(faction_id) {
        return Some(d);
    }
    dict.and_then(|d| d.get(&faction_id)).and_then(|f| by_id(f.parent))
}

/// `getOrder(id)`.
pub fn get_order(faction_id: i64) -> Option<&'static str> {
    ORDERS.iter().find(|(_, f)| *f == faction_id).map(|(o, _)| *o)
}

/// `isDivine(id)`.
pub fn is_divine(faction_id: i64) -> bool {
    DIVINES.iter().any(|(_, f)| *f == faction_id)
}

/// `getDivineLocalized(divine)`.
pub fn get_divine_localized(divine: &str, w: &dyn Words) -> String {
    if DIVINES.iter().any(|(d, _)| *d == divine) {
        localized_text(w, divine, divine)
    } else {
        divine.to_string()
    }
}

/// `resolveVariantGuild(dict)(id)`: an order, else a temple.
pub fn resolve_variant_guild(dict: Option<&BTreeMap<i64, Faction>>, faction_id: i64) -> Option<GuildDef> {
    if let Some(o) = get_order(faction_id) {
        return order_of(o);
    }
    get_divine(dict, faction_id).and_then(temple_of)
}

/// `guildOfFaction(id, resolveVariant, dict)`: one of the four by faction, or by the faction's group; else the
/// variant resolver's answer where one is given.
pub fn guild_of_faction(
    faction_id: i64,
    resolve_variant: bool,
    dict: Option<&BTreeMap<i64, Faction>>,
) -> Option<GuildDef> {
    if let Some(g) = GUILDS.iter().find(|g| g.faction_id == faction_id) {
        return Some(*g);
    }
    if dict.is_some() {
        let group = guild_group_of_faction(dict, faction_id);
        if group != GUILD_GROUP_NONE {
            if let Some(g) = GUILDS.iter().find(|g| g.guild_group == group) {
                return Some(*g);
            }
        }
    }
    if resolve_variant {
        resolve_variant_guild(dict, faction_id)
    } else {
        None
    }
}

/// `createGuildForGroup(group, buildingFactionId, dict)`: the guild a hall of this group stands for.
pub fn create_guild_for_group(
    group: i64,
    building_faction_id: i64,
    dict: Option<&BTreeMap<i64, Faction>>,
) -> Option<GuildDef> {
    match group {
        GUILD_GROUP_FIGHTERS_GUILD => Some(GUILDS[0]),
        GUILD_GROUP_MAGES_GUILD => Some(GUILDS[1]),
        GUILD_GROUP_GENERAL_POPULACE => Some(GUILDS[2]),
        GUILD_GROUP_DARK_BROTHERHOOD => Some(GUILDS[3]),
        GUILD_GROUP_HOLY_ORDER => get_divine(dict, building_faction_id).and_then(temple_of),
        GUILD_GROUP_KNIGHTLY_ORDER => get_order(building_faction_id).and_then(order_of),
        _ => None,
    }
}

/// `guildFastTravel(entity, minutes)`: Akatosh's temple shortens a journey by its member's rank.
pub fn guild_fast_travel(memberships: &Memberships, minutes: f64) -> f64 {
    let mut out = minutes;
    for m in memberships.values() {
        if m.guild == TEMPLE_NAMES[0] {
            out = ((95.0 - m.rank as f64) / 100.0 * out).trunc();
        }
    }
    out
}

/// `joinGuild(memberships, guild, now, store)`: rank 0 from today; the mod's floor raises the reputation.
/// The caller sends [`guild_join_ask`] first where the server holds the guilds.
pub fn join_guild(
    memberships: &mut Memberships,
    guild: &GuildDef,
    now: GameDate,
    store: Option<&mut FactionRep>,
    underworld: Option<&UnderworldRule>,
) -> Membership {
    let m =
        Membership { guild: guild.name.to_string(), rank: 0, last_rank_change: day_since_zero(now), probation: false };
    memberships.insert(guild.guild_group, m.clone());
    if let (Some(store), Some(floor)) = (store, underworld.and_then(|r| r.join_reputation_floor)) {
        if store.reputation(guild.faction_id) < floor {
            store.set_reputation(guild.faction_id, floor);
        }
    }
    m
}

/// `alterReward(guildGroup, rank, reward)` (src/systems/guild/guilds.js): the Fighters Guild's reward grows with rank.
pub fn alter_reward_group(group: i64, rank: i64, reward: f64) -> f64 {
    if group != GUILD_GROUP_FIGHTERS_GUILD {
        return reward;
    }
    let tenths = (f64::from(to_int32(10.0 + rank as f64) << 8) / 10.0).trunc();
    f64::from(to_int32(tenths * reward) >> 8)
}

/// `hasJoinedGroup(memberships, group)`.
pub fn has_joined_group(memberships: &Memberships, group: i64) -> bool {
    memberships.contains_key(&group)
}

/// `isEligibleToJoin(entity, guild, store)`: standing 0 or more, one guild skill past rank 0's high bar and a second
/// past its low.
pub fn is_eligible_to_join(guild: &GuildDef, skill: &dyn Fn(i64) -> f64, store: &FactionRep) -> bool {
    let rep = store.reputation(guild.faction_id);
    let (high, low) = num_high_low_skills(&guild.rank_guild(), 0, skill);
    rep >= RANK_REQ_REPUTATION[0] && high > 0 && low + high > 1
}

/// `isJoinableByApplication(guild)`.
pub fn is_joinable_by_application(guild: &GuildDef) -> bool {
    !INVITATION_ONLY.contains(&guild.name)
}

/// `guildInitiationQuestEnded(...)`: a won initiation quest joins its guild.
pub fn guild_initiation_quest_ended(
    memberships: &mut Memberships,
    quest_name: &str,
    quest_success: bool,
    now: GameDate,
    mut store: Option<&mut FactionRep>,
    underworld: &dyn Fn(&str) -> Option<UnderworldRule>,
) -> Vec<GuildDef> {
    if !quest_success {
        return Vec::new();
    }
    let mut joined = Vec::new();
    for g in [GUILDS[2], GUILDS[3]] {
        if g.initiation_quest != Some(quest_name) {
            continue;
        }
        let rule = underworld(g.name);
        join_guild(memberships, &g, now, store.as_deref_mut(), rule.as_ref());
        joined.push(g);
    }
    joined
}

/// The hall's answer to Join (`joinDecision`).
#[derive(Clone, Debug, PartialEq)]
pub struct JoinDecision {
    pub eligible: bool,
    /// "reputation" or "skill" when not eligible.
    pub reason: Option<&'static str>,
    pub text_id: Option<i64>,
}

/// `joinDecision(entity, guild, store, memberships)`: none where the group's slot is taken or the guild is joined
/// only by invitation.
pub fn join_decision(
    guild: &GuildDef,
    skill: &dyn Fn(i64) -> f64,
    store: &FactionRep,
    memberships: Option<&Memberships>,
) -> Option<JoinDecision> {
    if memberships.is_some_and(|m| joined_guild_of_group(m, guild.guild_group).is_some()) {
        return None;
    }
    if !is_joinable_by_application(guild) {
        return None;
    }
    if is_eligible_to_join(guild, skill, store) {
        return Some(JoinDecision { eligible: true, reason: None, text_id: guild.text.eligible });
    }
    let bad = store.reputation(guild.faction_id) < 0.0;
    Some(JoinDecision {
        eligible: false,
        reason: Some(if bad { "reputation" } else { "skill" }),
        text_id: if bad { guild.text.ineligible_bad_rep } else { guild.text.ineligible_low_skill },
    })
}

/// `src/systems/guildHeld.js`'s Join ask: the `guildJoin` act's payload, none for a guild joined only by its
/// initiation. The caller sends it where the server holds the guilds.
pub fn guild_join_ask(guild: &GuildDef) -> Option<Value> {
    is_joinable_by_application(guild).then(|| json!({ "f": guild.faction_id }))
}

/// `src/systems/guildHeld.js`'s review ask: the `guildReview` act's payload, none where the character holds no membership.
pub fn guild_review_ask(guild: &GuildDef, memberships: &Memberships, ctx: &ReviewCtx) -> Option<Value> {
    membership_of(memberships, guild)?;
    let mut o = serde_json::Map::new();
    o.insert("f".into(), json!(guild.faction_id));
    if let Some(c) = ctx.rank_ceiling.filter(|c| *c >= 0) {
        o.insert("c".into(), json!(c.min(9)));
    }
    o.insert("w".into(), json!(if ctx.promote_when_earned { 1 } else { 0 }));
    let owed = if ctx.owed.is_nan() { 0.0 } else { dfo_sheet::js::round(ctx.owed) };
    if dfo_sheet::js::is_safe_integer(owed) && owed > 0.0 {
        o.insert("o".into(), json!(owed.min(200.0) as i64));
    }
    Some(Value::Object(o))
}
