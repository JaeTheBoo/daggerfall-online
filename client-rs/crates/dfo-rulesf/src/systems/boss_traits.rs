//! A hard foe's own rules: `src/systems/bossTraits.js` - the traits' numbers, the clock (tickBossClock), the mask's
//! reader (bossTraitsMost, bossTraitsOfMask), giving traits (giveBossTraits, standBossWard), the ward (bossWardNow,
//! bossWardShare), the striker's half (bossStrike) and the owner's (bossTake), the wrath (bossWrathDue,
//! bossTraitsTick, markBossWrath), the words and rules (BOSS_TRAIT_WORDS, BOSS_TRAIT_RULES, bossTraitWords,
//! bossTraitRules, bossTraitsTaught and the said lines), the doors (bossStrikeAt, bossTakeAt), eliteTraits and the
//! relay bosses' traits (relayBossTraits, bossTraitsMetLine).
//!
//! Already ported elsewhere: BOSS_TRAITS, rollBossTraits and bossTraitMask in dfo-trades `hunt::mark` (used here).
//! The foe title format's registration (src/systems/foeTitle.js) is wiring. A page-hosted foe's ward, curb and wrath are decided
//! by its owner's page, and the striker's resistances and thorns by the striker's (CLIENT-DECIDES).

use dfo_items::rri::Rri;
use dfo_motor::jsmath;
use dfo_trades::hunt::mark::{roll_boss_traits, BOSS_TRAITS};
use serde_json::Value;

/// `ELEMENT_TRAITS`: the resistance each spell element answers (fire, frost, poison, shock, magic).
pub const ELEMENT_TRAITS: [&str; 5] = ["flameproof", "frostproof", "venomproof", "stormproof", "spellproof"];
/// `WARD_SHARE`, `WARD_REGROW_S`, `WARD_REFILL_S`.
pub const WARD_SHARE: f64 = 0.3;
pub const WARD_REGROW_S: f64 = 10.0;
pub const WARD_REFILL_S: f64 = 4.0;
/// `RESIST_SHARE`: what a resisted spell lands.
pub const RESIST_SHARE: f64 = 0.25;
/// `WEAPON_RESIST_SHARE`: what a resisted weapon lands.
pub const WEAPON_RESIST_SHARE: f64 = 0.5;
/// `CURB_SHARE`: the most of its maximum health one blow takes from a curbing foe.
pub const CURB_SHARE: f64 = 0.05;
/// `WRATH_AFTER_S`, `WRATH_X`, `WRATH_COOL_S`.
pub const WRATH_AFTER_S: f64 = 75.0;
pub const WRATH_X: f64 = 1.6;
pub const WRATH_COOL_S: f64 = 30.0;
/// `THORN_SHARE`.
pub const THORN_SHARE: f64 = 0.2;
/// `BOSS_TRAIT_MASK_MAX`.
pub const BOSS_TRAIT_MASK_MAX: i64 = (1 << BOSS_TRAITS.len()) - 1;
const EXCLUSIVE: [[&str; 2]; 1] = [["bladeturning", "stoneskin"]];
/// `RELAY_BOSS_TRAITS`, `RELAY_BOSS_BLOW_TRAITS`.
pub const RELAY_BOSS_TRAITS: [&str; 8] =
    ["flameproof", "frostproof", "venomproof", "stormproof", "spellproof", "bladeturning", "stoneskin", "thorned"];
pub const RELAY_BOSS_BLOW_TRAITS: [&str; 3] = ["bladeturning", "stoneskin", "thorned"];

/// The traits' clock (`tickBossClock`, `bossClockS`): game seconds, held by a pause, a second at most a tick.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BossClock {
    s: f64,
    at: Option<f64>,
}

impl BossClock {
    /// `tickBossClock(nowMs, paused)`.
    pub fn tick(&mut self, now_ms: f64, paused: bool) -> f64 {
        if let (Some(at), false) = (self.at, paused) {
            self.s += jsmath::max(0.0, jsmath::min(1.0, (now_ms - at) / 1000.0));
        }
        self.at = Some(now_ms);
        self.s
    }

    /// `bossClockS()`.
    pub fn s(&self) -> f64 {
        self.s
    }
}

/// `BOSS_TRAITS_MOST` through `bossTraitsMost(leader, colossus)`: an elite's one, a leader's two, the Colossus's three.
pub fn boss_traits_most(leader: bool, colossus: bool) -> usize {
    if !leader {
        1
    } else if colossus {
        3
    } else {
        2
    }
}

/// `bossTraitsOfMask(mask, most)`: the traits a mask holds, at most `most`, the later of an exclusive pair dropped.
pub fn boss_traits_of_mask(mask: f64, most: Option<usize>) -> Vec<&'static str> {
    if !(mask.is_finite() && mask.fract() == 0.0) || mask <= 0.0 {
        return Vec::new();
    }
    let m = dfo_js::to_int32(mask);
    let most = most.unwrap_or(usize::MAX);
    let mut out: Vec<&'static str> = Vec::new();
    for (i, id) in BOSS_TRAITS.iter().enumerate() {
        if m & (1 << i) == 0 || out.len() >= most {
            continue;
        }
        if EXCLUSIVE.iter().any(|p| p.contains(id) && p.iter().any(|o| o != id && out.contains(o))) {
            continue;
        }
        out.push(id);
    }
    out
}

/// A ward as it was last touched: the share standing and when.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ward {
    pub f: f64,
    pub at: f64,
}

/// What the traits read and write of a foe's entity.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BossFoe {
    pub boss_traits: Vec<&'static str>,
    pub boss_title: String,
    pub boss_ward: Option<Ward>,
    /// The ward's share its owner last streamed (a puppet's), 0..1.
    pub boss_ward_shown: Option<f64>,
    pub max_health: f64,
    pub boss_fought_s: Option<f64>,
    pub boss_wrath_from: Option<f64>,
    pub boss_wrath: bool,
    pub damage_scale: Option<f64>,
}

impl BossFoe {
    /// `hasBossTrait(entity, id)`.
    pub fn has(&self, id: &str) -> bool {
        self.boss_traits.contains(&id)
    }

    /// `entity.maxHealth || 1`.
    fn max_health_or_1(&self) -> f64 {
        if self.max_health != 0.0 && !self.max_health.is_nan() {
            self.max_health
        } else {
            1.0
        }
    }
}

/// `giveBossTraits(entity, traits, { own })`: traits in BOSS_TRAITS order, the title's word; `own` stands the ward
/// at the clock. A foe that already has traits keeps them.
pub fn give_boss_traits(e: &mut BossFoe, traits: &[&str], own: bool, clock_s: f64) -> bool {
    if traits.is_empty() || !e.boss_traits.is_empty() {
        return false;
    }
    e.boss_traits = BOSS_TRAITS.iter().copied().filter(|id| traits.contains(id)).collect();
    e.boss_title = e.boss_traits.first().map_or("", |id| trait_word(id)).into();
    if own {
        stand_boss_ward(e, clock_s);
    }
    !e.boss_traits.is_empty()
}

/// `standBossWard(entity, nowS)`: a warded foe's ward stood (whole, or at its last streamed share regrowing from now).
pub fn stand_boss_ward(e: &mut BossFoe, now_s: f64) -> bool {
    if e.boss_ward.is_some() || !e.has("warded") {
        return false;
    }
    let shown = e.boss_ward_shown.filter(|v| v.is_finite()).map_or(1.0, |v| jsmath::max(0.0, jsmath::min(1.0, v)));
    e.boss_ward = Some(Ward { f: shown, at: if shown < 1.0 { now_s } else { f64::NEG_INFINITY } });
    true
}

fn ward_max(e: &BossFoe) -> f64 {
    jsmath::max(1.0, dfo_js::round(e.max_health_or_1() * WARD_SHARE))
}

/// `bossWardNow(entity, nowS)`: (now, max) of the ward grown back since its last blow; a puppet's as last said.
pub fn boss_ward_now(e: &BossFoe, now_s: f64) -> Option<(f64, f64)> {
    let max = ward_max(e);
    let Some(w) = e.boss_ward else {
        return match e.boss_ward_shown.filter(|v| v.is_finite()) {
            Some(shown) if e.has("warded") => Some((max * shown, max)),
            _ => None,
        };
    };
    let since = now_s - w.at - WARD_REGROW_S;
    let f = if since > 0.0 { jsmath::min(1.0, w.f + since / WARD_REFILL_S) } else { w.f };
    Some((max * f, max))
}

/// `bossWardShare(entity, nowS)`: the ward's share standing, 0-100; 0 for none.
pub fn boss_ward_share(e: &BossFoe, now_s: f64) -> f64 {
    boss_ward_now(e, now_s).map_or(0.0, |(now, max)| {
        jsmath::max(0.0, jsmath::min(100.0, dfo_js::round(100.0 * now / jsmath::max(1.0, max))))
    })
}

/// A blow's kind as the doors name it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlowKind<'a> {
    Melee,
    Arrow,
    /// A spell, with its element's index (fire, frost, poison, shock, magic) when it has a whole one.
    Spell(Option<i64>),
    /// Any other kind (as the JS's string).
    Other(&'a str),
}

fn blunt_weapon(weapon: &Value, rri: &Rri) -> bool {
    dfo_items::weapons::weapon_skill_used(weapon.get("templateIndex").and_then(Value::as_f64), rri)
        == Some(dfo_sheet::skills::id::BLUNT_WEAPON as i64)
}

/// A blunt blow: a melee blow with no weapon, hand wraps (a fist) or a blunt weapon.
fn blunt_blow(kind: BlowKind, weapon: Option<&Value>, rri: &Rri) -> bool {
    kind == BlowKind::Melee && weapon.is_none_or(|w| dfo_sysa::hand_wraps::is_hand_wraps(w) || blunt_weapon(w, rri))
}

/// A blade's blow (any weapon but a blunt one or wraps) or an arrow's.
fn blade_blow(kind: BlowKind, weapon: Option<&Value>, rri: &Rri) -> bool {
    kind == BlowKind::Arrow
        || (kind == BlowKind::Melee
            && weapon.is_some_and(|w| !dfo_sysa::hand_wraps::is_hand_wraps(w) && !blunt_weapon(w, rri)))
}

/// `bossStrike(entity, damage, { kind, weapon, element, whole })`: (damage landed, thorns back). `weapon` is the item
/// (None for none); `rri` the Roleplay & Realism switches weaponSkillUsed reads.
pub fn boss_strike(
    traits: &[&str],
    damage: f64,
    kind: BlowKind,
    weapon: Option<&Value>,
    whole: bool,
    rri: &Rri,
) -> (f64, f64) {
    if traits.is_empty() || whole || damage.is_nan() || damage <= 0.0 {
        return (damage, 0.0);
    }
    let mut d = damage;
    if let BlowKind::Spell(Some(el)) = kind {
        if usize::try_from(el).ok().and_then(|i| ELEMENT_TRAITS.get(i)).is_some_and(|t| traits.contains(t)) {
            d *= RESIST_SHARE;
        }
    }
    if traits.contains(&"bladeturning") && blade_blow(kind, weapon, rri) {
        d *= WEAPON_RESIST_SHARE;
    }
    if traits.contains(&"stoneskin") && blunt_blow(kind, weapon, rri) {
        d *= WEAPON_RESIST_SHARE;
    }
    let landed = if d < damage { jsmath::max(1.0, dfo_js::round(d)) } else { damage };
    let thorns = if traits.contains(&"thorned") && matches!(kind, BlowKind::Melee | BlowKind::Arrow) {
        jsmath::max(1.0, dfo_js::round(landed * THORN_SHARE))
    } else {
        0.0
    };
    (landed, thorns)
}

/// What a blow does on the owner's side (`bossTake`'s answer).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Take {
    pub damage: f64,
    pub ward: f64,
    pub broke: bool,
}

/// `bossTake(entity, damage, { whole, nowS, blow, mine })`: the curb, then the ward; a player's blow keeps the fight
/// alive and starts the wrath's clock.
pub fn boss_take(e: &mut BossFoe, damage: f64, whole: bool, now_s: f64, blow: bool, mine: bool) -> Take {
    if e.boss_traits.is_empty() || whole || !blow || damage.is_nan() || damage <= 0.0 {
        return Take { damage, ward: 0.0, broke: false };
    }
    let mut d = damage;
    if e.has("curbing") {
        d = jsmath::min(d, jsmath::max(1.0, dfo_js::round(e.max_health_or_1() * CURB_SHARE)));
    }
    if mine {
        boss_traits_tick(e, now_s);
        e.boss_fought_s = Some(now_s);
        if e.has("wrathful") && e.boss_wrath_from.is_none() {
            e.boss_wrath_from = Some(now_s);
        }
    }
    let (mut ward, mut broke) = (0.0, false);
    if let (Some((now, max)), true) = (boss_ward_now(e, now_s), e.boss_ward.is_some()) {
        ward = jsmath::min(now, d);
        let f = if max > 0.0 { (now - ward) / max } else { 0.0 };
        e.boss_ward = Some(Ward { f, at: now_s });
        broke = now > 0.0 && f <= 0.0;
        d -= ward;
    }
    Take { damage: d, ward, broke }
}

/// `bossWrathDue(entity, nowS)`: a wrathful foe whose fight began WRATH_AFTER_S ago turns, once.
pub fn boss_wrath_due(e: &mut BossFoe, now_s: f64) -> bool {
    let Some(from) = e.boss_wrath_from.filter(|_| !e.boss_wrath && e.has("wrathful")) else {
        return false;
    };
    if now_s - from < WRATH_AFTER_S {
        return false;
    }
    mark_boss_wrath(e)
}

/// `bossTraitsTick(entity, nowS)`: a fight unstruck for WRATH_COOL_S is over; a wrath come due turns. True on the
/// tick it turns ('wrath').
pub fn boss_traits_tick(e: &mut BossFoe, now_s: f64) -> bool {
    let Some(from) = e.boss_wrath_from.filter(|_| !e.boss_wrath) else {
        return false;
    };
    if now_s - e.boss_fought_s.unwrap_or(from) > WRATH_COOL_S {
        e.boss_wrath_from = None;
        return false;
    }
    boss_wrath_due(e, now_s)
}

/// `markBossWrath(entity)`: its blows WRATH_X as hard, once.
pub fn mark_boss_wrath(e: &mut BossFoe) -> bool {
    if e.boss_wrath {
        return false;
    }
    e.boss_wrath = true;
    let prior = e.damage_scale.filter(|v| v.is_finite() && *v > 0.0).unwrap_or(1.0);
    e.damage_scale = Some(prior * WRATH_X);
    true
}

/// `BOSS_TRAIT_WORDS[id]`: a trait's word as a title wears it; an unknown id is itself.
pub fn trait_word(id: &str) -> &str {
    match id {
        "warded" => "Warded",
        "flameproof" => "Flameproof",
        "frostproof" => "Frostproof",
        "venomproof" => "Venomproof",
        "stormproof" => "Stormproof",
        "spellproof" => "Spellproof",
        "bladeturning" => "Blade-turning",
        "stoneskin" => "Stoneskinned",
        "curbing" => "Curbing",
        "wrathful" => "Wrathful",
        "thorned" => "Thorned",
        other => other,
    }
}

/// `BOSS_TRAIT_RULES[id]`: a trait's rule as its tip says it; empty for an unknown id.
pub fn trait_rule(id: &str) -> &'static str {
    match id {
        "warded" => "A ward takes every blow first. It grows back if you stop hitting it.",
        "flameproof" => "Fire spells do a quarter of their damage.",
        "frostproof" => "Frost spells do a quarter of their damage.",
        "venomproof" => "Poison spells do a quarter of their damage.",
        "stormproof" => "Shock spells do a quarter of their damage.",
        "spellproof" => "Magic spells do a quarter of their damage.",
        "bladeturning" => "Blades and arrows do half damage. Blunt weapons and fists do full.",
        "stoneskin" => "Blunt weapons and fists do half damage. Blades do full.",
        "curbing" => "No single blow takes more than 5% of its health.",
        "wrathful" => "It hits much harder once the fight has gone on for 75 seconds.",
        "thorned" => "Some of every weapon blow that lands comes back at you.",
        _ => "",
    }
}

/// The title a traited foe wears (`bossTraits.title`): its first trait's word, then its name.
pub fn trait_title(word: &str, name: &str) -> String {
    format!("{word} {name}")
}

/// `bossTraitWords(entity)`.
pub fn boss_trait_words(traits: &[&str]) -> Vec<String> {
    traits.iter().map(|id| trait_word(id).to_string()).collect()
}

/// `bossTraitRules(entity)`: the rules, empty ones dropped.
pub fn boss_trait_rules(traits: &[&str]) -> Vec<&'static str> {
    traits.iter().map(|id| trait_rule(id)).filter(|r| !r.is_empty()).collect()
}

/// The traits this session has taught (`bossTraitsTaught`): each trait's rule said once.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Taught(Vec<String>);

impl Taught {
    /// `bossTraitsTaught(entity)`: the lines not said yet ("Warded: A ward takes ...").
    pub fn teach(&mut self, traits: &[&str]) -> Vec<String> {
        let mut out = Vec::new();
        for id in traits {
            if self.0.iter().any(|t| t == id) {
                continue;
            }
            self.0.push(id.to_string());
            out.push(format!("{}: {}", trait_word(id), trait_rule(id)));
        }
        out
    }
}

/// `bossWardBrokeLine(name)`.
pub fn boss_ward_broke_line(name: &str) -> String {
    format!("The ward on {name} breaks!")
}

/// `bossWrathLine(name)`.
pub fn boss_wrath_line(name: &str) -> String {
    format!("{name} flies into a rage!")
}

/// `bossStrikeAt(...)`: the striker's door - the blow resisted, its thorns handed to `thorns`.
pub fn boss_strike_at(
    traits: &[&str],
    damage: f64,
    kind: BlowKind,
    weapon: Option<&Value>,
    whole: bool,
    rri: &Rri,
    thorns: &mut dyn FnMut(f64),
) -> f64 {
    let (d, t) = boss_strike(traits, damage, kind, weapon, whole, rri);
    if t > 0.0 {
        thorns(t);
    }
    d
}

/// `bossTakeAt(...)`: the owner's door - curbed and warded, the ward's break and the wrath said in the foe's name.
#[allow(clippy::too_many_arguments)]
pub fn boss_take_at(
    e: &mut BossFoe,
    damage: f64,
    whole: bool,
    now_s: f64,
    say: &mut dyn FnMut(String),
    name_of: &dyn Fn() -> String,
    blow: bool,
    mine: bool,
) -> f64 {
    if e.boss_traits.is_empty() {
        return damage;
    }
    let tk = boss_take(e, damage, whole, now_s, blow, mine);
    if tk.broke {
        say(boss_ward_broke_line(&name_of()));
    }
    if boss_wrath_due(e, now_s) {
        say(boss_wrath_line(&name_of()));
    }
    tk.damage
}

/// `eliteTraits(entity, seed)`: an elite's one trait off `roll` (the host's die: eliteRng(seed) where every client
/// draws alike, else its own).
pub fn elite_traits(e: &mut BossFoe, roll: &mut impl FnMut() -> f64, clock_s: f64) -> bool {
    let t = roll_boss_traits(1, roll);
    give_boss_traits(e, &t, true, clock_s)
}

/// `relayBossTraits(name, kind)`: a relay boss's element proof and blow answer, off a stream seeded by its name and
/// kind.
pub fn relay_boss_traits(name: &str, kind: &str) -> [&'static str; 2] {
    let mut r = dfo_events::elite::foes::elite_rng(dfo_events::elite::foes::elite_hash(&["relay-boss", name, kind]));
    let mut pick = |l: &[&'static str]| l[(l.len() - 1).min((r() * l.len() as f64).floor() as usize)];
    [pick(&ELEMENT_TRAITS), pick(&RELAY_BOSS_BLOW_TRAITS)]
}

/// `bossTraitsMetLine(name, words)`.
pub fn boss_traits_met_line(name: &str, words: &[String]) -> String {
    format!("{name}: {}.", words.join(", "))
}
