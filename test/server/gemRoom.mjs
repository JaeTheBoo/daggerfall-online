// A game-server room for the special gems' tests: the server's own count of one seat that wears gems by their effects,
// enemies on flat ground, and the room's doors as records of what the gems asked of them. Not a .test.js: a helper.
import { stockSheet } from '../../game-server/src/character.js';
import { RoomVitals } from '../../game-server/src/seatVitals.js';
import { computeEntityMods } from '../../src/systems/entityMods.js';
import { _resetFoeHoldsForTests } from '../../src/systems/specialGems/foeHolds.js';
import { _resetGemStatesForTests } from '../../src/systems/specialGems/gemState.js';
import { gemFoe } from '../gemScene.mjs';
import { wearGems } from '../specialGemPieces.mjs';

/** The room's first moment, past every wait that a fresh seat has, in milliseconds. */
export const GEM_ROOM_START_MS = 1_000_000;

/** An enemy of the room by its number, `enc` for one of an encounter, which stands in the room's other list.
 *  @param {number} number @param {number} x metres east @param {any} [more] its record's */
export const roomFoe = (number, x, more = {}) => Object.assign(gemFoe(x), { i: number, ...more });

/**
 * A room that counts one seat who wears `effects`, 100 of 100 health and magicka.
 * @param {readonly string[]} effects @param {{ foes?: any[], rolls?: () => number, record?: any }} [setting]
 */
export function gemRoom(effects, { foes = [], rolls = () => 0, record = {} } = {}) {
  const clock = { ms: GEM_ROOM_START_MS };
  _resetFoeHoldsForTests(() => clock.ms / 1000);
  _resetGemStatesForTests();
  const done = { landed: [], held: [], gains: [], drained: 0, cured: 0, hurt: [] };
  const magic = {
    paralysedMs: 0,
    of: () => null,
    paralysed: () => magic.paralysedMs > 0,
    heldFor: () => magic.paralysedMs,
    drained: (_seat, points) => void (done.drained += points),
    cured: () => void (done.cured++, (magic.paralysedMs = 0)),
  };
  const isEncounters = (foe) => foe.enc === true;
  const room = {
    log() {},
    key: 'dungeon:test',
    rolls,
    led: false,
    get nowMs() {
      return clock.ms;
    },
    rest: new Map(foes.filter(isEncounters).map((foe) => [foe.i, foe])),
    foes: foes.filter((foe) => !isEncounters(foe)),
    bodies: [],
    spells: {
      magic,
      _live: () => foes.filter((foe) => !foe.dead),
      _hold: (foe) => void done.held.push(foe),
      _gain: (_seat, gain) => void done.gains.push(gain),
    },
    _clear: () => true,
    _land(foe, _seat, points, _nowMs, _blow, { power }) {
      done.landed.push({ foe, points, power });
      foe.entity.health -= points;
      return points;
    },
  };
  room.vitals = new RoomVitals(room, { mode: 'all', bank: 'off' });

  /** One seat of the room's, its count begun by its page's first report. */
  const enter = (account, worn, x = 0) => {
    const sheet = Object.assign(stockSheet(), { isPlayer: true, servedPlayer: true, level: 5, items: [], ...record });
    Object.assign(sheet, { maxHealth: 100, health: 100, maxMagicka: 100, magicka: 100 });
    wearGems(sheet, ...worn);
    computeEntityMods(sheet);
    const sent = [];
    const motor = { pos: Float32Array.of(x, 0, 0), grounded: true, jumping: false };
    const seat = { account, ci: account, name: account, rid: account, sheet, sheetFrom: 'record', level: 5, sent };
    Object.assign(seat, { send: (frame) => sent.push(frame), shadow: { anchored: true, motor } });
    room.vitals.join(seat, { vt: true, signed: 5 }, clock.ms);
    room.bodies.push({ seat, feet: motor.pos });
    let count = 0;
    /** The seat's page reports the server's word it has heard and the health it has. */
    seat.report = (word, health, more = {}) =>
      room.vitals.report(
        seat,
        { n: ++count, w: word, h: health, hm: 100, m: null, mm: null, f: null, fm: null, u: [], g: [], ...more },
        clock.ms,
      );
    seat.report(0, 100);
    return seat;
  };
  const seat = enter('acct-a', effects);
  return {
    room,
    seat,
    clock,
    done,
    magic,
    enter,
    /** What the seat's page was told its gems did, by effect. */
    shows: () => seat.sent.filter((frame) => frame.t === 'gem').flatMap((frame) => frame.l),
  };
}

/** Puts the clock and the gems' memory back. */
export function endGemRoom() {
  _resetFoeHoldsForTests();
  _resetGemStatesForTests();
}
