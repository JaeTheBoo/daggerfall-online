//! Oblivion Remaster-like leveling (src/systems/oblivionLeveling.js, the vendored OpenMW mod): the offline lane's
//! virtue leveling. Skill use fills a bar to 100; a full bar owes a level whose attribute points the player spends
//! under the mod's limits. Online every character levels the classic way. The commit's health roll and the online
//! layer are dfo-sheet's (`level.rs`); this ports the bar, the purse and the spend plan.

/// The vendor key.
pub const ORL_VENDOR: &str = "oblivion-remaster-leveling";
/// `iLevelupTotal`.
pub const LEVELUP_TOTAL: f64 = 100.0;
/// The most one attribute rises a level.
pub const ATTRIBUTE_INCREASE_LIMIT: f64 = 5.0;
pub const MAX_ATTRIBUTE_VALUE: f64 = 100.0;
pub const MAX_SKILL_VALUE: f64 = 100.0;
pub const LUCK: &str = "luck";
pub const LEVELING_CLASSIC: &str = "classic";
pub const LEVELING_VIRTUE: &str = "virtue";
/// Online characters level the classic way.
pub const ONLINE_LEVELING_SYSTEM: &str = LEVELING_CLASSIC;
/// src/systems/chargen.js `STAT_KEYS_ORDER`.
pub const STAT_KEYS_ORDER: [&str; 8] =
    ["strength", "intelligence", "willpower", "agility", "endurance", "personality", "speed", "luck"];

/// `levelingSettings(read)`: the mod's settings, each as the JS coerces it (`| 0`, `!!`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Settings {
    pub attribute_points: f64,
    pub max_updatable_attribute: f64,
    pub allow_luck_increase: bool,
    pub luck_increase_cost: f64,
    pub primary_skills_impact: f64,
    pub major_skills_impact: f64,
    pub minor_skills_impact: f64,
    pub misc_skills_impact: f64,
}

/// `newCharacterLevelingSystem(requested, { online })`.
pub fn new_character_leveling_system(requested: Option<&str>, online: bool) -> &'static str {
    if online {
        ONLINE_LEVELING_SYSTEM
    } else if requested == Some(LEVELING_VIRTUE) {
        LEVELING_VIRTUE
    } else {
        LEVELING_CLASSIC
    }
}

/// A career's skill lists, as `skillTier` reads them (None: no career).
#[derive(Clone, Debug, Default)]
pub struct CareerSkills {
    pub primary: Vec<f64>,
    pub major: Vec<f64>,
    pub minor: Vec<f64>,
}

/// `skillTier(entity, skillId)`.
pub fn skill_tier(c: Option<&CareerSkills>, id: f64) -> &'static str {
    match c {
        None => "misc",
        Some(c) if c.primary.contains(&id) => "primary",
        Some(c) if c.major.contains(&id) => "major",
        Some(c) if c.minor.contains(&id) => "minor",
        _ => "misc",
    }
}

/// `skillImpact(tier, s)`.
pub fn skill_impact(tier: &str, s: &Settings) -> f64 {
    match tier {
        "primary" => s.primary_skills_impact,
        "major" => s.major_skills_impact,
        "minor" => s.minor_skills_impact,
        _ if s.misc_skills_impact > 0.0 => s.misc_skills_impact,
        _ => 0.0,
    }
}

/// The bar's two fields (`levelProgress`, `levelRollUp`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Bar {
    pub progress: f64,
    pub roll_up: f64,
}

/// `addSkillProgress(entity, skillId, s)`: a raise of a skill below 100 fills the bar by its tier's impact; past the
/// top it rolls up. Answers what it added.
pub fn add_skill_progress(bar: &mut Bar, skill_value: f64, tier: &str, s: &Settings) -> f64 {
    if !(MAX_SKILL_VALUE > skill_value) {
        return 0.0;
    }
    let value = skill_impact(tier, s);
    if value <= 0.0 {
        return 0.0;
    }
    let mut added = value;
    let next = bar.progress + value;
    if next > LEVELUP_TOTAL {
        let roll_up = next - LEVELUP_TOTAL;
        added = value - roll_up;
        bar.roll_up += roll_up;
    }
    bar.progress += added;
    added
}

/// `levelBarProgress(entity)`.
pub fn level_bar_progress(progress: f64) -> f64 {
    crate::js::max(0.0, crate::js::min(LEVELUP_TOTAL, progress))
}

/// `rollOverLevelProgress(entity)`.
pub fn roll_over_level_progress(bar: &mut Bar) {
    if bar.roll_up >= LEVELUP_TOTAL {
        bar.progress = LEVELUP_TOTAL;
        bar.roll_up -= LEVELUP_TOTAL;
    } else {
        bar.progress = bar.roll_up;
        bar.roll_up = 0.0;
    }
}

/// `attributeOffset(key, s)`: Luck costs its cost where it may rise.
pub fn attribute_offset(key: &str, s: &Settings) -> f64 {
    if key == LUCK && s.allow_luck_increase {
        s.luck_increase_cost
    } else {
        1.0
    }
}

/// `attributeIncreaseLimit(key, s)`.
pub fn attribute_increase_limit(key: &str, s: &Settings) -> f64 {
    if key == LUCK && !s.allow_luck_increase {
        1.0
    } else {
        ATTRIBUTE_INCREASE_LIMIT
    }
}

fn spendable_on(value: f64, key: &str, s: &Settings) -> f64 {
    let limit = attribute_increase_limit(key, s);
    let offset = attribute_offset(key, s);
    let headroom = MAX_ATTRIBUTE_VALUE - value;
    if headroom > limit {
        limit * offset
    } else if headroom > 0.0 {
        headroom * offset
    } else {
        0.0
    }
}

/// `modVirtuePurse(stats, s)`: the mod's purse, `stats` in [`STAT_KEYS_ORDER`].
pub fn mod_virtue_purse(stats: &[f64; 8], s: &Settings) -> f64 {
    let mut purse = s.attribute_points;
    let mut total = 0.0;
    let mut luck = 0.0;
    for (k, v) in STAT_KEYS_ORDER.iter().zip(stats) {
        let sp = spendable_on(*v, k, s);
        if *k == LUCK {
            luck = sp;
        }
        total += sp;
    }
    if total < purse {
        return total;
    }
    let off = attribute_offset(LUCK, s);
    let others = total - luck;
    if purse > others {
        purse = others + ((purse - others) / off).floor() * off;
    }
    purse
}

/// `virtueSpendPlan(stats, s, budget, deltas)`: the most points the budget buys under the slots and the limits;
/// `(cost, plan)`, the plan in [`STAT_KEYS_ORDER`].
pub fn virtue_spend_plan(stats: &[f64; 8], s: &Settings, budget: f64, deltas: Option<&[f64; 8]>) -> (f64, [f64; 8]) {
    struct Row {
        off: f64,
        room: i64,
        slot: usize,
    }
    let rows: Vec<Row> = STAT_KEYS_ORDER
        .iter()
        .enumerate()
        .map(|(i, k)| {
            let taken = deltas.map_or(0.0, |d| d[i]);
            let headroom = MAX_ATTRIBUTE_VALUE - stats[i] - taken;
            let room = crate::js::max(0.0, crate::js::min(attribute_increase_limit(k, s) - taken, headroom));
            Row { off: attribute_offset(k, s), room: room as i64, slot: if taken > 0.0 { 0 } else { 1 } }
        })
        .collect();
    let open = rows.iter().filter(|r| r.slot == 0).count() as f64;
    let max_upd = f64::from(crate::js::to_int32(s.max_updatable_attribute));
    let slots = crate::js::min(rows.len() as f64, crate::js::max(0.0, max_upd - open)) as usize;
    let reachable: f64 = rows.iter().fold(0.0, |n, r| n + r.room as f64 * r.off);
    let b = crate::js::min(reachable, crate::js::max(0.0, f64::from(crate::js::to_int32(budget))));
    let bn = if b > 0.0 { b as usize } else { 0 };
    let mk = || vec![vec![-1i16; bn + 1]; slots + 1];
    let mut best = mk();
    best[0][0] = 0;
    let mut trail = Vec::new();
    for row in &rows {
        let (mut nb, mut nt) = (mk(), mk());
        for n in 0..=slots {
            for c in 0..=bn {
                let have = best[n][c];
                if have < 0 {
                    continue;
                }
                if have > nb[n][c] {
                    nb[n][c] = have;
                    nt[n][c] = 0;
                }
                let n2 = n + row.slot;
                if n2 > slots {
                    continue;
                }
                for d in 1..=row.room.max(0) {
                    let cc = c as f64 + d as f64 * row.off;
                    if cc > bn as f64 {
                        break;
                    }
                    let cc = cc as usize;
                    let v = have.wrapping_add(d as i16); // Int16Array wraps
                    if v > nb[n2][cc] {
                        nb[n2][cc] = v;
                        nt[n2][cc] = d as i16;
                    }
                }
            }
        }
        trail.push(nt);
        best = nb;
    }
    let (mut cost, mut used) = (0usize, 0usize);
    'find: for c in (0..=bn).rev() {
        let (mut n, mut pts) = (-1i64, -1i16);
        for (i, row) in best.iter().enumerate() {
            if row[c] > pts {
                pts = row[c];
                n = i as i64;
            }
        }
        if n >= 0 && pts >= 0 {
            cost = c;
            used = n as usize;
            break 'find;
        }
    }
    let mut plan = [0.0; 8];
    let (mut c, mut n) = (cost, used);
    for i in (0..rows.len()).rev() {
        let d = trail[i][n][c];
        if d > 0 {
            plan[i] = f64::from(d);
            c -= (f64::from(d) * rows[i].off) as usize;
            n -= rows[i].slot;
        }
    }
    (cost as f64, plan)
}

/// `virtuePurse(stats, s)`: what the mod's purse can buy.
pub fn virtue_purse(stats: &[f64; 8], s: &Settings) -> f64 {
    virtue_spend_plan(stats, s, mod_virtue_purse(stats, s), None).0
}

/// `canRaiseAttribute(key, stats, deltas, purse, s)`.
pub fn can_raise_attribute(i: usize, stats: &[f64; 8], deltas: &[f64; 8], purse: f64, s: &Settings) -> bool {
    let key = STAT_KEYS_ORDER[i];
    let delta = deltas[i];
    if purse == 0.0 || purse - attribute_offset(key, s) < 0.0 || delta == attribute_increase_limit(key, s) {
        return false;
    }
    if stats[i] + delta == MAX_ATTRIBUTE_VALUE {
        return false;
    }
    let raised = deltas.iter().filter(|&&d| d > 0.0).count() as f64;
    !(s.max_updatable_attribute <= raised && delta == 0.0)
}

/// `canLowerAttribute(key, deltas)`.
pub fn can_lower_attribute(i: usize, deltas: &[f64; 8]) -> bool {
    deltas[i] > 0.0
}
