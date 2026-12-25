// @ts-check
// The swing watch: how soon each seat's melee blows come, held against the fastest its own character can swing. The
// time is the page's own law (src/characters/weaponStates.js) on the seat's sheet and the weapon the blow named. What
// quickens the page before the sheet can show it is laid over the sheet: a path's window, a curse's change of form, the
// live health, a set's tier, a kill's haste. It refuses nothing: the room's own floor (seatHands.js) judges the blow.
// Each line is `swing watch: ` and JSON: `quick`, a blow sooner than its character can swing, and `visit`, what a
// seat's blows came to as it left.
import { getMeleeWeaponAnimTime, registerSwingPaceMod, swingPacePct, MELEE_NUM_FRAMES, SWING_FLOOR_S } from '../../src/characters/weaponStates.js';
import { weaponTypeForItem, WEAPON_TYPES } from '../../src/combat/fpsWeapon.js';
import { equipTableOf, EQUIP_SLOTS } from '../../src/systems/equip.js';
import { SWING_PAIR_FLOOR_S } from '../../src/net/refereeUses.js';
import { templateByIndex } from '../../src/systems/item/itemTemplates.js';
import { liveStat } from '../../src/systems/statMods.js';
import { powerKind } from '../../src/systems/loot/lootPowers.js';
import { liveLycanthropy, LYCANTHROPE_STAT_MOD } from '../../src/systems/lycanthropy.js';
import { liveVampirism } from '../../src/systems/racialLive.js';
import { vampireStatAmount } from '../../src/systems/vampirism.js';
import { MARTIAL_NUMBERS, signatureById } from '../../src/systems/martialPaths.js';
import { awakeMartialId } from '../../src/systems/martialPowers.js';
import { asSetSeat, setFold } from '../../src/systems/sigil/sigilSetPowers.js';
import '../../src/combat/swingLaw.js'; // registers how a swing's weapon is read
import '../../src/systems/weaponMastery.js'; // registers the Short Blade's quickening
import { take } from './bucket.js';
import { holdsPair, SWING_BANK } from './seatHands.js';
import { ROUND_MS } from './spells.js';

/** The start of every line the watch writes: a query finds them by it. */
export const SWING_WATCH_LINE = 'swing watch: ';
/** The least time between two swings this rule would ask of any character, in seconds, however quick its own swing. */
export const SWING_LEAST_S = 0.3;
/** How much sooner than its character's own time a blow may come, as a share of that time: a page's word and its gear
 *  reach the server a little early or late. */
export const SWING_EARLY_SHARE = 0.1;
/** The least time between two `quick` lines of one seat. */
export const QUICK_TOLD_MS = 10_000;

/** What a flurry's blow takes of one weapon's swing: a pair's hands take turns, the next one already raised. */
const PAIR_SHARE = SWING_PAIR_FLOOR_S / SWING_FLOOR_S;
/** The attributes that move a swing's time: Speed its tempo, Strength its weapon's weight. */
const SWING_STATS = Object.freeze(/** @type {const} */ (['speed', 'strength']));
/** The name this module's quickening is registered under. */
const SEAT_PACE = 'gs:swingWatch';

// A quickening the seat's sheet cannot show rides the swing's own ctx, so the page's law adds it to the rest and holds
// the sum as it holds every swing. No other swing's ctx carries one.
registerSwingPaceMod(SEAT_PACE, (/** @type {any} */ ctx) => ctx?.quickenedPct ?? 0);

/**
 * What the watch keeps of one seat: its blows judged (`judged`), the ones too quick (`quick`), the ones whose weapon
 * the server could not time (`untimed`), its shortest own time (`shortestS`), and what quickens it for a while.
 * @typedef {{ judged: number, quick: number, untimed: number, shortestS: number, toldAt: number, faulted: boolean,
 *   rhythmUntil: number, cycloneUntil: number, haste: { speed: number, until: number }, banks: WeakMap<object, any> }} Watch
 */

/** @type {WeakMap<object, Watch>} */
const watches = new WeakMap();

/** The watch of `seat`, made at its first blow or kill. @param {any} seat @returns {Watch} */
function watchOf(seat) {
  let watch = watches.get(seat);
  if (!watch) {
    watch = { judged: 0, quick: 0, untimed: 0, shortestS: Infinity, toldAt: -Infinity, faulted: false, rhythmUntil: -Infinity, cycloneUntil: -Infinity, haste: { speed: 0, until: -Infinity }, banks: new WeakMap() };
    watches.set(seat, watch);
  }
  return watch;
}

/** Whether the seat plays a character the server holds: a stock sheet says nothing of how fast its player swings. */
const timed = (/** @type {any} */ seat) => seat?.sheetFrom === 'record' && !!seat.sheet;

/** Runs `fn` for `seat`, and logs its first fault: a watch that only counts never costs a player a blow. */
function guarded(/** @type {any} */ room, /** @type {any} */ seat, /** @type {() => void} */ fn) {
  try {
    fn();
  } catch (error) {
    const watch = watchOf(seat);
    if (watch.faulted) return;
    watch.faulted = true;
    tell(room, seat, 'fault', { why: String(/** @type {any} */ (error)?.message ?? error) });
  }
}

/** Writes a line of `kind` about `seat`. @param {any} room @param {any} seat @param {string} kind @param {object} words */
function tell(room, seat, kind, words) {
  room.log?.(SWING_WATCH_LINE + JSON.stringify({ kind, room: room.key, id: seat.ci ?? null, name: seat.name ?? '?', ...words }));
}

/** A number of seconds as a line carries it. @param {number} seconds */
const thousandths = (seconds) => Math.round(seconds * 1000) / 1000;

// ---- what quickens a swing ---------------------------------------------------------------------------------------

/**
 * The seat killed a foe: a Warblade's War Rhythm and a worn Courier's Haste quicken its swings for a while, as its page
 * lets them (martialPowers.js martialKill, lootPowers.js lootKill). The haste holds a round more than it says, as its
 * bundle does.
 * @param {any} room @param {any} seat @param {number} nowMs
 */
export function noteSwingKill(room, seat, nowMs) {
  if (!timed(seat)) return;
  guarded(room, seat, () => {
    const watch = watchOf(seat);
    if (awakeMartialId(seat.sheet) === 'warblade') watch.rhythmUntil = nowMs + MARTIAL_NUMBERS.warRhythm.seconds * 1000;
    const haste = powerKind(seat.sheet, 'haste');
    if (haste) watch.haste = { speed: haste.speed, until: nowMs + (haste.rounds + 1) * ROUND_MS };
  });
}

/** The percent the seat's windows quicken its swing by now, named for the log. @param {Watch} watch @param {number} nowMs */
function windowsOf(watch, nowMs) {
  /** @type {Record<string, number>} */
  const windows = {};
  if (nowMs < watch.rhythmUntil) windows.warRhythm = MARTIAL_NUMBERS.warRhythm.pct;
  if (nowMs < watch.cycloneUntil) windows.cyclone = MARTIAL_NUMBERS.cyclone.pace;
  return windows;
}

/**
 * What a curse may give `stat` past what the sheet's last read holds. Its page changes form, or meets the night, before
 * the record is read again, so the curse is taken at its best: a vampire's out of the sun, and a werewolf's beast form
 * where the blow was a bare hand's, since the beast strikes with nothing else.
 * @param {any} sheet @param {boolean} bareHand @param {'speed' | 'strength'} stat
 */
function curseMore(sheet, bareHand, stat) {
  const wolf = liveLycanthropy(sheet);
  const vampire = wolf ? null : liveVampirism(sheet);
  const best = wolf ? (bareHand ? LYCANTHROPE_STAT_MOD : 0) : vampire ? vampireStatAmount(sheet, stat) : 0;
  return Math.max(0, best - (Number((wolf ?? vampire)?.statMods?.[stat]) || 0));
}

/**
 * The seat's sheet as its page's character fights now: the live health the server counts, which Frenzy reads, and the
 * Speed and Strength its last read lacks. The sheet itself is left as it is.
 * @param {any} seat @param {Watch} watch @param {boolean} bareHand @param {number} nowMs
 */
function fightingSheet(seat, watch, bareHand, nowMs) {
  const { sheet, vitals } = seat;
  const mods = sheet._mods ?? {};
  // the sheet's own fold leaves the sets out, as they wake at the seat's Renown
  const sets = asSetSeat(seat.renown, () => setFold(sheet)).stats ?? {};
  const stats = { ...mods.stats };
  for (const stat of SWING_STATS) stats[stat] = (stats[stat] ?? 0) + curseMore(sheet, bareHand, stat) + (sets[stat] ?? 0);
  if (nowMs < watch.haste.until) stats.speed += watch.haste.speed;
  const live = { _mods: { ...mods, stats }, ...(vitals?.max > 0 ? { health: vitals.hp, maxHealth: vitals.max } : {}) };
  return Object.create(sheet, Object.getOwnPropertyDescriptors(live));
}

// ---- a swing's time ----------------------------------------------------------------------------------------------

/**
 * The time a swing of `weapon` (null a bare hand) takes the seat's character now, as its page times it. `seconds` is a
 * pair's flurry where the sheet holds one. Null where the weapon is in neither hand of the sheet, so the server cannot
 * tell which piece the page timed. The rest is what the time was read from, for the log.
 * @param {any} seat @param {any} weapon @param {number} nowMs
 * @returns {{ seconds: number, pair: boolean, speed: number, strength: number, quickerPct: number, windows: Record<string, number> } | null}
 */
export function ownSwing(seat, weapon, nowMs) {
  const table = equipTableOf(seat.sheet);
  const weaponType = weaponTypeForItem(weapon);
  const bareHand = weaponType === WEAPON_TYPES.Melee;
  const usingRightHand = bareHand || table?.[EQUIP_SLOTS.RightHand] === weapon;
  if (!usingRightHand && table?.[EQUIP_SLOTS.LeftHand] !== weapon) return null;
  const watch = watchOf(seat);
  const entity = fightingSheet(seat, watch, bareHand, nowMs);
  const windows = windowsOf(watch, nowMs);
  const quickenedPct = Object.values(windows).reduce((total, percent) => total + percent, 0);
  const ctx = { entity, weaponType, usingRightHand, quickenedPct };
  const speed = liveStat(entity, 'speed');
  const pair = holdsPair(seat.sheet);
  const seconds = MELEE_NUM_FRAMES.StrikeDown * getMeleeWeaponAnimTime(speed, ctx) * (pair ? PAIR_SHARE : 1);
  return { seconds, pair, speed, strength: liveStat(entity, 'strength'), quickerPct: swingPacePct(ctx), windows };
}

/**
 * The least time this rule would ask between two blows of a character whose own swing takes `ownSeconds`.
 * @param {number} ownSeconds
 */
export const leastSwingSeconds = (ownSeconds) => Math.max(SWING_LEAST_S, ownSeconds * (1 - SWING_EARLY_SHARE));

/**
 * Draws a blow at `foe` from the seat's bank, which refills one blow each `leastSeconds`, as the room's own bank does.
 * Answers whether the bank held one, and the time between the blows of this run on the average, 0 for its first: a run
 * begins where the bank was full.
 * @param {Watch} watch @param {object} foe @param {number} leastSeconds @param {number} nowMs
 */
function drawBlow(watch, foe, leastSeconds, nowMs) {
  let bank = watch.banks.get(foe);
  if (!bank) watch.banks.set(foe, (bank = { n: SWING_BANK, at: nowMs, runFrom: nowMs, runBlows: 0 }));
  const refilled = (nowMs - bank.at) / 1000 / leastSeconds;
  if (bank.n + refilled >= SWING_BANK) Object.assign(bank, { runFrom: nowMs, runBlows: 0 });
  else bank.runBlows++;
  const held = take(bank, nowMs, 1 / leastSeconds, SWING_BANK);
  return { held, blows: bank.runBlows, apartSeconds: bank.runBlows ? (nowMs - bank.runFrom) / 1000 / bank.runBlows : 0 };
}

/**
 * A melee blow of the seat's the room took, at `foe` with `weapon` (null a bare hand), by the technique `technique` or
 * none. Counted, and logged where it came sooner than its character's own swing allows.
 * @param {any} room the room's foes @param {any} seat @param {any} foe
 * @param {{ weapon: any, technique?: string | null }} blow @param {number} nowMs
 */
export function watchSwing(room, seat, foe, { weapon, technique = null }, nowMs) {
  if (!timed(seat)) return;
  guarded(room, seat, () => {
    const watch = watchOf(seat);
    // the press's own blows ride its window, as every blow after it does (martialPowers.js martialUsed)
    if (signatureById(technique)?.path === 'bladedancer') watch.cycloneUntil = nowMs + MARTIAL_NUMBERS.cyclone.seconds * 1000;
    watch.judged++;
    const own = ownSwing(seat, weapon, nowMs);
    if (!own) {
      watch.untimed++;
      return;
    }
    watch.shortestS = Math.min(watch.shortestS, own.seconds);
    const least = leastSwingSeconds(own.seconds);
    const drawn = drawBlow(watch, foe, least, nowMs);
    if (drawn.held) return;
    watch.quick++;
    if (nowMs - watch.toldAt < QUICK_TOLD_MS) return;
    watch.toldAt = nowMs;
    tell(room, seat, 'quick', {
      count: watch.quick,
      weapon: weapon ? (templateByIndex(weapon.templateIndex)?.name ?? weapon.name ?? 'a weapon') : 'Hand-to-Hand',
      technique,
      pair: own.pair,
      ownSeconds: thousandths(own.seconds),
      leastSeconds: thousandths(least),
      apartSeconds: thousandths(drawn.apartSeconds),
      blows: drawn.blows,
      speed: own.speed,
      strength: own.strength,
      quickerPct: Math.round(own.quickerPct),
      windows: own.windows,
      path: awakeMartialId(seat.sheet),
    });
  });
}

/**
 * The seat left its room: a seat whose blows were judged there writes its visit's line, with how many came too quick,
 * so a count of them has the whole it is a part of.
 * @param {any} room @param {any} seat
 */
export function swingWatchEnded(room, seat) {
  const watch = watches.get(seat);
  if (!watch) return;
  watches.delete(seat);
  if (!watch.judged) return;
  const { judged, quick, untimed, shortestS } = watch;
  tell(room, seat, 'visit', { judged, quick, untimed, shortestOwnSeconds: Number.isFinite(shortestS) ? thousandths(shortestS) : null });
}
