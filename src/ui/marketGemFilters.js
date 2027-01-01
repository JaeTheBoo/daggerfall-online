// @ts-check
// The Market tab's gem lists for the Goods: what sort of gem, and then what tells that sort's gems apart. An ordinary gem
// is found by its kind and grade, an Unknown Gem by its type, a special gem by its effect and rarity, and an imprint gem
// by its power. The picks go to the account service as net/marketJewelLaw.js gemFilterOf reads them.
import { GEM_GRADE_CHOICES, GEM_SORTS, imprintPowerIds } from '../net/marketJewelLaw.js';
import { UNKNOWN_GEM_TYPES } from '../net/gemVeins.js';
import { SPECIAL_GEMS, SPECIAL_GEM_RARITIES } from '../net/specialGemLaw.js';
import { GEM_IDS, GEM_KIND_NAMES } from '../systems/loot/gemGrades.js';
import { powerNameOf } from '../systems/loot/imprintGemWords.js';
import { gemPowerName, gemRarityWord, gemTypeWord } from '../systems/specialGems/specialGemWords.js';
import { t } from '../systems/textManager.js';

/** The gem lists with nothing picked. */
export const NO_GEM_PICKS = Object.freeze({
  gemSort: /** @type {string|null} */ (null),
  gemKind: /** @type {string|null} */ (null),
  gemGrade: /** @type {string|null} */ (null),
  gemType: /** @type {string|null} */ (null),
  gemStone: /** @type {string|null} */ (null),
  gemRarity: /** @type {string|null} */ (null),
  gemPower: /** @type {string|null} */ (null),
});
/** @typedef {typeof NO_GEM_PICKS} GemPicks */
/** One list: the pick it sets, its words for no pick, its name, and its choices, each `[id, name]`.
 *  @typedef {{ pick: keyof GemPicks, any: string, label: string, choices: ReadonlyArray<ReadonlyArray<string>> }} GemList */

/** @type {Readonly<Record<string, () => string>>} */
const SORT_WORDS = Object.freeze({
  plain: () => t('market.gem.plain', 'Ordinary gems'),
  unknown: () => t('market.gem.unknown', 'Unknown Gems'),
  special: () => t('market.gem.special', 'Special gems'),
  imprint: () => t('market.gem.imprint', 'Imprint gems'),
});
const byName = (/** @type {string[][]} */ choices) =>
  choices.sort((first, second) => first[1].localeCompare(second[1]));

/** The ordinary gems' lists, which Goods shows before a sort is picked. @returns {GemList[]} */
const plainLists = () => [
  {
    pick: 'gemKind',
    any: t('market.jewel.anyGem', 'Any gem'),
    label: t('market.jewel.gem', 'Gem'),
    choices: GEM_IDS.map((kind) => [kind, GEM_KIND_NAMES[kind]]),
  },
  {
    pick: 'gemGrade',
    any: t('market.jewel.anyGrade', 'Any grade'),
    label: t('market.jewel.grade', 'Gem grade'),
    choices: GEM_GRADE_CHOICES,
  },
];

/** Each sort's own lists. */
const LISTS = Object.freeze({
  plain: plainLists,
  unknown: () =>
    /** @type {GemList[]} */ ([
      {
        pick: 'gemType',
        any: t('market.gem.anyType', 'Any type'),
        label: t('market.gem.type', 'Type of Unknown Gem'),
        choices: UNKNOWN_GEM_TYPES.map((type) => [type, gemTypeWord(type)]),
      },
    ]),
  special: () =>
    /** @type {GemList[]} */ ([
      {
        pick: 'gemStone',
        any: t('market.gem.anyEffect', 'Any effect'),
        label: t('market.gem.effect', 'Effect'),
        choices: byName(SPECIAL_GEMS.map((gem) => [gem.id, `${gemPowerName(gem)} (${gem.name})`])),
      },
      {
        pick: 'gemRarity',
        any: t('market.gem.anyRarity', 'Any rarity'),
        label: t('market.gem.rarity', 'Rarity'),
        choices: SPECIAL_GEM_RARITIES.map((rarity) => [rarity, gemRarityWord(rarity)]),
      },
    ]),
  imprint: () =>
    /** @type {GemList[]} */ ([
      {
        pick: 'gemPower',
        any: t('market.gem.anyPower', 'Any power'),
        label: t('market.gem.power', 'Power'),
        choices: byName(imprintPowerIds().map((id) => [id, powerNameOf(id)])),
      },
    ]),
});

/** The lists the Goods show for the picks made. @param {GemPicks} picks @returns {GemList[]} */
export const gemLists = (picks) => [
  {
    pick: 'gemSort',
    any: t('market.gem.anySort', 'Any kind of gem'),
    label: t('market.gem.sort', 'Kind of gem'),
    choices: GEM_SORTS.map((sort) => [sort, SORT_WORDS[sort]()]),
  },
  ...LISTS[/** @type {keyof typeof LISTS} */ (picks.gemSort ?? 'plain')](),
];

/** The picks as a read asks them, or null with nothing picked. @param {GemPicks} picks */
export function gemsAsked({ gemSort, gemKind, gemGrade, gemType, gemStone, gemRarity, gemPower }) {
  const asked = Object.entries({
    sort: gemSort,
    kind: gemKind,
    grade: gemGrade,
    type: gemType,
    stone: gemStone,
    rarity: gemRarity,
    power: gemPower,
  });
  const picked = asked.filter(([, value]) => value);
  return picked.length ? Object.fromEntries(picked) : null;
}
