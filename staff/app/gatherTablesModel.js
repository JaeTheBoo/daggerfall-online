// The Gathering tab's view models: the regional tables as an edit holds them (every region, each resource's chance as a
// percent, and each climate's common tables, each entry's weight), the tables a save sends, the lines that say what an
// edit changes, the change log's rows and the words for the version in force. The service checks every bound again on
// a save (server-account/src/staffGatherTables.js); the page checks only what its fields can get wrong.
import { CLIMATES, REGION_NAMES, BAY_REGION_COUNT } from '../../src/formats/mapsTables.js';
import { COMMON_WEIGHT_MOST, commonShares } from '../../src/net/commonDraws.js';
import { refusalWords } from './actionsModel.js';

/** The most decimals a percent field keeps. */
const PERCENT_DECIMALS = 3;
/** The most decimals a weight field keeps. */
const WEIGHT_DECIMALS = 3;
/** The decimals a share of its kind is written to: enough to tell two close shares apart. */
const SHARE_DECIMALS = 1;
/** The kinds of resource a region holds, in the order a region's section lists them, each with its words. */
export const RESOURCE_KINDS = Object.freeze([
  Object.freeze({ kind: 'vein', name: 'Ore' }),
  Object.freeze({ kind: 'tree', name: 'Tree' }),
  Object.freeze({ kind: 'herb', name: 'Herb' }),
]);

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

/** What names a resource in its region, as the service's check does: its material, or its plant.
 *  @param {{ kind: string, material?: string, herb?: number }} resource */
export const resourceKey = (resource) => (resource.kind === 'herb' ? `plant ${resource.herb}` : String(resource.material));

/**
 * Every resource a region may hold, from the service's choices, each with its key, kind and name; a material with its
 * tier. @param {{ materials: any[], herbs: any[] }} choices
 */
export function resourceChoices(choices) {
  return [
    ...choices.materials.map((choice) => ({ key: choice.material, kind: choice.kind, material: choice.material, tier: choice.tier, name: choice.name })),
    ...choices.herbs.map((choice) => ({ key: `plant ${choice.herb}`, kind: 'herb', herb: choice.herb, name: choice.name })),
  ];
}

/**
 * The materials a climate's common table of `kind` may hold, from the service's choices, each with its key, name and
 * tier; or the herbs, each at the tier it starts at. @param {{ commonMaterials: any[], herbs: any[] }} choices
 * @param {string} kind
 */
export function commonChoices(choices, kind) {
  if (kind === 'herb') return choices.herbs.map((choice) => ({ key: `plant ${choice.herb}`, kind, herb: choice.herb, tier: 1, name: choice.name }));
  return choices.commonMaterials
    .filter((choice) => choice.kind === kind)
    .map((choice) => ({ key: choice.material, kind, material: choice.material, tier: choice.tier, name: choice.name }));
}

/** A material's name from the service's choices, rare or common, else its key. @param {{ materials: any[], commonMaterials: any[] }} choices @param {string} key */
export const materialNameOf = (choices, key) => [...choices.materials, ...choices.commonMaterials].find((choice) => choice.material === key)?.name ?? key;

/** A resource choice in words: its name, and a material's tier. @param {{ name: string, tier?: number }} choice */
export const choiceWords = (choice) => (choice.tier ? `${choice.name} (tier ${choice.tier})` : choice.name);

/** A resource as an edit holds it: its chance as a percent's text beside the number it started from (null for a new
 *  one), and its own list of climates. @param {any} resource @param {number | null} started */
function draftResource(resource, started) {
  const named = resource.kind === 'herb' ? { herb: resource.herb } : { material: resource.material };
  return { kind: resource.kind, ...named, chance: started === null ? '0' : percentText(started), started, climates: [...resource.climates] };
}

/**
 * An edit of `tables`: every region in map order with its resources (none where the tables hold none), the raise as
 * text, each climate's common tables, and copies of every list, so the edit never changes the tables it started from.
 * A field left as it was keeps its exact number. @param {any} tables
 */
export function draftOf(tables) {
  const held = new Map(tables.regions.map((home) => [home.region, home.resources]));
  return {
    surveyor: String(tables.surveyor),
    regions: REGION_CHOICES.map((choice) => ({
      region: choice.id,
      resources: (held.get(choice.id) ?? []).map((resource) => draftResource(resource, resource.chance)),
    })),
    common: draftCommonOf(tables),
  };
}

/** A weight as a field shows it. @param {number} weight */
export const weightText = (weight) => String(Number(weight.toFixed(WEIGHT_DECIMALS)));

/** A weight field's text as a number above 0 up to COMMON_WEIGHT_MOST, or null where it is none. @param {string} text */
export function weightOfText(text) {
  const weight = plainNumberOf(text);
  return weight !== null && weight > 0 && weight <= COMMON_WEIGHT_MOST ? weight : null;
}

/** A common entry as an edit holds it: its tier, and its weight as text beside the number it started from (null for a
 *  new one). @param {{ material?: string, herb?: number, tier: number }} entry @param {number | null} started */
function draftEntry(entry, started) {
  const named = entry.herb === undefined ? { material: entry.material } : { herb: entry.herb };
  return { ...named, tier: entry.tier, weight: started === null ? '1' : weightText(started), started };
}

/** What names a common entry in its table: its material, or its plant. @param {{ material?: string, herb?: number }} entry */
export const entryKey = (entry) => (entry.herb === undefined ? String(entry.material) : `plant ${entry.herb}`);

/** An entry the edit adds to a climate's common table, at weight 1. @param {{ material?: string, herb?: number, tier: number }} choice */
export const newCommonEntry = (choice) => draftEntry(choice, null);

/** A draft entry's weight: the number it started from where its text is still that number's, else its text's.
 *  @param {{ weight: string, started: number | null }} entry */
export const draftWeight = (entry) => (entry.started !== null && entry.weight === weightText(entry.started) ? entry.started : weightOfText(entry.weight));

/** `tables`' common tables as an edit holds them: each kind's, one a climate in climate order. @param {any} tables */
function draftCommonOf(tables) {
  return Object.fromEntries(
    RESOURCE_KINDS.map(({ kind }) => [
      kind,
      CLIMATE_CHOICES.filter((choice) => tables.common[kind][choice.id]).map((choice) => ({
        climate: choice.id,
        entries: tables.common[kind][choice.id].map((/** @type {any} */ entry) => draftEntry(entry, entry.weight)),
      })),
    ]),
  );
}

/**
 * An edit's common tables as a draw reads them: each kind's entries by climate, each with its tier and the weight its
 * field holds, an entry whose field holds no weight yet left out. @param {{ common: any }} draft
 */
export function draftCommon(draft) {
  return Object.fromEntries(
    RESOURCE_KINDS.map(({ kind }) => [
      kind,
      Object.fromEntries(
        draft.common[kind].map((/** @type {any} */ table) => [
          table.climate,
          table.entries
            .map((/** @type {any} */ entry) => ({ ...(entry.herb === undefined ? { material: entry.material } : { herb: entry.herb }), tier: entry.tier, weight: draftWeight(entry) }))
            .filter((/** @type {any} */ entry) => entry.weight !== null),
        ]),
      ),
    ]),
  );
}

/** A climate's common table of a kind in words: `Mountain ores`. @param {string} kind @param {number} climate */
export const commonWords = (kind, climate) => `${climateWords(climate)} ${(RESOURCE_KINDS.find((each) => each.kind === kind)?.name ?? kind).toLowerCase()}s`;

/**
 * The shares a node of `kind` draws over `entries` on read ground, each herb counted in season, by each entry's key
 * (entryKey); Pine's too where it stands in a forest with no tier-1 wood. @param {string} kind
 * @param {Array<{ material?: string, herb?: number, tier: number, weight: number }>} entries
 * @returns {Map<string, number>}
 */
export const sharesByKey = (kind, entries) =>
  new Map(commonShares(/** @type {'vein' | 'tree' | 'herb'} */ (kind), entries).map((share) => [entryKey(share), share.share]));

/** A share in words: `20.5%`. @param {number} share */
export const shareWords = (share) => `${Number((share * 100).toFixed(SHARE_DECIMALS))}%`;

/** A resource the edit adds, at no chance and on no climate yet. @param {{ kind: string, material?: string, herb?: number }} choice */
export const newResource = (choice) => draftResource({ ...choice, climates: [] }, null);

/** A draft resource's chance: the number it started from where its text is still that number's, else its text's.
 *  @param {{ chance: string, started: number | null }} resource */
export const draftChance = (resource) =>
  resource.started !== null && resource.chance === percentText(resource.started) ? resource.started : chanceOfPercent(resource.chance);

/**
 * The tables an edit saves, or the faults its fields hold: `{ tables }` or `{ faults }`. A region with no resource is
 * left out. A climate's common table holds an entry at least. @param {ReturnType<typeof draftOf>} draft
 * @param {number} surveyorMost the largest raise the service takes
 */
export function tablesOfDraft(draft, surveyorMost) {
  const faults = [];
  // an empty field is 0, under the bound
  const surveyor = Number(draft.surveyor);
  if (!(surveyor >= 1 && surveyor <= surveyorMost)) faults.push(`The Surveyor's raise must be from 1 to ${surveyorMost}.`);
  const regions = [];
  for (const home of draft.regions) {
    if (!home.resources.length) continue;
    const resources = home.resources.map((resource) => {
      const named = resource.kind === 'herb' ? { herb: resource.herb } : { material: resource.material };
      return { kind: resource.kind, ...named, chance: draftChance(resource), climates: [...resource.climates] };
    });
    if (resources.some((resource) => resource.chance === null)) faults.push(`${regionWords(home.region)}: each chance must be a percent from 0 to 100.`);
    regions.push({ region: home.region, resources });
  }
  /** @type {Record<string, Record<number, object[]>>} */
  const common = {};
  for (const { kind } of RESOURCE_KINDS) {
    common[kind] = {};
    for (const table of draft.common[kind]) {
      const entries = table.entries.map((/** @type {any} */ entry) => ({
        ...(kind === 'herb' ? { herb: entry.herb, tier: entry.tier } : { material: entry.material }),
        weight: draftWeight(entry),
      }));
      if (!entries.length) faults.push(`${commonWords(kind, table.climate)}: keep one at least.`);
      if (entries.some((entry) => entry.weight === null)) faults.push(`${commonWords(kind, table.climate)}: each weight must be a number above 0, up to ${COMMON_WEIGHT_MOST}.`);
      common[kind][table.climate] = entries;
    }
  }
  return faults.length ? { faults } : { tables: { surveyor, regions, common } };
}

/** A region's resources counted by kind, in words: `2 ores, 1 herb`, or `None`. @param {Array<{ kind: string }>} resources */
export function regionCountWords(resources) {
  const said = RESOURCE_KINDS.map(({ kind, name }) => ({ count: resources.filter((resource) => resource.kind === kind).length, name: name.toLowerCase() }))
    .filter(({ count }) => count > 0)
    .map(({ count, name }) => `${count} ${name}${count === 1 ? '' : 's'}`);
  return said.length ? said.join(', ') : 'None';
}

/**
 * Whether an ore held at `chance` makes its region a main source of it, where a Motherlode of it rises: at its tier's
 * chance at a main source or more. @param {{ kind: string, tier?: number }} resource @param {number | null} chance
 * @param {Record<number, number>} mainChances each tier's chance at a main source, as the service answers them
 */
export const isMainSource = (resource, chance, mainChances) =>
  resource.kind === 'vein' && chance !== null && chance >= (mainChances[/** @type {number} */ (resource.tier)] ?? Infinity);

/** A list of climates in words, or `no climate`. @param {readonly number[]} climates */
export const climatesWords = (climates) => (climates.length ? climates.map(climateWords).join(', ') : 'no climate');

// ═══ ONE RESOURCE IN EVERY REGION: each answers a new edit and how many regions it changed, or a fault ═══

/** A count of regions in words: `1 region`, `71 regions`. @param {number} count */
export const regionsWords = (count) => `${count} region${count === 1 ? '' : 's'}`;

/** Each region of `draft` that holds `key`, in map order, with the resource it holds. @param {ReturnType<typeof draftOf>} draft @param {string} key */
const holdingsOf = (draft, key) =>
  draft.regions.flatMap((home) => home.resources.filter((resource) => resourceKey(resource) === key).map((resource) => ({ region: home.region, resource })));

/** Every resource named `key` in `draft`, one a region that holds it. @param {ReturnType<typeof draftOf>} draft @param {string} key */
const heldAcross = (draft, key) => holdingsOf(draft, key).map(({ resource }) => resource);

/**
 * Each region of `draft` that holds `key`, in map order, as the edit holds it now: its name, and its climates and
 * chance in words for its hint. @param {ReturnType<typeof draftOf>} draft @param {string} key
 */
export function acrossHolders(draft, key) {
  return holdingsOf(draft, key).map(({ region, resource }) => {
    const chance = draftChance(resource);
    const climates = resource.climates.length ? resource.climates.map(climateWords).join(', ') : 'none';
    return { region, name: regionWords(region), hint: `Climates: ${climates}. Chance: ${chance === null ? 'not a percent yet' : chanceWords(chance)}.` };
  });
}

/**
 * What an edit holds of one resource across every region: how many regions hold it, its chances there (each with how
 * many regions hold it at that chance, in map order), the climates every one of them grows it on, and whether they all
 * grow it on just those. @param {ReturnType<typeof draftOf>} draft @param {string} key the resource's key (resourceKey)
 */
export function resourceAcross(draft, key) {
  const held = heldAcross(draft, key);
  const chances = new Map();
  for (const resource of held) chances.set(resource.chance, (chances.get(resource.chance) ?? 0) + 1);
  const climates = held.length ? CLIMATE_CHOICES.map((choice) => choice.id).filter((climate) => held.every((resource) => resource.climates.includes(climate))) : [];
  return {
    regions: held.length,
    chances: [...chances].map(([chance, count]) => ({ chance, count })),
    climates,
    climatesAlike: held.every((resource) => resource.climates.length === climates.length),
  };
}

/** What `resourceAcross` found, in words. @param {ReturnType<typeof resourceAcross>} across */
export function acrossWords(across) {
  if (!across.regions) return 'No region holds it.';
  const chances = across.chances.map(({ chance, count }) => `${chance}% in ${count}`).join(', ');
  const climates = across.climatesAlike
    ? `On ${climatesWords(across.climates)} in each.`
    : `Its climates differ by region. ${across.climates.length ? `Each has ${climatesWords(across.climates)}.` : 'No climate is in all.'}`;
  return `In ${regionsWords(across.regions)}, at ${chances}. ${climates}`;
}

/**
 * `draft` with each resource named `key` passed through `change`, and how many it changed.
 * @param {ReturnType<typeof draftOf>} draft @param {string} key @param {(resource: any) => any} change
 */
function changedAcross(draft, key, change) {
  let count = 0;
  const regions = draft.regions.map((home) => ({
    region: home.region,
    resources: home.resources.map((resource) => {
      if (resourceKey(resource) !== key) return resource;
      count += 1;
      return change(resource);
    }),
  }));
  return { draft: { ...draft, regions }, count };
}

/** What an edit across every region says of a chance field that holds no percent. */
const PERCENT_FAULT = 'The spawn chance must be a percent from 0 to 100.';

/** Every region that holds `key` holds it at the percent `chanceText`. @param {ReturnType<typeof draftOf>} draft @param {string} key @param {string} chanceText */
export function acrossChance(draft, key, chanceText) {
  if (chanceOfPercent(chanceText) === null) return { fault: PERCENT_FAULT };
  return changedAcross(draft, key, (resource) => ({ ...resource, chance: chanceText.trim(), climates: [...resource.climates] }));
}

/**
 * Every region's chance for `key` times `factorText`, each kept exact, so main and lesser sources keep their ratio.
 * A fault where the factor is no number of 0 or more, a region's chance is no percent, or one would pass 100%.
 * @param {ReturnType<typeof draftOf>} draft @param {string} key @param {string} factorText
 */
export function acrossScale(draft, key, factorText) {
  const factor = Number(String(factorText ?? '').trim());
  if (!String(factorText ?? '').trim() || !Number.isFinite(factor) || factor < 0) return { fault: 'Scale by a number of 0 or more.' };
  const chances = heldAcross(draft, key).map(draftChance);
  if (chances.includes(null)) return { fault: 'A region holds it at a chance that is no percent. Fix that region first.' };
  const past = chances.filter((chance) => /** @type {number} */ (chance) * factor > 1).length;
  if (past) return { fault: `That puts it past 100% in ${regionsWords(past)}.` };
  return changedAcross(draft, key, (resource) => {
    const scaled = /** @type {number} */ (draftChance(resource)) * factor;
    return { ...resource, chance: percentText(scaled), started: scaled, climates: [...resource.climates] };
  });
}

/** Every region that holds `key` grows it on `climates`. @param {ReturnType<typeof draftOf>} draft @param {string} key @param {readonly number[]} climates */
export const acrossClimates = (draft, key, climates) => changedAcross(draft, key, (resource) => ({ ...resource, climates: [...climates] }));

/**
 * Every region that does not hold `choice` holds it at the percent `chanceText` on `climates`.
 * @param {ReturnType<typeof draftOf>} draft @param {{ key: string, kind: string, material?: string, herb?: number }} choice
 * @param {string} chanceText @param {readonly number[]} climates
 */
export function acrossAdd(draft, choice, chanceText, climates) {
  if (chanceOfPercent(chanceText) === null) return { fault: PERCENT_FAULT };
  let count = 0;
  const regions = draft.regions.map((home) => {
    if (home.resources.some((resource) => resourceKey(resource) === choice.key)) return home;
    count += 1;
    return { region: home.region, resources: [...home.resources, { ...newResource(choice), chance: chanceText.trim(), climates: [...climates] }] };
  });
  return { draft: { ...draft, regions }, count };
}

/** No region holds `key`. @param {ReturnType<typeof draftOf>} draft @param {string} key */
export function acrossTakeOut(draft, key) {
  let count = 0;
  const regions = draft.regions.map((home) => {
    const kept = home.resources.filter((resource) => resourceKey(resource) !== key);
    count += home.resources.length - kept.length;
    return kept.length === home.resources.length ? home : { region: home.region, resources: kept };
  });
  return { draft: { ...draft, regions }, count };
}

/**
 * What an edit across every region did, in words: `done` and the regions it changed, or `none` where it changed none.
 * @param {string} done what it did, up to the regions: `Taken out of` @param {number} count @param {string} none
 */
export const acrossDoneWords = (done, count, none) => (count ? `${done} ${regionsWords(count)}. Save to keep it.` : none);

/** What `after` adds to `before` and takes from it, in words: `+ Mountain, - Swamp`. */
function listChange(before, after, wordsOf) {
  const added = after.filter((item) => !before.includes(item)).map((item) => `+ ${wordsOf(item)}`);
  const taken = before.filter((item) => !after.includes(item)).map((item) => `- ${wordsOf(item)}`);
  return [...added, ...taken].join(', ');
}

/** A chance in words where it is one, else `0%`. @param {number} chance */
const addedWords = (chance) => (chance > 0 ? chanceWords(chance) : '0%');

/**
 * The lines that say what `after` changes from `before`, one a change: the raise, then each region's resources added,
 * changed and taken out, in map order. Each material and herb is named by `names`.
 * @param {any} before @param {any} after
 * @param {{ material: (key: string) => string, herb: (herb: number) => string }} names
 */
export function tablesChanges(before, after, names) {
  const lines = [];
  if (before.surveyor !== after.surveyor) lines.push(`The Surveyor's raise: x${before.surveyor} to x${after.surveyor}.`);
  const nameOf = (/** @type {any} */ resource) => (resource.kind === 'herb' ? names.herb(resource.herb) : names.material(resource.material));
  const resourcesIn = (/** @type {any} */ tables, /** @type {number} */ region) =>
    new Map((tables.regions.find((home) => home.region === region)?.resources ?? []).map((resource) => [resourceKey(resource), resource]));
  const regions = [...new Set([...before.regions, ...after.regions].map((home) => home.region))].sort((first, second) => first - second);
  for (const region of regions) {
    const was = resourcesIn(before, region);
    const now = resourcesIn(after, region);
    const where = (/** @type {any} */ resource) => `${regionWords(region)}, ${nameOf(resource)}`;
    for (const [key, resource] of now) {
      const old = was.get(key);
      if (!old) {
        lines.push(`${where(resource)}: added at ${addedWords(resource.chance)} on ${climatesWords(resource.climates)}.`);
        continue;
      }
      const changed = [];
      if (old.chance !== resource.chance) changed.push(`chance ${chanceWords(old.chance)} to ${chanceWords(resource.chance)}`);
      const climates = listChange(old.climates, resource.climates, climateWords);
      if (climates) changed.push(`climates ${climates}`);
      if (changed.length) lines.push(`${where(resource)}: ${changed.join('; ')}.`);
    }
    for (const [key, resource] of was) if (!now.has(key)) lines.push(`${where(resource)}: taken out.`);
  }
  return [...lines, ...commonChanges(before.common, after.common, nameOf)];
}

/**
 * The lines that say what `after`'s common tables change from `before`'s, one a change, kind by kind and climate by
 * climate: each entry added, changed in weight or tier, and taken out.
 * @param {any} before @param {any} after @param {(entry: any) => string} nameOf an entry's name
 */
function commonChanges(before, after, nameOf) {
  const lines = [];
  for (const { kind } of RESOURCE_KINDS) {
    for (const climate of CLIMATE_CHOICES.map((choice) => choice.id)) {
      const was = new Map((before?.[kind]?.[climate] ?? []).map((/** @type {any} */ entry) => [entryKey(entry), entry]));
      const now = new Map((after?.[kind]?.[climate] ?? []).map((/** @type {any} */ entry) => [entryKey(entry), entry]));
      const where = (/** @type {any} */ entry) => `${commonWords(kind, climate)}, ${nameOf({ kind, ...entry })}`;
      for (const [key, entry] of now) {
        const old = was.get(key);
        if (!old) {
          lines.push(`${where(entry)}: added at ${kind === 'herb' ? `tier ${entry.tier}, ` : ''}weight x${entry.weight}.`);
          continue;
        }
        const changed = [];
        if (kind === 'herb' && old.tier !== entry.tier) changed.push(`tier ${old.tier} to ${entry.tier}`);
        if (old.weight !== entry.weight) changed.push(`weight x${old.weight} to x${entry.weight}`);
        if (changed.length) lines.push(`${where(entry)}: ${changed.join('; ')}.`);
      }
      for (const [key, entry] of was) if (!now.has(key)) lines.push(`${where(entry)}: taken out.`);
    }
  }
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
