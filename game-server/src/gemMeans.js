// @ts-check
// What a seat's special gems ask of its room (src/systems/specialGems/gemStage.js GemMeans): the seat's body and its
// allies as the server knows them, the staggers and shoves of the room's enemies, and what a gem gives, through the
// server's own count. What the gems did is kept as shows, which the seat's page is told at the end of the step
// (seatGems.js). An enemy its page leads has no brain here: the enemy's record tells that page of a stagger or a shove.
import { GEM_SHOWS_MAX, GEM_SHOW_FOES_MAX, gemFoeNumber } from '../../src/net/gemWire.js';
import { exhaustionStagger } from '../../src/ai/tactics.js';
import { enemyEntityWeight } from '../../src/combat/formulas.js';
import { shoveFoe } from '../../src/systems/specialGems/foeHolds.js';
import { runsOnFoot } from '../../src/systems/specialGems/gemStage.js';

/** @typedef {import('../../src/systems/specialGems/gemStage.js').GemMeans} GemMeans */
/** @typedef {import('../../src/systems/specialGems/gemStage.js').GemAlly} GemAlly */
/** @typedef {import('../../src/net/gemWire.js').GemShowWire} GemShowWire */

/** How long the page's word of where its sworn Revenant stands is believed, in milliseconds. */
const SWORN_KEPT_MS = 3000;

/**
 * @typedef {object} SeatGems what the server keeps of a seat for its special gems
 * @property {GemShowWire[]} shows what its page is told next
 * @property {{ feet: number[], maxHealth: number, atMs: number } | null} sworn its sworn Revenant, as its page said last
 * @property {any} sheet the sheet its gems were read from @property {number} worn the count of its worn sets then
 * @property {boolean} any whether that sheet wears a gem with an effect
 * @property {boolean} inAir whether its body was in a jump at the last step
 * @property {number} stepAt when its gems are stepped next, on the room's clock
 * @property {Record<string, { n: number, at: number }>} toldHits how many more hits its page may tell of, by kind
 */

/** What the server keeps of a seat for its special gems. @param {any} seat @returns {SeatGems} */
export const gemsOf = (seat) =>
  (seat.gems ??= {
    shows: [],
    sworn: null,
    sheet: null,
    worn: 0,
    any: false,
    inAir: false,
    stepAt: -Infinity,
    toldHits: {},
  });

const toHundredths = (/** @type {number} */ value) => Math.round(value * 100) / 100;
const placeOf = (/** @type {ArrayLike<number>} */ at) => Array.from(at, toHundredths);

/** Keeps one show for the seat's page. @param {any} seat @param {GemShowWire} show */
function tellShow(seat, show) {
  const { shows } = gemsOf(seat);
  shows.push(show);
  if (shows.length > GEM_SHOWS_MAX) shows.shift();
}

/** The seat's body as the server counts it, or null for one it does not count. @param {any} room @param {any} seat */
function bodyOf(room, seat) {
  const motor = seat.shadow?.anchored ? seat.shadow.motor : null;
  const ledger = seat.vitals;
  if (!motor || !ledger || room.vitals.out(seat)) return null;
  const hasMagicka = ledger.m?.heard === true;
  return {
    feet: motor.pos,
    health: ledger.hp,
    maxHealth: ledger.max,
    magicka: hasMagicka ? ledger.m.v : 0,
    maxMagicka: hasMagicka ? ledger.m.max : 0,
    maxFatigue: ledger.f?.max ?? 0,
    runs: runsOnFoot(motor),
    ill: null,
    yaw: seat.shadow.yaw,
  };
}

/** The seat's party mates in the room, and its sworn Revenant where its page said it stands.
 *  @param {any} room @param {any} seat @param {number} nowMs @returns {GemAlly[]} */
function alliesOf(room, seat, nowMs) {
  const mates = room.bodies
    .filter((/** @type {any} */ body) => body.seat !== seat && seat.events?.kin?.has(body.seat.account))
    .map((/** @type {any} */ { seat: mate, feet }) => ({
      feet,
      maxHealth: mate.vitals?.max ?? 0,
      isSworn: false,
      heal: (/** @type {number} */ points, /** @type {string} */ effect) =>
        room.vitals.healSent(mate, points, nowMs, `gem ${effect}`),
      hurt() {},
    }));
  const { sworn } = gemsOf(seat);
  if (!sworn || !seat.sworn?.length || nowMs - sworn.atMs > SWORN_KEPT_MS) return mates;
  // the page holds a sworn Revenant's health, so it lands what a gem does to it
  const land = (/** @type {number} */ points, /** @type {import('../../src/net/gemWire.js').GemEffect} */ effect) =>
    tellShow(seat, { e: effect, r: Math.round(points) });
  return [
    ...mates,
    {
      feet: sworn.feet,
      maxHealth: sworn.maxHealth,
      isSworn: true,
      heal: land,
      hurt: (/** @type {number} */ points) => land(-points, 'bodyguard'),
    },
  ];
}

/** Staggers a room's enemy: here for a brain that runs here, else at its page. @param {any} foe */
function stagger(foe) {
  if (foe.led) foe.emptyDrains = (foe.emptyDrains ?? 0) + 1;
  else exhaustionStagger(foe.ai, foe.entity, enemyEntityWeight(foe.entity));
}

/** Shoves a room's enemy `x` metres east and `z` north. @param {any} foe @param {number} x @param {number} z */
function shove(foe, x, z) {
  if (foe.led) foe.gemShove = [(foe.gemShove?.[0] ?? 0) + 1, toHundredths(x), toHundredths(z)];
  else shoveFoe(foe.entity, x, z);
}

/** A show in the wire's short names. @param {import('../../src/net/gemWire.js').GemEffect} effect
 *  @param {import('../../src/systems/specialGems/gemStage.js').GemShow} show @returns {GemShowWire} */
const showSaid = (effect, { foe, foes, at, count, seconds, element }) => ({
  e: effect,
  ...(foe ? { i: gemFoeNumber(foe) } : {}),
  ...(foes?.length ? { o: foes.slice(0, GEM_SHOW_FOES_MAX).map(gemFoeNumber) } : {}),
  ...(at ? { p: placeOf(at) } : {}),
  ...(count === undefined ? {} : { n: Math.round(count) }),
  ...(seconds === undefined ? {} : { s: toHundredths(Math.max(0, seconds)) }),
  ...(element ? { el: element } : {}),
});

/**
 * What the seat's special gems may ask of the room, now.
 * @param {any} room @param {any} seat @param {number} nowMs @returns {GemMeans}
 */
export const gemMeansOf = (room, seat, nowMs) => ({
  body: () => bodyOf(room, seat),
  allies: () => alliesOf(room, seat, nowMs),
  takeMagicka: (points) => room.spells.magic?.drained(seat, points, nowMs),
  cure: () => room.spells.magic?.cured(seat, nowMs),
  runs: () => true,
  // the page that leads an enemy says of nobody whom it fights, so it is taken to fight this seat
  hunts: (foe) => !!foe.led || foe.target === seat,
  stagger,
  shove,
  afflict: (foe) => room.spells._hold(foe, seat),
  givesPlayer: () => true,
  give({ health = 0, magicka = 0, fatigue = 0 }, effect) {
    if (health > 0) room.vitals.healSent(seat, health, nowMs, `gem ${effect}`);
    if (magicka > 0 || fatigue > 0) room.spells._gain(seat, { health: 0, fatigue, magicka, rider: null, riderN: 0 });
  },
  show: (effect, show) => tellShow(seat, showSaid(effect, show)),
});
