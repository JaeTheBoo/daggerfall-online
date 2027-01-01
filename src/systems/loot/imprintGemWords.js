// @ts-check
// Everything the game says about imprint gems: the gem's name and card, the questions before one is made or set, and
// why a press is refused. The Reforge's Imprint page, the pack and the name law read these, so one gem has one wording.
import { t } from '../textManager.js';
import { survivalOn } from '../survival/switch.js';
import { GARMENT_RECORD_GROUP, SURVIVAL_OFF_NOTE, legendaryById, powerNeedOf, powerOf } from './lootRarity.js';
import { GEM_NAMES } from './gemGrades.js';
import { isImprintGem } from './imprintGem.js';

/** A power's own name, by its Legendary's record id. @param {string} recordId */
export const powerNameOf = (recordId) => powerOf(recordId)?.name ?? '';

/** The whole of what a power does, as one sentence. @param {string} recordId */
export function powerSentence(recordId) {
  const power = powerOf(recordId);
  if (!power) return '';
  return `${power.text}${power.survival && !survivalOn() ? SURVIVAL_OFF_NOTE : ''}.`;
}

/** An imprint gem's name: "Imprint Gem: Dragonsbane". @param {any} gem */
export const imprintGemName = (gem) =>
  t('imprint.gem.name', 'Imprint Gem: {power}', { power: powerNameOf(gem.imprint) });

/** The Rare piece a power goes in, as a phrase after "in". @param {string} recordId */
export function imprintPieceWord(recordId) {
  const record = legendaryById(recordId);
  const need = powerNeedOf(powerOf(recordId));
  if (need === 'shot') return t('imprint.piece.shot', 'a Rare bow or gun');
  if (need === 'melee') return t('imprint.piece.melee', 'a Rare melee weapon');
  if (need === 'hood') return t('imprint.piece.hood', 'a Rare cloak or robe with a hood');
  if (record?.group === GARMENT_RECORD_GROUP) return t('imprint.piece.clothing', 'a Rare piece of clothing');
  if (record?.group === 'Jewellery') return t('imprint.piece.accessory', 'a Rare accessory');
  if (record?.group === 'Armor') return t('imprint.piece.armour', 'a Rare piece of armor or a shield');
  return t('imprint.piece.weapon', 'a Rare weapon');
}

/** What an imprint gem's card says: the power and where it is from, what it does, and where the gem goes. Empty for any
 *  other item. @param {any} item @returns {string[]} */
export function imprintGemLines(item) {
  const record = isImprintGem(item) ? legendaryById(item.imprint) : null;
  if (!record) return [];
  return [
    t('imprint.gem.power', '{power}, the power of {legendary}', {
      power: powerNameOf(record.id),
      legendary: record.name,
    }),
    powerSentence(record.id),
    t('imprint.gem.goesIn', 'Goes in a socket of {piece}. Once set, it cannot be taken out.', {
      piece: imprintPieceWord(record.id),
    }),
  ];
}

/** The question before a Legendary is made into a gem. @param {string} name @param {string} recordId @param {string} stoneId
 *  @param {string} price */
export const imprintMakeAsk = (name, recordId, stoneId, price) =>
  t(
    'imprint.make.ask',
    'Destroy {name} for an imprint gem of {power}? It uses up one {gem}, {price}. The Legendary is gone for good.',
    { name, power: powerNameOf(recordId), gem: GEM_NAMES[stoneId] ?? '', price },
  );

/** What a made gem's press says. @param {string} name the Legendary's @param {any} gem */
export const imprintMadeText = (name, gem) =>
  t('imprint.make.done', '{name} is destroyed. You have an {gem}.', { name, gem: imprintGemName(gem) });

/** The question before a gem is set, a line each. A bound gem says what it does to a piece that is not bound yet.
 *  @param {string} name the piece's @param {any} gem @param {{ binds?: boolean }} [facts] @returns {string[]} */
export const imprintSetAskLines = (name, gem, { binds = false } = {}) => [
  t('imprint.set.ask', 'Set the {gem} in {name}?', { gem: imprintGemName(gem), name }),
  t('imprint.set.askGood', 'It is free, and it is for good: the gem cannot be taken out or replaced.'),
  ...(binds ? [t('imprint.set.askBinds', 'The gem is bound to you, so the piece will be bound to you too.')] : []),
];

/** What a set gem's press says. @param {string} name the piece's @param {string} recordId */
export const imprintSetText = (name, recordId) =>
  t('imprint.set.done', '{name} now has {power}.', { name, power: powerNameOf(recordId) });

/** What breaking a piece says of the imprint gem set in it. */
export const imprintLostLine = () =>
  t('imprint.lost', 'The imprint gem set in it is destroyed too. Its power does not come back.');

/** The same of more than one piece: how many of them hold a gem. @param {number} n */
export const imprintsLostLine = (n) =>
  t(
    'imprint.lostMany',
    '{n, plural, one {# of them holds} other {# of them hold}} an imprint gem. It is destroyed too.',
    { n },
  );

/** Why a Legendary makes no gem now, by the law's word (lootImprint.js imprintMakeRefusal). @type {Readonly<Record<string, () => string>>} */
const MAKE_REFUSALS = Object.freeze({
  off: () => t('imprint.refusal.off', 'Loot rarity is off'),
  shut: () => t('imprint.refusal.shut', 'Imprint gems are closed for now'),
  not: () => t('imprint.refusal.noPower', 'It has no power to put in a gem'),
  unknown: () => t('imprint.refusal.unknown', 'Not identified yet. Have the guild identify it first'),
  quest: () => t('imprint.refusal.quest', "Quest items can't be destroyed"),
  held: () => t('imprint.refusal.held', 'Locked by the realm. It cannot be destroyed'),
  gems: () => t('imprint.refusal.gems', 'Extract or unset its gem first'),
  worn: () => t('imprint.refusal.worn', 'Take it off first'),
  locked: () => t('imprint.refusal.locked', 'Locked. Unlock it first'),
  stone: () => t('imprint.refusal.stone', 'You need a Flawless or Perfect gem of any kind'),
  shards: () => t('imprint.refusal.shards', 'Not enough Welkynd Shards'),
  gold: () => t('imprint.refusal.gold', 'Not enough gold'),
  gone: () => t('imprint.refusal.gone', 'No longer in your pack'),
});

/** Why a gem is not set in a piece now, by the law's word (lootImprint.js imprintSetRefusal). @type {Readonly<Record<string, () => string>>} */
const SET_REFUSALS = Object.freeze({
  off: MAKE_REFUSALS.off,
  shut: MAKE_REFUSALS.shut,
  gem: () => t('imprint.refusal.gem', 'That is not an imprint gem'),
  not: () => t('imprint.refusal.rare', "Only a Rare piece or a Master's work takes an imprint gem"),
  unknown: MAKE_REFUSALS.unknown,
  held: () => t('imprint.refusal.heldSet', 'Locked by the realm. It cannot be changed'),
  imprinted: () => t('imprint.refusal.imprinted', 'It already has a power. A piece takes only one'),
  fit: () => t('imprint.refusal.fit', 'Its power belongs to another kind of piece'),
  locked: () => t('imprint.refusal.gemLocked', 'The gem is locked. Unlock it first'),
  socket: () => t('imprint.refusal.socket', 'It has no empty socket. A Jeweler can open one'),
  gone: MAKE_REFUSALS.gone,
});

/** A refused press's words, or what the realm answered. @param {{ reason?: string | null, text?: string }} answer */
const refusalText = (/** @type {Readonly<Record<string, () => string>>} */ words, answer) =>
  words[answer.reason ?? '']?.() ?? answer.text ?? t('imprint.refusal.other', 'That did not work');

/** Why a gem was not made. @param {{ reason?: string | null, text?: string }} answer */
export const imprintMakeRefused = (answer) => refusalText(MAKE_REFUSALS, answer);
/** Why a gem was not set. @param {{ reason?: string | null, text?: string }} answer */
export const imprintSetRefused = (answer) => refusalText(SET_REFUSALS, answer);
