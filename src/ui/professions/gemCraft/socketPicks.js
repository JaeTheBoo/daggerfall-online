// @ts-check
// What the player has chosen on the Sockets and Socket Kits tabs of the jeweler's bench: the piece, the gem and the ore
// a try uses up, and the kind of kit. Both tabs share the gem and the ore.
import { socketGoods, socketKitFor, SOCKET_ORES } from '../../../net/socketLaw.js';
import { GEM_IDS, gemId } from '../../../systems/loot/gemGrades.js';

/** @typedef {import('../../../net/socketLaw.js').SocketGear} SocketGear */
/** The tabs' choices. `piece` is a piece's id on the Sockets tab, `kind` a gem's kind and `ore` a Stores key, each null
 *  until the player picks one. `told` is what the last try came to, and `scroll` how far down the pieces' list stands.
 *  @typedef {{ piece: string | null, kind: string | null, ore: string | null, kit: { gear: SocketGear, nth: number },
 *    told: { words: string, isGood: boolean } | null, scroll: number }} SocketPicks */

/** @returns {SocketPicks} */
const freshPicks = () => ({
  piece: null,
  kind: null,
  ore: null,
  kit: { gear: 'weapon', nth: 1 },
  told: null,
  scroll: 0,
});
/** The bench's choices, made the first time they are asked for. @param {any} state the bench's page state @returns {SocketPicks} */
export const socketPicksOf = (state) => (state.sockets ??= freshPicks());
/** A fresh visit starts with nothing chosen. @param {any} state */
export const resetSocketPicks = (state) => {
  state.sockets = freshPicks();
};

/** Chooses a kind of kit. A socket the gear cannot have moves the choice to a weapon, which has all three.
 *  @param {SocketPicks} picks @param {{ gear?: SocketGear, nth?: number }} change */
export function pickKit(picks, change) {
  const next = { ...picks.kit, ...change };
  picks.kit = socketKitFor(next.gear, next.nth) ? next : { ...next, gear: 'weapon' };
}

/** A gem's key in the Stores, at the grade a try asks. @param {Readonly<import('../../../net/socketLaw.js').SocketTry>} attempt @param {string} kind */
export const tryGemKey = (attempt, kind) => `gem:${gemId(kind, attempt.grade)}`;

/**
 * What a try uses up as the player has chosen it. Until they choose, it is the first gem and the first ore they hold.
 * @param {SocketPicks} picks @param {Readonly<import('../../../net/socketLaw.js').SocketTry>} attempt
 * @param {(key: string) => number} held how many of a good the station may use
 */
export function chosenGoods(picks, attempt, held) {
  const kind = picks.kind ?? GEM_IDS.find((one) => held(tryGemKey(attempt, one)) > 0) ?? GEM_IDS[0];
  const ore = attempt.ore ? (picks.ore ?? SOCKET_ORES.find((key) => held(key) > 0) ?? SOCKET_ORES[0]) : null;
  const gem = String(gemId(kind, attempt.grade));
  const goods = /** @type {{ key: string, n: number }[]} */ (socketGoods(attempt, gem, ore));
  return { kind, gem, ore, goods, isHeld: goods.every(({ key, n }) => held(key) >= n) };
}
