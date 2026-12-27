// The stand-in room, foe and seat that the balance log's tests drive the log with (game-server/src/balanceLog.js).
import { BALANCE_LINE } from '../game-server/src/balanceLog.js';

/**
 * A room that keeps the lines it logs: `lines` as written, and `balance()` the balance lines read back as objects.
 */
export function standInRoom() {
  /** @type {string[]} */
  const lines = [];
  /** @type {any} */
  const room = { key: 'dungeon:1', nowMs: 0, level: { location: null }, log: (/** @type {string} */ line) => lines.push(line) };
  const balance = () => lines.filter((line) => line.startsWith(BALANCE_LINE)).map((line) => JSON.parse(line.slice(BALANCE_LINE.length)));
  return { room, balance, lines };
}

/** An Orc built at level 6, its blows at 1.25. @returns {any} */
export const standInFoe = (index = 0) => ({ t: 7, i: index, entity: { level: 6, maxHealth: 40, health: 40, damageScale: 1.25, progression: { place: 2, hero: { damage: 1, health: 1 } } } });

/** A level 5 character with a 60-point count. @returns {any} */
export const standInSeat = () => ({ ci: 'r0123456789abcdef0123', name: 'Tester', level: 5, renown: 3, sheet: { level: 5, career: { name: 'Warrior' }, stats: { strength: 60 }, skills: [40, 30] }, vitals: { max: 60 } });
