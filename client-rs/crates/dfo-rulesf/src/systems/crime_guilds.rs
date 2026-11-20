//! The road into the Thieves Guild and the Dark Brotherhood: `src/systems/crimeGuilds.js` - the guilds' faction ids
//! and initiation quests, INVITE_SENT, the tally targets and the letter's delays, crimeGuildDefaults,
//! tallyCrimeGuildRequirements and handleStartingCrimeGuildQuests.
//!
//! The clock (setCrimeGuildClock) and the quest host (setCrimeGuildQuestHost) are wiring: the caller passes the
//! classic minute and the quest starter in. THIEVES_GUILD_FACTION_ID and DARK_BROTHERHOOD_FACTION_ID are also in
//! dfo-loot `piles` (not a dependency here); the initiation quests also stand in dfo-society `guilds`.

/// `THIEVES_GUILD_FACTION_ID`, `DARK_BROTHERHOOD_FACTION_ID`.
pub const THIEVES_GUILD_FACTION_ID: f64 = 42.0;
pub const DARK_BROTHERHOOD_FACTION_ID: f64 = 108.0;
/// `THIEVES_GUILD_INITIATION_QUEST`, `DARK_BROTHERHOOD_INITIATION_QUEST`.
pub const THIEVES_GUILD_INITIATION_QUEST: &str = "O0A0AL00";
pub const DARK_BROTHERHOOD_INITIATION_QUEST: &str = "L0A01L00";
/// `INVITE_SENT`: the tally parked once the quest line starts.
pub const INVITE_SENT: f64 = 100.0;
/// `THIEVES_GUILD_TALLY_TARGET`, `DARK_BROTHERHOOD_TALLY_TARGET`.
pub const THIEVES_GUILD_TALLY_TARGET: f64 = 10.0;
pub const DARK_BROTHERHOOD_TALLY_TARGET: f64 = 15.0;
/// `CRIME_GUILD_LETTER_DELAY_MINUTES`: three classic days.
pub const CRIME_GUILD_LETTER_DELAY_MINUTES: f64 = 4320.0;
/// `CRIME_GUILD_LETTER_ONLINE_MINUTES`: online, the quest clocks' short wait.
pub const CRIME_GUILD_LETTER_ONLINE_MINUTES: f64 = 24.0;

/// The four entity fields (`crimeGuildDefaults()`: all zero; a missing field reads as zero).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CrimeGuilds {
    pub time_for_thieves_guild_letter: f64,
    pub time_for_dark_brotherhood_letter: f64,
    pub thieves_guild_requirement_tally: f64,
    pub dark_brotherhood_requirement_tally: f64,
}

/// `tallyCrimeGuildRequirements(entity, thievingCrime, amount, nowClassicMinutes)`: a theft (true) or a murder
/// (false) of weight `amount`; true when the tally crosses its target and the letter's clock is stamped. No clock
/// (None) is inert; a pending letter or a parked tally takes nothing.
pub fn tally_crime_guild_requirements(e: &mut CrimeGuilds, thieving: bool, amount: f64, now: Option<f64>) -> bool {
    let Some(now) = now else {
        return false;
    };
    let (time, tally, target) = if thieving {
        (&mut e.time_for_thieves_guild_letter, &mut e.thieves_guild_requirement_tally, THIEVES_GUILD_TALLY_TARGET)
    } else {
        (
            &mut e.time_for_dark_brotherhood_letter,
            &mut e.dark_brotherhood_requirement_tally,
            DARK_BROTHERHOOD_TALLY_TARGET,
        )
    };
    if *time != 0.0 || *tally == INVITE_SENT {
        return false;
    }
    *tally += amount;
    if *tally >= target {
        *time = now + CRIME_GUILD_LETTER_DELAY_MINUTES;
        return true;
    }
    false
}

/// The host's `startQuest(name, factionId)`: true for a quest started.
pub type QuestStart<'a> = &'a mut dyn FnMut(&str, f64) -> bool;

/// `handleStartingCrimeGuildQuests(entity, { nowClassicMinutes, inside, online })`: each letter come due while the
/// player is outside starts its initiation quest through `start` (the host's `startQuest(name, factionId)`: true for
/// a quest started, false for none or a throw). A started letter parks its tally; one that did not start is stamped
/// again from now. No host (None) fires nothing. Answers the quests started.
pub fn handle_starting_crime_guild_quests(
    e: &mut CrimeGuilds,
    now: f64,
    inside: bool,
    online: bool,
    start: Option<QuestStart>,
) -> Vec<&'static str> {
    let Some(start) = start else {
        return Vec::new();
    };
    if inside {
        return Vec::new();
    }
    let due = if online { now + CRIME_GUILD_LETTER_DELAY_MINUTES - CRIME_GUILD_LETTER_ONLINE_MINUTES } else { now };
    let mut started = Vec::new();
    let letters = [
        (
            &mut e.thieves_guild_requirement_tally,
            &mut e.time_for_thieves_guild_letter,
            THIEVES_GUILD_INITIATION_QUEST,
            THIEVES_GUILD_FACTION_ID,
        ),
        (
            &mut e.dark_brotherhood_requirement_tally,
            &mut e.time_for_dark_brotherhood_letter,
            DARK_BROTHERHOOD_INITIATION_QUEST,
            DARK_BROTHERHOOD_FACTION_ID,
        ),
    ];
    for (tally, clock, quest, faction) in letters {
        if *tally == INVITE_SENT || clock.is_nan() || *clock <= 0.0 || due.is_nan() || *clock >= due {
            continue;
        }
        if start(quest, faction) {
            *tally = INVITE_SENT;
            *clock = 0.0;
            started.push(quest);
        } else {
            *clock = now + CRIME_GUILD_LETTER_DELAY_MINUTES;
        }
    }
    started
}
