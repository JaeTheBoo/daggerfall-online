//! src/scenes/hostCombat.js, the weapon and kit laws: the swing's skill (`attackSkillOf`, `isBowWeapon`), a foe's bow
//! (`hasBowAttack`), the swing's tallies (`tallySwingSkills`, `backstabChanceOf`), the area going hostile
//! (`makeEnemiesHostile`), the aimed shot's loose (`takeAimedShot`, `aimedDirection`, `aimedArrowMeta`,
//! `aimedBlowInfo`), a plain foe's keep (`plainFoeLootKeep`) and the wild zone's gold (`wildLootAfter`).
//!
//! The swing's fatigue charge (`SWING_FATIGUE_COST`) is dfo-combat's (`technique::runner`), re-exported here.

use dfo_actors::ai::tells::blow;
use dfo_items::rri::Rri;
use dfo_items::weapons::{weapon_skill_used, SKILL_ARCHERY, SKILL_HAND_TO_HAND};
use dfo_motor::jsmath;
use dfo_rulesd::ai::enemy_motor::EnemyAi;
use dfo_rulesd::ai::tactics_brain::BlowShot;
use dfo_sheet::skills::id as sk;

pub use dfo_combat::technique::runner::SWING_FATIGUE_COST;
/// `SWING_WEAPON_FATIGUE_LOSS` (WeaponManager.cs:72): DFU's fatigue a swing spends.
pub const SWING_WEAPON_FATIGUE_LOSS: f64 = 11.0;

/// `attackSkillOf(weapon)`: the weapon template's skill, or Hand-to-Hand with none. `template` is the held item's
/// `templateIndex` (`None` for a bare hand or an item without one).
pub fn attack_skill_of(template: Option<f64>, rri: &Rri) -> i64 {
    weapon_skill_used(template, rri).unwrap_or(SKILL_HAND_TO_HAND)
}

/// `isBowWeapon(weapon)`: its skill is Archery.
pub fn is_bow_weapon(template: Option<f64>, rri: &Rri) -> bool {
    attack_skill_of(template, rri) == SKILL_ARCHERY
}

/// `hasBowAttack(basics)` (EnemyMotor.cs:131-137): RangedAttack1 and no magic, or both ranged flags.
pub fn has_bow_attack(ranged1: bool, casts_magic: bool, ranged2: bool) -> bool {
    ranged1 && (!casts_magic || ranged2)
}

/// One player's carry of off-hand swings (`_swingTallyCarry`): a blow under weight 1 tallies once its weights add
/// to a whole swing.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SwingTally {
    owed: f64,
}

impl SwingTally {
    /// `tallySwingSkills(player, weapon, weight)`: whether this swing tallies one use of the weapon's skill
    /// ([`attack_skill_of`]) and one of Critical Strike.
    pub fn tally(&mut self, weight: f64) -> bool {
        let w = if weight.is_finite() { jsmath::max(0.0, jsmath::min(1.0, weight)) } else { 1.0 };
        if w < 1.0 {
            let owed = self.owed + w;
            self.owed = if owed >= 1.0 - 1e-9 { jsmath::max(0.0, owed - 1.0) } else { owed };
            if owed < 1.0 - 1e-9 {
                return false;
            }
        }
        true
    }
}

/// The skill Critical Strike, tallied with every swing [`SwingTally::tally`] passes.
pub const CRITICAL_STRIKE: i64 = sk::CRITICAL_STRIKE as i64;
/// The skill Backstabbing.
pub const BACKSTABBING: i64 = sk::BACKSTABBING as i64;

/// `backstabChanceOf(player, isEnemyFacingAwayFromPlayer, foe)` (FormulaHelper.cs:975-990): the chance (the player's
/// live Backstabbing `backstab_value`) and whether one Backstabbing use is tallied. A foe facing me, or a Watchful
/// revenant, gives none and tallies none.
pub fn backstab_chance_of(facing_away: bool, watchful: bool, backstab_value: f64) -> (f64, bool) {
    if !(facing_away && !watchful) {
        return (0.0, false);
    }
    (backstab_value, true)
}

/// `makeEnemiesHostile(foes)` (GameManager.cs:790-806): every live foe with a motor goes hostile; answers how many were
/// not. Each item is a foe's `dead` and its motor (`None`: its AI has not landed yet).
pub fn make_enemies_hostile<'a>(foes: impl IntoIterator<Item = (bool, Option<&'a mut EnemyAi>)>) -> u32 {
    let mut flipped = 0;
    for (dead, ai) in foes {
        let Some(ai) = ai.filter(|_| !dead) else { continue };
        if !ai.is_hostile {
            flipped += 1;
        }
        ai.is_hostile = true;
    }
    flipped
}

/// `takeAimedShot(ai)`: the aimed shot the brain landed on this archer, spent by the loose (`None`: a plain shot).
pub fn take_aimed_shot(ai: &mut EnemyAi) -> Option<BlowShot> {
    let shot = ai.io.blow_shot.filter(|s| s.fired)?;
    ai.io.blow_shot = None;
    Some(shot)
}

/// `aimedDirection(dir, shot)`: the arrow's aim turned onto the shot's locked bearing, its pitch kept. `yaw` is the
/// shot's (`None`: a plain shot, the aim unchanged).
pub fn aimed_direction(dir: [f64; 3], yaw: Option<f64>) -> [f64; 3] {
    let Some(yaw) = yaw.filter(|y| y.is_finite()) else { return dir };
    let h = jsmath::hypot2(dir[0], dir[2]);
    [jsmath::sin(yaw) * h, dir[1], jsmath::cos(yaw) * h]
}

/// `aimedArrowMeta(shot)`: an aimed shot's arrow flies `BLOW.aimed.speed` as fast (`None`: a plain arrow).
pub fn aimed_arrow_meta(aimed: bool) -> Option<f64> {
    aimed.then(|| blow("aimed").map_or(1.0, |s| s.speed))
}

/// `aimedBlowInfo(m)`: an arrow that struck the player tells the formulas it was aimed.
pub fn aimed_blow_info(aimed: bool) -> bool {
    aimed
}

/// `PLAIN_FOE_LOOT_KEEP_BEFORE`, PLAIN-LOOT's half.
pub const PLAIN_FOE_LOOT_KEEP_BEFORE: f64 = 0.5;
/// `PLAIN_FOE_LOOT_KEEP`, LOOT-EASE's three in four.
pub const PLAIN_FOE_LOOT_KEEP: f64 = 0.75;

/// `plainFoeLootKeep(quarters)`: the share of its pieces a plain foe keeps at `quarters` of LOOT-EASE's buff.
pub fn plain_foe_loot_keep(quarters: f64) -> f64 {
    dfo_travel::rest_items::loot_eased(PLAIN_FOE_LOOT_KEEP_BEFORE, PLAIN_FOE_LOOT_KEEP, quarters)
}

/// `wildLootAfter(entity)`: a wild foe's gold stacks at its ring's multiplier `m` (`wildFoeLoot`). Each item is
/// `(is gold, stackCount)`; the stacks are written in place.
pub fn wild_loot_after(m: f64, items: &mut [(bool, Option<f64>)]) {
    if m == 1.0 {
        return;
    }
    for (gold, stack) in items.iter_mut() {
        if *gold {
            let s = jsmath::max(1.0, stack.unwrap_or(1.0));
            *stack = Some(jsmath::max(1.0, dfo_js::round(s * m)));
        }
    }
}

/// What a first meeting's tongue did (`tryLanguagePacification`'s answer).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pacify {
    pub pacified: bool,
    /// The language skill rolled.
    pub lang: f64,
    /// The server took the meeting (systems/tongueDoor.js): its roll is shown when it comes.
    pub served: bool,
    /// The uses of `lang` tallied (`tongueUses`): 3 talked down, 1 a failed monster tongue, 0 a failed Etiquette or
    /// Streetwise.
    pub tally: u32,
}

/// `tryLanguagePacification(ai, entity, mobileType, playerEntity, opts)` (EnemySenses.cs:504-527): on a foe's first
/// sight of me (`ai.justEncountered`, consumed whatever happens) its language skill is rolled. A quest foe, a foe
/// immune to it (`pacifyImmune`) or one with no tongue (`lang` -1, `enemyLanguageSkill`) is not. `served` is
/// `tongueServed(ai, lang, shown)`, asked only for a foe with a tongue; `roll` is `calculateEnemyPacification` with the
/// live Comprehend Languages chance. A foe talked down stands down (`isHostile` false); the host says
/// `calmLine(mobileType, lang)` and tallies `tally` uses of `lang`.
pub fn try_language_pacification(
    ai: &mut EnemyAi,
    is_quest_foe: bool,
    pacify_immune: bool,
    lang: impl FnOnce() -> f64,
    served: impl FnOnce(f64) -> bool,
    roll: impl FnOnce(f64) -> bool,
) -> Option<Pacify> {
    if !ai.just_encountered {
        return None;
    }
    ai.just_encountered = false;
    if is_quest_foe || pacify_immune {
        return None;
    }
    let lang = lang();
    if lang == -1.0 {
        return None;
    }
    if served(lang) {
        return Some(Pacify { pacified: false, lang, served: true, tally: 0 });
    }
    let pacified = roll(lang);
    if pacified {
        ai.is_hostile = false;
    }
    Some(Pacify { pacified, lang, served: false, tally: dfo_sysb::sw::skill_uses::tongue_uses(pacified, lang) })
}
