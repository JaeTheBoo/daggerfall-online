//! RegionPowerAndConditionsUpdate (`src/systems/region/regionPower.js`): every faction's power walk, and on the
//! conditions cadence the alliances, rivalries, wars, famines, plagues, persecuted temples, crime waves, witch burnings
//! and new rulers, over the faction dictionary and the region store, DFU's quirks kept.
//!
//! CLIENT-DECIDES: the whole walk rolls on the device (`src/systems/region/regionPower.js:117` factionPowerStep, `:248`
//! factionConditionsStep, `:658` regionPowerUpdate, from src/systems/worldTick.js and chargen); faction power, the regions' wars and
//! plagues and the rulers are the character's offline world. A shared world would need the server to run this walk on
//! its own clock and send the conditions down.

use dfo_sheet::dfrandom::DfRandom;

use super::conditions::{
    condition_flag, condition_group_flag, flag, reset_war_data_for_region, turn_off_condition_flag,
    turn_on_condition_flag, RegionRecord,
};
use super::relations::{
    common_allies_and_enemies, end_faction_allies, end_faction_enemies, is_ally, is_enemy,
    is_enemy_state_permanent_until_war_over, is_potential_war_enemy, relation, set_new_ruler_data,
    start_faction_allies, start_faction_enemies, Faction, FactionDict, FACTION_GROUP, FACTION_NONE, FACTION_PROVINCE,
    FACTION_SUBGROUP, FACTION_WITCHES_COVEN, RULER_IMMUNE,
};

/// `src/systems/region/regionPower.js RUMOR_MILL_EXCLUDED`.
pub const RUMOR_MILL_EXCLUDED: [i64; 13] = [17, 514, 844, 845, 846, 847, 848, 240, 810, 813, 811, 852, 350];
/// `src/systems/region/regionPower.js ALWAYS_AVAILABLE_RUMORS`.
pub const ALWAYS_AVAILABLE_RUMORS: [i64; 7] = [1450, 1451, 1452, 1453, 1454, 1455, 1456];
/// `src/systems/faction/factionRep.js THE_THIEVES_GUILD`.
pub const THE_THIEVES_GUILD: i64 = 42;
/// `src/systems/faction/factionRep.js THE_DARK_BROTHERHOOD`.
pub const THE_DARK_BROTHERHOOD: i64 = 108;
/// `guilds.js MERCHANTS_FACTION_ID`.
pub const MERCHANTS_FACTION_ID: i64 = 510;

/// A rumor the walk adds: `addNonQuestRumor(faction1, faction2, region, type, textId)`.
pub type Rumor = [i64; 5];

/// What the walk is handed beside the dictionary: the uniform draw, classic's random stream (a new ruler's), and the
/// rumor mill, which hears each rumor.
pub struct Walk<'a> {
    /// `rolls`: a uniform [0, 1) draw.
    pub rolls: &'a mut dyn FnMut() -> f64,
    /// The DFRandom stream `setNewRulerData` draws from (the JS's module-wide one).
    pub dfrandom: &'a mut DfRandom,
    /// The rumor mill, when there is one.
    pub rumors: Option<&'a mut Vec<Rumor>>,
    /// `refreshRumorMill` calls heard.
    pub refreshes: u32,
}

impl Walk<'_> {
    fn rumor(&mut self, r: Rumor) {
        if let Some(m) = self.rumors.as_mut() {
            m.push(r);
        }
    }
}

/// `src/combat/formulas.js dice100`.
pub fn dice100(chance: f64, roll: f64) -> bool {
    (roll * 100.0).floor() < chance
}

/// `src/systems/region/regionPower.js isFactionValidForRumorMill`: a Province, Group or Subgroup not excluded.
pub fn is_faction_valid_for_rumor_mill(f: Option<&Faction>) -> bool {
    f.is_some_and(|f| {
        matches!(f.faction_type, FACTION_PROVINCE | FACTION_GROUP | FACTION_SUBGROUP)
            && !RUMOR_MILL_EXCLUDED.contains(&f.id)
    })
}

fn power_of(d: &FactionDict, id: i64) -> f64 {
    d.get(id).map_or(0.0, |f| f.power)
}

fn zero() -> Faction {
    Faction { region: -1, faction_type: FACTION_NONE, ..Faction::default() }
}

fn tr(x: f64) -> f64 {
    x.trunc()
}

/// `src/systems/region/regionPower.js factionPowerStep`: one faction's power walk; answers the net change (-1, +1 or +2).
pub fn faction_power_step(d: &mut FactionDict, id: i64, rolls: &mut dyn FnMut() -> f64) -> i64 {
    let Some(f) = d.get(id).cloned() else { return 0 };
    let sum = |ids: [i64; 3]| ids.iter().map(|i| power_of(d, *i)).sum::<f64>();
    let allies = tr(sum([f.ally1, f.ally2, f.ally3]) / 10.0);
    let enemies = tr(sum([f.enemy1, f.enemy2, f.enemy3]) / 10.0);
    let parent = if f.parent != 0 { tr(power_of(d, f.parent) / 10.0) } else { 0.0 };
    let chance = parent + allies + f.ruler_power_bonus - enemies;
    let mut delta = 0;
    if !dice100(chance, rolls()) {
        d.change_power(id, -1.0);
        delta -= 1;
    } else {
        d.change_power(id, 1.0);
        delta += 1;
    }
    if let Some(children) = &f.children {
        let now = power_of(d, id);
        if children.iter().any(|c| d.get(*c).is_some_and(|c| c.power > now)) {
            d.change_power(id, 1.0);
            delta += 1;
        }
    }
    delta
}

/// The slots and the allies' power read at the top of the loop body.
#[derive(Clone, Debug)]
pub struct Snapshot {
    /// The ally slots.
    pub allies: [i64; 3],
    /// The enemy slots.
    pub enemies: [i64; 3],
    /// The allies' summed power.
    pub allies_power: f64,
}

/// `src/systems/region/regionPower.js alliesEnemiesSnapshot`.
pub fn allies_enemies_snapshot(d: &FactionDict, f: &Faction) -> Snapshot {
    let allies = [f.ally1, f.ally2, f.ally3];
    Snapshot {
        allies,
        enemies: [f.enemy1, f.enemy2, f.enemy3],
        allies_power: allies.iter().map(|a| power_of(d, *a)).sum(),
    }
}

fn pick_partner(d: &FactionDict, keys: &[i64], rolls: &mut dyn FnMut() -> f64) -> Faction {
    let mut keys2 = keys.to_vec();
    let mut count = keys2.len();
    loop {
        let i = (rolls() * count as f64).floor() as usize;
        let at = keys2.get(i).and_then(|k| d.get(*k));
        let random = at.and_then(|a| d.get(a.id)).cloned().unwrap_or_else(zero);
        if let Some(rm) = keys.get(i).and_then(|k| keys2.iter().position(|x| x == k)) {
            keys2.remove(rm);
        }
        count = count.saturating_sub(1);
        if is_faction_valid_for_rumor_mill(Some(&random)) || count == 0 {
            return random;
        }
    }
}

fn region_templates(region: i64) -> Option<i64> {
    usize::try_from(region).ok().and_then(|r| dfo_assets::maps::REGION_TEMPLES.get(r)).map(|t| i64::from(*t))
}

fn find_by_type_and_region(d: &FactionDict, ty: i64, region: i64) -> Option<&Faction> {
    let mut partial = None;
    for f in &d.list {
        if ty == f.faction_type && region == f.region {
            return Some(f);
        }
        if ty == f.faction_type && f.region == -1 {
            partial = Some(f);
        }
    }
    partial
}

fn partner_free(d: &FactionDict, f: &Faction, rid: i64) -> bool {
    !is_ally(d, f.id, rid)
        && !is_enemy(d, f.id, rid)
        && !is_enemy(d, f.ally1, rid)
        && !is_enemy(d, f.ally2, rid)
        && !is_enemy(d, f.ally3, rid)
        && !is_ally(d, f.enemy1, rid)
        && !is_ally(d, f.enemy2, rid)
        && !is_ally(d, f.enemy3, rid)
}

/// `src/systems/region/regionPower.js factionConditionsStep`: the conditions half for one faction (already power-stepped). False with no
/// region store.
pub fn faction_conditions_step(
    d: &mut FactionDict,
    id: i64,
    keys: &[i64],
    snap: &mut Snapshot,
    rc: Option<&mut [RegionRecord]>,
    w: &mut Walk,
) -> bool {
    let Some(rc) = rc else { return false };
    let fac = |d: &FactionDict| d.get(id).cloned().unwrap_or_else(zero);
    let power_sum = |d: &FactionDict| {
        let f = fac(d);
        tr(f.power / 5.0) + f.ruler_power_bonus
    };
    let roll = |w: &mut Walk| (w.rolls)();

    for i in 0..3 {
        let a = snap.allies[i];
        if a != 0
            && !dice100(tr((power_sum(d) + common_allies_and_enemies(d, id, a) as f64 * 3.0) / 5.0) + 70.0, roll(w))
        {
            end_faction_allies(d, id, a);
            w.rumor([id, a, -1, 100, 1402]);
        }
    }
    let f = fac(d);
    snap.allies = [f.ally1, f.ally2, f.ally3];

    for i in 0..3 {
        let e = snap.enemies[i];
        let Some(enemy) = d.get(e).cloned() else { continue };
        if !is_enemy_state_permanent_until_war_over(&fac(d), &enemy)
            && dice100(tr((power_sum(d) + common_allies_and_enemies(d, id, e) as f64 * 3.0) / 5.0), roll(w))
        {
            end_faction_enemies(d, id, e);
            w.rumor([id, e, -1, 100, 1403]);
        }
    }
    let f = fac(d);
    snap.enemies = [f.enemy1, f.enemy2, f.enemy3];

    for i in 0..3 {
        if snap.allies[i] != 0 {
            continue;
        }
        let random = pick_partner(d, keys, w.rolls);
        let f = fac(d);
        if partner_free(d, &f, random.id) && relation(d, id, random.id) == -1 {
            let chance = tr((power_sum(d) + common_allies_and_enemies(d, id, random.id) as f64 * 3.0) / 5.0);
            if dice100(chance, roll(w)) {
                if f.faction_type == FACTION_PROVINCE && f.region != -1 {
                    w.rumor([id, random.id, f.region, 26, 1481]);
                }
                if random.faction_type == FACTION_PROVINCE && random.region != -1 {
                    w.rumor([random.id, id, random.region, 26, 1481]);
                }
                start_faction_allies(d, id, i as i64, random.id);
                w.rumor([id, random.id, -1, 100, 1400]);
            }
        }
        break;
    }
    let f = fac(d);
    snap.allies = [f.ally1, f.ally2, f.ally3];

    let war_enemy_id =
        [f.enemy1, f.enemy2, f.enemy3].into_iter().find(|e| is_potential_war_enemy(d, id, *e)).unwrap_or(0);
    if war_enemy_id != 0 {
        if let Some(war_enemy) = d.get(war_enemy_id).cloned() {
            let war_enemy_power_at_copy = war_enemy.power;
            let region = f.region as f64;
            if condition_flag(rc, region, flag::WAR_WON) || condition_flag(rc, region, flag::WAR_LOST) {
                reset_war_data_for_region(rc, region, f.faction_type, FACTION_PROVINCE);
                reset_war_data_for_region(rc, war_enemy.region as f64, war_enemy.faction_type, FACTION_PROVINCE);
                end_faction_enemies(d, id, war_enemy_id);
            } else if condition_flag(rc, region, flag::WAR_BEGINNING) {
                w.rumor([id, war_enemy_id, f.region, 0, 1479]);
                w.rumor([war_enemy_id, id, war_enemy.region, 0, 1479]);
                turn_on_condition_flag(rc, region, flag::WAR_ONGOING, w.rolls);
                turn_on_condition_flag(rc, region, flag::WAR_ONGOING, w.rolls);
            } else if condition_flag(rc, region, flag::WAR_ONGOING) {
                if !dice100(5.0, roll(w)) {
                    let mut combined = f.power + tr(snap.allies_power / 5.0);
                    let enemy_allies: f64 =
                        [war_enemy.ally1, war_enemy.ally2, war_enemy.ally3].iter().map(|a| power_of(d, *a)).sum();
                    let mut combined_enemy = war_enemy_power_at_copy + tr(enemy_allies / 5.0);
                    let power_loss = 1.0 + (roll(w) * tr(combined_enemy / 10.0)).floor();
                    let enemy_power_loss = 1.0 + (roll(w) * tr(combined / 10.0)).floor();
                    d.change_power(id, power_loss);
                    d.change_power(war_enemy.id, enemy_power_loss);
                    combined = -power_loss;
                    combined_enemy -= enemy_power_loss;
                    if combined - combined_enemy > combined_enemy {
                        w.rumor([id, war_enemy.id, -1, 100, 1408]);
                        d.change_power(id, tr(war_enemy_power_at_copy / 2.0));
                        turn_on_condition_flag(rc, war_enemy.region as f64, flag::WAR_LOST, w.rolls);
                        turn_on_condition_flag(rc, region, flag::WAR_WON, w.rolls);
                    } else if combined_enemy - combined > combined {
                        w.rumor([war_enemy.id, id, -1, 100, 1408]);
                        d.change_power(war_enemy.id, tr(fac(d).power / 2.0));
                        turn_on_condition_flag(rc, war_enemy.region as f64, flag::WAR_WON, w.rolls);
                        turn_on_condition_flag(rc, region, flag::WAR_LOST, w.rolls);
                    } else {
                        w.rumor([id, war_enemy.id, -1, 100, 1407]);
                    }
                } else {
                    turn_off_condition_flag(rc, region, flag::WAR_ONGOING);
                    turn_off_condition_flag(rc, war_enemy.region as f64, flag::WAR_ONGOING);
                }
            }
        }
    }
    let f = fac(d);
    snap.enemies = [f.enemy1, f.enemy2, f.enemy3];

    for i in 0..3 {
        if snap.enemies[i] != 0 {
            continue;
        }
        let random = pick_partner(d, keys, w.rolls);
        let f = fac(d);
        if partner_free(d, &f, random.id) {
            let rel = relation(d, id, random.id);
            if rel == -1 || rel == 2 {
                let m = if rel == 2 { 10.0 } else { 0.0 };
                let chance =
                    m + tr((power_sum(d) + common_allies_and_enemies(d, id, random.id) as f64 * 3.0) / 5.0) + 70.0;
                if !dice100(chance, roll(w)) {
                    let fp = f.region != -1 && f.faction_type == FACTION_PROVINCE;
                    let rp = random.region != -1 && random.faction_type == FACTION_PROVINCE;
                    if fp {
                        w.rumor([id, random.id, f.region, 27, 1482]);
                    }
                    if rp {
                        w.rumor([random.id, id, random.region, 27, 1482]);
                    }
                    start_faction_enemies(d, id, i as i64, random.id);
                    w.rumor([id, random.id, -1, 100, 1401]);
                    if fp && rp && is_enemy_state_permanent_until_war_over(&fac(d), &random) {
                        w.rumor([id, random.id, -1, 100, 1407]);
                        w.rumor([id, random.id, f.region, 28, 1479]);
                        w.rumor([random.id, id, random.region, 28, 1479]);
                        turn_on_condition_flag(rc, f.region as f64, flag::WAR_BEGINNING, w.rolls);
                        turn_on_condition_flag(rc, random.region as f64, flag::WAR_BEGINNING, w.rolls);
                    }
                }
            }
        }
        break;
    }

    if !d.flag(id, RULER_IMMUNE) {
        let f = fac(d);
        let m = tr(f.ruler_power_bonus / 3.0);
        if !dice100(m + 70.0, roll(w)) {
            if f.region != -1 && f.faction_type == FACTION_PROVINCE {
                w.rumor([id, 0, -1, 12, 1480]);
            }
            set_new_ruler_data(d, id, w.dfrandom);
        }
    }

    let f = fac(d);
    if f.region != -1 && f.faction_type == FACTION_PROVINCE {
        let region = f.region as f64;
        let ap: f64 = snap.allies.iter().map(|a| power_of(d, *a)).sum();
        let allies_mod = tr(ap / 10.0);

        if condition_flag(rc, region, flag::FAMINE_ENDING) {
            turn_off_condition_flag(rc, region, flag::FAMINE_ENDING);
        } else if condition_flag(rc, region, flag::FAMINE_ONGOING) {
            let f = fac(d);
            if dice100(tr(f.ruler_power_bonus / 5.0) + allies_mod + tr(f.power / 5.0), roll(w)) {
                turn_on_condition_flag(rc, region, flag::FAMINE_ENDING, w.rolls);
                w.rumor([id, 0, f.region, 7, 1477]);
            }
        } else if condition_flag(rc, region, flag::FAMINE_BEGINNING) {
            turn_on_condition_flag(rc, region, flag::FAMINE_ONGOING, w.rolls);
            w.rumor([id, 0, f.region, 7, 1477]);
        } else if dice100(2.0, roll(w)) && !dice100(fac(d).ruler_power_bonus + allies_mod, roll(w)) {
            turn_on_condition_flag(rc, region, flag::FAMINE_BEGINNING, w.rolls);
            w.rumor([id, 0, f.region, 7, 1477]);
        }

        let temple_id_slot = region_templates(f.region);
        let temple = temple_id_slot.and_then(|t| d.get(t)).cloned().unwrap_or_else(zero);
        let temple_power_at_copy = temple.power;
        let bill = |d: &mut FactionDict| {
            if temple.id != 0 {
                d.change_power(temple.id, -1.0);
            }
            d.change_power(id, -1.0);
        };
        if condition_flag(rc, region, flag::PLAGUE_ENDING) {
            turn_off_condition_flag(rc, region, flag::PLAGUE_ENDING);
        } else if condition_flag(rc, region, flag::PLAGUE_ONGOING) {
            bill(d);
            let f = fac(d);
            if dice100(tr(f.power / 5.0) + tr(f.ruler_power_bonus / 5.0) + allies_mod, roll(w)) {
                turn_on_condition_flag(rc, region, flag::PLAGUE_ENDING, w.rolls);
                w.rumor([id, 0, f.region, 4, 1478]);
            }
        } else if condition_flag(rc, region, flag::PLAGUE_BEGINNING) {
            bill(d);
            w.rumor([id, 0, f.region, 4, 1478]);
            turn_on_condition_flag(rc, region, flag::PLAGUE_ONGOING, w.rolls);
        } else if dice100(2.0, roll(w)) && !dice100(fac(d).ruler_power_bonus + allies_mod, roll(w)) {
            bill(d);
            w.rumor([id, 0, f.region, 4, 1478]);
            turn_on_condition_flag(rc, region, flag::PLAGUE_BEGINNING, w.rolls);
        }

        // BAY-OWN: REGION_TEMPLES is MAPS.BSA's table (71 slots, the provinces' 0); past it the JS reads undefined.
        if temple_id_slot != Some(0) {
            let fp = fac(d).power;
            if !dice100(tr((temple_power_at_copy - fp + 5.0) / 5.0), roll(w)) || temple_power_at_copy >= 2.0 * fp {
                turn_off_condition_flag(rc, region, flag::PERSECUTED_TEMPLE);
            } else {
                if let Some(r) = rc.get_mut(f.region as usize) {
                    r.id_of_persecuted_temple = serde_json::json!(temple.id & 0xffff);
                }
                turn_on_condition_flag(rc, region, flag::PERSECUTED_TEMPLE, w.rolls);
                d.change_power(temple.id, -1.0);
                w.rumor([id, 0, f.region, 18, 1476]);
            }
        }

        if condition_flag(rc, region, flag::CRIME_WAVE) {
            d.change_power(id, -1.0);
        }
        let tg = d.get(THE_THIEVES_GUILD).map_or(0.0, |x| x.power);
        let db = d.get(THE_DARK_BROTHERHOOD).map_or(0.0, |x| x.power);
        if !dice100(tr((tr((tg + db) / 2.0) - fac(d).power + 5.0) / 5.0), roll(w)) {
            turn_off_condition_flag(rc, region, flag::CRIME_WAVE);
        } else {
            turn_on_condition_flag(rc, region, flag::CRIME_WAVE, w.rolls);
            d.change_power(id, -1.0);
            w.rumor([0, 0, f.region, 11, 1410]);
        }

        let witches = find_by_type_and_region(d, FACTION_WITCHES_COVEN, f.region).cloned().unwrap_or_else(zero);
        let witches_power_at_copy = witches.power;
        if condition_flag(rc, region, flag::WITCH_BURNINGS) {
            d.change_power(witches.id, -1.0);
        }
        if witches.id != 0 {
            if !dice100(tr((witches_power_at_copy - fac(d).power + 5.0) / 5.0), roll(w)) {
                turn_off_condition_flag(rc, region, flag::WITCH_BURNINGS);
            } else {
                turn_on_condition_flag(rc, region, flag::WITCH_BURNINGS, w.rolls);
                d.change_power(witches.id, -1.0);
                w.rumor([id, 0, f.region, 10, 1475]);
            }
        }
    }

    // The tallies are per faction (DFU's), so they reach 1 at most and only the crime-wave arm moves anything.
    let f = fac(d);
    let (mut crime, mut high, mut low, mut famines, mut wars) = (0.0, 0, 0, 0, 0);
    if f.region != -1 && f.faction_type == FACTION_PROVINCE {
        let region = f.region as f64;
        crime += f64::from(u8::from(condition_flag(rc, region, flag::CRIME_WAVE)));
        high += i32::from(condition_flag(rc, region, flag::PRICES_HIGH));
        low += i32::from(condition_flag(rc, region, flag::PRICES_LOW));
        famines += i32::from(condition_group_flag(rc, region, 2));
        wars += i32::from(condition_group_flag(rc, region, 0));
    }
    let tg_id = d.get(THE_THIEVES_GUILD).map_or(0, |x| x.id);
    d.change_power(tg_id, crime);
    let db_id = d.get(THE_DARK_BROTHERHOOD).map_or(0, |x| x.id);
    d.change_power(db_id, crime);
    let merchants = d.get(MERCHANTS_FACTION_ID).map_or(0, |x| x.id);
    if high >= 3 {
        d.change_power(merchants, 1.0);
    }
    if low >= 3 {
        d.change_power(merchants, -1.0);
    }
    if famines >= 3 {
        d.change_power(merchants, -1.0);
    }
    if wars >= 3 {
        d.change_power(merchants, 1.0);
    }
    true
}

/// `src/systems/region/regionPower.js regionPowerUpdate`'s answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Walked {
    /// Factions walked.
    pub walked: u32,
    /// Factions whose power changed.
    pub changed: u32,
}

/// `src/systems/region/regionPower.js regionPowerUpdate`: the power walk over every faction the rumor mill takes, and the conditions half
/// when `update_conditions`.
pub fn region_power_update(
    d: &mut FactionDict,
    w: &mut Walk,
    update_conditions: bool,
    mut rc: Option<&mut [RegionRecord]>,
) -> Walked {
    if w.rumors.is_some() {
        w.refreshes += 1;
    }
    let keys: Vec<i64> = d.list.iter().map(|f| f.id).collect();
    let (mut walked, mut changed) = (0, 0);
    for key in &keys {
        let Some(f) = d.get(*key).cloned() else { continue };
        if !is_faction_valid_for_rumor_mill(Some(&f)) {
            continue;
        }
        walked += 1;
        let mut snap = allies_enemies_snapshot(d, &f);
        if faction_power_step(d, f.id, w.rolls) != 0 {
            changed += 1;
        }
        if update_conditions {
            faction_conditions_step(d, f.id, &keys, &mut snap, rc.as_deref_mut(), w);
        }
    }
    if update_conditions {
        for t in ALWAYS_AVAILABLE_RUMORS {
            w.rumor([0, 0, -1, 100, t]);
        }
    }
    Walked { walked, changed }
}

/// `src/systems/region/regionPower.js bootstrapRegionPower`: InitializeRegionData's twelve passes of both arms.
pub fn bootstrap_region_power(d: &mut FactionDict, w: &mut Walk, mut rc: Option<&mut [RegionRecord]>) {
    for _ in 0..12 {
        region_power_update(d, w, false, None);
        region_power_update(d, w, true, rc.as_deref_mut());
    }
}
