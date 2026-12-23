// @ts-check
// A seat with companions and a room of plain foes for their blows, for the tests of what the game server does with an
// `ally` frame. The seat stands on a real saved record. The room needs no game files: its foes stand where the test
// puts them, no blow fells one, and each blow that lands is kept.
import { HIT_HZ_MAX } from '../../src/net/wire.js';
import { NAVAL_VENDOR, REVENANT_VENDOR } from '../../src/net/realm/realmGoldLaw.js';
import { playerEntity } from '../../src/characters/playerEntity.js';
import { snapshotPlayer } from '../../src/systems/save/save.js';
import { recordStats } from '../../game-server/src/character.js';
import { standSheet } from '../../game-server/src/sheet.js';
import { AllyBlows } from '../../game-server/src/allyBlows.js';
import { RoomSpells } from '../../game-server/src/spells.js';

/** A Warrior: a crew hand's kind, and one a sworn revenant can be. */
export const WARRIOR = 144;
/** The room a seat of these stands in. */
export const ROOM = 'dungeon:m1';

/** The same rolls every run. */
function seeded(seed = 7) {
  let state = seed >>> 0;
  return () => {
    state = (Math.imul(state, 1664525) + 1013904223) >>> 0;
    return state / 2 ** 32;
  };
}

/** A sworn revenant's record as a save holds it. */
export const swornRecord = (/** @type {string} */ id, over = {}, companion = {}) => ({
  id,
  rev: 1,
  mobileType: WARRIOR,
  gender: 'male',
  given: id,
  epithet: 'the Risen',
  name: `${id} the Risen`,
  rank: 1,
  sworn: true,
  ...over,
  companion: { state: 'with', loyalty: 50, xp: 0, stars: ['oath'], gear: {}, ...companion },
});

/**
 * A seat welcomed on a saved record that holds these revenants and this crew.
 * @param {any[]} revenants @param {{ boat: number, name: string, mobile: number }[]} [crew] @returns {Promise<any>}
 */
export async function seatWith(revenants, crew = []) {
  const entity = Object.assign(
    Object.create(Object.getPrototypeOf(playerEntity)),
    structuredClone({ ...playerEntity }),
  );
  const modData = { [NAVAL_VENDOR]: { party: { party: crew, resting: [] } }, [REVENANT_VENDOR]: { list: revenants } };
  const record = await recordStats(JSON.stringify(snapshotPlayer(entity, { modData })));
  /** @type {any} */
  const seat = {
    rid: 'seat0001',
    name: 'Ann',
    level: 20,
    roomKey: ROOM,
    left: false,
    shadow: { anchored: true, motor: { pos: [0, 0, 0] } },
    closed: [],
  };
  seat.close = (/** @type {number} */ code, /** @type {string} */ why) => seat.closed.push([code, why]);
  standSheet(seat, { who: {}, hello: {}, read: { record }, log: () => {} });
  return seat;
}

/** A foe no blow fells, numbered `number`, its feet at `feet`. */
const plainFoe = (/** @type {number} */ number, /** @type {number[]} */ feet) => ({
  i: number,
  dead: false,
  trailN: 0,
  trail: [],
  ai: { feet: [...feet], height: 1.8 },
  entity: {
    level: 1,
    health: 1e9,
    maxHealth: 1e9,
    armorValues: new Array(7).fill(60),
    stats: {},
    skills: {},
    activeEffects: [],
  },
});

/**
 * A room of plain foes: the layout's at `feet`, numbered from 0, and a rest's encounters at `encounters`, numbered
 * from 1. `book` is the spells its foes and companions cast, by index, `sees(p, q)` whether no wall stands between two
 * points, and `rolls` its dice. Each blow that lands is kept in `landed`.
 * @param {{ feet?: number[][], encounters?: number[][], book?: Map<number, any> | null, sees?: (p: number[], q: number[]) => boolean, rolls?: () => number }} [layout]
 */
export function room({ feet = [[1, 0, 0]], encounters = [], book = null, sees = () => true, rolls = seeded() } = {}) {
  /** @type {{ foe: any, seat: any, dmg: number, how: any, source: any }[]} */
  const landed = [];
  /** @type {any} */
  const foes = {
    key: ROOM,
    nowMs: 0,
    rolls,
    level: { bytes: async () => new Uint8Array(74) },
    foes: feet.map((at, index) => plainFoe(index, at)),
    rest: new Map(encounters.map((at, index) => [index + 1, plainFoe(index + 1, at)])),
    log: () => {},
    sees,
    _seat: () => ({ bank: { n: HIT_HZ_MAX, at: foes.nowMs } }),
    _land: (
      /** @type {any} */ foe,
      /** @type {any} */ seat,
      /** @type {number} */ dmg,
      /** @type {number} */ _nowMs,
      /** @type {any} */ how,
      /** @type {any} */ source,
    ) => {
      landed.push({ foe, seat, dmg, how, source });
      return dmg;
    },
  };
  foes.spells = new RoomSpells(foes);
  foes.spells.book = book;
  foes.allies = new AllyBlows(foes);
  return { foes, rooms: new Map([[ROOM, { foes }]]), landed };
}
