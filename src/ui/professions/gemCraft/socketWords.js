// @ts-check
// The words of the Sockets and Socket Kits tabs of the jeweler's bench, and of the tries they make: a chance to its last
// decimal, a socket by its number, the gear a kit is for.
import { socketMore, socketOdds } from '../../../net/socketLaw.js';
import { t } from '../../../systems/textManager.js';

/** The decimals a chance is said to: half of a third socket's added chance is 0.25%. */
const ODDS_DECIMALS = 2;
/** A chance in percent, with no zeros after its last figure: "2%", "0.25%". @param {number} chance */
export const exactPercent = (chance) => `${Number(chance.toFixed(ODDS_DECIMALS))}%`;
/** The chance of a piece's next try. @param {{ attempt: any, fails: number, isHard: boolean }} next */
export const oddsWords = ({ attempt, fails, isHard }) => exactPercent(socketOdds(attempt, fails, isHard));
/** What a piece's failed tries have added to its chance. @param {{ attempt: any, fails: number, isHard: boolean }} next */
export const addedWords = ({ attempt, fails, isHard }) =>
  exactPercent(socketOdds(attempt, fails, isHard) - socketOdds(attempt, 0, isHard));
/** What one more failed try adds to the chance. @param {{ attempt: any, isHard: boolean }} next */
export const moreWords = ({ attempt, isHard }) => exactPercent(socketMore(attempt, isHard));

/** A socket by its number, from 1. @param {number} nth */
export const socketRowWord = (nth) =>
  [
    t('prof.sockets.row.first', 'First socket'),
    t('prof.sockets.row.second', 'Second socket'),
    t('prof.sockets.row.third', 'Third socket'),
  ][nth - 1];
/** The kit for a socket by its number, from 1. @param {number} nth */
export const kitWord = (nth) =>
  [
    t('prof.sockets.kit.first', 'First Socket Kit'),
    t('prof.sockets.kit.second', 'Second Socket Kit'),
    t('prof.sockets.kit.third', 'Third Socket Kit'),
  ][nth - 1];

/** The gear a kit can be for. @type {Readonly<Record<import('../../../net/socketLaw.js').SocketGear, () => string>>} */
const GEAR_WORDS = Object.freeze({
  weapon: () => t('prof.sockets.gear.weapon', 'Weapon'),
  armour: () => t('prof.sockets.gear.armour', 'Armor or shield'),
  accessory: () => t('prof.sockets.gear.accessory', 'Accessory'),
});
/** @param {import('../../../net/socketLaw.js').SocketGear} gear */
export const socketGearWord = (gear) => GEAR_WORDS[gear]();

/** @type {readonly (() => string)[]} */
const KIT_SOCKET_WORDS = Object.freeze([
  () => t('prof.socket.first', 'First socket'),
  () => t('prof.socket.second', 'Second socket'),
  () => t('prof.socket.third', 'Third socket'),
]);
/** The socket a kit is for, in words. @param {number} nth from 1 */
export const kitSocketWord = (nth) => KIT_SOCKET_WORDS[nth - 1]();
