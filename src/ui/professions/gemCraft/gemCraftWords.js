// @ts-check
// The words of a craft with gems, as the four stations' pages, the finished-pieces window and the affix screens say them:
// a gem's strengths, what it gives on each kind of gear, and the nine results of chaos.
import { affixRangeAt } from '../../../net/gemCraftLaw.js';
import { OVERCHARGED_POINTS } from '../../../systems/loot/gemAffixes.js';
import { AFFIX_KINDS } from '../../../systems/loot/lootRarity.js';
import { t } from '../../../systems/textManager.js';

/** The most a craft's odds are shown to: one place after the point under 10%. */
const WHOLE_FROM = 10;
/** A chance of 100 as the pages show it. @param {number} chance */
export const percentWords = (chance) =>
  `${chance >= WHOLE_FROM || Number.isInteger(chance) ? Math.round(chance) : chance.toFixed(1)}%`;

/** @type {Readonly<Record<string, () => string>>} */
const STRENGTH_WORDS = Object.freeze({
  minor: () => t('prof.gem.strength.minor', 'Minor'),
  good: () => t('prof.gem.strength.good', 'Good'),
  strong: () => t('prof.gem.strength.strong', 'Strong'),
  prized: () => t('prof.gem.strength.prized', 'Prized'),
  chaos: () => t('prof.gem.strength.chaos', 'Chaos'),
  twisted: () => t('prof.gem.strength.twisted', 'Twisted'),
});
/** The name of an affix's strength, or of the chaos a gem can roll in its place. @param {string} id */
export const strengthWord = (id) => STRENGTH_WORDS[id]?.() ?? '';

/** What a gem is for. @type {Readonly<Record<string, () => string>>} */
const THEME_WORDS = Object.freeze({
  ruby: () => t('prof.gem.theme.ruby', 'Offense'),
  sapphire: () => t('prof.gem.theme.sapphire', 'Spell power'),
  emerald: () => t('prof.gem.theme.emerald', 'Life'),
  diamond: () => t('prof.gem.theme.diamond', 'Defense'),
  jade: () => t('prof.gem.theme.jade', 'Focus'),
  turquoise: () => t('prof.gem.theme.turquoise', 'Grace'),
  malachite: () => t('prof.gem.theme.malachite', 'Might'),
  amber: () => t('prof.gem.theme.amber', 'Fortune and shadow'),
});
/** What a gem is for on a gathering tool. @type {Readonly<Record<string, () => string>>} */
const TOOL_THEME_WORDS = Object.freeze({
  ruby: () => t('prof.gem.theme.tool.ruby', 'Speed'),
  sapphire: () => t('prof.gem.theme.tool.sapphire', 'Sight'),
  emerald: () => t('prof.gem.theme.tool.emerald', 'Second harvest'),
  diamond: () => t('prof.gem.theme.tool.diamond', 'Care'),
  jade: () => t('prof.gem.theme.tool.jade', 'Timing'),
  turquoise: () => t('prof.gem.theme.tool.turquoise', 'Extra units'),
  malachite: () => t('prof.gem.theme.tool.malachite', 'Yield'),
  amber: () => t('prof.gem.theme.tool.amber', 'Rare finds'),
});
/** What a gem's affixes are about: the same on every kind of gear, and another thing on a gathering tool.
 *  @param {string} kind a gem's kind, `ruby` @param {{ kind: string } | null} [recipe] the piece's, where it is known */
export const gemThemeWord = (kind, recipe = null) =>
  (recipe?.kind === 'tool' ? TOOL_THEME_WORDS : THEME_WORDS)[kind]?.() ?? '';

/** @type {Readonly<Record<string, () => string>>} */
const GRADE_WORDS = Object.freeze({
  chipped: () => t('prof.page.jewel.grade.chipped', 'Chipped'),
  flawed: () => t('prof.page.jewel.grade.flawed', 'Flawed'),
  plain: () => t('prof.gem.grade.plain', 'Plain'),
  flawless: () => t('prof.page.jewel.grade.flawless', 'Flawless'),
  perfect: () => t('prof.page.jewel.grade.perfect', 'Perfect'),
});
/** The name of a gem's grade over its column. @param {string} grade */
export const gemGradeWord = (grade) => GRADE_WORDS[grade]?.() ?? '';

/** Each chaos result's name and what it does. @type {Readonly<Record<string, { name: () => string, does: () => string }>>} */
const CHAOS_WORDS = Object.freeze({
  wild: {
    name: () => t('prof.gem.chaos.wild', 'Wild'),
    does: () => t('prof.gem.chaos.wild.does', 'three Strong affixes from any gem, and you keep one'),
  },
  blessed: {
    name: () => t('prof.gem.chaos.blessed', 'Blessed'),
    does: () => t('prof.gem.chaos.blessed.does', 'a Prized affix at its best value'),
  },
  overcharged: {
    name: () => t('prof.gem.chaos.overcharged', 'Overcharged'),
    does: () =>
      t(
        'prof.gem.chaos.overcharged.does',
        'a Minor affix, {points} more points, and room past ten enchantments with one drawback or bound soul',
        { points: OVERCHARGED_POINTS.toLocaleString('en-US') },
      ),
  },
  twinned: {
    name: () => t('prof.gem.chaos.twinned', 'Twinned'),
    does: () => t('prof.gem.chaos.twinned.does', 'two Good affixes from this gem, so the piece has four'),
  },
  setting: {
    name: () => t('prof.gem.chaos.setting', 'Open Setting'),
    does: () => t('prof.gem.chaos.setting.does', 'a Good affix, and one open socket'),
  },
  twisted: {
    name: () => t('prof.gem.chaos.twisted', 'Twisted'),
    does: () => t('prof.gem.chaos.twisted.does', 'a trade-off, a big gain with a price'),
  },
  cursed: {
    name: () => t('prof.gem.chaos.cursed', 'Cursed'),
    does: () => t('prof.gem.chaos.cursed.does', 'a Strong affix with a drawback'),
  },
  dud: {
    name: () => t('prof.gem.chaos.dud', 'Dud'),
    does: () => t('prof.gem.chaos.dud.does', 'only a Minor affix, but you keep the gem'),
  },
  cracked: {
    name: () => t('prof.gem.chaos.cracked', 'Cracked'),
    does: () => t('prof.gem.chaos.cracked.does', 'a Minor affix, and a quarter of the points lost'),
  },
});
/** A chaos result's name, or '' for a result that is no chaos. @param {string} id */
export const chaosWord = (id) => CHAOS_WORDS[id]?.name() ?? '';
/** What a chaos result does. @param {string} id */
export const chaosDoes = (id) => CHAOS_WORDS[id]?.does() ?? '';

/** The affix kinds whose line has no number. */
const NUMBERLESS = Object.freeze(['enchantment', 'tradeoff']);
/** An affix as a line with the two ends of its values: "+6 to 9% damage". @param {{ id: string, param?: string | number }} row
 *  @param {readonly number[]} range */
export function rangeWords(row, [low, high]) {
  const value =
    low === high || NUMBERLESS.includes(row.id) ? low : t('prof.gem.range', '{low} to {high}', { low, high });
  return AFFIX_KINDS[/** @type {keyof typeof AFFIX_KINDS} */ (row.id)].label({ id: row.id, param: row.param, value });
}
/** A row of a gem's list as a line with the values it can have at a strength. @param {{ id: string, param?: string | number }} row
 *  @param {import('../../../net/gemCraftLaw.js').Strength} strength */
export const affixRangeWords = (row, strength) => rangeWords(row, affixRangeAt(row, strength));
