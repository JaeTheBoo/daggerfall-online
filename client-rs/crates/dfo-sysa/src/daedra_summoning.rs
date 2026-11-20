//! `src/systems/daedraSummoning.js`: DaggerfallQuestPopupWindow.DaedraSummoningService. Fifteen of the sixteen princes
//! answer on one day of the year; Glenmoril's witches always call Hircine, any other coven a prince of the day drawn
//! once, and online the summoner calls the prince the player names. The price is the summoner's regard inverted, and
//! Sheogorath may gatecrash.

/// One prince: his faction, his quest, his day, his film, his weather and his name.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Daedra {
    pub faction_id: f64,
    pub quest: &'static str,
    pub day_of_year: f64,
    pub video: &'static str,
    pub bonus_cond: Option<&'static str>,
    pub name: &'static str,
}

const fn d(
    faction_id: f64,
    quest: &'static str,
    day_of_year: f64,
    video: &'static str,
    bonus_cond: Option<&'static str>,
    name: &'static str,
) -> Daedra {
    Daedra { faction_id, quest, day_of_year, video, bonus_cond, name }
}

/// The sixteen in DFU's order: index 0 is Hircine and index 8 Sheogorath.
pub const DAEDRA: [Daedra; 16] = [
    d(4.0, "X0C00Y00", 155.0, "HIRCINE.FLC", None, "Hircine"),
    d(1.0, "V0C00Y00", 1.0, "CLAVICUS.FLC", None, "Clavicus Vile"),
    d(2.0, "Y0C00Y00", 320.0, "MEHRUNES.FLC", None, "Mehrunes Dagon"),
    d(3.0, "20C00Y00", 350.0, "MOLAGBAL.FLC", None, "Molag Bal"),
    d(5.0, "70C00Y00", 46.0, "SANGUINE.FLC", Some("Rain"), "Sanguine"),
    d(6.0, "50C00Y00", 99.0, "PERYITE.FLC", Some("Rain"), "Peryite"),
    d(7.0, "80C0XY00", 278.0, "MALACATH.FLC", None, "Malacath"),
    d(8.0, "W0C00Y00", 65.0, "HERMAEUS.FLC", None, "Hermaeus Mora"),
    d(9.0, "60C00Y00", 32.0, "SHEOGRTH.FLC", Some("Thunder"), "Sheogorath"),
    d(10.0, "U0C00Y00", 302.0, "BOETHIAH.FLC", Some("Rain"), "Boethiah"),
    d(11.0, "30C00Y00", 129.0, "NAMIRA.FLC", None, "Namira"),
    d(12.0, "10C00Y00", 13.0, "MERIDIA.FLC", None, "Meridia"),
    d(13.0, "90C00Y00", 190.0, "VAERNIMA.FLC", None, "Vaernima"),
    d(14.0, "40C00Y00", 248.0, "NOCTURNA.FLC", Some("Rain"), "Nocturnal"),
    d(15.0, "Z0C00Y00", 283.0, "MEPHALA.FLC", None, "Mephala"),
    d(16.0, "T0C00Y00", 81.0, "AZURA.FLC", None, "Azura"),
];
pub const HIRCINE_INDEX: usize = 0;
pub const SHEOGORATH_INDEX: usize = 8;
pub const GLENMORIL_WITCHES: f64 = 419.0;
/// `FACTION_TYPES.WitchesCoven` and `GUILD_GROUPS.Witches`.
pub const WITCHES_COVEN_TYPE: f64 = 8.0;
pub const WITCHES_GUILD_GROUP: f64 = 22.0;
/// `FACTION_FLAGS.Summoned`.
pub const SUMMONED_FLAG: f64 = 0x40 as f64;

/// The TEXT.RSC records the summoner speaks.
pub const SUMMON_TEXT_NOT_TODAY: f64 = 480.0;
pub const SUMMON_TEXT_ARE_YOU_SURE: f64 = 481.0;
pub const SUMMON_TEXT_BEFORE: f64 = 482.0;
pub const SUMMON_TEXT_FAILED: f64 = 484.0;

/// `summonsByName({ factionId, factionType, online })`: online, every summoner but a coven calls the prince named.
pub fn summons_by_name(faction_id: f64, faction_type: Option<f64>, online: bool) -> bool {
    online && faction_id != GLENMORIL_WITCHES && faction_type != Some(WITCHES_COVEN_TYPE)
}

/// `PRINCES_BY_NAME`: the sixteen by name (`localeCompare`; the names are plain ASCII, so a case-blind order).
pub fn princes_by_name() -> Vec<&'static Daedra> {
    let mut v: Vec<&Daedra> = DAEDRA.iter().collect();
    v.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()).then(a.name.cmp(b.name)));
    v
}

/// One row of a box: its text and whether it is centred.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub text: String,
    pub center: bool,
    /// The row came as a plain string (no alignment).
    pub plain: bool,
}

/// `SUMMON_BY_NAME_ROWS`: the vendored record's question.
pub fn summon_by_name_rows() -> Vec<Row> {
    ["Do you, %pcn, wish", "to risk you life and very soul by summoning", "%dae into our mundane world?"]
        .iter()
        .map(|t| Row { text: t.to_string(), center: true, plain: false })
        .collect()
}

/// `summonQuestionRows(record)`: record 481's rows from the end of its first sentence on, else the vendored rows.
pub fn summon_question_rows(rows: &[Row]) -> Vec<Row> {
    for (i, row) in rows.iter().enumerate() {
        let Some((at, len)) = sentence_end(&row.text) else { continue };
        let rest = &row.text[at + len..];
        let mut tail = Vec::new();
        if !rest.is_empty() {
            tail.push(Row { text: rest.to_string(), ..row.clone() });
        }
        tail.extend(rows[i + 1..].iter().cloned());
        return if tail.is_empty() { summon_by_name_rows() } else { tail };
    }
    summon_by_name_rows()
}

/// `/[.!?](?:\s+|$)/.exec(text)`: where the first sentence's end stands and how long its mark and space are.
fn sentence_end(text: &str) -> Option<(usize, usize)> {
    for (i, c) in text.char_indices() {
        if !matches!(c, '.' | '!' | '?') {
            continue;
        }
        let after = &text[i + 1..];
        let ws: usize =
            after.chars().take_while(|c| crate::js::trim(&c.to_string()).is_empty()).map(char::len_utf8).sum();
        if ws > 0 || after.is_empty() {
            return Some((i, 1 + ws));
        }
    }
    None
}

/// `DAEDRIC_FOES`: what a failed coven summoning spawns.
pub const DAEDRIC_FOES: [&str; 5] = ["DaedraLord", "DaedraSeducer", "Daedroth", "FireDaedra", "FrostDaedra"];

/// `summoningCost(npcRep)`: two hundred thousand at regard 0.
pub fn summoning_cost(npc_rep: f64) -> f64 {
    200000.0 - npc_rep * 1000.0
}
/// `summoningChance(daedraRep, bonus)`.
pub fn summoning_chance(daedra_rep: f64, bonus: f64) -> f64 {
    30.0 + daedra_rep + bonus
}

/// The player's remembered coven roll.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CovenRoll {
    pub index: Option<f64>,
    pub day: Option<f64>,
}

/// `daedraForSummoner`: who answers, if anyone. A coven re-rolls `state` once per `reroll_day`, never Hircine.
pub fn daedra_for_summoner(
    faction_id: f64,
    faction_type: Option<f64>,
    day_of_year: f64,
    reroll_day: f64,
    state: &mut CovenRoll,
    rolls: &mut dyn FnMut() -> f64,
) -> Option<&'static Daedra> {
    if faction_id == GLENMORIL_WITCHES {
        return Some(&DAEDRA[HIRCINE_INDEX]);
    }
    if faction_type == Some(WITCHES_COVEN_TYPE) {
        if state.day != Some(reroll_day) || !state.index.is_some_and(|i| i != 0.0 && !i.is_nan()) {
            state.index = Some(1.0 + (rolls() * (DAEDRA.len() - 1) as f64).floor());
            state.day = Some(reroll_day);
        }
        return state.index.and_then(|i| DAEDRA.get(i as usize));
    }
    DAEDRA.iter().find(|d| d.day_of_year == day_of_year)
}

/// `weatherBonus(daedra, { raining, storming })`: 30 always for a prince with no condition, else in his own sky.
pub fn weather_bonus(daedra: Option<&Daedra>, raining: bool, storming: bool) -> f64 {
    match daedra.and_then(|d| d.bonus_cond) {
        None => 30.0,
        Some("Rain") if raining => 30.0,
        Some("Thunder") if storming => 30.0,
        _ => 0.0,
    }
}

/// `attemptSummoning`'s decision.
#[derive(Clone, Debug, PartialEq)]
pub enum Summoning {
    Poor { cost: f64 },
    Failed { cost: f64, daedra: &'static Daedra, chance: f64, roll: f64, spawn_foes: bool },
    Greeting { daedra: &'static Daedra, cost: f64, text_id: f64 },
    NoQuest { daedra: &'static Daedra, cost: f64, quest: &'static str },
    Quest { daedra: &'static Daedra, cost: f64, quest: &'static str, flag: f64 },
}

/// What a summoning reads besides the rolls.
pub struct SummonAsk<'a> {
    pub daedra: &'static Daedra,
    pub summoner_rep: f64,
    pub summoner_guild_group: Option<f64>,
    pub gold: f64,
    pub daedra_rep: &'a dyn Fn(f64) -> f64,
    pub has_summoned: &'a dyn Fn(f64) -> bool,
    /// `offerQuest(questName)`: whether the prince's quest could be made here.
    pub offer_quest: &'a dyn Fn(&str) -> bool,
    pub raining: bool,
    pub storming: bool,
}

/// `attemptSummoning`: ConfirmSummon_OnButtonClick as a decision. Sheogorath's 5% (15% storming) is rolled first, then
/// the summoning's Dice100 against the prince who came.
pub fn attempt_summoning(a: &SummonAsk, rolls: &mut dyn FnMut() -> f64) -> Summoning {
    let cost = summoning_cost(a.summoner_rep);
    if a.gold < cost {
        return Summoning::Poor { cost };
    }
    let sheo = if a.storming { 15.0 } else { 5.0 };
    let called = if (rolls() * 100.0).floor() + 1.0 <= sheo { &DAEDRA[SHEOGORATH_INDEX] } else { a.daedra };
    let bonus = weather_bonus(Some(called), a.raining, a.storming);
    let chance = summoning_chance((a.daedra_rep)(called.faction_id), bonus);
    let roll = (rolls() * 100.0).floor() + 1.0;
    if roll > chance {
        return Summoning::Failed {
            cost,
            daedra: called,
            chance,
            roll,
            spawn_foes: a.summoner_guild_group == Some(WITCHES_GUILD_GROUP),
        };
    }
    if (a.has_summoned)(called.faction_id) {
        return Summoning::Greeting { daedra: called, cost, text_id: SUMMON_TEXT_BEFORE };
    }
    if !(a.offer_quest)(called.quest) {
        return Summoning::NoQuest { daedra: called, cost, quest: called.quest };
    }
    Summoning::Quest { daedra: called, cost, quest: called.quest, flag: SUMMONED_FLAG }
}

/// `noQuestText(daedra)` with the prince's name as the player's language has it.
pub fn no_quest_text(prince: &str) -> String {
    format!("{prince} answers, but has no task for you in this region. You keep your gold. Try summoning in another region.")
}
