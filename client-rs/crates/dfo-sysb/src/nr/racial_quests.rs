//! The curses' quests (src/systems/racialQuests.js, DFU RacialOverride StartRacialOverrideQuest): a werewolf's and a
//! vampire's cure quests and the vampire's clan line, rolled on the arm's tick. The quest machine is the host's.

/// The cure-quest arm (`% 120960`, eighty-four days).
pub const CURE_QUEST_INTERVAL_MINUTES: f64 = 120960.0;
/// The clan line's prefix.
pub const VAMPIRE_QUEST_PREFIX: &str = "P0";
pub const LYCANTHROPY_CURE_QUEST: &str = "$CUREWER";
pub const VAMPIRISM_CURE_QUEST: &str = "$CUREVAM";
pub const VAMPIRE_INITIAL_QUEST: &str = "P0A01L00";
/// Online, each arm rolls on the quest clocks' short wait whenever it has nothing running.
pub const ONLINE_RACIAL_INTERVAL_MINUTES: f64 = 24.0;

/// The quest machine, as the arms ask it.
pub trait RacialHost {
    /// `findQuests(name)`: how many of that quest run.
    fn find_quests(&self, name: &str) -> usize;
    /// `startQuest(name)`.
    fn start_quest(&mut self, name: &str);
    /// `getVampireClanQuest(factionId, level)` started (`startQuestObject`): the quest's name, None when none.
    fn start_vampire_clan_quest(&mut self, faction_id: f64, level: f64) -> Option<Option<String>>;
    /// `activeQuestNames()`, or None with no host.
    fn active_quest_names(&self) -> Option<Vec<String>>;
}

/// The curse the arm reads (`entity.racialOverride`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RacialOverride {
    /// `lycanthropy` or `vampirism`.
    pub racial: String,
    pub ended: bool,
    pub has_started_initial_vampire_quest: bool,
    pub clan: Option<f64>,
}

fn range_inclusive(rolls: &mut dyn FnMut() -> f64, lo: f64, hi: f64) -> f64 {
    lo + crate::js::min(hi - lo, (rolls() * (hi - lo + 1.0)).floor())
}

/// What a roll of the arm started.
#[derive(Clone, Debug, PartialEq)]
pub enum Started {
    Nothing,
    /// A quest started, by its name (None for a clan quest with no name).
    Quest(Option<String>),
}

/// `startRacialOverrideQuest(entity, isCureQuest, { rolls })`.
pub fn start_racial_override_quest(
    o: Option<&mut RacialOverride>,
    level: f64,
    is_cure: bool,
    host: Option<&mut dyn RacialHost>,
    rolls: &mut dyn FnMut() -> f64,
) -> Started {
    let (Some(o), Some(host)) = (o, host) else { return Started::Nothing };
    if o.ended {
        return Started::Nothing;
    }
    match o.racial.as_str() {
        "lycanthropy" => {
            if !is_cure || range_inclusive(rolls, 1.0, 100.0) >= 30.0 || host.find_quests(LYCANTHROPY_CURE_QUEST) > 0 {
                return Started::Nothing;
            }
            host.start_quest(LYCANTHROPY_CURE_QUEST);
            Started::Quest(Some(LYCANTHROPY_CURE_QUEST.into()))
        }
        "vampirism" if is_cure => {
            if range_inclusive(rolls, 10.0, 100.0) >= 30.0 {
                return Started::Nothing;
            }
            host.start_quest(VAMPIRISM_CURE_QUEST);
            Started::Quest(Some(VAMPIRISM_CURE_QUEST.into()))
        }
        "vampirism" if o.has_started_initial_vampire_quest => {
            if range_inclusive(rolls, 1.0, 100.0) >= 50.0 {
                return Started::Nothing;
            }
            match host.start_vampire_clan_quest(o.clan.unwrap_or(0.0), level) {
                Some(name) => Started::Quest(name),
                None => Started::Nothing,
            }
        }
        "vampirism" => {
            if range_inclusive(rolls, 1.0, 100.0) >= 50.0 {
                return Started::Nothing;
            }
            host.start_quest(VAMPIRE_INITIAL_QUEST);
            o.has_started_initial_vampire_quest = true;
            Started::Quest(Some(VAMPIRE_INITIAL_QUEST.into()))
        }
        _ => Started::Nothing,
    }
}

/// `racialArmIdle(isCureQuest)`: the arm has nothing running (no host answers false).
pub fn racial_arm_idle(is_cure: bool, live: Option<&[String]>) -> bool {
    let Some(live) = live else { return false };
    !live.iter().any(|n| {
        if is_cure {
            n == LYCANTHROPY_CURE_QUEST || n == VAMPIRISM_CURE_QUEST
        } else {
            n.starts_with(VAMPIRE_QUEST_PREFIX)
        }
    })
}
