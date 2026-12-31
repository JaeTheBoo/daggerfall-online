// @ts-check
// The Gathering tab's gem table as an edit holds it (src/net/gemTables.js): how many gem veins a square of each climate
// stands, a dungeon's chance of its own vein, each region's gems with their weights and climates, and its Amber Trees'
// share of its trees. Every number is its field's text beside the number it started from. Answers the table a save
// sends or the faults its fields hold, and the lines that say what the edit changes.
import {
  CLIMATE_CHOICES,
  REGION_CHOICES,
  chanceOfPercent,
  chanceWords,
  climateWords,
  climatesChange,
  climatesWords,
  numberOfText,
  percentText,
  regionWords,
  weightOfText,
  weightText,
} from './gatherFields.js';
import { GEM_COUNT_MOST, GEM_DEFAULTS, GEM_WEIGHT_MOST, VEIN_GEM_KINDS } from '../../src/net/gemTables.js';

/**
 * @typedef {import('../../src/net/gemTables.js').GemTables} GemTables
 * @typedef {{ text: string, started: number | null }} DraftNumber a field's text, and the number it started from (null
 *   for a new field)
 * @typedef {{ gem: string, weight: DraftNumber, climates: number[] }} DraftGem
 * @typedef {{ share: DraftNumber, climates: number[] }} DraftAmber
 * @typedef {{ region: number, gems: DraftGem[], amber: DraftAmber | null }} DraftGemRegion
 * @typedef {{ dungeon: DraftNumber, counts: { climate: number, count: DraftNumber }[], regions: DraftGemRegion[] }} DraftGems
 */

/** What a new Amber Tree share starts at, in per cent. */
const NEW_SHARE = '0';
/** What a new gem weighs. */
const NEW_WEIGHT = '1';

/** A gem kind's name: `Ruby`. @param {string} gem */
export const gemName = (gem) => gem.replace(/^./, (first) => first.toUpperCase());
/** A gem's own weight field and its count's hold plain numbers; a chance's holds a percent.
 *  @param {number} number @returns {DraftNumber} */
const plainField = (number) => ({ text: weightText(number), started: number });
/** @param {number} chance @returns {DraftNumber} */
const percentField = (chance) => ({ text: percentText(chance), started: chance });

/** A field's number: the exact one it started from while its text is still that number's, else its text's, or null.
 *  @param {DraftNumber} field @param {(number: number) => string} textOf @param {(text: string) => number | null} numberOf */
const numberOf = ({ text, started }, textOf, numberOf) =>
  started !== null && text === textOf(started) ? started : numberOf(text);
/** The number of gem veins a count's field holds, or null. @param {DraftNumber} field */
const countOf = (field) => numberOf(field, weightText, (text) => numberOfText(text, GEM_COUNT_MOST));
/** The weight a gem's field holds, or null. @param {DraftNumber} field */
export const gemWeightOf = (field) => numberOf(field, weightText, (text) => weightOfText(text, GEM_WEIGHT_MOST));
/** The chance a percent field holds, or null. @param {DraftNumber} field */
export const gemChanceOf = (field) => numberOf(field, percentText, chanceOfPercent);

/** The gem table of saved tables: the code's own for a version saved before gems had one, as the service reads it.
 *  @param {{ gems?: GemTables }} tables @returns {GemTables} */
export const gemsOfTables = (tables) => tables.gems ?? GEM_DEFAULTS;

/** A gem table as an edit holds it: every region of the map in its order, those with nothing too.
 *  @param {GemTables} gems @returns {DraftGems} */
export function draftGemsOf(gems) {
  const held = new Map(gems.regions.map((home) => [home.region, home]));
  return {
    dungeon: percentField(gems.dungeon),
    counts: CLIMATE_CHOICES.filter(({ id }) => gems.counts[id] !== undefined).map(({ id }) => ({
      climate: id,
      count: plainField(gems.counts[id]),
    })),
    regions: REGION_CHOICES.map(({ id }) => {
      const home = held.get(id);
      return {
        region: id,
        gems: (home?.gems ?? []).map(({ gem, weight, climates }) => ({
          gem,
          weight: plainField(weight),
          climates: [...climates],
        })),
        amber: home?.amber ? { share: percentField(home.amber.share), climates: [...home.amber.climates] } : null,
      };
    }),
  };
}

/** A gem the edit adds to a region: on no climate yet. @param {string} gem @returns {DraftGem} */
export const newGem = (gem) => ({ gem, weight: { text: NEW_WEIGHT, started: null }, climates: [] });
/** Amber Trees the edit adds to a region: none of its trees, and on no climate yet. @returns {DraftAmber} */
export const newAmber = () => ({ share: { text: NEW_SHARE, started: null }, climates: [] });
/** The gems a region does not hold yet. @param {DraftGemRegion} home */
export const freeGems = (home) => VEIN_GEM_KINDS.filter((kind) => !home.gems.some((row) => row.gem === kind));

/** What a region holds, in words: `Ruby, Diamond, Amber Trees`, or `None`. @param {DraftGemRegion} home */
export function gemRegionWords({ gems, amber }) {
  const held = [...gems.map((row) => gemName(row.gem)), ...(amber ? ['Amber Trees'] : [])];
  return held.length ? held.join(', ') : 'None';
}

/** How often a region's vein is of one gem, on each climate it stands on, in words: `100% on Mountain`. A gem whose own
 *  weight is no number yet has no share. @param {DraftGemRegion} home @param {DraftGem} row */
export function gemShareWords(home, row) {
  const own = gemWeightOf(row.weight);
  if (own === null) return '';
  return row.climates
    .map((climate) => {
      const whole = home.gems
        .filter((other) => other.climates.includes(climate))
        .reduce((sum, other) => sum + (gemWeightOf(other.weight) ?? 0), 0);
      return `${Math.round((own / whole) * 100)}% on ${climateWords(climate)}`;
    })
    .join(', ');
}

/**
 * The gem table an edit saves, with the faults its fields hold: a table with any fault is not to be sent.
 * @param {DraftGems} draft @returns {{ gems: any, faults: string[] }}
 */
export function gemsOfDraft(draft) {
  const faults = [];
  const dungeon = gemChanceOf(draft.dungeon);
  if (dungeon === null) faults.push("A dungeon's chance of a gem vein must be a percent from 0 to 100.");
  const counts = Object.fromEntries(draft.counts.map(({ climate, count }) => [climate, countOf(count)]));
  if (Object.values(counts).includes(null))
    faults.push(`Each climate's gem veins must be a number from 0 to ${GEM_COUNT_MOST}.`);
  const regions = draft.regions
    .filter((home) => home.gems.length > 0 || home.amber)
    .map((home) => ({
      region: home.region,
      gems: home.gems.map(({ gem, weight, climates }) => ({
        gem,
        weight: gemWeightOf(weight),
        climates: [...climates],
      })),
      amber: home.amber && { share: gemChanceOf(home.amber.share), climates: [...home.amber.climates] },
    }));
  for (const home of regions) {
    const where = regionWords(home.region);
    if (home.gems.some((row) => row.weight === null))
      faults.push(`${where}: each gem's weight must be a number above 0, up to ${GEM_WEIGHT_MOST}.`);
    if (home.amber && home.amber.share === null)
      faults.push(`${where}: its Amber Trees' share must be a percent from 0 to 100.`);
  }
  return { gems: { counts, dungeon, regions }, faults };
}

/** What a share of the trees is in words: `12.5% (1 in 8) of its trees`, or `none of its trees`. @param {number} share */
export const amberShareWords = (share) => `${share > 0 ? chanceWords(share) : 'none'} of its trees`;

/** The lines for one region's change of its gems. @param {string} where @param {any} was @param {any} now */
function regionGemChanges(where, was, now) {
  const lines = [];
  const rowsOf = (/** @type {any} */ home) =>
    new Map((home?.gems ?? []).map((/** @type {any} */ row) => [row.gem, row]));
  const [before, after] = [rowsOf(was), rowsOf(now)];
  for (const [gem, row] of after) {
    const old = before.get(gem);
    if (!old) {
      lines.push(
        `${where}, ${gemName(gem)} veins: added at weight ${weightText(row.weight)} on ${climatesWords(row.climates)}.`,
      );
      continue;
    }
    const changed = [];
    if (old.weight !== row.weight) changed.push(`weight ${weightText(old.weight)} to ${weightText(row.weight)}`);
    const climates = climatesChange(old.climates, row.climates);
    if (climates) changed.push(`climates ${climates}`);
    if (changed.length) lines.push(`${where}, ${gemName(gem)} veins: ${changed.join('; ')}.`);
  }
  for (const gem of before.keys()) if (!after.has(gem)) lines.push(`${where}, ${gemName(gem)} veins: taken out.`);
  return lines;
}

/** The line for one region's change of its Amber Trees, or none. @param {string} where @param {any} was @param {any} now */
function amberChanges(where, was, now) {
  const tree = `${where}, Amber Trees`;
  if (!was && !now) return [];
  if (!now) return [`${tree}: taken out.`];
  if (!was) return [`${tree}: added at ${amberShareWords(now.share)} on ${climatesWords(now.climates)}.`];
  const changed = [];
  if (was.share !== now.share) changed.push(`share ${chanceWords(was.share)} to ${chanceWords(now.share)}`);
  const climates = climatesChange(was.climates, now.climates);
  if (climates) changed.push(`climates ${climates}`);
  return changed.length ? [`${tree}: ${changed.join('; ')}.`] : [];
}

/** The lines that say what `after` changes from `before`, one a change: the counts, the dungeons' chance, then each
 *  region in map order. @param {GemTables} before @param {GemTables} after */
export function gemChanges(before, after) {
  const homeIn = (/** @type {GemTables} */ gems, /** @type {number} */ region) =>
    gems.regions.find((home) => home.region === region);
  const counts = CLIMATE_CHOICES.filter(({ id }) => before.counts[id] !== after.counts[id]).map(
    ({ id, name }) => `${name}: gem veins a square ${before.counts[id]} to ${after.counts[id]}.`,
  );
  const dungeon =
    before.dungeon === after.dungeon
      ? []
      : [`A dungeon's gem vein: ${chanceWords(before.dungeon)} to ${chanceWords(after.dungeon)}.`];
  const regions = REGION_CHOICES.flatMap(({ id }) => {
    const [was, now] = [homeIn(before, id), homeIn(after, id)];
    const where = regionWords(id);
    return [...regionGemChanges(where, was, now), ...amberChanges(where, was?.amber, now?.amber)];
  });
  return [...counts, ...dungeon, ...regions];
}
