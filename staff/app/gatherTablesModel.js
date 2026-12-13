// The Gathering tab's view models: the regional tables as an edit holds them (chances as percents), the tables a save
// sends, the lines that say what an edit changes, the change log's rows and the words for the version in force. The
// service checks every bound again on a save (server-account/src/staffGatherTables.js); the page checks only what its
// fields can get wrong.
import { CLIMATES, REGION_NAMES, BAY_REGION_COUNT } from '../../src/formats/mapsTables.js';
import { refusalWords } from './actionsModel.js';

/** The tiers the regional tables give a chance for. */
export const GATHER_TIERS = Object.freeze([4, 5, 6]);
/** The most decimals a percent field keeps. */
const PERCENT_DECIMALS = 3;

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
/** Every region a home may be, in map order. */
export const REGION_CHOICES = Object.freeze(REGION_NAMES.map((_, region) => Object.freeze({ id: region, name: regionWords(region) })));

/** A climate's words. @param {number} climate */
export const climateWords = (climate) => CLIMATE_CHOICES.find((choice) => choice.id === climate)?.name ?? `Climate ${climate}`;

/** A chance as a percent's text, as a field shows it. @param {number} chance */
export const percentText = (chance) => String(Number((chance * 100).toFixed(PERCENT_DECIMALS)));

/** A chance in words: `10% (1 in 10)`, or `never`. @param {number} chance */
export function chanceWords(chance) {
  if (!(chance > 0)) return 'never';
  return `${percentText(chance)}% (1 in ${Number((1 / chance).toFixed(1))})`;
}

/** A percent field's text as a chance from 0 to 1, or null where it is none. @param {string} text */
export function chanceOfPercent(text) {
  const trimmed = String(text ?? '').trim();
  if (!/^\d+(\.\d+)?$/.test(trimmed)) return null;
  const percent = Number(trimmed);
  return percent <= 100 ? percent / 100 : null;
}

/**
 * An edit of `tables`: each chance as a percent's text, the raise as text, and copies of every list, so the edit never
 * changes the tables it started from. It keeps those (`start`): a field left as it was keeps its exact number.
 * @param {any} tables
 */
export function draftOf(tables) {
  return {
    start: tables,
    chances: Object.fromEntries(GATHER_TIERS.map((tier) => [tier, percentText(tables.chances[tier] ?? 0)])),
    surveyor: String(tables.surveyor),
    herbChance: percentText(tables.herbChance),
    materials: tables.materials.map((entry) => ({ material: entry.material, kind: entry.kind, climates: [...entry.climates], full: [...entry.full], half: [...entry.half] })),
    herbs: tables.herbs.map((home) => ({ herb: home.herb, climates: [...home.climates], homes: [...home.homes] })),
  };
}

/**
 * The tables an edit saves, or the faults its fields hold: `{ tables }` or `{ faults }`.
 * @param {ReturnType<typeof draftOf>} draft @param {number} surveyorMost the largest raise the service takes
 */
export function tablesOfDraft(draft, surveyorMost) {
  const faults = [];
  /** A percent field's chance: the start's exact number where the text is still the start's. */
  const chanceOf = (/** @type {string} */ text, /** @type {number} */ started) => (text === percentText(started) ? started : chanceOfPercent(text));
  const chances = {};
  for (const tier of GATHER_TIERS) {
    chances[tier] = chanceOf(draft.chances[tier], draft.start.chances[tier] ?? 0);
    if (chances[tier] === null) faults.push(`Tier ${tier}'s chance must be a percent from 0 to 100.`);
  }
  // an empty field is 0, under the bound
  const surveyor = Number(draft.surveyor);
  if (!(surveyor >= 1 && surveyor <= surveyorMost)) faults.push(`The Surveyor's raise must be from 1 to ${surveyorMost}.`);
  const herbChance = chanceOf(draft.herbChance, draft.start.herbChance);
  if (herbChance === null) faults.push("The home herb's chance must be a percent from 0 to 100.");
  if (faults.length) return { faults };
  return {
    tables: {
      chances,
      surveyor,
      herbChance,
      materials: draft.materials.map((entry) => ({ material: entry.material, kind: entry.kind, climates: [...entry.climates], full: [...entry.full], half: [...entry.half] })),
      herbs: draft.herbs.map((home) => ({ herb: home.herb, climates: [...home.climates], homes: [...home.homes] })),
    },
  };
}

/** What `after` adds to `before` and takes from it, in words: `+ Skyrim, - Morrowind`. */
function listChange(before, after, wordsOf) {
  const added = after.filter((item) => !before.includes(item)).map((item) => `+ ${wordsOf(item)}`);
  const taken = before.filter((item) => !after.includes(item)).map((item) => `- ${wordsOf(item)}`);
  return [...added, ...taken].join(', ');
}

/**
 * The lines that say what `after` changes from `before`, one a change. Each material and herb is named by `names`.
 * @param {any} before @param {any} after
 * @param {{ material: (key: string) => string, herb: (herb: number) => string }} names
 */
export function tablesChanges(before, after, names) {
  const lines = [];
  for (const tier of GATHER_TIERS) {
    if (before.chances[tier] !== after.chances[tier]) lines.push(`Tier ${tier}'s chance: ${chanceWords(before.chances[tier])} to ${chanceWords(after.chances[tier])}.`);
  }
  if (before.surveyor !== after.surveyor) lines.push(`The Surveyor's raise: x${before.surveyor} to x${after.surveyor}.`);
  if (before.herbChance !== after.herbChance) lines.push(`A home herb's chance: ${chanceWords(before.herbChance)} to ${chanceWords(after.herbChance)}.`);
  const parts = [
    ['climates', 'climates', climateWords],
    ['full', 'main sources', regionWords],
    ['half', 'lesser sources', regionWords],
  ];
  const sides = (key, list, nameOf, fields) => {
    const was = new Map(before[list].map((entry) => [entry[key], entry]));
    const now = new Map(after[list].map((entry) => [entry[key], entry]));
    for (const [id, entry] of now) {
      const old = was.get(id);
      if (!old) {
        lines.push(`${nameOf(id)}: added.`);
        continue;
      }
      const changed = fields.map(([field, words, wordsOf]) => [words, listChange(old[field], entry[field], wordsOf)]).filter(([, change]) => change);
      if (changed.length) lines.push(`${nameOf(id)}: ${changed.map(([words, change]) => `${words} ${change}`).join('; ')}.`);
    }
    for (const id of was.keys()) if (!now.has(id)) lines.push(`${nameOf(id)}: taken out.`);
  };
  sides('material', 'materials', names.material, parts);
  sides('herb', 'herbs', names.herb, [parts[0], ['homes', 'homes', regionWords]]);
  return lines;
}

/**
 * The change log's rows, newest first: each version's words, when it was saved and by whom, when it comes in force, its
 * note, and whether it is in force now, waits, or came before. @param {any[]} log @param {number} nowMs
 * @param {number | null} inForce the version in force now @param {(seconds: number) => string} when a time's words
 */
export function logRows(log, nowMs, inForce, when) {
  return log.map((entry) => {
    const state = entry.v === inForce ? 'in-force' : entry.from > nowMs ? 'waiting' : 'earlier';
    const stateWords = { 'in-force': 'In force now', waiting: `Comes in force ${when(entry.from / 1000)}`, earlier: 'Came before' }[state];
    return { v: entry.v, title: `Version ${entry.v}`, saved: `Saved ${when(entry.savedAt)} by ${entry.savedBy}`, note: entry.note, state, stateWords };
  });
}

/** What is in force now and what waits, in words. @param {any} read the service's read @param {(seconds: number) => string} when */
export function forceWords(read, when) {
  const now = read.inForce === null ? "The code's own tables are in force." : `Version ${read.inForce} is in force.`;
  const waiting = read.log.filter((entry) => entry.from > read.nowMs).map((entry) => entry.v).sort((a, b) => a - b);
  const next = waiting.length ? ` Version ${waiting.at(-1)} comes in force ${when(read.log.find((entry) => entry.v === waiting.at(-1)).from / 1000)}.` : '';
  return `${now}${next}`;
}

/** The words after a save: its number and when it comes in force. @param {{ v: number, from: number }} saved @param {(seconds: number) => string} when */
export const savedWords = (saved, when) => `Saved as version ${saved.v}. It comes in force ${when(saved.from / 1000)}, and each pixel takes it at its next roll.`;

/** The Gathering tab's refusals, in plain words. @param {unknown} error */
export function gatherRefusalWords(error) {
  const words = {
    'gather-tables-bad': 'The service refused these tables: a value is out of bounds.',
    'gather-tables-same': 'These tables are the same as the newest version. Change something first.',
    'no-gather-version': 'No version has that number.',
    'staff-note': 'Write a note that says why, in 200 letters or fewer.',
  };
  return words[/** @type {string} */ (error)] ?? refusalWords(error);
}
