// What a record's own powers give its health, magicka and fatigue, read from what the game server holds of it: the sky
// it plays under, the pieces it wears, its sets' awake tiers and its paths. Each gift is its page's own rule
// (firmamentPowers.js, loot/lootPowers.js, sigil/sigilSetPowers.js, arcanePowers.js, martialPowers.js), so the server
// computes the rise an honest page makes and credits it (seatVitals.js). A gift behind a chance, a clock or a state the
// server does not run is counted at its most: credit pays a rise the page shows, and is never a rise of its own.
import { wornPowers, wellspringOf } from '../../src/systems/loot/lootPowers.js';
import { MENDING_KIND } from '../../src/systems/loot/titansMending.js';
import { itemRegenPct } from '../../src/systems/itemRegen.js';
import { regeneratesHealth } from '../../src/systems/loot/tradeoffs.js';
import { wornSets } from '../../src/systems/sigil/sigilSets.js';
import { awakeMartialId } from '../../src/systems/martialPowers.js';
import { MARTIAL_NUMBERS } from '../../src/systems/martialPaths.js';
import { awakePathId } from '../../src/systems/arcanePowers.js';
import { PATH_NUMBERS } from '../../src/systems/arcanePaths.js';
import { mentorScaled, mentorPowerScale } from '../../src/systems/mentorMode.js';
import { firmamentFight } from '../../src/systems/firmamentPowers.js';
import { maxFatigue, liveStat, FATIGUE_MULTIPLIER } from '../../src/systems/statMods.js';
import { spellPoints, spellPointMultiplier } from '../../src/systems/chargen.js';
import { NEEDS_TOP } from './seatBuffs.js';
import { REST_ITEM, REST_ITEM_GROUP, CANDLE_USES } from '../../src/systems/rest/restItemRows.js';
import { TONIC_FATIGUE, CANDLE_MAGICKA } from '../../src/systems/rest/restItems.js';
import { FOODS, FORAGING_GROUP } from '../../src/systems/foraging/foragingLaw.js';
import { WELKYND_STONE_TEMPLATE } from '../../src/systems/ayleidStones.js';
import { hasSpecialAbility, SPECIAL_ABILITY } from '../../src/systems/rest/rest.js';
import { DISH_STAMINA_DIVISOR } from '../../src/systems/cookItems.js';
import { willpowerRegenPct } from '../../src/systems/attributeVitals.js';
import { CLASSIC_MINUTES_PER_SECOND } from '../../src/systems/worldTick.js';
import { keepFraction } from '../../src/systems/renownLayer.js';

/** A magic round in seconds, as the page's clock runs it: a classic minute. */
export const ROUND_S = 1 / CLASSIC_MINUTES_PER_SECOND;

/**
 * Pool `P` goes on under the maximum `most`: it keeps its fraction as its page keeps it (renownLayer.js), and only
 * ever rises by it, never past the maximum, so no page that kept its count is cut.
 * @param {{ v: number, max: number }} P @param {number} most
 */
export function poolUnder(P, most) {
  P.v = Math.min(most, Math.max(P.v, keepFraction(P.v, P.max, most)));
  P.max = most;
}

/** The most the wardrobe's Long Road takes off the fatigue a minute costs, in per cent (scenes/shared.js). */
export const WARDROBE_FATIGUE_MOST = 50;

/** A round's share of a pool's maximum, in per cent: `pct`, or `low` while the pool stands under half. */
const share = (pct, low) => Object.freeze({ pct, low });

/**
 * The record's gifts to its pools, in per cent of each pool's maximum unless named otherwise:
 * - `round` each magic round (no health under Blood Price): Willpower's magicka (attributeVitals.js, every career's online), the sky's mpRegen
 *   (tenths of a per cent), the Wellspring of Artaeum, Grit's health and fatigue, Hist-Sap, Steadfast and the
 *   Regenerates Health enchantments worn, whatever light they ask for;
 * - `kill` each foe its blow fells: the sky's killMana, the wellspring lines, Soul Siphon, Death's Due, Soul Well,
 *   Soul Harvest and Tireless;
 * - `blow` each weapon blow that lands: Conduit and Azura magicka (points), the Discipline's refund, Meridia's `h`;
 * - `press` each foe a path's technique press strikes, up to `foes`: Windstrike's fatigue and Judgement's health;
 * - `cross` a blow that takes health under a line: Absolution's and Stand Firm's heal;
 * - `mend` Titan's Mending's record, or null: the server runs it on its own count (seatMending.js).
 * @param {any} sheet @param {number|null} [renown] what the sets' tiers wake by (sigilSets.js wornSets)
 */
export function poolBookOf(sheet, renown = null) {
  const powers = wornPowers(sheet);
  const first = (/** @type {string} */ kind) => powers.find((p) => p.power.kind === kind)?.power ?? null;
  // the kill's and the blow's loops on the page give each worn power of the kind its own gift
  const sum = (/** @type {string} */ kind, /** @type {string} */ key) => powers.reduce((n, p) => n + (p.power.kind === kind ? Number(p.power[key]) || 0 : 0), 0);
  const tiers = new Map();
  if (Number.isInteger(renown)) for (const st of wornSets(sheet, renown, true, { text: false })) tiers.set(st.id, st.tiers.map((t) => (t.awake ? t.values : null)));
  const tier = (/** @type {string} */ id, /** @type {number} */ i) => tiers.get(id)?.[i] ?? null;
  const martial = awakeMartialId(sheet);
  const arcane = awakePathId(sheet);
  const M = MARTIAL_NUMBERS;
  const A = PATH_NUMBERS;
  const scaled = (/** @type {number} */ n) => mentorScaled(sheet, n);
  const k = mentorPowerScale(sheet);
  const sky = firmamentFight(sheet);
  const attune = first('attune');
  const hist = first('regen');
  const skyM = (Number(sky.mpRegen) || 0) / 10;
  const willM = willpowerRegenPct(sheet);
  const healthRound = (martial === 'brawler' ? scaled(M.grit.health) : 0) + (arcane === 'warden' ? scaled(A.steadfast.pct) : 0) + itemRegenPct(sheet, sheet?.maxHealth);
  const regenerates = regeneratesHealth(sheet);
  const grit = martial === 'brawler' ? scaled(M.grit.fatigue) : 0;
  const soulWell = arcane === 'soulbinder' ? scaled(Math.max(A.soulWell.magicka, A.soulWell.trapped)) : 0;
  return {
    round: {
      m: share(skyM + willM + (attune?.pct ?? 0), skyM + willM + (attune?.low ?? attune?.pct ?? 0)),
      f: share(grit, grit),
      h: regenerates ? share(healthRound + (hist?.pct ?? 0), healthRound + (hist?.low ?? hist?.pct ?? 0)) : share(0, 0),
    },
    kill: {
      m:
        (Number(sky.killMana) || 0) +
        wellspringOf(sheet) +
        sum('siphon', 'pct') +
        (arcane === 'necromancer' ? scaled(A.deathsDue.magicka) : 0) +
        soulWell +
        (tier('wyrd', 2)?.heal ?? 0),
      f: martial === 'woodsman' ? scaled(M.tireless.fatigue) : 0,
    },
    // the Realm Defender's Azura's Prophecy and Meridia's Preservation (sigilSetPowers.js defended)
    blow: {
      m: sum('conduit', 'mana') + (Number(tier('defender', 1)?.mana) || 0),
      refund: Number(tier('panoply', 1)?.refund) || 0,
      h: Number(tier('defender', 2)?.heal) || 0,
    },
    press: {
      path: martial,
      foes: martial === 'windrunner' ? M.windstrike.foes : martial === 'vanguard' ? M.judgement.foes : 0,
      f: martial === 'windrunner' ? M.windstrike.fatigue * k : 0,
      h: martial === 'vanguard' ? M.judgement.heal * k : 0,
    },
    cross: [
      arcane === 'hierophant' && { below: A.absolution.below, heal: scaled(A.absolution.heal) },
      martial === 'juggernaut' && { below: M.standFirm.below, heal: scaled(M.standFirm.heal) },
    ].filter(Boolean),
    mend: first(MENDING_KIND),
    // the least the fatigue a minute costs is multiplied by (scenes/shared.js fatigueLossMultiplierFor): the career's
    // Athleticism at its improved share, a Tart the server does not see at its most, and the Long Road the record wears
    loss: (hasSpecialAbility(sheet?.career, SPECIAL_ABILITY.Athleticism) ? 0.8 : 1) / DISH_STAMINA_DIVISOR * (1 - Math.min(WARDROBE_FATIGUE_MOST, sum('longroad', 'fatigue')) / 100),
  };
}

/** `pct` per cent of `max`, whole points up, as the page's gift rounds its own. */
export const shareOf = (/** @type {number} */ max, /** @type {number} */ pct) => (max > 0 && pct > 0 ? Math.ceil((max * pct) / 100) : 0);

/** What `s` seconds of rounds give a pool standing at `v` of `max`, by its round `r` (poolBookOf). */
export function roundGift(/** @type {{ pct: number, low: number }|null|undefined} */ r, /** @type {number} */ v, /** @type {number} */ max, /** @type {number} */ s) {
  if (!r || !(s > 0) || !(max > 0)) return 0;
  const pct = v < max / 2 ? r.low : r.pct;
  return pct > 0 ? (s / ROUND_S) * ((max * pct) / 100) : 0;
}

/** The heal a blow that took health from `before` to `after` of `max` raises by the record's `cross` lines. */
export function crossHeal(/** @type {Array<{ below: number, heal: number }>} */ cross, /** @type {number} */ before, /** @type {number} */ after, /** @type {number} */ max) {
  let n = 0;
  for (const c of cross) if (after > 0 && after < max * c.below && before >= max * c.below) n += shareOf(max, c.heal);
  return n;
}

/** An attribute as it stands with the needs at their best: without the needs' entry, and the needs' most on it. */
const needsBest = (/** @type {any} */ sheet, /** @type {string} */ stat) => liveStat(sheet, stat, 'survival') + (NEEDS_TOP[stat] ?? 0);
/** The magicka Well rested is worth to `sheet`: its spell points at the boon's Intelligence, past those without it. */
function restedWorth(/** @type {any} */ sheet) {
  const by = spellPointMultiplier(sheet.career?.abilityFlagsAndSpellPointsBitfield ?? 0x1000);
  const wit = liveStat(sheet, 'intelligence', 'survival');
  return Math.max(0, spellPoints(wit + (NEEDS_TOP.intelligence ?? 0), by) - spellPoints(wit, by));
}

/**
 * The most of a pool the record holds (`m` magicka, `f` fatigue), or null when the server cannot tell: a sheet that is
 * no record's, or one that says nothing of it. The needs are the page's to run, and a meal or a night's rest moves
 * them while the seat sits, so the most counts them at their best: Well fed's Strength and Endurance in the fatigue,
 * Well rested's Intelligence in the magicka. A page that shows a boon it earned since the record was read is not past it.
 */
export function poolMaxOf(/** @type {any} */ seat, /** @type {'m'|'f'} */ which) {
  const sheet = seat?.sheetFrom === 'record' ? seat.sheet : null;
  if (!sheet) return null;
  const n =
    which === 'm'
      ? Number(sheet.maxMagicka) + restedWorth(sheet)
      : Math.max(maxFatigue(sheet), (needsBest(sheet, 'strength') + needsBest(sheet, 'endurance')) * FATIGUE_MULTIPLIER);
  return Number.isFinite(n) && n > 0 ? n : null;
}

/**
 * The uses of template `ti` the record holds: each piece's stack, and each candle's charges (rest/restItems.js
 * spendCharge), one charge a kneel.
 */
export function itemUsesHeld(/** @type {any} */ sheet, /** @type {number} */ ti) {
  let n = 0;
  for (const it of sheet?.items ?? []) {
    if (it?.templateIndex !== ti || (it.group !== REST_ITEM_GROUP && it.group !== FORAGING_GROUP)) continue;
    if (ti === REST_ITEM.Candle) n += Number.isInteger(it.currentCondition) && it.currentCondition > 0 ? it.currentCondition : CANDLE_USES;
    else n += Number.isInteger(it.stackCount) && it.stackCount > 0 ? it.stackCount : 1;
  }
  return n;
}

/**
 * What one use of template `ti` gives, by the page's own rule: a tonic's share of the fatigue (useTonic), a candle's
 * kneel's of the magicka (meditate), a food's fatigue, health and magicka (foraging/foragingInstall.js
 * eatForagingFood, IncreaseFatigue with the multiplier).
 */
export function itemGift(/** @type {number} */ ti, /** @type {number} */ maxM, /** @type {number} */ maxF) {
  if (ti === REST_ITEM.Tonic) return { h: 0, m: 0, f: Math.round(maxF * TONIC_FATIGUE) };
  if (ti === REST_ITEM.Candle) return { h: 0, m: Math.round(maxM * CANDLE_MAGICKA), f: 0 };
  // a Welkynd Stone fills the magicka (ayleidStones.js useWelkyndStone)
  if (ti === WELKYND_STONE_TEMPLATE) return { h: 0, m: maxM, f: 0 };
  const food = FOODS[ti];
  return food ? { h: food.health, m: food.magicka, f: food.fatigue * FATIGUE_MULTIPLIER } : { h: 0, m: 0, f: 0 };
}
