// @ts-check
// A socket try, on the piece: the socket it is for, why a piece takes none, and what the account service's answer leaves
// on it. A try that works adds an open socket and clears the count of failed ones. A try that fails adds one to it.
// Nothing here rolls: the service does (server-account/src/sockets.js), and the page and the judge each lay its word.
import { socketTryOf } from '../../net/socketLaw.js';
import { itemIsIdentified } from '../tradeModes.js';
import { SOCKET_EMPTY, socketCount, socketsOf, writeSockets } from './lootRarity.js';
import { isHardToSocket, socketGearOf, socketMost } from './socketGear.js';

/**
 * The next socket a piece can be given, as a try names it, or null for a piece that has every socket it can or takes none.
 * @param {any} item
 * @returns {{ gear: import('../../net/socketLaw.js').SocketGear, nth: number, fails: number, isHard: boolean,
 *   attempt: Readonly<import('../../net/socketLaw.js').SocketTry> } | null}
 */
export function nextSocket(item) {
  const gear = socketGearOf(item);
  const nth = socketCount(item) + 1;
  const attempt = socketTryOf(gear, nth);
  if (!gear || !attempt) return null;
  return { gear, nth, fails: item.socketFails ?? 0, isHard: isHardToSocket(item), attempt };
}

/** Why no socket can be tried for on a piece now, or null: `not` for one that takes none, `full` for one that has them
 *  all, `unknown` for one not yet identified. @param {any} item @returns {'not'|'full'|'unknown'|null} */
export function socketRefusal(item) {
  if (!socketMost(item)) return 'not';
  if (!nextSocket(item)) return 'full';
  return itemIsIdentified(item) ? null : 'unknown';
}

/**
 * A try's answer laid on the piece, in place. An answer for another kind of gear, another socket, another count of
 * failed tries or another hardness is not this piece's, and changes nothing.
 * @param {any} item @param {{ gear: string, nth: number, fails: number, hard: boolean, opened: boolean }} answer
 * @returns {boolean} whether the piece took it
 */
export function laySocketTry(item, { gear, nth, fails, hard, opened }) {
  const next = socketRefusal(item) ? null : nextSocket(item);
  if (!next || next.gear !== gear || next.nth !== nth || next.fails !== fails || next.isHard !== hard) return false;
  if (opened) {
    writeSockets(item, [...socketsOf(item), SOCKET_EMPTY]);
    delete item.socketFails;
  } else item.socketFails = fails + 1;
  return true;
}
