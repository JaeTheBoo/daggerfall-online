// @ts-check
// Everything the game says about special gems: a gem's card, the question before one is set, why a press is refused, and
// what breaking a piece costs. The pack, the bench, the Market and the item cards read these, so one gem has one wording.
import { t } from '../textManager.js';
import { techniqueById, techniqueParts } from '../../combat/technique/techniqueRoster.js';
import { REFINE_RANK, specialGemOf } from '../../net/specialGemLaw.js';
import { specialGemWorks } from '../../net/specialGemSwitch.js';
import { isUnknownGem } from '../../net/unknownGemLaw.js';
import { imprintLine } from '../loot/lootRarity.js';
import { imprintLostLine } from '../loot/imprintGemWords.js';
import { GEM_TECHNIQUE_POWER } from './effectNumbers.js';
import { gemEffectName, effectSentence } from './effectWords.js';
import { setGemsIn } from './setGems.js';

/** @typedef {import('../../net/specialGemLaw.js').SpecialGem} SpecialGem */

/** Each rarity's word. @type {Readonly<Record<string, () => string>>} */
const RARITY_WORDS = Object.freeze({
  common: () => t('gem.rarity.common', 'Common'),
  uncommon: () => t('gem.rarity.uncommon', 'Uncommon'),
  rare: () => t('gem.rarity.rare', 'Rare'),
  veryRare: () => t('gem.rarity.veryRare', 'Very rare'),
});
/** A rarity's word. @param {string} rarity */
export const gemRarityWord = (rarity) => RARITY_WORDS[rarity]?.() ?? '';

/** Each type's word alone, as a list of types gives it. @type {Readonly<Record<string, () => string>>} */
const TYPE_WORDS = Object.freeze({
  weapon: () => t('prof.refine.type.weapon', 'Weapon'),
  technique: () => t('prof.refine.type.technique', 'Technique'),
  armour: () => t('prof.refine.type.armour', 'Armor'),
  accessory: () => t('prof.refine.type.accessory', 'Accessory'),
});
/** A type's word. @param {string} type */
export const gemTypeWord = (type) => TYPE_WORDS[type]?.() ?? '';

/** Each type's word, as a gem's card says it with its rarity. @type {Readonly<Record<string, (rarity: string) => string>>} */
const KIND_LINES = Object.freeze({
  weapon: (rarity) => t('gem.kind.weapon', '{rarity} weapon gem', { rarity }),
  technique: (rarity) => t('gem.kind.technique', '{rarity} technique gem', { rarity }),
  armour: (rarity) => t('gem.kind.armour', '{rarity} armor gem', { rarity }),
  accessory: (rarity) => t('gem.kind.accessory', '{rarity} accessory gem', { rarity }),
});

/** What a gem gives, by name: its effect, or the technique it holds. @param {SpecialGem} gem */
export const gemPowerName = (gem) =>
  gem.type === 'technique' ? (techniqueById(gem.effect)?.name ?? '') : gemEffectName(gem.effect);

/** What a gem does, in a sentence or two. @param {SpecialGem} gem */
export function gemPowerSentence(gem) {
  if (gem.type !== 'technique') return effectSentence(gem.effect);
  const parts = techniqueParts(gem.effect, GEM_TECHNIQUE_POWER);
  if (!parts) return '';
  return t('gem.does.technique', '{what}. It costs {fatigue} fatigue and recharges in {seconds} seconds.', {
    what: parts.what,
    fatigue: parts.fatigue,
    seconds: parts.cooldown,
  });
}

/** The families of weapon in a phrase after "in", for a technique that fits one or two of them.
 *  @type {Readonly<Record<string, () => string>>} */
const FAMILY_WORDS = Object.freeze({
  'archery,thunderlock': () => t('gem.fits.shot', 'a bow or a gun'),
  archery: () => t('gem.fits.bow', 'a bow'),
  longBlade: () => t('gem.fits.longBlade', 'a long blade'),
  shortBlade: () => t('gem.fits.shortBlade', 'a short blade'),
  axe: () => t('gem.fits.axe', 'an axe'),
  blunt: () => t('gem.fits.blunt', 'a blunt weapon'),
  handToHand: () => t('gem.fits.hands', 'Gauntlets or Hand Wraps'),
});

/** The piece a gem goes in, as a phrase after "in". @param {SpecialGem} gem */
export function gemPieceWord(gem) {
  if (gem.isForShield) return t('gem.fits.shield', 'a shield');
  if (gem.type === 'weapon') return t('gem.fits.weapon', 'a weapon');
  if (gem.type === 'armour') return t('gem.fits.armour', 'a piece of armor or a shield');
  if (gem.type === 'accessory') return t('gem.fits.accessory', 'an accessory');
  const families = techniqueById(gem.effect)?.families ?? [];
  const words = FAMILY_WORDS[families.join(',')];
  if (words) return words();
  return families.includes('archery')
    ? t('gem.fits.anyWeapon', 'any weapon, or Gauntlets')
    : t('gem.fits.anyMelee', 'any melee weapon, or Gauntlets');
}

/** What a loose gem's card says: its power, what that does, and where the gem goes. Empty for any other item.
 *  @param {any} item @returns {string[]} */
export function specialGemLines(item) {
  const gem = specialGemOf(item);
  if (!gem) return [];
  return [
    `${KIND_LINES[gem.type](gemRarityWord(gem.rarity))}: ${gemPowerName(gem)}`,
    gemPowerSentence(gem),
    t('gem.goesIn', 'Goes in a socket of {piece}. Once set, it cannot be taken out.', { piece: gemPieceWord(gem) }),
    ...(specialGemWorks(gem.id) ? [] : [closedLine()]),
  ];
}

/** What an Unknown Gem's card says: who can open it, and what is inside. Empty for any other item.
 *  @param {any} item @returns {string[]} */
export const unknownGemLines = (item) =>
  isUnknownGem(item)
    ? [
        t(
          'gem.unknown.card',
          'A rough stone with a special gem of its type inside. It can be opened at a jeweler’s bench, from Jewelcrafting rank {rank}.',
          { rank: REFINE_RANK },
        ),
      ]
    : [];

/** What a gem whose switch is off says beside its effect. */
const closedLine = () => t('gem.closed', 'Its effect is closed for now.');

/** A set gem in one line: its stone, its power and what that does. @param {SpecialGem} gem */
export const setGemText = (gem) =>
  [
    `${gem.name}, ${gemPowerName(gem)}: ${gemPowerSentence(gem)}`,
    ...(specialGemWorks(gem.id) ? [] : [closedLine()]),
  ].join(' ');

/** A line on a piece's card for each special gem set in it. @param {any} item @returns {string[]} */
export const setGemCardLines = (item) => setGemsIn(item).map(({ gem }) => setGemText(gem));

/** The question before a gem is set, a line each. @param {string} name the piece's @param {SpecialGem} gem @returns {string[]} */
export const gemSetAskLines = (name, gem) => [
  t('gem.set.ask', 'Set the {gem} in {name}?', { gem: gem.name, name }),
  t('gem.set.askGood', 'It is free, and it is for good: the gem cannot be taken out or replaced.'),
];

/** What a set gem's press says. @param {string} name the piece's @param {SpecialGem} gem */
export const gemSetText = (name, gem) =>
  t('gem.set.done', '{name} now has {power}.', { name, power: gemPowerName(gem) });

/** Why a gem is not set in a piece now, by the law's word (specialGemSet.js specialGemSetRefusal).
 *  @type {Readonly<Record<string, () => string>>} */
const REFUSALS = Object.freeze({
  off: () => t('gem.refusal.off', 'Loot rarity is off'),
  gem: () => t('gem.refusal.gem', 'That is not a special gem'),
  fit: () => t('gem.refusal.fit', 'It goes in another kind of piece'),
  same: () => t('gem.refusal.same', 'That gem is in it already'),
  technique: () => t('gem.refusal.technique', 'It already has a technique. A weapon takes only one'),
  brand: () => t('gem.refusal.brand', 'It already holds a Brand. A weapon takes only one'),
  mind: () => t('gem.refusal.mind', 'It already holds a Mind gem. A weapon takes only one'),
  unknown: () => t('gem.refusal.unknown', 'Not identified yet. Have the guild identify it first'),
  held: () => t('gem.refusal.held', 'Locked by the realm. It cannot be changed'),
  locked: () => t('gem.refusal.locked', 'The gem is locked. Unlock it first'),
  socket: () => t('gem.refusal.socket', 'It has no empty socket. A Jeweler can open one'),
  gone: () => t('gem.refusal.gone', 'No longer in your pack'),
});

/** Why a gem was not set, or what the realm answered. @param {{ reason?: string | null, text?: string }} answer */
export const gemSetRefused = (answer) =>
  REFUSALS[answer.reason ?? '']?.() ?? answer.text ?? t('gem.refusal.other', 'That did not work');

/** What breaking a piece says of the special gems set in it, one count of them. @param {number} count */
const gemsLostLine = (count) =>
  t(
    'gem.lost',
    '{count, plural, one {The special gem} other {The # special gems}} set in it {count, plural, one {is} other {are}} destroyed too.',
    { count },
  );

/** What breaking a piece says of the gems set in it for good, a line for its imprint gem and one for its special gems.
 *  @param {any} item @returns {string[]} */
export function lostGemLines(item) {
  const count = setGemsIn(item).length;
  return [...(imprintLine(item) ? [imprintLostLine()] : []), ...(count ? [gemsLostLine(count)] : [])];
}

/** The same of many pieces at once: how many special gems go with them. Empty with none. @param {readonly any[]} items @returns {string[]} */
export function specialGemsLostLines(items) {
  const count = items.reduce((sum, item) => sum + setGemsIn(item).length, 0);
  return count
    ? [
        t('gem.lostMany', '{count, plural, one {# special gem is} other {# special gems are}} destroyed with them.', {
          count,
        }),
      ]
    : [];
}
