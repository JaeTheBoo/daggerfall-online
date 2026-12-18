// @ts-check
// The rules of the four spell acts (net/realm/actKinds.js): a spell bought in a shop, a spell made, a book entry's new
// name or icon, and a curse's spells. The page runs each offline and as its prediction, and the judge runs it on the
// server's copy, so the two cannot disagree. A paid act checks and spends the save's gold: through a home it is a
// money act, so the judge's spend is the record's and the page keeps only the home's change (realmActs.js lined).
import { t, localizedText } from '../textManager.js';
import { spellRecordOfIndex } from '../loot/loot.js';
import {
  buildCustomSpell,
  validateSpellPurchase,
  purchaseSpell,
  soldInShops,
  hasSpellbook,
  isReadyMadeSpellIndex,
  lastMadeIndexOf,
  seedCustomSpellIndex,
  spinnerRange,
  NO_SPELLBOOK_ID,
  SPELLMAKER_NOT_ENOUGH_GOLD_ID,
  MUST_CHOOSE_NAME_ID,
  MAX_SPELL_NAME,
} from './spellMaker.js';
import { madeByMaker, madeEffectKey, madeStonesOk, MADE_SETTINGS } from './madeSpell.js';
import { STONE_COUNT_FIELD } from './stoneEffect.js';
import { spellOfferPrice, makerPrice, onlineOf } from './spellPrices.js';
import { totalGoldAmount } from '../court.js';
import { resurrectionSpell } from '../resurrect.js';
import { sharedCartographySpell } from '../party/partyMap.js';
import { signatureOffers } from '../signatureSpells.js';
import { liveVampirism } from '../racialLive.js';
import { vampireSpellIds, vampireBookSpell } from '../vampirism.js';
import { liveLycanthropy, lycanthropyBookSpell, LYCANTHROPY_SPELL_ID, LYCANTHROPY_SPELL_TAG, VAMPIRE_SPELL_TAG } from '../lycanthropy.js';
import { CHAPTER_BANDS } from '../../net/npcChapterLaw.js';
import { SPELL_RENAME_MAX, spellNameOk, iconOk } from '../../net/realm/actKinds.js';
import { GS_BOOK_MAX } from '../../net/gsWire.js';
import { actPlaceOf } from '../actPlace.js';
import { chapterFactorRefusal, hallFactionOfKey } from '../chapterAct.js';
import { hallSeatRefusal } from '../skillActs.js';

export { spellNameOk };

/** @typedef {{ ok: boolean, text: string }} RuleAnswer */

const notSoldText = () => t('realm.act.spellNotSold', 'That spell is not for sale here.');
const goldText = () => t('realm.act.spellGold', 'You do not have enough gold for that spell.');
const unmadeText = () => t('realm.act.spellUnmade', 'The spell maker cannot make that spell.');
const nameText = () => t('realm.act.spellName', 'Give the spell a name of 1 to {n, number} characters.', { n: MAX_SPELL_NAME });
const renameText = () => t('realm.act.spellName', 'Give the spell a name of 1 to {n, number} characters.', { n: SPELL_RENAME_MAX });
const missingText = () => t('realm.act.spellMissing', 'That spell is not in your book.');
const iconText = () => t('realm.act.spellIcon', 'That spell icon does not exist.');
const fullText = () => t('realm.act.spellBookFull', 'Your spellbook is full. Delete a spell first.');
const noBookText = () => localizedText('noSpellbook', 'You have no spellbook!');
const YES = Object.freeze({ ok: true, text: '' });

/** A hall's band as the page names it: 1 with no chapter, else one band's own price factor. @param {unknown} f */
const bandOk = (f) => f === 1 || CHAPTER_BANDS.some((b) => b.price === f);
/** Whether a book holds as many spells as a cast can name (gsWire.js GS_BOOK_MAX). DFU's book has no bound; past this
 *  one a sale or a make waits for a delete. @param {any} entity */
const bookFull = (entity) => Array.isArray(entity?.spells) && entity.spells.length >= GS_BOOK_MAX;

/**
 * GetSpell/SetSpell (DaggerfallSpellBookWindow :940-951, :960-974): an edit lands on a copy of the book's entry, marked
 * `custom` so the save keeps it whole, for the entry may be a shared SPELLS.STD record or a frozen RRI one. Answers the
 * new entry, or null when the row is empty. Both skins' books and the spellEdit act write here.
 * @param {any[] | null | undefined} list @param {number} index @param {Record<string, unknown>} fields
 */
export function editBookSpell(list, index, fields) {
  const spell = list?.[index];
  if (!spell) return null;
  return (list[index] = { ...spell, ...fields, custom: true });
}

/**
 * Why the seat a spell act carries is no hall that sells it at this price (the judge's run), or null: a hall the seat
 * stands in (`a.g`, else the building's own), the shop's quality the building's where the files name it (`q`, a
 * sale's), and the band its chapter charges. The page's own run carries no seat. @param {any} a @param {boolean} sale
 */
function spellHallRefusal(a, sale) {
  const place = actPlaceOf(a);
  if (place === null) return null;
  if (!place || (a.g !== undefined && hallSeatRefusal(a))) return sale ? notSoldText() : unmadeText();
  const quality = place.building?.quality;
  if (sale && Number.isSafeInteger(quality) && a.q !== quality) return notSoldText();
  return chapterFactorRefusal(a, 'spells', a.g === undefined ? {} : { hall: hallFactionOfKey(a.g) });
}

// ---- spellBuy { s, q, f, g }: a spell a shop offers, at its price ----

/**
 * The spell a shop offers `entity` under index `i`, or null: a record of SPELLS.STD or a mod's that the shops sell,
 * the ready-made Resurrection and Shared Cartography online, or the character's path's signature spell.
 * @param {any} entity @param {unknown} i
 */
export function offeredSpell(entity, i) {
  if (!Number.isSafeInteger(i)) return null;
  const stock = spellRecordOfIndex(i);
  if (stock) return soldInShops(stock) ? stock : null;
  const shelf = [...(onlineOf(entity) ? [resurrectionSpell(), sharedCartographySpell()] : []), ...signatureOffers(entity)];
  return shelf.find((sp) => sp.index === i && soldInShops(sp)) ?? null;
}

/** Why `entity` cannot buy the spell act `a` names, or null. @param {any} entity @param {any} a */
export function spellBuyRefusal(entity, a) {
  const spell = offeredSpell(entity, a?.s);
  if (!spell || !bandOk(a.f) || !Number.isSafeInteger(a.q)) return notSoldText();
  const hall = spellHallRefusal(a, true);
  if (hall) return hall;
  if (!hasSpellbook(entity)) return noBookText();
  if (bookFull(entity)) return fullText();
  if (totalGoldAmount(entity) < spellOfferPrice(spell, entity, { quality: a.q, factor: a.f })) return goldText();
  return null;
}

/** The shop's sale: the price paid, a copy of the spell in the book. @param {any} entity @param {any} a @returns {RuleAnswer} */
export function buySpell(entity, a) {
  const why = spellBuyRefusal(entity, a);
  if (why) return { ok: false, text: why };
  const spell = offeredSpell(entity, a.s);
  purchaseSpell(entity, { ...spell }, spellOfferPrice(spell, entity, { quality: a.q, factor: a.f }));
  return YES;
}

// ---- spellMake { e, r, l, m, c, f, g }: a spell the maker makes ----

/**
 * The next made spell's index: one below the lowest the book holds and the last the maker gave (`lastMadeIndex`), so
 * the page and the server mint the same, and a deleted spell's index is never used again. @param {any} entity
 */
export function nextMadeIndex(entity) {
  let low = lastMadeIndexOf(entity?.lastMadeIndex);
  for (const sp of Array.isArray(entity?.spells) ? entity.spells : []) {
    const i = sp?.index;
    if (Number.isSafeInteger(i) && i < low && !isReadyMadeSpellIndex(i)) low = i;
  }
  return low - 1;
}

/** Where a row's stones stand: past its type, its subtype and its settings. */
const STONES_AT = 2 + MADE_SETTINGS.length;

/** A spell's effects as the spellMake act carries them: each real one's 13 numbers (gsWire.js SPELL_EFFECT_KEYS), and a
 *  Stone's Throw's stones as a 14th. @param {any} spell */
export const madeRows = (spell) =>
  spell.effects
    .filter((/** @type {any} */ e) => e && e.type >= 0)
    .map((/** @type {any} */ e) => [e.type, e.subType, ...MADE_SETTINGS.map((k) => e[k]), ...(e[STONE_COUNT_FIELD] == null ? [] : [e[STONE_COUNT_FIELD]])]);

/** The maker's slots from the act's rows (each the 13 numbers in gsWire.js SPELL_EFFECT_KEYS, and its stones). @param {number[][]} rows */
const slotsOf = (rows) =>
  rows.map((row) => {
    const settings = Object.fromEntries(MADE_SETTINGS.map((k, j) => [k, row[j + 2]]));
    if (row.length > STONES_AT) settings[STONE_COUNT_FIELD] = row[STONES_AT];
    return { type: row[0], subType: row[1], settings };
  });

/** Each number a whole one in its spinner's range, from its least (1, where every spinner starts) to its most, as the
 *  act sent it, and stones only on a Stone's Throw: one outside is refused, never moved. @param {any[]} slots */
const withinSpinners = (slots) =>
  slots.every(
    (s) =>
      madeStonesOk({ type: s.type, ...s.settings }) &&
      MADE_SETTINGS.every((k) => {
        const n = s.settings[k];
        const [least, most] = spinnerRange(k, madeEffectKey(s));
        return Number.isSafeInteger(n) && n >= least && n <= most;
      }),
  );

/** The record act `a` makes for `entity`: the maker's own, at the book's next made index. @param {any} entity @param {any} a */
const madeOf = (entity, a) =>
  buildCustomSpell({ slots: slotsOf(a.e), rangeType: a.r, element: a.l, name: a.m, icon: a.c, index: nextMadeIndex(entity) });

/** The maker's ladder's words for a refusal (validateSpellPurchase). @param {{ textId?: number, text?: string }} check */
const ladderText = (check) =>
  check.textId === NO_SPELLBOOK_ID
    ? noBookText()
    : check.textId === SPELLMAKER_NOT_ENOUGH_GOLD_ID
      ? goldText()
      : check.textId === MUST_CHOOSE_NAME_ID
        ? nameText()
        : (check.text ?? unmadeText());

/** Why the maker cannot make act `a`'s spell for `entity`, or null. @param {any} entity @param {any} a */
export function spellMakeRefusal(entity, a) {
  if (!Array.isArray(a?.e) || !a.e.length || !a.e.every(Array.isArray) || !bandOk(a.f)) return unmadeText();
  const hall = spellHallRefusal(a, false);
  if (hall) return hall;
  const slots = slotsOf(a.e);
  const spell = madeOf(entity, a);
  const check = validateSpellPurchase({ entity, slots, goldCost: makerPrice(spell, entity, a.f), name: a.m });
  if (!check.ok) return ladderText(check);
  if (bookFull(entity)) return fullText();
  if (!spellNameOk(a.m)) return nameText();
  if (isReadyMadeSpellIndex(spell.index)) return unmadeText();
  if (!iconOk(a.c) || !withinSpinners(slots) || !madeByMaker(spell)) return unmadeText();
  return null;
}

/** The maker's sale: the price paid, the made spell in the book. @param {any} entity @param {any} a @returns {RuleAnswer} */
export function makeSpell(entity, a) {
  const why = spellMakeRefusal(entity, a);
  if (why) return { ok: false, text: why };
  const spell = madeOf(entity, a);
  purchaseSpell(entity, spell, makerPrice(spell, entity, a.f));
  entity.lastMadeIndex = spell.index;
  seedCustomSpellIndex([spell]);
  return YES;
}

// ---- spellEdit { x, m, i, o }: a book entry's new name, its icon, or its icon shown or not ----

/** Why book entry `a.x` cannot take name `a.m`, icon `a.i` or no-icon mark `a.o`, or null. @param {any} entity @param {any} a */
export function spellEditRefusal(entity, a) {
  const book = entity?.spells;
  if (!Array.isArray(book) || !Number.isSafeInteger(a?.x) || a.x < 0 || a.x >= book.length || !book[a.x]) return missingText();
  if (a.m === undefined && a.i === undefined && a.o === undefined) return renameText();
  if (a.m !== undefined && !spellNameOk(a.m, SPELL_RENAME_MAX)) return renameText();
  if ((a.i !== undefined && !iconOk(a.i)) || (a.o !== undefined && a.o !== 0 && a.o !== 1)) return iconText();
  return null;
}

/** The edit, as both books write it (editBookSpell). @param {any} entity @param {any} a @returns {RuleAnswer} */
export function editSpell(entity, a) {
  const why = spellEditRefusal(entity, a);
  if (why) return { ok: false, text: why };
  /** @type {Record<string, unknown>} */
  const fields = {};
  if (a.m !== undefined) fields.name = a.m;
  if (a.i !== undefined) fields.icon = a.i;
  if (a.o !== undefined) fields.noIcon = a.o === 1;
  editBookSpell(entity.spells, a.x, fields);
  return YES;
}

// ---- curseSpells {}: the book's curse spells, as the live curse grants them ----

/**
 * What the live curse grants, or null for none: its tag, the SPELLS.STD indices of its spells, and `copy`, the book's
 * copy of one of their records (tagged, at the flat cost). @param {any} entity
 * @returns {{ tag: string, ids: number[], copy: (record: any) => any } | null}
 */
export function liveCurseGrant(entity) {
  const vampire = liveVampirism(entity);
  if (vampire) return { tag: VAMPIRE_SPELL_TAG, ids: vampireSpellIds(vampire.clan), copy: vampireBookSpell };
  if (liveLycanthropy(entity)) return { tag: LYCANTHROPY_SPELL_TAG, ids: [LYCANTHROPY_SPELL_ID], copy: lycanthropyBookSpell };
  return null;
}

/** What the live curse grants: its tag, the SPELLS.STD indices and the copies of the records loaded of them. @param {any} entity */
function curseGrant(entity) {
  const grant = liveCurseGrant(entity);
  if (!grant) return { tag: null, ids: /** @type {number[]} */ ([]), spells: /** @type {any[]} */ ([]) };
  const records = grant.ids.map((id) => spellRecordOfIndex(id)).filter(Boolean);
  return { tag: grant.tag, ids: grant.ids, spells: records.map((record) => grant.copy(record)) };
}

/** @param {any} s */
const cursed = (s) => s?.tag === VAMPIRE_SPELL_TAG || s?.tag === LYCANTHROPY_SPELL_TAG;

/**
 * The book with its curse spells made the live curse's grant: each it holds stays as it stands (renamed or not), each
 * missing goes at the end, and every other curse spell goes. The other spells stay. A grant whose record is not loaded
 * adds nothing and takes nothing. @param {any} entity
 */
export function curseBookOf(entity) {
  const grant = curseGrant(entity);
  const wanted = (/** @type {any} */ s) => s?.tag === grant.tag && grant.ids.includes(s.index);
  const book = (Array.isArray(entity?.spells) ? entity.spells : []).filter((s) => !cursed(s) || wanted(s));
  for (const s of grant.spells) if (!book.some((b) => b?.tag === s.tag && b.index === s.index)) book.push(s);
  return book;
}

/** The curse's spells written into the book. @param {any} entity @returns {RuleAnswer} */
export function curseSpells(entity) {
  entity.spells = curseBookOf(entity);
  return YES;
}
