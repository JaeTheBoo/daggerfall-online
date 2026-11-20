//! The talk window's world reads (`src/systems/talk/talk.js`, DFU's TalkManager, PersistentFactionData, PlayerGPS
//! and PlayerActivate): factions by type and region, how a faction takes the player, a ruler's name, which way a
//! remote place lies, and a pickpocket's try.
//!
//! FACTION.TXT reaches this module as [`Faction`] rows in the faction dictionary's order, MAPS through
//! [`MapsReader`], and NameGen's names through [`NameBank`]; the asset reader fills them.

use crate::talk::{direction_hint, hint};
use dfo_sheet::dfrandom::DfRandom;

/// TEXT.RSC 8999: "you found nothing valuable".
pub const FOUND_NOTHING_VALUABLE_TEXT_ID: i64 = 8999;
/// `SOCIAL_GROUP_COUNT`: the reputation arrays' length.
pub const SOCIAL_GROUP_COUNT: usize = 11;
/// `REGION_NAMES.length`: the world's regions, the Bay's and the provinces'.
pub const REGION_COUNT: i64 = 71;

/// FactionFile's faction types, guild groups and social groups the talk reads.
pub mod faction_type {
    pub const INDIVIDUAL: i64 = 4;
    pub const TEMPLE: i64 = 9;
    pub const COURTS: i64 = 14;
    pub const PEOPLE: i64 = 15;
    pub const COMMONERS: i64 = 0;
    pub const GENERAL_POPULACE: i64 = 4;
    pub const REGION_GROUP: i64 = 15;
}

/// One FACTION.TXT faction as the player's save holds it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Faction {
    pub id: i64,
    pub name: String,
    pub kind: i64,
    pub region: i64,
    pub sgroup: i64,
    pub ggroup: i64,
    pub rep: f64,
    pub children: Vec<i64>,
    pub ruler: i64,
    pub race: i64,
    pub ruler_name_seed: u32,
}

/// `findFactionByTypeAndRegion(dict, type, region)`: the first exact match, else the last of that type with no
/// region.
pub fn find_faction_by_type_and_region(factions: &[Faction], kind: i64, region: i64) -> Option<&Faction> {
    let mut partial = None;
    for f in factions {
        if f.kind == kind && f.region == region {
            return Some(f);
        }
        if f.kind == kind && f.region == -1 {
            partial = Some(f);
        }
    }
    partial
}

/// `findFactions`' filter: -1 matches anything.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FactionFilter {
    pub kind: i64,
    pub social_group: i64,
    pub guild_group: i64,
    pub region: i64,
}

impl Default for FactionFilter {
    fn default() -> Self {
        FactionFilter { kind: -1, social_group: -1, guild_group: -1, region: -1 }
    }
}

/// `findFactions(dict, filter)`: every faction the filter matches, in the dictionary's order.
pub fn find_factions(factions: &[Faction], f: FactionFilter) -> Vec<&Faction> {
    let ok = |want: i64, have: i64| want == -1 || want == have;
    factions
        .iter()
        .filter(|x| ok(f.kind, x.kind) && ok(f.social_group, x.sgroup) && ok(f.guild_group, x.ggroup))
        .filter(|x| ok(f.region, x.region))
        .collect()
}

fn single(list: Vec<&Faction>) -> Option<&Faction> {
    if list.len() == 1 {
        list.first().copied()
    } else {
        None
    }
}

/// `getPeopleOfCurrentRegion(dict, region)`: the region's one People faction (`None` unless exactly one).
pub fn people_of_region(factions: &[Faction], region: i64) -> Option<&Faction> {
    use faction_type as t;
    let filter =
        FactionFilter { kind: t::PEOPLE, social_group: t::COMMONERS, guild_group: t::GENERAL_POPULACE, region };
    single(find_factions(factions, filter))
}

/// `getCourtOfCurrentRegion(dict, region)`: the region's one noble court (`None` unless exactly one).
pub fn court_of_region(factions: &[Faction], region: i64) -> Option<&Faction> {
    use faction_type as t;
    let filter = FactionFilter { kind: t::COURTS, social_group: -1, guild_group: t::REGION_GROUP, region };
    single(find_factions(factions, filter))
}

/// The player's standing as the reaction reads it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ReactionPlayer {
    /// `biographyReactionMod` (`None`: 0).
    pub biography_reaction_mod: Option<f64>,
    /// `reactionMods`: the live effects' mod per social group (`None` until first read).
    pub reaction_mods: Option<Vec<f64>>,
    /// `sGroupReputations` (`None` until first read).
    pub sgroup_reputations: Option<Vec<f64>>,
    /// `_dressStanding.temple`: the priestly robes' bonus with a temple.
    pub dress_temple: Option<f64>,
}

/// `ensureReactionState(entity)`: the two per-group arrays, zero at chargen.
pub fn ensure_reaction_state(p: &mut ReactionPlayer) {
    p.sgroup_reputations.get_or_insert_with(|| vec![0.0; SOCIAL_GROUP_COUNT]);
    p.reaction_mods.get_or_insert_with(|| vec![0.0; SOCIAL_GROUP_COUNT]);
}

/// `getReactionToPlayer(faction, player)`: the faction's rep, the biography's mod, the group's live mod and
/// reputation, and the robes' temple bonus.
pub fn reaction_to_player(faction: &Faction, p: &mut ReactionPlayer) -> f64 {
    ensure_reaction_state(p);
    let mut reaction = faction.rep + p.biography_reaction_mod.unwrap_or(0.0);
    let at = |list: &Option<Vec<f64>>| {
        usize::try_from(faction.sgroup).ok().and_then(|i| list.as_ref().and_then(|l| l.get(i))).copied()
    };
    if let Some(m) = at(&p.reaction_mods) {
        reaction += m;
    }
    if let Some(r) = at(&p.sgroup_reputations) {
        reaction += r;
    }
    if faction.kind == faction_type::TEMPLE {
        reaction += p.dress_temple.unwrap_or(0.0);
    }
    reaction
}

/// `FACTION_RACE_KEYS`: FACTION.TXT's race byte as a race key (`None` for the others).
pub fn faction_race_key(race: i64) -> Option<&'static str> {
    Some(match race {
        0 => "Nord",
        1 => "Khajiit",
        2 => "Redguard",
        3 => "Breton",
        4 => "Argonian",
        5 => "WoodElf",
        6 => "HighElf",
        7 => "DarkElf",
        _ => return None,
    })
}

/// NameGen's names (`src/characters/nameHelper.js`).
pub trait NameBank {
    /// `fullName(getNameBank(race), gender)`: a full name drawn from DFRandom's stream; `gender` 0 male, 1 female.
    fn full_name(&mut self, rng: &mut DfRandom, race: Option<&str>, gender: i64) -> String;
}

/// `lordNameForFaction(dict, id, oldRuler)`: a faction's ruler. An Individual first child is the ruler by name;
/// else a name is drawn from the faction's race, its ruler title's gender, and the stream seeded from
/// `rulerNameSeed` (its high half for the old ruler), so a region keeps the same two rulers.
pub fn lord_name_for_faction(
    factions: &[Faction],
    faction_id: i64,
    old_ruler: bool,
    rng: &mut DfRandom,
    names: &mut dyn NameBank,
) -> String {
    let fd = factions.iter().find(|f| f.id == faction_id);
    if let Some(first) = fd.and_then(|f| f.children.first()) {
        if let Some(child) = factions.iter().find(|f| f.id == *first) {
            if child.kind == faction_type::INDIVIDUAL {
                return child.name.clone();
            }
        }
    }
    let ruler = fd.map_or(0, |f| f.ruler);
    // even ruler titles are female, odd ones male
    let gender = if (ruler + 1) % 2 == 1 { 1 } else { 0 };
    let race = faction_race_key(fd.map_or(0, |f| f.race));
    let seed = fd.map_or(0, |f| f.ruler_name_seed);
    rng.srand(i64::from(if old_ruler { seed >> 16 } else { seed & 0xffff }));
    names.full_name(rng, race, gender)
}

/// One MAPS location row: where it lies.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MapRow {
    pub longitude: f64,
    pub latitude: f64,
}

/// One region's MAPS table as the compass reads it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RegionMap {
    pub map_names: Vec<String>,
    /// `MapNameLookup`: a name to its first row (`None`: the region has no lookup).
    pub map_name_lookup: Option<Vec<(String, usize)>>,
    pub map_table: Vec<MapRow>,
}

/// MAPS, as the quest layer's reader holds it (a province's region its own table).
pub trait MapsReader {
    /// `getPoliticIndex(x, y)` at a map pixel.
    fn politic_index(&self, x: i64, y: i64) -> Option<i64>;
    /// `getRegion(region)` (-1 for none).
    fn region(&self, region: i64) -> Option<&RegionMap>;
}

/// `longitudeLatitudeToMapPixel`.
pub fn longitude_latitude_to_map_pixel(longitude: f64, latitude: f64) -> (f64, f64) {
    ((longitude / 128.0).trunc(), 499.0 - (latitude / 128.0).trunc())
}

/// `locationCompassDirection({ playerMapPixel, maps }, name)`: which way a named location of the player's region
/// lies, in map pixels. A location at pixel (0, 0), or not found, is the resolving error.
pub fn location_compass_direction(
    player_pixel: Option<(i64, i64)>,
    maps: Option<&dyn MapsReader>,
    location_name: &str,
) -> &'static str {
    let (px, py) = player_pixel.unwrap_or((0, 0));
    let mut region = maps.and_then(|m| m.politic_index(px, py)).unwrap_or(0) - 128;
    if region < 0 || region >= REGION_COUNT {
        region = -1;
    }
    let dfr = maps.and_then(|m| m.region(region));
    let wanted = location_name.to_lowercase();
    let mut loc = (0.0, 0.0);
    if let Some(r) = dfr {
        for name in &r.map_names {
            if name.to_lowercase() != wanted {
                continue;
            }
            // the lookup is first-wins and by exact name, so a duplicated name reads its first row
            let Some(i) = r.map_name_lookup.as_ref().and_then(|l| l.iter().find(|(k, _)| k == name)).map(|x| x.1)
            else {
                continue;
            };
            let Some(row) = r.map_table.get(i) else { continue };
            loc = longitude_latitude_to_map_pixel(row.longitude.trunc(), row.latitude.trunc());
        }
    }
    if loc.0 == 0.0 && loc.1 == 0.0 {
        return hint::RESOLVING_ERROR;
    }
    direction_hint(loc.0 - px as f64, -(loc.1 - py as f64))
}

/// The player a pickpocket's try reads and changes.
pub trait PickpocketPlayer {
    /// `tallySkill(player, Pickpocket, 1)`.
    fn tally_pickpocket(&mut self);
    /// `skillValue(player, Pickpocket)`.
    fn pickpocket_skill(&self) -> f64;
    fn level(&self) -> f64;
    /// `addGoldPieces(player, gold, 'pick')`.
    fn add_gold(&mut self, gold: i64);
    /// `tallyCrimeGuildRequirements(player, true, 1)`: the purse counts toward the Thieves Guild's ten.
    fn tally_thieving(&mut self);
    /// `racialSuppressCrime(player)`: a transformed lycanthrope commits no crime.
    fn suppress_crime(&self) -> bool;
    /// `crimeCommitted = CRIMES.Pickpocketing`.
    fn commit_pickpocketing(&mut self);
}

/// `CRIMES.Pickpocketing`.
pub const CRIME_PICKPOCKETING: i64 = 12;

/// A pickpocket's try.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pickpocket {
    pub success: bool,
    pub gold: i64,
    /// A box (both successes) rather than a HUD line (the failure, with the guards coming).
    pub modal: bool,
    pub message: String,
}

/// `calculatePickpocketingChance(skill, level, targetLevel)`: 5 .. 95.
pub fn pickpocketing_chance(skill: f64, player_level: f64, target_level: Option<f64>) -> f64 {
    let mut chance = skill;
    if let Some(t) = target_level {
        chance += 5.0 * (player_level - t);
    }
    dfo_sheet::js::max(5.0, dfo_sheet::js::min(95.0, chance))
}

/// `dice100(chance, roll)`.
fn dice100(chance: f64, roll: f64) -> bool {
    (roll * 100.0).floor() < chance
}

/// `pickpocket(player, { target, rolls, nothingText, told })`. `target` is an enemy's level (`None`: a
/// townsperson, whose failed try is a crime). `told` is the game server's roll `(ok, gold)`; without it `rolls`
/// (uniform in [0, 1)) decides, in the JS's order: the chance, the 33% nothing-found, the 1 .. 6 gold.
pub fn pickpocket(
    player: &mut dyn PickpocketPlayer,
    target: Option<f64>,
    mut rolls: impl FnMut() -> f64,
    nothing_text: impl FnOnce() -> String,
    told: Option<(bool, i64)>,
) -> Pickpocket {
    player.tally_pickpocket();
    let chance = pickpocketing_chance(player.pickpocket_skill(), player.level(), target);
    let ok = match told {
        Some((ok, _)) => ok,
        None => dice100(chance, rolls()),
    };
    if ok {
        let found = match told {
            Some((_, g)) => g > 0,
            None => !dice100(33.0, rolls()),
        };
        if found {
            let gold = match told {
                Some((_, g)) => g,
                None => (rolls() * 6.0).floor() as i64 + 1,
            };
            // the server's roll pays through the character's home
            if told.is_none() {
                player.add_gold(gold);
            }
            player.tally_thieving();
            let message = if gold == 1 {
                "You pinched 1 gold piece.".to_string()
            } else {
                format!("You pinched {gold} gold pieces.")
            };
            return Pickpocket { success: true, gold, modal: true, message };
        }
        return Pickpocket { success: true, gold: 0, modal: true, message: nothing_text() };
    }
    if target.is_none() && !player.suppress_crime() {
        player.commit_pickpocketing();
    }
    Pickpocket { success: false, gold: 0, modal: false, message: "You are not successful.".to_string() }
}
