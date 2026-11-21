//! What a guild's NPCs offer and to whom (`src/systems/guild/guildServices.js` and `src/systems/guild/guildNpcServices.js`, DFU's
//! GuildServices and each guild's CanAccessService): the service each NPC faction gives, training, who may use a
//! service, and a member's benefits (rests, free healing, rooms and ships, Stendarr's mercy, the rank's prices).
//!
//! Full paths of the JS this module ports: `src/systems/guild/guildNpcServices.js`.

use crate::guild_words::{localized_text, Words};
use crate::guilds::{is_member, GuildDef, GuildKind, Membership, Memberships};
use dfo_sheet::js::to_int32;

/// `GUILD_SERVICES`, in the JS's order.
pub const GUILD_SERVICES: [&str; 20] = [
    "Training",
    "Quests",
    "Repair",
    "Identify",
    "Donate",
    "CureDisease",
    "BuyPotions",
    "MakePotions",
    "BuySpells",
    "BuySpellsMages",
    "MakeSpells",
    "BuyMagicItems",
    "MakeMagicItems",
    "SellMagicItems",
    "Teleport",
    "DaedraSummoning",
    "Spymaster",
    "BuySoulgems",
    "ReceiveArmor",
    "ReceiveHouse",
];

/// `NPC_SERVICE`: the service each NPC faction gives (FACTION.TXT's guild service factions).
pub const NPC_SERVICE: [(i64, &str); 61] = [
    (60, "BuySpellsMages"),
    (61, "Training"),
    (62, "Teleport"),
    (63, "Quests"),
    (64, "MakeSpells"),
    (65, "BuyMagicItems"),
    (66, "DaedraSummoning"),
    (240, "Quests"),
    (241, "Training"),
    (243, "Training"),
    (245, "Training"),
    (247, "Training"),
    (249, "Training"),
    (250, "Training"),
    (252, "Training"),
    (254, "Training"),
    (453, "BuyPotions"),
    (454, "MakePotions"),
    (455, "BuySoulgems"),
    (456, "DaedraSummoning"),
    (462, "BuyPotions"),
    (463, "MakePotions"),
    (464, "DaedraSummoning"),
    (468, "BuyPotions"),
    (469, "MakePotions"),
    (470, "DaedraSummoning"),
    (473, "BuyPotions"),
    (474, "MakePotions"),
    (475, "DaedraSummoning"),
    (480, "BuyMagicItems"),
    (481, "MakeMagicItems"),
    (482, "DaedraSummoning"),
    (485, "BuyPotions"),
    (487, "MakePotions"),
    (488, "DaedraSummoning"),
    (490, "BuyPotions"),
    (491, "MakePotions"),
    (492, "DaedraSummoning"),
    (496, "BuySpells"),
    (497, "MakeSpells"),
    (498, "DaedraSummoning"),
    (801, "Identify"),
    (802, "MakeMagicItems"),
    (803, "Training"),
    (804, "Quests"),
    (805, "SellMagicItems"),
    (806, "Spymaster"),
    (807, "Quests"),
    (810, "Donate"),
    (813, "CureDisease"),
    (839, "Training"),
    (840, "MakePotions"),
    (841, "BuyPotions"),
    (842, "Spymaster"),
    (843, "BuySoulgems"),
    (845, "ReceiveArmor"),
    (846, "Quests"),
    (848, "ReceiveHouse"),
    (849, "Training"),
    (850, "Repair"),
    (851, "Quests"),
];

/// `npcServiceKind(id)`.
pub fn npc_service_kind(npc_faction_id: i64) -> Option<&'static str> {
    NPC_SERVICE.iter().find(|(id, _)| *id == npc_faction_id).map(|(_, s)| *s)
}

/// `hasGuildService(id)`.
pub fn has_guild_service(npc_faction_id: i64) -> bool {
    npc_service_kind(npc_faction_id).is_some()
}

/// `TRAINING_SKILLS`: what the four guilds' trainers teach.
pub const TRAINING_SKILLS: [(&str, &[i64]); 4] = [
    ("FightersGuild", &[33, 31, 32, 34, 6, 30, 3, 29, 4, 21, 28, 17]),
    ("MagesGuild", &[25, 9, 22, 7, 5, 24, 12, 27, 4, 23, 10, 26]),
    ("ThievesGuild", &[19, 32, 18, 20, 3, 13, 15, 28, 16, 2, 17]),
    ("DarkBrotherhood", &[33, 19, 18, 34, 9, 22, 20, 21, 28, 16, 2, 17]),
];

/// `TEMPLE_TRAINING_SKILLS`, by divine.
pub const TEMPLE_TRAINING_SKILLS: [(&str, &[i64]); 8] = [
    ("Akatosh", &[25, 33, 9, 22, 7, 29, 21, 16, 17]),
    ("Arkay", &[31, 19, 18, 34, 9, 22, 0, 23, 28]),
    ("Dibella", &[9, 1, 5, 24, 13, 29, 8, 4, 23, 2]),
    ("Julianos", &[25, 34, 9, 12, 13, 14, 27, 28, 26]),
    ("Kynareth", &[33, 18, 9, 22, 20, 7, 5, 24, 3, 21, 16]),
    ("Mara", &[33, 34, 9, 1, 5, 24, 0, 8, 23, 2]),
    ("Stendarr", &[31, 32, 34, 9, 20, 0, 4, 23, 10]),
    ("Zenithar", &[32, 11, 9, 1, 6, 5, 14, 4, 15, 10, 2, 26]),
];

/// `DEITY_DESCRIPTIONS`: each divine's Internal_Strings key and English.
pub const DEITY_DESCRIPTIONS: [(&str, &str, &str); 8] = [
    ("Akatosh", "akatoshDesc", "God of Time"),
    ("Arkay", "arkayDesc", "God of Birth and Death"),
    ("Dibella", "dibellaDesc", "Goddess of Beauty"),
    ("Julianos", "julianosDesc", "God of Logic"),
    ("Kynareth", "kynarethDesc", "Goddess of Air"),
    ("Mara", "maraDesc", "Goddess of Love"),
    ("Stendarr", "stendarDesc", "God of Mercy"),
    ("Zenithar", "zenDesc", "God of Work and Commerce"),
];

/// `DEITY_DESCRIPTIONS[divine]` in the player's language.
pub fn deity_description(divine: &str, w: &dyn Words) -> Option<String> {
    DEITY_DESCRIPTIONS.iter().find(|(d, _, _)| *d == divine).map(|(_, k, en)| localized_text(w, k, en))
}

/// `trainingSkills(guild)`: none for an order.
pub fn training_skills(guild: &GuildDef) -> Option<&'static [i64]> {
    match guild.kind {
        GuildKind::Temple(_) => {
            let d = guild.divine()?;
            TEMPLE_TRAINING_SKILLS.iter().find(|(n, _)| *n == d).map(|(_, s)| *s)
        }
        GuildKind::Order(_) => None,
        GuildKind::Classic => TRAINING_SKILLS.iter().find(|(n, _)| *n == guild.name).map(|(_, s)| *s),
    }
}

/// `trainingMax()`.
pub const fn training_max() -> f64 {
    50.0
}

/// `trainingPrice(membership, level)`.
pub fn training_price(m: Option<&Membership>, level: f64) -> f64 {
    (if is_member(m) { 100.0 } else { 400.0 }) * level
}

fn rank_of(m: Option<&Membership>) -> i64 {
    m.map_or(-1, |m| m.rank)
}

fn base_can_access(m: Option<&Membership>, service: &str) -> bool {
    match service {
        "Training" | "Repair" => is_member(m),
        "Quests" | "Identify" | "BuySpellsMages" | "Donate" | "CureDisease" => true,
        _ => false,
    }
}

fn temple_can_access(guild: &GuildDef, m: Option<&Membership>, service: &str) -> bool {
    let Some(d) = guild.services() else { return false };
    let rank = rank_of(m);
    match service {
        "Training" | "Quests" | "Donate" | "CureDisease" => true,
        "BuyPotions" => d.buy_potions <= rank,
        "MakePotions" => d.make_potions <= rank,
        "BuySpells" => d.buy_spells <= rank,
        "MakeSpells" => d.make_spells <= rank,
        "BuyMagicItems" => d.buy_magic <= rank,
        "MakeMagicItems" => d.make_magic <= rank,
        "DaedraSummoning" => d.summoning <= rank,
        "BuySoulgems" => d.soul_gems <= rank,
        _ => false,
    }
}

fn mages_can_access(m: Option<&Membership>, service: &str) -> bool {
    let rank = rank_of(m);
    match service {
        "Training" | "MakeSpells" => is_member(m),
        "Quests" | "Identify" | "BuySpellsMages" => true,
        "BuyMagicItems" => rank >= 3,
        "MakeMagicItems" => rank >= 5,
        "Teleport" => rank >= 8,
        "DaedraSummoning" => rank >= 6,
        "BuySoulgems" => rank >= 4,
        _ => false,
    }
}

fn thieves_can_access(m: Option<&Membership>, service: &str) -> bool {
    let rank = rank_of(m);
    match service {
        "Training" => is_member(m),
        "Quests" => true,
        "SellMagicItems" => rank >= 2,
        "Spymaster" => rank >= 4,
        _ => false,
    }
}

fn brotherhood_can_access(m: Option<&Membership>, service: &str) -> bool {
    let rank = rank_of(m);
    match service {
        "Training" => is_member(m),
        "Quests" => true,
        "BuyPotions" => rank >= 1,
        "MakePotions" => rank >= 3,
        "BuySoulgems" => rank >= 5,
        "Spymaster" => rank >= 7,
        _ => false,
    }
}

fn knightly_can_access(m: Option<&Membership>, service: &str) -> bool {
    match service {
        "Quests" | "ReceiveHouse" => true,
        "ReceiveArmor" => is_member(m),
        _ => false,
    }
}

/// A mod's own rule for a guild by name (`registerCustomGuild`): `None` leaves the guild's own rule.
pub type CustomGuildRule<'a> = &'a dyn Fn(Option<&Membership>, &str) -> Option<bool>;

/// `canAccessService(guild, membership, service)`. A non-member gets the base rule (a temple trains anyone);
/// `custom` is a mod's rule registered under this guild's name.
pub fn can_access_service(
    guild: &GuildDef,
    m: Option<&Membership>,
    service: &str,
    custom: Option<CustomGuildRule>,
) -> bool {
    if !is_member(m) {
        if service == "Training" {
            return guild.divine().is_some();
        }
        return base_can_access(m, service);
    }
    match guild.kind {
        GuildKind::Temple(_) => return temple_can_access(guild, m, service),
        GuildKind::Order(_) => return knightly_can_access(m, service),
        GuildKind::Classic => {}
    }
    if let Some(r) = custom.and_then(|f| f(m, service)) {
        return r;
    }
    match guild.name {
        "MagesGuild" => mages_can_access(m, service),
        "ThievesGuild" => thieves_can_access(m, service),
        "DarkBrotherhood" => brotherhood_can_access(m, service),
        _ => base_can_access(m, service),
    }
}

/// `canAccessLibrary(guild, membership)`.
pub fn can_access_library(guild: &GuildDef, m: Option<&Membership>) -> bool {
    if guild.name == "MagesGuild" {
        return rank_of(m) >= 2;
    }
    guild.services().is_some_and(|d| d.library <= rank_of(m))
}

/// `scaleByRank(n, price)`: tenths of a price, as Daggerfall's fixed point.
fn scale_by_rank(n: f64, price: f64) -> f64 {
    let tenths = (f64::from(to_int32(n) << 8) / 10.0).trunc();
    f64::from(to_int32(tenths * price) >> 8)
}

/// `canRest(guild, m)`.
pub fn can_rest(guild: &GuildDef, m: Option<&Membership>) -> bool {
    guild.name == "FightersGuild" && is_member(m)
}

/// `hallAccessAnytime(guild, m)`.
pub fn hall_access_anytime(guild: &GuildDef, m: Option<&Membership>) -> bool {
    match guild.name {
        "FightersGuild" | "MagesGuild" => rank_of(m) >= 6,
        "ThievesGuild" | "DarkBrotherhood" => is_member(m),
        _ => false,
    }
}

/// `freeHealing(guild, m)`.
pub fn free_healing(guild: &GuildDef, m: Option<&Membership>) -> bool {
    guild.services().is_some_and(|d| d.healing <= rank_of(m))
}

/// `freeMagickaRecharge(guild, m, entity)`: `no_regen` is the career's NoRegenSpellPoints.
pub fn free_magicka_recharge(guild: &GuildDef, m: Option<&Membership>, no_regen: bool) -> bool {
    guild.name == "MagesGuild" && is_member(m) && no_regen
}

/// `freeTavernRooms(guild, m, { regionIndex, orderRegion })`.
pub fn free_tavern_rooms(
    guild: &GuildDef,
    m: Option<&Membership>,
    region: Option<f64>,
    order_region: Option<f64>,
) -> bool {
    if guild.order().is_none() {
        return false;
    }
    if rank_of(m) >= 4 {
        return true;
    }
    matches!((region, order_region), (Some(r), Some(o)) if r == o)
}

/// `freeShipTravel(guild, m)`.
pub fn free_ship_travel(guild: &GuildDef, m: Option<&Membership>) -> bool {
    guild.order().is_some() && rank_of(m) >= 6
}

/// `avoidDeath(memberships, { submerged, rolls })`: Stendarr's member survives a death blow on a roll under the
/// rank in 50. `roll` is the mercy roll in [0, 1), asked once a Stendarr membership, never under water.
pub fn avoid_death(memberships: &Memberships, submerged: bool, roll: &mut dyn FnMut() -> f64) -> bool {
    for m in memberships.values() {
        if m.guild != "Temple:Stendarr" {
            continue;
        }
        if !submerged && ((roll() * 50.0).floor()) < m.rank as f64 {
            return true;
        }
    }
    false
}

/// `AVOID_DEATH_TEXT`, and `avoidDeathText()`.
pub const AVOID_DEATH_TEXT: &str = "By the mercy of Stendarr, you survive certain death!";
pub fn avoid_death_text(w: &dyn Words) -> String {
    localized_text(w, "avoidDeath", AVOID_DEATH_TEXT)
}

fn rank_or0(m: Option<&Membership>) -> f64 {
    m.map_or(0.0, |m| m.rank as f64)
}

/// `alterReward(guild, m, reward)` (src/systems/guild/guildServices.js): the Fighters Guild pays more by rank.
pub fn alter_reward(guild: &GuildDef, m: Option<&Membership>, reward: f64) -> f64 {
    if guild.name == "FightersGuild" {
        scale_by_rank(10.0 + rank_or0(m), reward)
    } else {
        reward
    }
}

/// `reducedRepairCost(guild, m, price)`.
pub fn reduced_repair_cost(guild: &GuildDef, m: Option<&Membership>, price: f64) -> f64 {
    if guild.name == "FightersGuild" {
        scale_by_rank(10.0 - rank_or0(m), price)
    } else {
        price
    }
}

/// `reducedCureCost(guild, m, price)`: Arkay's temple cures cheaper by rank.
pub fn reduced_cure_cost(guild: &GuildDef, m: Option<&Membership>, price: f64) -> f64 {
    if guild.divine() == Some("Arkay") {
        scale_by_rank(10.0 - rank_or0(m), price)
    } else {
        price
    }
}
