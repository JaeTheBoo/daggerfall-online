//! The Spire's client systems, their rules without their hosts: the spoils' keys, gold and words
//! (`src/systems/eliteGates/egSpoils.js`), the Athenaeum's Orrery slot and stone words (`src/systems/eliteGates/spireOrrery.js`), the holder's
//! Vestiges on its own body (`src/systems/eliteGates/spireVestiges.js`, `egHolderBlow`), the Weir Key (`src/systems/eliteGates/weirKey.js`, `src/systems/eliteGates/weirKeyRow.js`), the key
//! a dungeon elite drops (`src/systems/eliteGates/egFind.js`), and the mix's and score's numbers (`src/systems/eliteGates/egMix.js`, `src/systems/eliteGates/egScore.js`).
//!
//! The spoils' item rolls (`rollEgSpoils`, `egSpoilsList`, `egReliquaryList`, `egLordArm`), the Orrery's own draw
//! (`orreryOf`, the Super Dungeons' law) and the WebAudio hosts (`createSpireMix`, `createEgReverb`,
//! `createSpireScoreHost`) are not ported here.
//!
//! Full paths of the JS this module ports: `src/systems/eliteGates/spireOrrery.js`,
//! `src/systems/eliteGates/weirKeyRow.js`.
//!
//! Full paths of the JS this module ports (in part): `src/systems/eliteGates/spireVestiges.js`.

use crate::js::{is_safe_integer, num_str, to_int32, to_uint32, JsMath};

use super::law::eg_seed;
use super::pay::{eg_panoply_draw, eg_panoply_in, eg_pass_seed};
use super::vestige::{eg_resonance, eg_v_of, Held, EG_MOMENTUM_STEP, EG_SECOND_WIND_UNDER};

/// The spoils' gold a level.
pub const EG_SPOILS_GOLD_PER_LEVEL: f64 = 200.0;
/// The gold's growth a Redoubt.
pub const EG_SPOILS_GOLD_STEP: f64 = 0.1;
/// The gold's most growth.
pub const EG_SPOILS_GOLD_MAX: f64 = 3.0;
/// Where the spoils are kept (store, day).
pub const EG_SPOILS_KEYS: (&str, &str) = ("eg.spoils", "eg.spoilsDay");
/// The most spoils records kept.
pub const EG_SPOILS_RECORDS_MAX: usize = 12;
/// The most embers a stack holds.
pub const EG_EMBERS_MAX: f64 = 2001.0;
/// A Reliquary's panoply odds over a Redoubt's.
pub const EG_RELIQUARY_PANOPLY_X: f64 = 2.0;
/// The most Reliquaries opened at once.
pub const EG_RELIQUARIES_MAX: usize = 64;

/// The spoils spill.
pub const SPOILS_SPILLED: &str = "The Redoubt's spoils spill from the beacon.";
/// The spoils gathered.
pub const SPOILS_GATHERED: &str = "The Redoubt's spoils are in your pack.";
/// A guest's spoils.
pub const SPOILS_GUEST: &str = "Add a username to keep the Spire's spoils. Its gold is yours.";
/// Spoils recovered.
pub const SPOILS_RECOVERED: &str = "The Spire's spoils are in your pack.";

/// The spoils granted.
pub fn spoils_granted(w: &str) -> String {
    format!("Your spoils from Redoubt {w} are in your pack.")
}
/// A Redoubt taken twice this week.
pub fn spoils_gold_only(w: &str) -> String {
    format!("You already took Redoubt {w} this week. You get its gold, and each of its Reliquaries gives 20 lumen.")
}
/// Reliquaries opened.
pub fn spoils_opened(n: f64) -> String {
    if n == 1.0 {
        "Your Reliquary opens: its spoils are in your pack.".into()
    } else {
        format!("Your {} Reliquaries open: their spoils are in your pack.", num_str(n))
    }
}

/// `egSpoilsDay`: a Redoubt's spoils' day key.
pub fn eg_spoils_day(b: &str, w: &str) -> String {
    format!("eg:{b}:{w}")
}

/// `egSpoilsOf`: the breach and Redoubt a day key names.
pub fn eg_spoils_of(day: &str) -> Option<(String, f64)> {
    let rest = day.strip_prefix("eg:")?;
    let (b, w) = rest.split_once(':')?;
    let hex = b.len() == 16 && b.bytes().all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c));
    let digits = (1..=5).contains(&w.len()) && w.bytes().all(|c| c.is_ascii_digit());
    (hex && digits).then(|| (b.to_string(), w.parse::<f64>().unwrap_or(f64::NAN)))
}

/// `egSpoilsGold`: a Redoubt's gold before its roll (0.8..1.2 of it).
pub fn eg_spoils_gold(lv: f64, w: f64) -> f64 {
    EG_SPOILS_GOLD_PER_LEVEL
        * 1f64.js_max(lv)
        * EG_SPOILS_GOLD_MAX.js_min(1.0 + EG_SPOILS_GOLD_STEP * (1f64.max(f64::from(to_int32(w))) - 1.0))
}

/// `egSpoilsSeedOf`: a receipt's spoils seed (the durable record's own, else the receipt's circle seed).
pub fn eg_spoils_seed_of(c_seed: Option<f64>, d_seed: Option<f64>) -> u32 {
    match d_seed {
        Some(s) if is_safe_integer(s) && s >= 0.0 => to_uint32(s),
        _ => to_uint32(c_seed.unwrap_or(0.0)),
    }
}

/// `egReliquarySeed`.
pub fn eg_reliquary_seed(seed: f64, i: f64) -> u32 {
    eg_pass_seed(f64::from(to_uint32(seed)), 16.0 + i)
}

/// `egReliquaryPanoply`: a Reliquary holds a panoply piece.
pub fn eg_reliquary_panoply(seed: f64, w: f64, i: f64) -> bool {
    eg_panoply_draw(f64::from(to_uint32(seed)), 16.0 + i) * eg_panoply_in(w) < EG_RELIQUARY_PANOPLY_X
}

/// `egReliquaryDay`.
pub fn eg_reliquary_day(b: &str) -> String {
    format!("eg:{b}:rl")
}

/// What a breach's end receipt grants of its Reliquaries (`egReliquaryGrant` without its roll): the day key, the
/// Redoubts (whole, from 1, at most 64), the words.
#[derive(Clone, Debug, PartialEq)]
pub struct ReliquaryGrant {
    /// The day key.
    pub day: String,
    /// The Redoubts whose Reliquaries open.
    pub rl: Vec<f64>,
    /// The seed the roll takes.
    pub seed: u32,
    /// The words.
    pub text: String,
}

/// `egReliquaryGrant`: only for an end receipt (`q` "x") with a whole circle seed and a breach.
pub fn eg_reliquary_grant(
    q: Option<&str>,
    c: Option<f64>,
    b: Option<&str>,
    d_seed: Option<f64>,
    rl: &[f64],
) -> Option<ReliquaryGrant> {
    let (Some(c), Some(b)) = (c.filter(|c| is_safe_integer(*c)), b) else { return None };
    if q != Some("x") {
        return None;
    }
    let rl: Vec<f64> =
        rl.iter().copied().filter(|w| is_safe_integer(*w) && *w >= 1.0).take(EG_RELIQUARIES_MAX).collect();
    if rl.is_empty() {
        return None;
    }
    Some(ReliquaryGrant {
        day: eg_reliquary_day(b),
        seed: eg_spoils_seed_of(Some(c), d_seed),
        text: spoils_opened(rl.len() as f64),
        rl,
    })
}

/// The Orrery's salt.
pub const EG_ORRERY_SALT: f64 = 2686.0;
/// How near a stone a body stands to turn it.
pub const EG_STONE_REACH_M: f64 = 3.5;
/// The stones' count times half the hours: the Orrery's reach.
pub const EG_ORRERY_REACH: f64 = 36.0;
/// The stones, in the wire's order (`SD_STONES` names).
pub const SD_STONE_NAMES: [&str; 6] = ["Daggerfall", "Sentinel", "Wayrest", "Orsinium", "the Underking", "the Blades"];

/// `egOrreryTurns`: the Orrery's shortest way's bounds at circle `c` (min, max).
pub fn eg_orrery_turns(c: f64) -> (f64, f64) {
    let k = 0f64.js_max(((c - 1.0) / 5.0).floor().js_min((EG_ORRERY_REACH - 28.0) / 2.0));
    (16.0 + 2.0 * k, 28.0 + 2.0 * k)
}

/// The Athenaeum's Orrery slot and its bounds (`spireOrreryOf` before the Super Dungeons' `orreryOf` draws it): the
/// slot, and the shortest way's least and most turns. `None` for any other hall.
pub fn spire_orrery_slot(seed: f64, kind: Option<&str>, h: f64, c: f64) -> Option<(f64, f64, f64)> {
    if kind != Some("athenaeum") || !is_safe_integer(h) {
        return None;
    }
    let (lo, hi) = eg_orrery_turns(c);
    Some((f64::from(eg_seed(seed, EG_ORRERY_SALT + h) % 2_147_483_646 + 1), lo, hi))
}

/// `spireStoneName`: a stone's name, capitalised.
pub fn spire_stone_name(j: f64) -> String {
    let n = if j >= 0.0 && j.fract() == 0.0 { SD_STONE_NAMES.get(j as usize).copied().unwrap_or("") } else { "" };
    let mut c = n.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + c.as_str())
}

/// `spireStoneWords`: a stone and the hour it shows (1..12).
pub fn spire_stone_words(j: f64, h: f64) -> String {
    let hour = (h % 12.0 + 12.0) % 12.0;
    let shown = if hour == 0.0 || hour.is_nan() { 12.0 } else { hour };
    format!("{} - {}", spire_stone_name(j), num_str(shown))
}

/// How long Long Step holds crumbling ground.
pub const EG_LONG_STEP_S: f64 = 0.5;
/// Every so many damage spells, Spellweave makes one free.
pub const EG_WEAVE_N: u32 = 4;
/// A blow's kind (`HIT_KINDS`): melee.
pub const HIT_MELEE: f64 = 0.0;
/// A shaft.
pub const HIT_SHAFT: f64 = 1.0;
/// A spell.
pub const HIT_SPELL: f64 = 2.0;

/// `egHolderBlow`: a holder's blow grown by its Vestiges (Searing Edge, Momentum, Bloodied Fury, Overcharge).
pub fn eg_holder_blow(vs: &Held, d: f64, r: f64, stacks: f64, low: bool) -> f64 {
    let mut x = d;
    if r == HIT_MELEE {
        x += eg_v_of(vs, "searing");
    }
    x *= 1.0 + EG_MOMENTUM_STEP * stacks.js_min(eg_v_of(vs, "momentum"));
    if low {
        x *= 1.0 + eg_v_of(vs, "bloodied");
    }
    if r == HIT_SPELL {
        x *= 1.0 + eg_v_of(vs, "overcharge");
    }
    x
}

/// The holder's Vestiges on its own body (`src/systems/eliteGates/spireVestiges.js`): what it holds this breach and hall, its Second Wind
/// and Spellweave, and the news the HUD shows.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SpireHolder {
    /// Its Vestiges.
    pub vs: Vec<(f64, f64)>,
    /// The breach.
    pub b: String,
    /// The hall.
    pub h: f64,
    /// Long Step is spent on this span.
    pub ls: bool,
    wind: String,
    weave_b: String,
    woven: u32,
    /// The news since last read: "secondWind" (with the heal), "spellweave", "rallyingCry".
    pub news: Vec<(&'static str, f64)>,
}

impl SpireHolder {
    /// A holder with its Vestiges in a breach's hall.
    pub fn new(vs: Vec<(f64, f64)>, b: &str, h: f64, ls: bool) -> SpireHolder {
        SpireHolder { vs, b: b.into(), h: f64::from(to_int32(h)), ls, ..SpireHolder::default() }
    }

    fn hall(&self) -> String {
        format!("{}:{}", self.b, num_str(self.h))
    }

    /// `spireCrumbleWait`: how much longer crumbling ground holds under the holder.
    pub fn crumble_wait(&self) -> f64 {
        eg_v_of(&self.vs, "featherstep") + if self.ls { EG_LONG_STEP_S } else { 0.0 }
    }

    /// Spellbane's resistance to every element.
    pub fn resist(&self) -> f64 {
        eg_v_of(&self.vs, "spellbane")
    }

    /// Battlemage's Focus on a spell's cost.
    pub fn spell_cost(&self, sp: f64) -> f64 {
        let v = eg_v_of(&self.vs, "focus");
        if v != 0.0 && !v.is_nan() {
            sp * (1.0 - v)
        } else {
            sp
        }
    }

    /// Shieldweaver on a Shield spell the holder casts on itself.
    pub fn shield_soak(&self, self_cast: bool) -> f64 {
        if self_cast {
            1.0 + eg_v_of(&self.vs, "shieldweaver")
        } else {
            1.0
        }
    }

    /// Fleetfoot on the run.
    pub fn run_speed(&self) -> f64 {
        1.0 + eg_v_of(&self.vs, "fleetfoot")
    }

    /// Stoneskin's added health over a body's most.
    pub fn spire_hp(&self, body_max: f64) -> f64 {
        let v = eg_v_of(&self.vs, "stoneskin");
        if v != 0.0 && !v.is_nan() {
            crate::js::round(body_max * v)
        } else {
            0.0
        }
    }

    /// Second Wind: falling under 30% health, once a hall, heals the holder; the heal asked for, if it fires.
    pub fn second_wind(&mut self, max: f64, before: f64, after: f64, saved: bool) -> Option<f64> {
        let v = eg_v_of(&self.vs, "secondwind");
        if v == 0.0 || v.is_nan() || saved || !(after > 0.0) || !(max > 0.0) {
            return None;
        }
        let line = max * EG_SECOND_WIND_UNDER;
        let hall = self.hall();
        if !(before >= line && after < line) || self.wind == hall {
            return None;
        }
        self.wind = hall;
        Some(max * v)
    }

    /// The heal Second Wind gave, for the news.
    pub fn second_wind_healed(&mut self, healed: f64) {
        self.news.push(("secondWind", if healed > 0.0 { healed } else { 0.0 }));
    }

    /// `spireRallyingCry`: a door's Rallying Cry renews Second Wind; true when it was spent.
    pub fn rallying_cry(&mut self) -> bool {
        let spent = self.wind == self.hall();
        if spent {
            self.news.push(("rallyingCry", 0.0));
        }
        self.wind.clear();
        spent
    }

    fn weaves(&self) -> bool {
        eg_resonance(&self.vs).contains(&"arcana")
    }

    /// `spireWeaveReady`: the next damage spell is free.
    pub fn weave_ready(&self) -> bool {
        self.weaves() && self.weave_b == self.b && self.woven % EG_WEAVE_N == EG_WEAVE_N - 1
    }

    /// A damage spell cast: Spellweave counts it.
    pub fn weave_cast(&mut self) {
        if !self.weaves() {
            return;
        }
        if self.weave_b != self.b {
            self.weave_b = self.b.clone();
            self.woven = 0;
        }
        if self.woven % EG_WEAVE_N == EG_WEAVE_N - 1 {
            self.news.push(("spellweave", 0.0));
        }
        self.woven += 1;
    }

    /// `spireVestigeNews`: the news since the last read.
    pub fn take_news(&mut self) -> Vec<(&'static str, f64)> {
        std::mem::take(&mut self.news)
    }
}

/// The Weir Key's item template.
pub const WEIR_KEY_TEMPLATE: f64 = 575.0;
/// The Weir Key's item group.
pub const WEIR_KEY_GROUP: &str = "UselessItems2";

/// The Weir Key's law row (`WEIR_KEY_LAW_ROW`): it weighs nothing, is bound, stacks and never leaves the pack.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WeirKeyRow {
    /// Its template.
    pub index: f64,
    /// Its weight.
    pub base_weight: f64,
    /// Its hit points.
    pub hit_points: f64,
    /// Its price.
    pub base_price: f64,
    /// Its rarity.
    pub rarity: f64,
    /// Bound.
    pub bound: bool,
    /// Stacks.
    pub stackable: bool,
    /// Never leaves the pack.
    pub pack_only: bool,
}

/// `WEIR_KEY_LAW_ROW`.
pub const WEIR_KEY_LAW_ROW: WeirKeyRow = WeirKeyRow {
    index: WEIR_KEY_TEMPLATE,
    base_weight: 0.0,
    hit_points: 1000.0,
    base_price: 500.0,
    rarity: 20.0,
    bound: true,
    stackable: true,
    pack_only: true,
};

/// An item as the Weir Key's rules read it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KeyItem {
    /// Its template.
    pub template_index: f64,
    /// Its group.
    pub group: String,
    /// Its stack (1 when it has none).
    pub stack_count: Option<f64>,
}

/// `isWeirKey`.
pub fn is_weir_key(it: &KeyItem) -> bool {
    it.template_index == WEIR_KEY_TEMPLATE && it.group == WEIR_KEY_GROUP
}

fn stack(it: &KeyItem) -> f64 {
    1f64.js_max(it.stack_count.unwrap_or(1.0))
}

/// `weirKeysHeld`: the keys in a list.
pub fn weir_keys_held(items: &[KeyItem]) -> f64 {
    items.iter().filter(|i| is_weir_key(i)).map(stack).fold(0.0, |a, b| a + b)
}

/// `weirKeys(n)`'s stack: at least one.
pub fn weir_keys_stack(n: f64) -> f64 {
    let t = if n.is_nan() || n == 0.0 { 1.0 } else { n.trunc() };
    1f64.js_max(t)
}

/// `restackWeirKeys`: the pack's keys made one stack of what the relay says the player holds (less the faces lying on
/// bodies); false when the pack already matches or `n` is not a whole count.
pub fn restack_weir_keys(items: &mut Vec<KeyItem>, n: f64, lying: f64) -> bool {
    if !is_safe_integer(n) || n < 0.0 {
        return false;
    }
    let want = 0f64.js_max(n - lying);
    let held: Vec<usize> = items.iter().enumerate().filter(|(_, i)| is_weir_key(i)).map(|(i, _)| i).collect();
    if held.len() == usize::from(want > 0.0) && (want == 0.0 || items[held[0]].stack_count.unwrap_or(1.0) == want) {
        return false;
    }
    items.retain(|i| !is_weir_key(i));
    if want > 0.0 {
        items.push(KeyItem {
            template_index: WEIR_KEY_TEMPLATE,
            group: WEIR_KEY_GROUP.into(),
            stack_count: Some(weir_keys_stack(want)),
        });
    }
    true
}

/// `foldStrayWeirKeys`: takes every key out of the lists and returns how many there were.
pub fn fold_stray_weir_keys(lists: &mut [Vec<KeyItem>]) -> f64 {
    let mut n = 0.0;
    for list in lists.iter_mut() {
        n += weir_keys_held(list);
        list.retain(|i| !is_weir_key(i));
    }
    n
}

/// The key a dungeon elite drops.
pub const EG_FIND_FOUND: &str = "A Weir Key falls from the body.";
/// The tiers of dungeon whose elites drop keys.
pub const DUNGEON_TIERS: [&str; 3] = ["regular", "elite", "super"];

/// `egFindAsks`: online, an elite, in a dungeon of a tier.
pub fn eg_find_asks(elite: bool, tier: Option<&str>, online: bool) -> bool {
    online && elite && tier.is_some_and(|t| DUNGEON_TIERS.contains(&t))
}

/// `dungeonTier`: a location's dungeon tier.
pub fn dungeon_tier(has_dungeon: bool, super_tier: bool, elite: bool) -> Option<&'static str> {
    if !has_dungeon {
        None
    } else if super_tier {
        Some("super")
    } else if elite {
        Some("elite")
    } else {
        Some("regular")
    }
}

/// The Spire's mix (`EG_MIX`): the duck, its time, the gap between adds' stings, barks a kind, a peer's level, the
/// Watchfire's pitch.
pub const EG_MIX_DUCK_DB: f64 = 6.0;
/// The duck's time.
pub const EG_MIX_DUCK_MS: f64 = 300.0;
/// The gap between adds' stings.
pub const EG_MIX_ADD_GAP_MS: f64 = 1500.0;
/// The barks a kind keeps.
pub const EG_MIX_BARKS_PER_KIND: usize = 4;
/// A peer's level.
pub const EG_MIX_PEER_DB: f64 = -4.0;
/// Watchfire's pitch.
pub const EG_MIX_WATCHFIRE_PITCH: f64 = 1.4;
/// The cues never culled.
pub const EG_CRITICAL: [&str; 4] = ["sting", "windup", "release", "check"];

/// `egDbGain`.
pub fn eg_db_gain(db: f64) -> f64 {
    10f64.powf(db / 20.0)
}

/// `egStingWanted`: a lord's and a check's always; an add's once a gap.
pub fn eg_sting_wanted(kind: &str, now: f64, last_add_at: f64) -> bool {
    kind == "lord" || kind == "check" || (kind == "add" && now - last_add_at >= EG_MIX_ADD_GAP_MS)
}

/// How long the end's music plays.
pub const SPIRE_END_MS: f64 = 36_000.0;
/// The count's warning.
pub const SPIRE_COUNT_WARN_MS: f64 = 120_000.0;
/// The wake's music.
pub const SPIRE_WAKE_MS: f64 = 3400.0;

/// `EG_SCORE_BAND_MOTIFS`: each band's motif, notes and beats.
pub const EG_SCORE_BAND_MOTIFS: [&[(&str, f64)]; 4] = [
    &[("E4", 0.5), ("E4", 0.5), ("B4", 1.0), ("G4", 1.0), ("F4", 1.0)],
    &[("B4", 1.0), ("A4", 1.0), ("G4", 1.0), ("F4", 1.0)],
    &[("E5", 1.5), ("F5", 0.5), ("E5", 1.0), ("B4", 1.0)],
    &[("E3", 0.5), ("E3", 0.5), ("F3", 1.0), ("E3", 0.5), ("E3", 0.5), ("B2", 1.0)],
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn second_wind_once_a_hall_and_weave_every_fourth() {
        let mut h = SpireHolder::new(vec![(2.0, 2.0), (15.0, 1.0), (16.0, 1.0), (19.0, 1.0)], "ab", 3.0, false);
        assert_eq!(h.second_wind(100.0, 40.0, 20.0, false), Some(25.0));
        assert_eq!(h.second_wind(100.0, 40.0, 20.0, false), None);
        assert!(h.rallying_cry());
        assert_eq!(h.second_wind(100.0, 40.0, 20.0, false), Some(25.0));
        for _ in 0..3 {
            h.weave_cast();
        }
        assert!(h.weave_ready());
        h.weave_cast();
        assert!(!h.weave_ready());
        assert_eq!(h.take_news(), vec![("rallyingCry", 0.0), ("spellweave", 0.0)]);
    }
}
