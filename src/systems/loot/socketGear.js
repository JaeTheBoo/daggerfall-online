// @ts-check
// Which pieces a socket can be made in, and how many (net/socketLaw.js has each kind's tries). Any weapon, piece of
// armour or accessory takes them, crafted or found. An Aetheric piece, an artifact, a quest's item, a conjured piece,
// clothing and ammunition take none. A leaf beside the ladder, so the item law, the judge and the bench read one answer.
import { MASTERWORK } from '../../net/recipeLaw.js';
import { SOCKET_TRIES, socketFailsMost, socketTryOf } from '../../net/socketLaw.js';
import { isAmmunition } from '../item/itemTemplates.js';
import { t } from '../textManager.js';

/** The kind of gear each item group is, as a try names it. @type {Readonly<Record<string, import('../../net/socketLaw.js').SocketGear>>} */
const GEAR_OF_GROUP = Object.freeze({ Weapons: 'weapon', Armor: 'armour', Jewellery: 'accessory' });

/** The rarities whose pieces stay as their record made them. */
const SOCKETLESS_RARITIES = Object.freeze(['aetheric', 'artifact']);

/** The kind of gear a socket would be made in, or null for a piece that takes none. @param {any} item */
export function socketGearOf(item) {
  const gear = Object.hasOwn(GEAR_OF_GROUP, item?.group) ? GEAR_OF_GROUP[item.group] : null;
  if (!gear || SOCKETLESS_RARITIES.includes(item.rarity) || item.artifact === true || item.questItem === true) return null;
  return isAmmunition(item) || item.timeForItemToDisappear > 0 ? null : gear;
}

/** The most sockets a piece can have, found and made together: 3 a weapon, 2 a piece of armour, 1 an accessory.
 *  @param {any} item */
export const socketMost = (item) => {
  const gear = socketGearOf(item);
  return gear ? SOCKET_TRIES[gear].length : 0;
};

/** Whether a piece's imprint fills one of its sockets: on every kind of gear but clothing, whose socket for an imprint
 *  gem is apart from these. @param {any} item */
export const imprintFillsSocket = (item) => typeof item?.imprint === 'string' && socketGearOf(item) !== null;

/** Whether a piece is hard to make a socket in: a Masterwork, or a Master's work. @param {any} item */
export const isHardToSocket = (item) => item?.quality === MASTERWORK;

/**
 * Whether a piece's failed tries (`socketFails`) could have come of tries: a whole number, on a piece with a socket still
 * to make, and no more than that socket can fail.
 * @param {any} item @param {number} open how many sockets it has, the one its imprint gem fills among them
 */
export function validSocketFails(item, open) {
  if (item?.socketFails == null) return true;
  const next = socketTryOf(socketGearOf(item), open + 1);
  return (
    !!next &&
    Number.isInteger(item.socketFails) &&
    item.socketFails >= 1 &&
    item.socketFails <= socketFailsMost(next, isHardToSocket(item))
  );
}

/** The card's word for the failed tries at a piece's next socket, or null for a piece with none. @param {any} item */
export function socketFailsLine(item) {
  if (!(item?.socketFails > 0)) return null;
  return item.socketFails === 1
    ? t('item.socket.failsOne', 'Next socket: 1 failed try')
    : t('item.socket.fails', 'Next socket: {n} failed tries', { n: item.socketFails });
}
