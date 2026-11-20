//! The classic guilds' rank law (`src/systems/guild/guilds.js`, DFU's Guild.cs): the reputation and the guild skills
//! each of the ten ranks needs, and the 28-day review gate. Where the server holds the guilds it decides a rank; the
//! client reads these to show the rank book and what the next rank asks.

/// The reputation each of the ten ranks needs (`RANK_REQ_REPUTATION`).
pub const RANK_REQ_REPUTATION: [f64; 10] = [0.0, 10.0, 20.0, 30.0, 40.0, 50.0, 60.0, 70.0, 80.0, 90.0];
/// The guild-skill bars each rank needs: one skill past the high bar, and a second past at least the low.
pub const RANK_REQ_SKILL_HIGH: [f64; 10] = [22.0, 23.0, 31.0, 39.0, 47.0, 55.0, 63.0, 71.0, 79.0, 87.0];
pub const RANK_REQ_SKILL_LOW: [f64; 10] = [4.0, 5.0, 9.0, 13.0, 17.0, 21.0, 25.0, 29.0, 33.0, 37.0];
/// Days between two rank changes, and the days of a year (`DaggerfallDateTime.DaysPerYear`).
pub const DAYS_BETWEEN_RANK_CHANGES: f64 = 28.0;
pub const DAYS_PER_YEAR: f64 = 360.0;
/// A member on probation is expelled only below this standing.
pub const GUILD_EXPEL_BELOW: f64 = -10.0;

/// One of the four guilds that are one guild each: its faction, its guild skills, and whether it never expels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Guild {
    pub name: &'static str,
    pub faction_id: i64,
    /// The rank law's skills (skill ids), in the JS's order.
    pub skills: &'static [i64],
    /// `AllowGuildExpulsion`: a rank law that would expel answers rank 0 instead.
    pub never_expels: bool,
}

/// The four guilds (`GUILDS`), skills by id.
pub const GUILDS: [Guild; 4] = [
    Guild { name: "FightersGuild", faction_id: 41, skills: &[33, 31, 32, 6, 30, 29, 4, 28], never_expels: false },
    Guild { name: "MagesGuild", faction_id: 40, skills: &[25, 22, 24, 27, 23, 26], never_expels: false },
    Guild { name: "ThievesGuild", faction_id: 42, skills: &[19, 18, 13, 15, 28, 16, 2], never_expels: true },
    Guild { name: "DarkBrotherhood", faction_id: 108, skills: &[33, 19, 18, 34, 9, 22, 28, 16, 2], never_expels: true },
];

/// A guild by its name.
pub fn guild_named(name: &str) -> Option<&'static Guild> {
    GUILDS.iter().find(|g| g.name == name)
}

/// `numHighLowSkills`: how many guild skills clear rank `rank`'s high bar, and how many (not high) clear its low.
/// `skill` answers a skill's permanent value.
pub fn num_high_low_skills(guild: &Guild, rank: usize, skill: impl Fn(i64) -> f64) -> (u32, u32) {
    let (mut high, mut low) = (0, 0);
    // a rank past the table compares against undefined in the JS: nothing clears it
    let (Some(&hi), Some(&lo)) = (RANK_REQ_SKILL_HIGH.get(rank), RANK_REQ_SKILL_LOW.get(rank)) else {
        return (0, 0);
    };
    for &s in guild.skills {
        let v = skill(s);
        if v >= hi {
            high += 1;
        } else if v >= lo {
            low += 1;
        }
    }
    (high, low)
}

/// `calculateNewRank` with no mod's rule registered: the rank a reputation and the guild skills earn, -1 to expel.
/// The two guilds that never expel answer 0 where the law would expel. `rep` is the guild faction's reputation (0 for
/// a faction the store does not hold).
pub fn calculate_new_rank(guild: &Guild, rep: f64, skill: impl Fn(i64) -> f64) -> i64 {
    let rank = base_calculate_new_rank(guild, rep, skill);
    if guild.never_expels && rank < 0 {
        0
    } else {
        rank
    }
}

/// `Guild.CalculateNewRank`, the base every guild shares.
pub fn base_calculate_new_rank(guild: &Guild, rep: f64, skill: impl Fn(i64) -> f64) -> i64 {
    if rep < 0.0 {
        return -1;
    }
    let mut r = 0;
    while r < RANK_REQ_REPUTATION.len() {
        let (high, low) = num_high_low_skills(guild, r, &skill);
        if rep < RANK_REQ_REPUTATION[r] || high < 1 || low + high < 2 {
            break;
        }
        r += 1;
    }
    r as i64 - 1
}

/// A day of the game's calendar: `month` and `day` 0-based.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GameDate {
    pub year: f64,
    pub month: f64,
    pub day: f64,
}

/// `daySinceZero(date)`: an absolute day number (30-day months).
pub fn day_since_zero(date: GameDate) -> f64 {
    date.year * DAYS_PER_YEAR + (date.month * 30.0 + (date.day + 1.0))
}

/// `reviewDaysLeft(m, now)`: the days until a membership's next review, 0 when it is due. `last_rank_change` is the
/// membership's `lastRankChange` read as a number (NaN for none).
pub fn review_days_left(last_rank_change: f64, now: GameDate) -> f64 {
    let due = last_rank_change + DAYS_BETWEEN_RANK_CHANGES - day_since_zero(now);
    if due.is_finite() {
        dfo_sheet::js::max(0.0, due)
    } else {
        0.0
    }
}
