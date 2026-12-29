// @ts-check
// The Gathering tab's fields and the words both parts of its edit share: a region's and a climate's names, a chance as a
// percent's text and back, a weight's, and a list's change in words. The page checks only what a field can get wrong.
import { CLIMATES, REGION_NAMES, BAY_REGION_COUNT } from '../../src/formats/mapsTables.js';
import { COMMON_WEIGHT_MOST } from '../../src/net/commonDraws.js';

/** The most decimals a percent field keeps. */
const PERCENT_DECIMALS = 3;
/** The most decimals a weight field keeps. */
const WEIGHT_DECIMALS = 3;

/** The climates a node stands in, each with its words: every climate but the sea's. */
export const CLIMATE_CHOICES = Object.freeze(
  Object.entries(CLIMATES)
    .filter(([name]) => name !== 'Ocean')
    .map(([name, id]) => Object.freeze({ id, name: name.replace(/([a-z])([A-Z0-9])/g, '$1 $2') })),
);

/** A region's words: its name, and past the Bay that it is a province's. @param {number} region */
export function regionWords(region) {
  const name = REGION_NAMES[region] || `Region ${region}`;
  return region >= BAY_REGION_COUNT ? `${name} (past the Bay)` : name;
}
/** Every region, in map order: each is a section of the edit. */
export const REGION_CHOICES = Object.freeze(
  REGION_NAMES.map((_, region) => Object.freeze({ id: region, name: regionWords(region) })),
);

/** A climate's words. @param {number} climate */
export const climateWords = (climate) =>
  CLIMATE_CHOICES.find((choice) => choice.id === climate)?.name ?? `Climate ${climate}`;

/** A chance as a percent's text, as a field shows it. @param {number} chance */
export const percentText = (chance) => String(Number((chance * 100).toFixed(PERCENT_DECIMALS)));

/** A chance in words: `10% (1 in 10)`, or `never`. @param {number} chance */
export function chanceWords(chance) {
  if (!(chance > 0)) return 'never';
  return `${percentText(chance)}% (1 in ${Number((1 / chance).toFixed(1))})`;
}

/** A field's text as the plain number it holds, with no sign, or null where it holds none. @param {string} text */
function plainNumberOf(text) {
  const trimmed = String(text ?? '').trim();
  return /^\d+(\.\d+)?$/.test(trimmed) ? Number(trimmed) : null;
}

/** A percent field's text as a chance from 0 to 1, or null where it is none. @param {string} text */
export function chanceOfPercent(text) {
  const percent = plainNumberOf(text);
  return percent !== null && percent <= 100 ? percent / 100 : null;
}

/** A weight as a field shows it. @param {number} weight */
export const weightText = (weight) => String(Number(weight.toFixed(WEIGHT_DECIMALS)));

/** A number field's text as a number from 0 up to `most`, or null where it is none. @param {string} text @param {number} most */
export function numberOfText(text, most) {
  const number = plainNumberOf(text);
  return number !== null && number <= most ? number : null;
}

/** A weight field's text as a number above 0 up to `most`, or null where it is none.
 *  @param {string} text @param {number} [most] */
export const weightOfText = (text, most = COMMON_WEIGHT_MOST) => numberOfText(text, most) || null;

/** A list of climates in words, or `no climate`. @param {readonly number[]} climates */
export const climatesWords = (climates) => (climates.length ? climates.map(climateWords).join(', ') : 'no climate');

/** The climates `after` adds to `before` and takes from it, in words: `+ Mountain, - Swamp`.
 *  @param {readonly number[]} before @param {readonly number[]} after */
export function climatesChange(before, after) {
  const added = after.filter((climate) => !before.includes(climate)).map((climate) => `+ ${climateWords(climate)}`);
  const taken = before.filter((climate) => !after.includes(climate)).map((climate) => `- ${climateWords(climate)}`);
  return [...added, ...taken].join(', ');
}
