//! The guild hall's talk and service flow (`src/systems/guild/guildServiceFlow.js`, DFU's StaticNPC click and
//! GuildServicePopupWindow): where a click on a hall NPC goes, whether Join shows, whether a service is open, what a
//! visit does (the review, free healing, a sorcerer's magicka), and the lines the rank book and the Standing page
//! read: probation, what the next rank asks, and the way back in.

use crate::guild_rank::num_high_low_skills;
use crate::guild_rank::{review_days_left, GameDate, DAYS_BETWEEN_RANK_CHANGES, GUILD_EXPEL_BELOW};
use crate::guild_rank::{RANK_REQ_REPUTATION, RANK_REQ_SKILL_HIGH, RANK_REQ_SKILL_LOW};
use crate::guild_services::{can_access_service, has_guild_service, CustomGuildRule};
use crate::guild_words::{localized_text, t, Words};
use crate::guilds::{
    get_title, is_divine, is_joinable_by_application, is_member, joined_guild_of_group, membership_of, rank_needs,
    reviewed_rank, update_rank, GuildDef, Membership, Memberships, RankChange, ReviewCtx, UnderworldRule,
    GUILD_GROUP_DARK_BROTHERHOOD, GUILD_GROUP_GENERAL_POPULACE, GUILD_GROUP_HOLY_ORDER, GUILD_GROUP_NONE,
};
use dfo_sheet::faction::FactionRep;
use dfo_sheet::ActiveEffect;

/// TEXT.RSC messages the flow shows.
pub const NO_POTION_INGREDIENTS: i64 = 34;
pub const SORCEROR_MAGICKA_RECHARGE: i64 = 465;
pub const TEMPLE_RESET_STATS: i64 = 403;
pub const INSUFFICIENT_RANK_ID: i64 = 3100;
pub const YOU_ARE_HEALED_ID: i64 = 350;
pub const SPYMASTER_GREETING_ID: i64 = 402;
/// What a non-member asking a members' service reads.
pub const SERVICE_MEMBERS_ONLY: &str = "My services are reserved for members only.";
/// The Thieves Guild's spymaster faction.
pub const TG_SPYMASTER_FACTION_ID: i64 = 806;
/// FACTION.TXT's Merchants social group and Witches' coven type.
pub const SOCIAL_GROUP_MERCHANTS: i64 = 1;
pub const FACTION_TYPE_WITCHES_COVEN: i64 = 8;

/// The chapter seats' ranks online (`SEAT_RANK`), and the seats' Merit rules (`src/net/npcChapterLaw.js`).
pub const SEAT_RANK_OFFICER: i64 = 8;
pub const SEAT_RANK_MASTER: i64 = 9;
pub const SEAT_MERIT_WEEKS: i64 = 4;
pub const SEAT_TENURE_S: i64 = 14 * 86_400;
pub const SEAT_ACCOUNT_AGE_S: i64 = 7 * 86_400;
/// The most standing the Roll raises a real day, and a hall writ's standing.
pub const ROLL_GAIN_DAY_MAX: i64 = 15;
pub const HALL_WRIT_REP: i64 = 2;
/// A quest done's standing (`QUEST_SUCCESS_REP`), and the days a point of standing below 0 takes to recover.
pub const QUEST_SUCCESS_REP: f64 = 5.0;
pub const RECOVERY_INTERVAL_MINUTES: f64 = 10_080.0;
pub const MINUTES_PER_DAY: f64 = 1_440.0;

/// `SERVICE_LABEL`: each service's Internal_Strings key and English.
pub const SERVICE_LABEL: [(&str, &str, &str); 20] = [
    ("Training", "serviceTraining", "Training"),
    ("Quests", "serviceQuests", "Get Quest"),
    ("Repair", "serviceRepairs", "Repairs"),
    ("Identify", "serviceIdentify", "Identify"),
    ("Donate", "serviceDonate", "Make Donation"),
    ("CureDisease", "serviceCure", "Cure Disease"),
    ("BuyPotions", "serviceBuyPotions", "Buy Potions"),
    ("MakePotions", "serviceMakePotions", "Make Potions"),
    ("BuySpells", "serviceBuySpells", "Buy Spells"),
    ("BuySpellsMages", "serviceBuySpells", "Buy Spells"),
    ("MakeSpells", "serviceMakeSpells", "Make Spells"),
    ("BuyMagicItems", "serviceBuyMagicItems", "Buy Magic Items"),
    ("MakeMagicItems", "serviceMakeMagicItems", "Make Magic Items"),
    ("SellMagicItems", "serviceSellMagicItems", "Sell Magic Items"),
    ("Teleport", "serviceTeleport", "Teleportation"),
    ("DaedraSummoning", "serviceDaedraSummon", "Daedra Summoning"),
    ("Spymaster", "serviceSpymaster", "Spymaster"),
    ("BuySoulgems", "serviceBuySoulgems", "Buy Soulgems"),
    ("ReceiveArmor", "serviceReceiveArmor", "Receive Armor"),
    ("ReceiveHouse", "serviceReceiveHouse", "Receive House"),
];

/// `serviceLabel(service)`.
pub fn service_label(service: &str, w: &dyn Words) -> String {
    SERVICE_LABEL
        .iter()
        .find(|(s, _, _)| *s == service)
        .map_or_else(|| "?".to_string(), |(_, k, en)| localized_text(w, k, en))
}

/// `SERVICE_DESTINATION`: the window each service opens.
pub const SERVICE_DESTINATION: [(&str, &str); 20] = [
    ("Training", "guildServiceTraining"),
    ("Donate", "guildServiceDonation"),
    ("CureDisease", "guildServiceCureDisease"),
    ("Quests", "questOffer"),
    ("Identify", "guildServiceIdentify"),
    ("Repair", "guildServiceRepair"),
    ("BuyPotions", "guildServiceBuyPotions"),
    ("MakePotions", "guildServicePotionMaker"),
    ("BuySpells", "guildServiceSpellbook"),
    ("BuySpellsMages", "guildServiceSpellbook"),
    ("MakeSpells", "guildServiceSpellMaker"),
    ("BuyMagicItems", "guildServiceBuyMagicItems"),
    ("MakeMagicItems", "guildServiceItemMaker"),
    ("SellMagicItems", "guildServiceSellMagicItems"),
    ("BuySoulgems", "guildServiceBuySoulgems"),
    ("Teleport", "guildServiceTeleport"),
    ("DaedraSummoning", "guildServiceDaedraSummoning"),
    ("Spymaster", "guildServiceSpymaster"),
    ("ReceiveArmor", "guildServiceReceiveArmor"),
    ("ReceiveHouse", "guildServiceReceiveHouse"),
];

/// `serviceDestination(service)`.
pub fn service_destination(service: &str) -> Option<&'static str> {
    SERVICE_DESTINATION.iter().find(|(s, _)| *s == service).map(|(_, d)| *d)
}

/// `SERVICE_SHORTCUT`: each service's keyboard shortcut.
pub const SERVICE_SHORTCUT: [(&str, &str); 20] = [
    ("Training", "GuildsTraining"),
    ("Quests", "GuildsGetQuest"),
    ("Repair", "GuildsRepair"),
    ("Identify", "GuildsIdentify"),
    ("Donate", "GuildsDonate"),
    ("CureDisease", "GuildsCure"),
    ("BuyPotions", "GuildsBuyPotions"),
    ("MakePotions", "GuildsMakePotions"),
    ("BuySpells", "GuildsBuySpells"),
    ("BuySpellsMages", "GuildsBuySpells"),
    ("MakeSpells", "GuildsMakeSpells"),
    ("BuyMagicItems", "GuildsBuyMagicItems"),
    ("MakeMagicItems", "GuildsMakeMagicItems"),
    ("SellMagicItems", "GuildsSellMagicItems"),
    ("Teleport", "GuildsTeleport"),
    ("DaedraSummoning", "GuildsDaedraSummon"),
    ("Spymaster", "GuildsSpymaster"),
    ("BuySoulgems", "GuildsBuySoulgems"),
    ("ReceiveArmor", "GuildsReceiveArmor"),
    ("ReceiveHouse", "GuildsReceiveHouse"),
];

/// `serviceShortcutButton(service)`.
pub fn service_shortcut_button(service: &str) -> Option<&'static str> {
    SERVICE_SHORTCUT.iter().find(|(s, _)| *s == service).map(|(_, d)| *d)
}

/// A FACTION.TXT record as the route reads it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RouteFaction {
    pub id: i64,
    pub ggroup: i64,
    pub sgroup: i64,
    pub faction_type: i64,
}

/// What a click on a static NPC opens (`staticNpcRoute`'s answer).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NpcRoute {
    Talk {
        spymaster: bool,
    },
    GuildService {
        guild_group: i64,
        building_faction_id: i64,
    },
    /// "sell", "repair", "banking" or "tavern".
    Merchant {
        service: &'static str,
    },
    WitchesCoven,
}

/// The building around a static NPC, as the route asks of it.
pub trait RouteBuilding {
    fn is_shop(&self, _building_type: i64) -> bool {
        false
    }
    fn is_repair_shop(&self, _building_type: i64) -> bool {
        false
    }
    fn is_bank(&self, _building_type: i64) -> bool {
        false
    }
    fn is_tavern(&self, _building_type: i64) -> bool {
        false
    }
    /// A mod's merchant service for this NPC faction (`hasCustomMerchantService`).
    fn has_custom_merchant_service(&self, _npc_faction_id: i64) -> bool {
        false
    }
}

/// `staticNpcRoute({ npcFactionId, npcFaction, buildingFaction, buildingType, insideBuilding, ... })`.
pub fn static_npc_route(
    npc_faction_id: i64,
    npc_faction: Option<&RouteFaction>,
    building_faction: Option<&RouteFaction>,
    building_type: i64,
    inside_building: bool,
    building: &dyn RouteBuilding,
) -> NpcRoute {
    let Some(npc) = npc_faction else {
        return NpcRoute::Talk { spymaster: false };
    };
    let inside = if inside_building { building_faction } else { None };
    let building_group = inside.map_or(GUILD_GROUP_NONE, |f| f.ggroup);
    let building_faction_id = inside.map_or(0, |f| f.id);
    if has_guild_service(npc_faction_id) {
        let mut guild_group = building_group;
        if guild_group == GUILD_GROUP_NONE {
            guild_group = npc.ggroup;
            if (guild_group == GUILD_GROUP_HOLY_ORDER && !is_divine(building_faction_id))
                || (npc_faction_id == TG_SPYMASTER_FACTION_ID && building_faction_id == 0)
            {
                return NpcRoute::Talk { spymaster: npc_faction_id == TG_SPYMASTER_FACTION_ID };
            }
        }
        return NpcRoute::GuildService { guild_group, building_faction_id };
    }
    if npc.sgroup == SOCIAL_GROUP_MERCHANTS {
        if building.has_custom_merchant_service(npc_faction_id) {
            return NpcRoute::Merchant { service: "sell" };
        }
        if building.is_shop(building_type) {
            let service = if building.is_repair_shop(building_type) { "repair" } else { "sell" };
            return NpcRoute::Merchant { service };
        }
        if building.is_bank(building_type) {
            return NpcRoute::Merchant { service: "banking" };
        }
        if building.is_tavern(building_type) {
            return NpcRoute::Merchant { service: "tavern" };
        }
        return NpcRoute::Talk { spymaster: false };
    }
    if npc.faction_type == FACTION_TYPE_WITCHES_COVEN {
        return NpcRoute::WitchesCoven;
    }
    NpcRoute::Talk { spymaster: false }
}

/// `showsJoinButton(memberships, group)`: never for the two invitation-only guilds, nor a member.
pub fn shows_join_button(memberships: &Memberships, guild_group: i64) -> bool {
    if guild_group == GUILD_GROUP_DARK_BROTHERHOOD || guild_group == GUILD_GROUP_GENERAL_POPULACE {
        return false;
    }
    !is_member(joined_guild_of_group(memberships, guild_group))
}

/// Whether a service is open, and what a closed one says (`serviceAccess`'s answer).
#[derive(Clone, Debug, PartialEq)]
pub struct ServiceAccess {
    pub allowed: bool,
    pub text: Option<String>,
    pub text_id: Option<i64>,
}

/// `serviceAccess(guild, membership, service, ctx)`. Online, a service a chapter seat's rank opens names that rank.
pub fn service_access(
    guild: &GuildDef,
    m: Option<&Membership>,
    service: &str,
    rank_ceiling: Option<i64>,
    custom: Option<CustomGuildRule>,
    w: &dyn Words,
) -> ServiceAccess {
    if can_access_service(guild, m, service, custom) {
        return ServiceAccess { allowed: true, text: None, text_id: None };
    }
    let Some(m) = m.filter(|m| m.rank >= 0) else {
        let text = localized_text(w, "serviceMembersOnly", SERVICE_MEMBERS_ONLY);
        return ServiceAccess { allowed: false, text: Some(text), text_id: None };
    };
    if let Some(ceiling) = rank_ceiling {
        let at = |rank: i64| Membership { rank, ..m.clone() };
        if !can_access_service(guild, Some(&at(ceiling)), service, custom) {
            for rank in ceiling + 1..=SEAT_RANK_MASTER {
                if can_access_service(guild, Some(&at(rank)), service, custom) {
                    let text = t(
                        w,
                        "guild.seatService",
                        "Rank {rank} offers this. Online, ranks {officer} and {master} are chapter chairs won by Merit, and a chair's services are at its own chapter's halls, for a member at rank {cap}. A notice board explains chapters.",
                        &[
                            ("rank", rank.into()),
                            ("officer", SEAT_RANK_OFFICER.into()),
                            ("master", SEAT_RANK_MASTER.into()),
                            ("cap", ceiling.into()),
                        ],
                    );
                    return ServiceAccess { allowed: false, text: Some(text), text_id: None };
                }
            }
        }
    }
    ServiceAccess { allowed: false, text: None, text_id: Some(INSUFFICIENT_RANK_ID) }
}

fn drains(a: &ActiveEffect) -> bool {
    a.is("drainAttribute") || a.is("transferAttribute")
}

fn stat_mods_low(a: &ActiveEffect) -> Vec<dfo_sheet::Stat> {
    let Some(mods) = a.stat_mods.as_ref() else { return Vec::new() };
    dfo_sheet::Stat::ALL.into_iter().filter(|s| mods.raw(*s).num() < 0.0).collect()
}

/// `hasDamagedAttributes(entity)`: a drain still biting, or a disease or poison lowering an attribute.
pub fn has_damaged_attributes(effects: &[ActiveEffect]) -> bool {
    for a in effects {
        if drains(a) {
            if a.magnitude.or(0.0) > 0.0 {
                return true;
            }
            continue;
        }
        if (a.is("disease") || a.is("poison")) && !stat_mods_low(a).is_empty() {
            return true;
        }
    }
    false
}

/// `cureAllAttributes(entity)`: every drain ended, every lowered attribute of a disease or poison back to 0; the
/// count of what was mended.
pub fn cure_all_attributes(effects: &mut [ActiveEffect]) -> usize {
    let mut n = 0;
    for a in effects.iter_mut() {
        if drains(a) {
            if a.magnitude.or(0.0) > 0.0 {
                a.magnitude = dfo_sheet::jsval::JsNum::Num(0.0);
                n += 1;
            }
            a.ended = true;
            continue;
        }
        if a.is("disease") || a.is("poison") {
            let low = stat_mods_low(a);
            if let Some(mods) = a.stat_mods.as_mut() {
                for s in low {
                    mods.set(s, 0.0);
                    n += 1;
                }
            }
        }
    }
    n
}

/// A character's vitals, as a visit restores them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vitals {
    pub health: f64,
    pub max_health: f64,
    pub magicka: f64,
    pub max_magicka: f64,
}

/// One box a visit shows (`onPushEffects`'s steps).
#[derive(Clone, Debug, PartialEq)]
pub struct PushStep {
    pub text_id: Option<i64>,
    /// Centered rows in place of the message (the probation lines, `%pcn` filled).
    pub rows: Option<Vec<String>>,
    pub click_anywhere: bool,
    /// A Yes/No box whose Yes runs [`cure_all_attributes`].
    pub yes_cures: bool,
    pub rank_change: Option<RankChange>,
}

/// What a visit did: its boxes, and the vitals places used (`placeUsed`: 1 healed, 3 recharged).
#[derive(Clone, Debug, PartialEq, Default)]
pub struct PushEffects {
    pub steps: Vec<PushStep>,
    pub places_used: Vec<i64>,
}

/// `onPushEffects(entity, guild, memberships, store, now, opts)`: the review on entering the service window, then a
/// temple's free healing and a sorcerer's free magicka. Offline the review decides the rank here.
#[allow(clippy::too_many_arguments)]
pub fn on_push_effects(
    vitals: &mut Vitals,
    effects: &[ActiveEffect],
    name: Option<&str>,
    skill: &dyn Fn(i64) -> f64,
    guild: &GuildDef,
    memberships: &mut Memberships,
    store: &FactionRep,
    now: GameDate,
    free_healing: bool,
    free_magicka_recharge: bool,
    ctx: &mut ReviewCtx,
) -> PushEffects {
    let mut out = PushEffects::default();
    if let Some(moved) = update_rank(memberships, guild, skill, store, now, ctx) {
        let rows =
            moved.lines.as_ref().map(|lines| lines.iter().map(|l| l.replace("%pcn", name.unwrap_or(""))).collect());
        out.steps.push(PushStep {
            text_id: moved.text_id,
            rows,
            click_anywhere: true,
            yes_cures: false,
            rank_change: Some(moved),
        });
    }
    let step = |text_id| PushStep {
        text_id: Some(text_id),
        rows: None,
        click_anywhere: true,
        yes_cures: false,
        rank_change: None,
    };
    if free_healing {
        if vitals.health < vitals.max_health {
            vitals.health = vitals.max_health;
            out.places_used.push(1);
            out.steps.push(step(YOU_ARE_HEALED_ID));
        }
        if has_damaged_attributes(effects) {
            out.steps.push(PushStep { click_anywhere: false, yes_cures: true, ..step(TEMPLE_RESET_STATS) });
        }
    }
    if free_magicka_recharge && vitals.magicka < vitals.max_magicka {
        out.steps.push(step(SORCEROR_MAGICKA_RECHARGE));
        vitals.magicka = vitals.max_magicka;
        out.places_used.push(3);
    }
    out
}

fn days_of(days: f64) -> f64 {
    if dfo_sheet::js::is_safe_integer(days) && days > 0.0 {
        days
    } else {
        0.0
    }
}

/// `probationWords(days, kind, online)`: kind "ends", "skills" or "expel".
pub fn probation_words(days: f64, kind: &str, online: bool, w: &dyn Words) -> String {
    if kind == "ends" {
        return t(w, "guild.probation.ends", "On probation: it ends at your next review, at the guild's hall.", &[]);
    }
    if kind == "skills" {
        return t(
            w,
            "guild.probation.skills",
            "On probation: your guild skills are short of a member's. Your review is {days, plural, =0 {at your next visit to the guild's hall} one {at the guild's hall in # day or later} other {at the guild's hall in # days or later}}: below {expel} you are expelled, and it ends only once one skill reaches {high}, a second {low}, and your standing is 0 or more.",
            &[
                ("days", days_of(days).into()),
                ("high", RANK_REQ_SKILL_HIGH[0].into()),
                ("low", RANK_REQ_SKILL_LOW[0].into()),
                ("expel", GUILD_EXPEL_BELOW.into()),
            ],
        );
    }
    if days_of(days) > 0.0 {
        t(
            w,
            "guild.probation.in",
            "On probation: your review is at the guild's hall in {days, plural, one {# day} other {# days}} or later{online, select, yes { - sooner if you earn the next rank} other {}}. Below {expel} you are expelled there, below 0 it runs {renew} days more, and at 0 or more it ends.",
            &[
                ("days", days.into()),
                ("online", if online { "yes" } else { "no" }.into()),
                ("expel", GUILD_EXPEL_BELOW.into()),
                ("renew", DAYS_BETWEEN_RANK_CHANGES.into()),
            ],
        )
    } else {
        t(
            w,
            "guild.probation.due",
            "On probation: your review is at your next visit to the guild's hall. Below {expel} you are expelled there, below 0 it runs {renew} days more, and at 0 or more it ends.",
            &[("expel", GUILD_EXPEL_BELOW.into()), ("renew", DAYS_BETWEEN_RANK_CHANGES.into())],
        )
    }
}

/// The character the lines are about: name, gender, and each skill's permanent value.
pub struct Who<'a> {
    pub name: Option<&'a str>,
    pub female: bool,
    pub skill: &'a dyn Fn(i64) -> f64,
}

/// Online pacing of promotions (`ctx.pace`): ranks above `ceiling` wait `wait(rank)` days.
pub struct Pace<'a> {
    pub ceiling: Option<f64>,
    pub wait: &'a dyn Fn(i64) -> f64,
}

/// The lines' options (`ctx`).
#[derive(Default)]
pub struct LinesCtx<'a> {
    pub now: Option<GameDate>,
    pub online: bool,
    pub rank_ceiling: Option<i64>,
    pub underworld: Option<&'a UnderworldRule>,
    /// `standingOwedOf(guild.factionId)`.
    pub owed: f64,
    pub pace: Option<Pace<'a>>,
    /// The book the warnings read, where it is not the memberships the needs read (`ctx.book`).
    pub book: Option<&'a Memberships>,
    /// The hall is shut this Season (`ctx.shut`).
    pub shut: bool,
    /// Online standing is paced (`ctx.paced`).
    pub paced: bool,
}

const REVIEW_AT: &str = "{days, plural, =0 {at your next visit to the guild's hall} one {at the guild's hall in # day or later} other {at the guild's hall in # days or later}}";

/// `reviewWarnings(entity, guild, book, store, ctx)`: probation, or what the next review does to a member.
pub fn review_warnings(
    who: &Who,
    guild: &GuildDef,
    book: &Memberships,
    store: Option<&FactionRep>,
    ctx: &LinesCtx,
    w: &dyn Words,
) -> Vec<String> {
    let m = membership_of(book, guild);
    let (Some(m), Some(store)) = (m.filter(|m| m.rank >= 0), store) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    let rctx = ReviewCtx { rank_ceiling: ctx.rank_ceiling, underworld: ctx.underworld, ..ReviewCtx::default() };
    let ruled = reviewed_rank(m, guild, who.skill, store, &rctx);
    let days = ctx.now.map_or(0.0, |now| review_days_left(m.last_rank_change, now));
    let (high, low) = num_high_low_skills(&guild.rank_guild(), 0, who.skill);
    let skills_short = high < 1 || high + low < 2;
    let rep = store.reputation(guild.faction_id);
    if m.probation {
        let kind = if guild.never_expels && ctx.underworld.is_none() {
            "ends"
        } else if skills_short {
            "skills"
        } else {
            "expel"
        };
        out.push(probation_words(days, kind, ctx.online, w));
    } else if ruled < 0 {
        let (key, en) = if rep < 0.0 {
            (
                "guild.probation.comingRep",
                format!("Your review {REVIEW_AT} puts you on probation: your standing is below 0."),
            )
        } else {
            (
                "guild.probation.comingSkills",
                format!("Your review {REVIEW_AT} puts you on probation: your guild skills are short of a member's."),
            )
        };
        out.push(t(w, key, &en, &[("days", days_of(days).into())]));
    }
    if ruled >= 0 && ruled < m.rank {
        let title = get_title(Some(ruled), who.name, who.female, Some(guild), w);
        let need = RANK_REQ_REPUTATION.get(m.rank as usize).copied().unwrap_or(f64::NAN);
        if rep < need {
            let current = get_title(Some(m.rank), who.name, who.female, Some(guild), w);
            let en = format!("Your review {REVIEW_AT} lowers you to {{title}}: {{current}} needs reputation {{need}}.");
            out.push(t(
                w,
                "guild.rankNeeds.fallsRep",
                &en,
                &[
                    ("days", days_of(days).into()),
                    ("title", title.into()),
                    ("current", current.into()),
                    ("need", need.into()),
                ],
            ));
        } else {
            let en = format!("Your review {REVIEW_AT} lowers you to {{title}}.");
            out.push(t(w, "guild.rankNeeds.falls", &en, &[("days", days_of(days).into()), ("title", title.into())]));
        }
    }
    out
}

fn reputation_line(have: f64, need: f64, owed: f64, w: &dyn Words) -> String {
    if owed > 0.0 {
        t(
            w,
            "guild.rankNeeds.reputationOwed",
            "Reputation {have} of {need} ({owed} more already earned, arriving at most {max} a real day)",
            &[("have", have.into()), ("need", need.into()), ("owed", owed.into()), ("max", ROLL_GAIN_DAY_MAX.into())],
        )
    } else {
        t(
            w,
            "guild.rankNeeds.reputation",
            "Reputation {have} of {need}",
            &[("have", have.into()), ("need", need.into())],
        )
    }
}

fn skills_list(guild: &GuildDef, w: &dyn Words) -> String {
    guild.skills.iter().map(|s| w.skill_name(*s)).collect::<Vec<_>>().join(", ")
}

/// `rankNeedsLines(entity, guild, memberships, store, ctx)`: the warnings, then what the next rank asks; none when
/// there is nothing to say. A JS `null` ctx is a default one with the faction's `owed`.
pub fn rank_needs_lines(
    who: &Who,
    guild: &GuildDef,
    memberships: &Memberships,
    store: Option<&FactionRep>,
    c: &LinesCtx,
    w: &dyn Words,
) -> Option<Vec<String>> {
    let wctx = LinesCtx {
        now: c.now,
        online: c.pace.is_some(),
        rank_ceiling: c.rank_ceiling,
        underworld: c.underworld,
        ..LinesCtx::default()
    };
    let warnings = review_warnings(who, guild, c.book.unwrap_or(memberships), store, &wctx, w);
    let Some(n) = rank_needs(memberships, guild, who.skill, store, c.rank_ceiling) else {
        return if warnings.is_empty() { None } else { Some(warnings) };
    };
    let next = t(
        w,
        "guild.rankNeeds.next",
        "Next rank: {title}",
        &[("title", get_title(Some(n.rank), who.name, who.female, Some(guild), w).into())],
    );
    let owed = c.owed;
    if n.seat {
        let mut out = warnings;
        out.push(next);
        out.push(t(
            w,
            "guild.rankNeeds.seat",
            "Ranks {officer} and {master} are each chapter's council and Master, won only by Merit",
            &[("officer", SEAT_RANK_OFFICER.into()), ("master", SEAT_RANK_MASTER.into())],
        ));
        if n.reputation < n.reputation_need {
            out.push(reputation_line(n.reputation, n.reputation_need, owed, w));
        }
        out.push(t(
            w,
            "guild.rankNeeds.seatMerit",
            "At each Sunday's Turning the chairs go to the members with the most Merit over the last {weeks} weeks, with {days} real days in the guild and accounts {age} real days old",
            &[
                ("weeks", SEAT_MERIT_WEEKS.into()),
                ("days", (SEAT_TENURE_S / 86_400).into()),
                ("age", (SEAT_ACCOUNT_AGE_S / 86_400).into()),
            ],
        ));
        return Some(out);
    }
    let mut lines = Vec::new();
    if n.reputation < n.reputation_need {
        lines.push(reputation_line(n.reputation, n.reputation_need, owed, w));
    }
    if n.high < 1 {
        lines.push(match n.best {
            Some((skill, value)) => t(
                w,
                "guild.rankNeeds.highBest",
                "A guild skill at {bar} - your best, {skill}, is {value}",
                &[("bar", n.skill_high.into()), ("skill", w.skill_name(skill).into()), ("value", value.into())],
            ),
            None => t(w, "guild.rankNeeds.high", "A guild skill at {bar}", &[("bar", n.skill_high.into())]),
        });
    }
    if n.high + n.low < 2 {
        lines.push(t(w, "guild.rankNeeds.second", "A second guild skill at {bar}", &[("bar", n.skill_low.into())]));
    }
    if n.high < 1 || n.high + n.low < 2 {
        lines.push(t(
            w,
            "guild.rankNeeds.skills",
            "Guild skills: {skills}",
            &[("skills", skills_list(guild, w).into())],
        ));
    }
    if let Some(pace) = &c.pace {
        if n.rank as f64 > pace.ceiling.unwrap_or(f64::INFINITY) {
            let wait = (pace.wait)(n.rank);
            if wait > 0.0 {
                lines.push(t(
                    w,
                    "guild.rankNeeds.paced",
                    "{days, plural, =1 {Earliest promotion: tomorrow} other {Earliest promotion: in # days}}",
                    &[("days", wait.into())],
                ));
            }
        }
    }
    if lines.is_empty() {
        return if warnings.is_empty() { None } else { Some(warnings) };
    }
    let mut out = warnings;
    out.push(next);
    out.extend(lines);
    Some(out)
}

/// The way back into a guild a character stands below 0 with (`wayBackOf`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WayBack {
    pub rep: f64,
    pub need: f64,
    pub owed: f64,
    pub quests: f64,
}

/// `wayBackOf(guild, memberships, store)`: none for a member, a guild joined by invitation, or standing enough.
pub fn way_back_of(
    guild: Option<&GuildDef>,
    memberships: &Memberships,
    store: Option<&FactionRep>,
    owed: f64,
) -> Option<WayBack> {
    let (guild, store) = (guild?, store?);
    if !is_joinable_by_application(guild) || is_member(joined_guild_of_group(memberships, guild.guild_group)) {
        return None;
    }
    let rep = store.reputation(guild.faction_id);
    let need = RANK_REQ_REPUTATION[0];
    if rep >= need {
        return None;
    }
    let quests = (dfo_sheet::js::max(0.0, need - rep - owed) / QUEST_SUCCESS_REP).ceil();
    Some(WayBack { rep, need, owed, quests })
}

fn quests_line(wb: &WayBack, w: &dyn Words) -> String {
    t(
        w,
        "guild.wayBack.quests",
        "As a stranger you may still ask its quest-giver for work: each quest done raises your standing {per}{n, plural, =0 {} one { - # more quest reaches {need}} other { - # more quests reach {need}}}.",
        &[("per", QUEST_SUCCESS_REP.into()), ("n", wb.quests.into()), ("need", wb.need.into())],
    )
}

/// `wayBackQuestLine(guild, memberships, store)`.
pub fn way_back_quest_line(
    guild: Option<&GuildDef>,
    memberships: &Memberships,
    store: Option<&FactionRep>,
    owed: f64,
    w: &dyn Words,
) -> Option<String> {
    way_back_of(guild, memberships, store, owed).map(|wb| quests_line(&wb, w))
}

/// `wayBackLines(guild, entity, memberships, store, ctx)`: the standing, the skills, the quests, and the drift.
pub fn way_back_lines(
    guild: Option<&GuildDef>,
    skill: &dyn Fn(i64) -> f64,
    memberships: &Memberships,
    store: Option<&FactionRep>,
    ctx: &LinesCtx,
    w: &dyn Words,
) -> Option<Vec<String>> {
    let wb = way_back_of(guild, memberships, store, ctx.owed)?;
    let guild = guild?;
    let (high, low) = num_high_low_skills(&guild.rank_guild(), 0, skill);
    let mut out = vec![t(
        w,
        "guild.wayBack.standing",
        "Your standing here is {rep}. It takes members at {need} or more.",
        &[("rep", wb.rep.into()), ("need", wb.need.into())],
    )];
    if high < 1 || high + low < 2 {
        out.push(t(
            w,
            "guild.wayBack.skills",
            "It also asks one of its guild skills at {high} and a second at {low}: {skills}.",
            &[
                ("high", RANK_REQ_SKILL_HIGH[0].into()),
                ("low", RANK_REQ_SKILL_LOW[0].into()),
                ("skills", skills_list(guild, w).into()),
            ],
        ));
    }
    out.push(quests_line(&wb, w));
    if ctx.shut {
        out.push(t(
            w,
            "guild.wayBack.shut",
            "This hall is shut this Season. The guild's halls in other regions still give work.",
            &[],
        ));
    }
    out.push(t(
        w,
        "guild.wayBack.drift",
        "Below 0 your standing also recovers a point {days, plural, one {every day} other {every # days}} of your own time. Rests and journeys count{online, select, yes {, and so does time logged off} other {}}.",
        &[
            ("days", (RECOVERY_INTERVAL_MINUTES / MINUTES_PER_DAY).into()),
            ("online", if ctx.online { "yes" } else { "no" }.into()),
        ],
    ));
    if ctx.paced {
        out.push(t(
            w,
            "guild.wayBack.paced",
            "Online, quests and the recovery raise it by at most {max} a real day (days start at midnight UTC){owed, plural, =0 {} other {, with # more standing on the way}}. On top of that, a chapter writ of the guild's on a notice board adds {writ}.",
            &[("max", ROLL_GAIN_DAY_MAX.into()), ("owed", wb.owed.into()), ("writ", HALL_WRIT_REP.into())],
        ));
    }
    Some(out)
}
