// The Create Item tab's view models: which fields the picked item takes, which enchantments a row may pick, the body
// the give route is sent, the faults that keep Preview or Give shut, and the words a preview and a refusal show. Pure:
// nothing here touches the document, the network or the clock. The service mints the piece and asks the item law again,
// so a preview is the truth and these checks only save a trip.
import { refusalWords, wholeWords, characterLine, actedWords } from './actionsModel.js';

/** A gift's reasons, in plain words (server-account/src/staffGive.js GIVE_REASONS). */
export const GIVE_REASON_WORDS = Object.freeze({
  'bug-refund': 'A bug took it',
  'event-prize': 'Event prize',
  compensation: 'Amends for a staff mistake',
  testing: 'Testing',
  other: 'Other',
});
/** The most suggestions a search box shows. */
export const SUGGESTIONS_MAX = 10;
/** How long the character box waits after the last key before it asks the service, ms. */
export const CHARACTER_SEARCH_WAIT_MS = 250;
/** The longest note the service keeps on a gift (server-account/src/review.js NOTE_MAX). */
export const GIVE_NOTE_MAX = 300;
/** The largest count or gold value the service mints (src/systems/item/itemLaw.js GOLD_INT_MAX). */
export const GIVE_NUMBER_MAX = 2_147_483_647;
/** The parameter of an enchantment that has no setting (src/systems/enchantmentCatalogue.js PARAM_NONE). */
export const NO_SETTING = -1;

/** What the item law found on a piece, in plain words. A code not here is shown as the law wrote it. */
const FINDING_WORDS = Object.freeze({
  enchantments: 'Its enchantments are more than this item may hold.',
  stack: 'The count is more than this item may stack.',
  value: 'Its gold value is out of bounds.',
  group: 'The item does not stand in that group.',
  material: 'The item does not take that material.',
  template: 'No such item.',
  artifact: 'Only the game makes artifacts.',
  soul: 'That soul cannot be bound.',
  shape: 'The piece is not one the game makes.',
});

/** The refusals this tab can meet, in plain words, before the shared ones. */
const ITEM_REFUSALS = Object.freeze({
  'staff-item-template': 'The item, its group, material or count is not one the game makes.',
  'staff-item-enchant': 'An enchantment or its setting is not one the item maker offers, or there are too many.',
  'staff-item-unlawful': 'The item law finds this piece, so it cannot be given.',
  'staff-reason': 'Pick a reason.',
  'staff-note': 'Write a note.',
  seq: 'The character changed since the preview. Preview again.',
  dead: 'That character is dead.',
  'discord-again': 'Discord did not confirm your role. Sign in again.',
  'discord-only': 'Your account has no Discord sign-in. Sign in again.',
});

/** A refusal's words for this tab. @param {unknown} error */
export function itemRefusalWords(error) {
  const word = typeof error === 'string' ? error : '';
  return ITEM_REFUSALS[word] ?? refusalWords(error);
}

/** A finding's words. @param {unknown} code */
export const findingWords = (code) => FINDING_WORDS[String(code)] ?? `The item law found: ${String(code)}.`;

/** A template's groups, each once, in the catalogue's order. @param {{ groups?: string[] } | null | undefined} item */
export const distinctGroups = (item) => [...new Set(Array.isArray(item?.groups) ? item.groups : [])];

/**
 * The items a typed name finds: names that start with it first, then names that hold it, each by name. Nothing for an
 * empty box. @param {any[]} items the catalogue's @param {string} typed @param {number} [most]
 */
export function itemMatches(items, typed, most = SUGGESTIONS_MAX) {
  const word = String(typed ?? '').trim().toLowerCase();
  if (!word || !Array.isArray(items)) return [];
  const starting = [];
  const holding = [];
  for (const item of items) {
    const name = String(item?.name ?? '').toLowerCase();
    if (name.startsWith(word)) starting.push(item);
    else if (name.includes(word)) holding.push(item);
  }
  const byName = (first, second) => String(first.name).localeCompare(String(second.name)) || first.i - second.i;
  return [...starting.sort(byName), ...holding.sort(byName)].slice(0, most);
}

/** An item's line in the suggestions: its name, then its groups, so two templates of one name stay apart. @param {any} item */
export const itemLine = (item) => ({ title: String(item?.name ?? '?'), facts: distinctGroups(item).join(', ') });

/**
 * A character's line in the suggestions, and whether it may be picked: a dead character is shown, never given to.
 * @param {any} row a `/v1/staff/characters` row
 */
export function characterSuggestion(row) {
  const line = characterLine(row);
  return { id: row?.id ?? null, name: row?.name ?? line.title, title: line.title, facts: line.facts, dead: row?.dead === true };
}

/** The catalogue's item for a template, or null. @param {any} catalogue @param {number | null} template */
export const itemOf = (catalogue, template) => (Array.isArray(catalogue?.items) ? catalogue.items.find((item) => item.i === template) ?? null : null);

/** The group the form stands in: the one picked, when the item stands in it, else its first. @param {any} item @param {any} form */
export function pickedGroup(item, form) {
  const groups = distinctGroups(item);
  return groups.includes(form?.group) ? form.group : (groups[0] ?? null);
}

/**
 * The fields the picked item takes: a group choice only for an item in more than one group, a material for a weapon or
 * an armour, a count where it stacks, and a gold value for a letter of credit.
 * @param {any} catalogue @param {any} form
 * @returns {{ group: string | null, groups: string[] | null, materials: Array<[number, string]> | null, count: boolean, gold: boolean }}
 */
export function fieldsFor(catalogue, form) {
  const item = itemOf(catalogue, form?.template ?? null);
  if (!item) return { group: null, groups: null, materials: null, count: false, gold: false };
  const groups = distinctGroups(item);
  const group = pickedGroup(item, form);
  const materials = group === 'Weapons' || group === 'Armor' ? (catalogue?.materials?.[group] ?? null) : null;
  return { group, groups: groups.length > 1 ? groups : null, materials, count: item.stacks === true, gold: item.i === catalogue?.letter };
}

/**
 * The enchantments a row may pick: the powers or the negative effects, each by name, and a weapon's own only on a weapon.
 * @param {any} catalogue @param {{ side: boolean, group: string | null }} which
 */
export function enchantChoices(catalogue, { side, group }) {
  return (Array.isArray(catalogue?.enchants) ? catalogue.enchants : [])
    .filter((enchant) => enchant.side === side && (!enchant.weaponOnly || group === 'Weapons'))
    .sort((first, second) => String(first.name).localeCompare(String(second.name)));
}

/** The catalogue's enchantment for a key, or null. @param {any} catalogue @param {unknown} key */
export const enchantOf = (catalogue, key) => (Array.isArray(catalogue?.enchants) ? catalogue.enchants.find((enchant) => enchant.key === key) ?? null : null);

/** Whether an enchantment has settings to pick from: one with only the no-setting parameter has none. @param {any} enchant */
export const hasSettings = (enchant) => Array.isArray(enchant?.params) && !(enchant.params.length === 1 && enchant.params[0][0] === NO_SETTING);

/** A setting's words: its name and what it costs. @param {[number, string, number]} setting */
export const settingWords = ([, name, cost]) => (name ? `${name} (cost ${cost})` : `cost ${cost}`);

/** How many more enchantment rows the form may add. @param {any} catalogue @param {any} form */
export const enchantRowsLeft = (catalogue, form) => Math.max(0, (Number(catalogue?.enchantMax) || 0) - (form?.enchants?.length ?? 0));

/**
 * What the picked settings cost, as the item maker prices them: powers add, negative effects take away. A power that
 * brings forced rows costs more on the service, so the preview's cost is the one to trust.
 * @param {any} catalogue @param {any[]} enchants
 */
export function chosenCost(catalogue, enchants) {
  let cost = 0;
  for (const row of enchants ?? []) {
    const setting = enchantOf(catalogue, row?.key)?.params?.find((param) => param[0] === row?.param);
    if (setting) cost += setting[2];
  }
  return cost;
}

const wholeIn = (value, least) => Number.isSafeInteger(value) && value >= least && value <= GIVE_NUMBER_MAX;

/**
 * The give route's body for the form, or the first fault that keeps Preview shut.
 * @param {any} catalogue @param {{ character: { id: string, name: string, dead?: boolean } | null, template: number | null,
 *   group?: string | null, material?: number | null, count?: number, gold?: number | null, enchants?: Array<{ side: boolean, key: string | null, param: number | null }> }} form
 * @returns {{ body: Record<string, any> } | { fault: string }}
 */
export function giveBody(catalogue, form) {
  if (!form?.character?.id) return { fault: 'Pick a character.' };
  if (form.character.dead) return { fault: 'That character is dead.' };
  const item = itemOf(catalogue, form.template ?? null);
  if (!item) return { fault: 'Pick an item.' };
  const fields = fieldsFor(catalogue, form);
  /** @type {Record<string, any>} */
  const body = { id: form.character.id, template: item.i };
  if (fields.groups) body.group = fields.group;
  if (fields.materials) {
    const material = fields.materials.some(([value]) => value === form.material) ? form.material : fields.materials[0]?.[0];
    if (material === undefined) return { fault: 'Pick a material.' };
    body.material = material;
  }
  if (fields.count) {
    if (!wholeIn(form.count, 1)) return { fault: 'Give a count of 1 or more.' };
    body.count = form.count;
  }
  if (fields.gold) {
    if (!wholeIn(form.gold, 1)) return { fault: 'Give the letter a gold value of 1 or more.' };
    body.gold = form.gold;
  }
  const rows = form.enchants ?? [];
  if (rows.length > (Number(catalogue?.enchantMax) || 0)) return { fault: `At most ${catalogue?.enchantMax ?? 0} enchantments.` };
  const enchant = [];
  for (const row of rows) {
    const known = enchantOf(catalogue, row?.key);
    if (!known) return { fault: 'Pick an enchantment in each row, or take the row away.' };
    if (known.weaponOnly && fields.group !== 'Weapons') return { fault: `${known.name} is for weapons alone.` };
    if (!known.params.some((param) => param[0] === row.param)) return { fault: `Pick a setting for ${known.name}.` };
    enchant.push({ key: known.key, param: row.param });
  }
  if (enchant.length) body.enchant = enchant;
  return { body };
}

/** A body's print, so a preview stands only for the form it was made from. @param {Record<string, any> | null} body */
export const bodyPrint = (body) => (body ? JSON.stringify(body) : '');

/**
 * What a preview shows: the piece's name, its facts, the law's findings in words, and whether it may be given.
 * @param {any} preview the give route's answer without `confirm`
 */
export function previewView(preview) {
  const piece = preview?.piece ?? {};
  const findings = Array.isArray(preview?.findings) ? preview.findings : [];
  const lines = [`Worth ${wholeWords(preview?.worth)} gold.`];
  if (Number(preview?.cost) || Number(preview?.power)) lines.push(`Enchantments cost ${wholeWords(preview?.cost)} of the ${wholeWords(preview?.power)} this item may hold.`);
  if (piece.stackCount > 1) lines.push(`A stack of ${wholeWords(piece.stackCount)}.`);
  if (preview?.playing) lines.push('In play now: giving sends their game to the title screen.');
  return {
    name: String(piece.name ?? 'A nameless piece'),
    lines,
    findings: findings.map(findingWords),
    lawful: findings.length === 0,
  };
}

/**
 * Why Give is shut, or null: no preview, a form changed since it, a piece the law finds, no reason or no note.
 * @param {{ preview: any, previewPrint: string, formPrint: string, reason: string, note: string, reasons: string[] }} state
 */
export function giveFault({ preview, previewPrint, formPrint, reason, note, reasons }) {
  if (!preview) return 'Preview the item first.';
  if (previewPrint !== formPrint) return 'The form changed since the preview. Preview again.';
  if (Array.isArray(preview.findings) && preview.findings.length) return 'The item law finds this piece, so it cannot be given.';
  if (!(Array.isArray(reasons) ? reasons : Object.keys(GIVE_REASON_WORDS)).includes(reason)) return 'Pick a reason.';
  if (!String(note ?? '').trim()) return 'Write a note.';
  return null;
}

/** The words said once a gift is given, and that their game went to the title screen where it did. @param {any} data @param {string} characterName */
export const giveDoneWords = (data, characterName) => actedWords(`Gave ${data?.piece?.name ?? 'the item'} to ${characterName}.`, data);
