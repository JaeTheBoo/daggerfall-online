//! A run's numbers and words the client shows: the Cantrips, twists and tides (`src/net/eliteGates/egRun.js`), the
//! relay brain's timers and small rules the HUD and fight predict (`src/net/eliteGates/egBrain.js`), the durable
//! store's (`src/net/eliteGates/egDurable.js`) and the Annals' pages (`src/net/eliteGates/egAnnals.js`).

use super::law::{eg_lord, EG_CAST_BACK_LOSS, EG_DECREES, EG_DECREE_FAMILIES};
use super::vestige::{eg_rank_of, Held};

/// A Cantrip a company may spend.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cantrip {
    /// Its id.
    pub id: usize,
    /// Its key.
    pub key: &'static str,
    /// Its name.
    pub name: &'static str,
    /// What it does.
    pub line: &'static str,
}

/// `EG_CANTRIPS`.
pub const EG_CANTRIPS: [Cantrip; 5] = [
    Cantrip {
        id: 0,
        key: "sight",
        name: "Sight",
        line: "Shows the company every cache, alcove and Lurker in the hall.",
    },
    Cantrip {
        id: 1,
        key: "stillness",
        name: "Stillness",
        line: "The next hall's first wave and rift come 10 s later.",
    },
    Cantrip { id: 2, key: "mending", name: "Mending", line: "The company heals 15%." },
    Cantrip {
        id: 3,
        key: "severance",
        name: "Severance",
        line: "The next lord's Sappers do not rise in its first phase.",
    },
    Cantrip {
        id: 4,
        key: "longstep",
        name: "Long Step",
        line: "Crumbling ground holds 0.5 s longer under you for one span.",
    },
];

/// `egTwistShown`: a hall's twist as shown; Dagon's Bargain hides once every family is wagered.
pub fn eg_twist_shown<'a>(twist: Option<&'a str>, dc: &[(f64, f64)]) -> Option<&'a str> {
    let full = EG_DECREE_FAMILIES.iter().all(|f| {
        dc.iter()
            .any(|(id, _)| *id >= 0.0 && id.fract() == 0.0 && EG_DECREES.get(*id as usize).is_some_and(|d| d.fam == *f))
    });
    if twist == Some("bargain") && full {
        None
    } else {
        twist
    }
}

/// `EG_TIDE_NAMES`.
pub fn eg_tide_name(key: &str) -> Option<&'static str> {
    Some(match key {
        "erupts" => "The Wellhead Erupts",
        "feud" => "Clan Feud",
        "warband" => "The Warband",
        "hungering" => "Hungering Dark",
        _ => return None,
    })
}

/// How long a fallen body waits to be raised.
pub const EG_DOWN_MS: f64 = 60_000.0;
/// Lifeline's health line.
pub const EG_LIFELINE_UNDER: f64 = 0.3;
/// Lifeline's span.
pub const EG_LIFELINE_MS: f64 = 3000.0;
/// The least heal Lifeline counts, in heal references.
pub const EG_LIFELINE_MIN: f64 = 0.05;
/// How long a heal's word takes.
pub const EG_HEAL_WORD_MS: f64 = 1000.0;
/// The relay brain's tick.
pub const BRAIN_TICK_MS: f64 = 250.0;
/// How long the client looks back for a Lifeline.
pub const EG_LIFELINE_LOOK_MS: f64 = EG_HEAL_WORD_MS + BRAIN_TICK_MS;
/// The ping's gap.
pub const EG_PING_MS: f64 = 3000.0;
/// The silence before a body is called absent.
pub const EG_SILENCE_MS: f64 = 3000.0;
/// A touch's reach.
pub const EG_TOUCH_M: f64 = 2.5;
/// The respite's step.
pub const EG_RESPITE_STEP_MS: f64 = 120_000.0;
/// Featherstep's void loss at each rank.
pub const EG_FEATHER_CAST: [f64; 3] = [0.08, 0.06, 0.04];
/// The lords a Twin Court pairs.
pub const EG_TWIN_COURT_LORDS: [&str; 4] = ["hound", "cairnkeeper", "dusk", "colossus"];

/// The gate's level bounds (`clampLv`).
fn clamp_lv(lv: f64) -> f64 {
    let l = if lv.is_finite() { lv.floor() } else { 1.0 };
    l.clamp(1.0, 60.0)
}

/// `healRef`: the reference heal at a level.
fn heal_ref(lv: f64) -> f64 {
    40.0 + 12.0 * 1f64.max(f64::from(crate::js::to_int32(lv)))
}

/// `egLifelineMin`: the least heal that counts for Lifeline at a level.
pub fn eg_lifeline_min(lv: f64) -> f64 {
    EG_LIFELINE_MIN * heal_ref(clamp_lv(lv))
}

/// `egCastBackCost`: the share of health the void takes (less with Featherstep).
pub fn eg_cast_back_cost(vs: &Held) -> f64 {
    let r = eg_rank_of(vs, "featherstep");
    if r == 0.0 || r.is_nan() {
        return EG_CAST_BACK_LOSS;
    }
    if r >= 1.0 && r.fract() == 0.0 {
        EG_FEATHER_CAST.get(r as usize - 1).copied().unwrap_or(f64::NAN)
    } else {
        f64::NAN
    }
}

/// `egStrataSecond`: the second lord a Court's strata bring (the Old Masters pair the Spellmaster and Armsmaster; a
/// Twin Court a lord of another band), else none.
pub fn eg_strata_second(strata: &[&str], key: &str, c: f64) -> Option<&'static str> {
    if strata.contains(&"oldmasters") {
        return Some(match key {
            "spellmaster" => "armsmaster",
            "armsmaster" => "spellmaster",
            _ if c % 2.0 != 0.0 && !c.is_nan() => "spellmaster",
            _ => "armsmaster",
        });
    }
    if !strata.contains(&"twincourt") {
        return None;
    }
    let band = eg_lord(key).map_or(-1.0, |l| l.band as f64);
    let open: Vec<&str> = EG_TWIN_COURT_LORDS
        .iter()
        .copied()
        .filter(|k| *k != key && eg_lord(k).map(|l| l.band as f64) != Some(band))
        .collect();
    let n = open.len() as f64;
    let i = (c % n + n) % n;
    if i >= 0.0 && i.fract() == 0.0 {
        open.get(i as usize).copied()
    } else {
        None
    }
}

/// The longest a void's mark is kept, in seconds.
pub const EG_VOID_MAX_S: f64 = 7.0 * 24.0 * 3600.0;
/// A beat's trial.
pub const EG_BEAT_TRIAL_MS: f64 = 250.0;

/// `egRcId`: a receipt's id (`breach:kind:redoubt`).
pub fn eg_rc_id(b: &str, q: &str, w: f64) -> String {
    format!("{b}:{q}:{}", crate::js::num_str(if crate::js::is_safe_integer(w) { w } else { 0.0 }))
}

/// The Annals' pages found before the lords' own.
pub const EG_ANNALS_FOUND: usize = 17;

/// `EG_ANNALS`: each page's title and words; the first 17 found along the Spire, the rest at each lord's first fall.
pub const EG_ANNALS: [(&str, &str); 30] = [
    ("The Apprentice's Ledger", "Third watch, and the slipstream hums wrong. The masters say it is the Weir settling; I have never heard a gate settle like a held breath."),
    ("A Battlemage at the Barricade", "We stacked the lecterns across the Galleries and held them for an hour. If you read this, the hour was worth it, and you are standing where I fell."),
    ("The Secretary's Surrender", "I gave them the portal keys because they promised the novices would live. They lied, and the keys are still out there, every one of them a door I opened."),
    ("Orrery Notes", "The stones answer the true hours and nothing else. When the frays come, slow down and turn surer."),
    ("The Quartermaster's Count", "Seventy staves, forty wands, nine rings of warding, and none of it enough. Leave the empty racks; let the Kyn wonder what we carried away."),
    ("On the Falling Halls", "The links are breaking and the wings go with them, whole rooms tearing loose into the void. Whatever falls, falls back along their road."),
    ("A Note Pinned in the Stacks", "The shelves fall in order, east to west, every time. Count three after the first and run."),
    ("The Warden of the Caverns", "Fire falls where the old tubes run, two breaths burning and three breaths out. The Deadlands keep better time than our bell-tower ever did."),
    ("From the Soul Cairn", "The wisps here drink from anyone who stands still. Keep moving, and they lose interest, like the masters at lecture."),
    ("The Mist Stair", "The mist hides the drop, never the step. Trust the gold at your feet and not the dark below it."),
    ("A Shadow's Lesson", "In the Shade the branches hold only under the moon. We learned to walk with the light, and the ones who ran ahead of it are not writing notes."),
    ("The Eclipse", "When the moon goes out in the Vault, stand in what light is left. The shafts walk slowly; walk with them."),
    ("Forge-Talk", "Every hammer in the Wellhead tells you where it will fall before it falls. The Kyn call this honor; I call it a timetable."),
    ("The Clan Pit", "They called me into the ring alone and I went alone. The crowd threw silver; had another stepped in, they would have thrown fire."),
    ("A Redoubt Taken Back", "We lit the lamps again in the north Redoubt, if only for a night. Anyone who comes after will find a little of us there."),
    ("The Last Lesson", "If the Spire falls, the lessons stay in the stone. Take what we left; it was always meant for whoever stood up next."),
    ("An Apprentice Again", "They say one of us drove them out. I hope it was the quiet one from the back row, who always finished the Orrery first."),
    ("Grath, the Hound", "The Hound was loosed from the Wellhead's arena to hold the Galleries, and it never learned to stop hunting. Lead it across cracking stone and it burns its own feet."),
    ("The Last Spellmaster", "Our Spellmaster taught the Examination for forty years. The Kyn raised him, and he still marks every answer."),
    ("The Last Armsmaster", "He would duel anyone, any hour, and laugh when he lost. Dead, he still answers a challenge before it is spoken."),
    ("Valkynaz Ilthys", "Ilthys held the Galleries for Dagon and called it a kindness to the dead. The keys she carries were ours."),
    ("The Cairn-Keeper", "The Keeper takes a tithe of every soul that passes the Cairn. Lay yours in the gems, or it will lay you there."),
    ("The Twin Lords", "Two Kyn who shared a Court and a grudge. Fell one, and the other remembers for fifteen breaths."),
    ("Valkynaz Morvayn", "Morvayn bound the Soul Cairn's gates with his own chains. They are still warm."),
    ("The Dusk-Warden", "Nocturnal's pocket of night took a warden from the Kyn, and kept her. She guards the dark as if it were hers."),
    ("The Night-Stalker", "It vanishes and returns where you are not looking. Stand together, and there is nowhere left to return to."),
    ("Valkynaz Seyth", "Seyth hunted the Shade Perilous for anyone who fled the Spire. Few did; none of them got far."),
    ("The Colossus", "The forges of the Wellhead built it to carry Dagon's banners into the Spire. Its rails still run the old route."),
    ("The Wyrm", "It perches on the burning pillars and watches the Kyn fight below. Drag it down, and it fights like one of them."),
    ("Valkynaz Garoth", "Garoth holds the Wellhead for the Prince who sent him, and has never once looked back at the door. The road ends where he stands, and goes on beneath him."),
];
