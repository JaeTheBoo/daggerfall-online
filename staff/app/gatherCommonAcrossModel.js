// @ts-check
// The Every climate panel's view models: one common entry across every climate's table of its kind. Each change answers
// a new edit and how many climates it changed, or a fault, and never changes the edit it was handed. A table keeps one
// entry at least, so taking an entry out everywhere keeps it where it is the only one.
import { COMMON_WEIGHT_MOST, HERB_RARITY_MOST } from '../../src/net/commonDraws.js';
import { climateWords, weightOfText, weightText } from './gatherFields.js';
import { RESOURCE_KINDS, entryKey, draftWeight, draftCommon, sharesByKey, shareWords, newCommonEntry, rarityWords } from './gatherTablesModel.js';

/** What the panel says of a weight field that holds no weight. */
const WEIGHT_FAULT = `The weight must be a number above 0, up to ${COMMON_WEIGHT_MOST}.`;
/** What the panel says of a herb's rarity out of bounds. */
const RARITY_FAULT = `A herb's rarity is ${rarityWords(1)} to ${rarityWords(HERB_RARITY_MOST)}.`;

/** A count of climates in words: `1 climate`, `12 climates`. @param {number} count */
export const climateCountWords = (count) => `${count} climate${count === 1 ? '' : 's'}`;

/** A kind's words in the plural, as a share names it: `ores`. @param {string} kind */
const kindWords = (kind) => `${(RESOURCE_KINDS.find((each) => each.kind === kind)?.name ?? kind).toLowerCase()}s`;

/**
 * Each climate's table of `kind` in `draft` that holds `key`, in climate order, with the entry it holds.
 * @param {any} draft @param {string} kind @param {string} key @returns {Array<{ climate: number, entry: any }>}
 */
function holdingsOf(draft, kind, key) {
  return draft.common[kind].flatMap((/** @type {any} */ table) =>
    table.entries.filter((/** @type {any} */ entry) => entryKey(entry) === key).map((/** @type {any} */ entry) => ({ climate: table.climate, entry })));
}

/**
 * What an edit holds of one common entry across its kind's tables: how many climates hold it of how many have a table
 * of its kind, its weights there and, for a herb, its rarities, each with how many climates hold it so, in climate order.
 * @param {any} draft @param {string} kind @param {string} key the entry's key (entryKey)
 */
export function commonAcross(draft, kind, key) {
  const held = holdingsOf(draft, kind, key).map(({ entry }) => entry);
  /** Each value's count among the held entries, in the order first met. @param {(entry: any) => any} valueOf */
  const counted = (valueOf) => {
    const counts = new Map();
    for (const entry of held) counts.set(valueOf(entry), (counts.get(valueOf(entry)) ?? 0) + 1);
    return [...counts].map(([value, count]) => ({ value, count }));
  };
  return {
    climates: held.length,
    tables: draft.common[kind].length,
    weights: counted((entry) => entry.weight.trim()),
    tiers: kind === 'herb' ? counted((entry) => entry.tier) : [],
  };
}

/** What `commonAcross` found, in words. @param {ReturnType<typeof commonAcross>} across */
export function commonAcrossWords(across) {
  if (!across.climates) return `No climate holds it, of ${climateCountWords(across.tables)} with a table of its kind.`;
  const weights = across.weights.map(({ value, count }) => `x${value} in ${count}`).join(', ');
  const tiers = across.tiers.length ? ` ${across.tiers.map(({ value, count }) => `${rarityWords(value)} in ${count}`).join(', ')}.` : '';
  return `In ${across.climates} of ${climateCountWords(across.tables)}, at weight ${weights}.${tiers}`;
}

/**
 * Each climate whose table of `kind` holds `key`, in climate order, as the edit holds it now: its name, and its
 * weight, a herb's rarity and its share there in words for its hint. @param {any} draft @param {string} kind @param {string} key
 */
export function commonHolders(draft, kind, key) {
  const weighed = draftCommon(draft)[kind];
  return holdingsOf(draft, kind, key).map(({ climate, entry }) => {
    const share = sharesByKey(kind, weighed[climate] ?? []).get(key);
    const tier = kind === 'herb' ? `${rarityWords(entry.tier)}, weight` : 'Weight';
    const shareSaid = share === undefined ? 'No share: its weight is no number yet.' : `${shareWords(share)} of ${kindWords(kind)} there.`;
    return { climate, name: climateWords(climate), hint: `${tier} x${entry.weight.trim()}. ${shareSaid}` };
  });
}

/**
 * `draft` with each entry of `kind` keyed `key` passed through `change`, and how many it changed. Every other table and
 * entry is the edit's own, so the new edit shares them.
 * @param {any} draft @param {string} kind @param {string} key @param {(entry: any) => any} change
 */
function changedAcross(draft, kind, key, change) {
  let count = 0;
  const tables = draft.common[kind].map((/** @type {any} */ table) => {
    if (!table.entries.some((/** @type {any} */ entry) => entryKey(entry) === key)) return table;
    count += 1;
    return { climate: table.climate, entries: table.entries.map((/** @type {any} */ entry) => (entryKey(entry) === key ? change(entry) : entry)) };
  });
  return { draft: { ...draft, common: { ...draft.common, [kind]: tables } }, count };
}

/** Every climate whose table of `kind` holds `key` holds it at the weight `weightField`. @param {any} draft @param {string} kind @param {string} key @param {string} weightField */
export function commonAcrossWeight(draft, kind, key, weightField) {
  if (weightOfText(weightField) === null) return { fault: WEIGHT_FAULT };
  return changedAcross(draft, kind, key, (entry) => ({ ...entry, weight: weightField.trim() }));
}

/**
 * Each climate's weight for `key` times `factorField`, each kept exact, so the climates keep their weights' ratios. A
 * fault where the factor is no number above 0, a climate's weight is no number, or one would pass COMMON_WEIGHT_MOST.
 * @param {any} draft @param {string} kind @param {string} key @param {string} factorField
 */
export function commonAcrossScale(draft, kind, key, factorField) {
  const factor = Number(String(factorField ?? '').trim());
  if (!String(factorField ?? '').trim() || !Number.isFinite(factor) || factor <= 0) return { fault: 'Scale by a number above 0.' };
  const weights = holdingsOf(draft, kind, key).map(({ entry }) => draftWeight(entry));
  if (weights.includes(null)) return { fault: 'A climate holds it at a weight that is no number. Fix that climate first.' };
  const past = weights.filter((weight) => /** @type {number} */ (weight) * factor > COMMON_WEIGHT_MOST).length;
  if (past) return { fault: `That puts it past x${COMMON_WEIGHT_MOST} in ${climateCountWords(past)}.` };
  return changedAcross(draft, kind, key, (entry) => {
    const scaled = /** @type {number} */ (draftWeight(entry)) * factor;
    return { ...entry, weight: weightText(scaled), started: scaled };
  });
}

/** Every climate whose herb table holds `key` grows it at the rarity `tier`. @param {any} draft @param {string} key @param {number} tier */
export function commonAcrossTier(draft, key, tier) {
  if (!Number.isInteger(tier) || tier < 1 || tier > HERB_RARITY_MOST) return { fault: RARITY_FAULT };
  return changedAcross(draft, 'herb', key, (entry) => ({ ...entry, tier }));
}

/**
 * Every climate whose table of `choice`'s kind does not hold it holds it at the weight `weightField`; a herb at the
 * rarity `tier`, a material at its own tier. @param {any} draft
 * @param {{ key: string, kind: string, material?: string, herb?: number, tier: number }} choice
 * @param {string} weightField @param {number} tier a herb's
 */
export function commonAcrossAdd(draft, choice, weightField, tier) {
  if (weightOfText(weightField) === null) return { fault: WEIGHT_FAULT };
  if (choice.kind === 'herb' && (!Number.isInteger(tier) || tier < 1 || tier > HERB_RARITY_MOST)) return { fault: RARITY_FAULT };
  let count = 0;
  const tables = draft.common[choice.kind].map((/** @type {any} */ table) => {
    if (table.entries.some((/** @type {any} */ entry) => entryKey(entry) === choice.key)) return table;
    count += 1;
    const added = { ...newCommonEntry({ ...choice, tier: choice.kind === 'herb' ? tier : choice.tier }), weight: weightField.trim() };
    return { climate: table.climate, entries: [...table.entries, added] };
  });
  return { draft: { ...draft, common: { ...draft.common, [choice.kind]: tables } }, count };
}

/**
 * No climate's table of `kind` holds `key`, but where it is the table's only entry: a table keeps one at least. Answers
 * those it kept, by climate, too. @param {any} draft @param {string} kind @param {string} key
 */
export function commonAcrossTakeOut(draft, kind, key) {
  let count = 0;
  /** @type {number[]} */
  const kept = [];
  const tables = draft.common[kind].map((/** @type {any} */ table) => {
    const left = table.entries.filter((/** @type {any} */ entry) => entryKey(entry) !== key);
    if (left.length === table.entries.length) return table;
    if (!left.length) {
      kept.push(table.climate);
      return table;
    }
    count += 1;
    return { climate: table.climate, entries: left };
  });
  return { draft: { ...draft, common: { ...draft.common, [kind]: tables } }, count, kept };
}

/**
 * What an edit across every climate did, in words: `done` and the climates it changed, or `none` where it changed none;
 * then any climate it kept an entry in, as its table's only one.
 * @param {string} done what it did, up to the climates: `Taken out of` @param {number} count @param {string} none
 * @param {string} kind @param {readonly number[]} [kept]
 */
export function commonDoneWords(done, count, none, kind, kept = []) {
  const said = count ? `${done} ${climateCountWords(count)}. Save to keep it.` : none;
  return kept.length ? `${said} Kept in ${kept.map(climateWords).join(', ')}: a table keeps one of its ${kindWords(kind)} at least.` : said;
}
