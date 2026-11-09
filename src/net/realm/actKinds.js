// @ts-check
// The acts a realm page may ask of the server, and which server fields each one may change. The home checks an act's
// shape here before it asks the judge, and keeps from the judge's answer only the fields the act names. The rule
// itself runs in src/systems/realmActRules.js, on the page and in the judge alike. The judge's `boot` is the home's
// own ask at a checkout, never the page's: the record as this build writes it.
import { SERVER_FIELDS, serverSetOf, ruleOf, lawfulSet, slotField } from './saveOwners.js';
import { REALM_TEXT_MAX_BYTES } from './realmSaveCodec.js';

/** A skill's slot in the save. @param {unknown} v */
const skillSlot = (v) => Number.isSafeInteger(v) && /** @type {number} */ (v) >= 0 && /** @type {number} */ (v) < 35;
/** A save's uses as the home writes them: 35 whole counts. @param {unknown} v */
const usesList = (v) => Array.isArray(v) && v.length === 35 && v.every((n) => Number.isSafeInteger(n) && n >= 0);
/** A mentor's level as the home writes it (ownSeats.js). @param {unknown} v */
const mentorLevel = (v) =>
  v === undefined || (Number.isSafeInteger(v) && /** @type {number} */ (v) >= 1 && /** @type {number} */ (v) <= 1000);
/** A hall's key: a short word, a divine's name or a guild's, which the rule looks up. @param {unknown} v */
const hallWord = (v) => typeof v === 'string' && /^[A-Za-z]{1,24}$/.test(v);
/** A session's seed as the home writes it: a hex HMAC (server/src/characterHome.js). @param {unknown} v */
export const sessionSeed = (v) => typeof v === 'string' && /^[0-9a-f]{64}$/.test(v);
/** A path's id: a short lowercase word, which the rule looks up. @param {unknown} v */
const pathWord = (v) => typeof v === 'string' && /^[a-z]{1,24}$/.test(v);
/** Attribute points to spend: eight whole numbers from 0 to `most`, in STAT_KEYS_ORDER. @param {unknown} v @param {number} most */
const spread = (v, most) =>
  Array.isArray(v) && v.length === 8 && v.every((n) => Number.isSafeInteger(n) && n >= 0 && n <= most);
/** A whole number from `least` to `most`. @param {unknown} v @param {number} least @param {number} most */
const whole = (v, least, most) =>
  Number.isSafeInteger(v) && /** @type {number} */ (v) >= least && /** @type {number} */ (v) <= most;
/** The spell maker's limits the shape knows (spellMaker.js MAX_SPELL_NAME, SPELL_ICON_COUNT, MAX_EFFECTS_PER_SPELL). */
export const SPELL_NAME_MAX = 31;
export const SPELL_ICONS = 69;
const MADE_EFFECTS_MAX = 3;
/** A book entry's new name may run past the maker's 31: the book's box opens on the name in the player's language,
 *  and a translated name can be longer. */
export const SPELL_RENAME_MAX = 64;
/** A spell's name: 1 to `most` characters, none a control character. @param {unknown} v @param {number} [most] */
export const spellNameOk = (v, most = SPELL_NAME_MAX) =>
  typeof v === 'string' && v.length >= 1 && v.length <= most && !/[\u0000-\u001f\u007f]/.test(v);
/** One of the icons the pickers show. @param {unknown} v */
export const iconOk = (v) => whole(v, 0, SPELL_ICONS - 1);
/** A made effect as the wire carries it: its type, its subtype and its 11 settings (gsWire.js SPELL_EFFECT_KEYS). */
const madeRow = (/** @type {unknown} */ v) =>
  Array.isArray(v) &&
  v.length === 13 &&
  whole(v[0], 0, 255) &&
  whole(v[1], -1, 255) &&
  v.slice(2).every((n) => whole(n, 0, 255));
/** A hall's chapter band on a price (npcChapterLaw.js CHAPTER_BANDS); the rule takes only a band's own. @param {unknown} v */
const band = (v) => typeof v === 'number' && v > 0 && v <= 2;
/** A building's quality: a byte, as a world-data pack may set it past DFU's 20. */
const QUALITY_MAX = 255;
/** A book's length past any a player keeps. */
const BOOK_MAX = 10_000;

/**
 * Each act: `keys` the server fields its rule may change, `ok` whether its arguments have the right shape, and
 * `landed` when its rule reads the uses: the page asks it only once the home holds the save made for it.
 * @type {Readonly<Record<string, { keys: readonly string[], ok: (a: any) => boolean, landed?: boolean }>>}
 */
export const ACT_KINDS = Object.freeze({
  master: Object.freeze({ keys: Object.freeze(['masteredSkills', 'skillUses']), ok: (a) => skillSlot(a?.id) }),
  arcanePath: Object.freeze({ keys: Object.freeze(['arcanePath']), ok: (a) => pathWord(a?.id) }),
  martialPath: Object.freeze({ keys: Object.freeze(['martialPath']), ok: (a) => pathWord(a?.id) }),
  specReset: Object.freeze({
    keys: Object.freeze(['arcanePath', 'martialPath', 'pathPrompted', 'martialPrompted']),
    ok: (a) => a?.family === 'arcane' || a?.family === 'martial',
  }),
  skillSwap: Object.freeze({
    keys: Object.freeze(['career', 'startingLevelUpSkillSum', 'currentLevelUpSkillSum', 'swappedFrom']),
    ok: (a) => skillSlot(a?.out) && skillSlot(a?.inn) && a.out !== a.inn,
  }),
  // `to` is the level asked for, so an answer for a screen left open over a level already taken is refused
  levelUp: Object.freeze({
    keys: Object.freeze(['level', 'maxHealth', 'stats', 'currentLevelUpSkillSum']),
    ok: (a) => spread(a?.s, 5) && Number.isSafeInteger(a?.to),
  }),
  oghma: Object.freeze({ keys: Object.freeze(['stats', 'oghmaRead']), ok: (a) => spread(a?.s, 30) }),
  spellBuy: Object.freeze({
    keys: Object.freeze(['spells']),
    ok: (a) => whole(a?.i, -1_000_000, 1_000_000) && whole(a.q, 0, QUALITY_MAX) && band(a.f),
  }),
  spellMake: Object.freeze({
    keys: Object.freeze(['spells', 'lastMadeIndex']),
    ok: (a) =>
      Array.isArray(a?.e) &&
      a.e.length >= 1 &&
      a.e.length <= MADE_EFFECTS_MAX &&
      a.e.every(madeRow) &&
      whole(a.r, 0, 4) &&
      whole(a.l, 0, 4) &&
      spellNameOk(a.m) &&
      iconOk(a.i) &&
      band(a.f),
  }),
  spellEdit: Object.freeze({
    keys: Object.freeze(['spells']),
    ok: (a) =>
      whole(a?.x, 0, BOOK_MAX) &&
      (a.m !== undefined || a.i !== undefined || a.o !== undefined) &&
      (a.m === undefined || spellNameOk(a.m, SPELL_RENAME_MAX)) &&
      (a.i === undefined || iconOk(a.i)) &&
      (a.o === undefined || a.o === 0 || a.o === 1),
  }),
  curseSpells: Object.freeze({ keys: Object.freeze(['spells']), ok: () => true }),
  // the raise and a session read the uses, so each waits for the save made for it. A raise's owed uses `o`, a session's
  // seed `r` and its mentor's level `u` are the home's: the page's own are written over
  raise: Object.freeze({
    keys: Object.freeze(['skills', 'skillUses', 'skillProgress', 'lastSkillCheckTime', 'currentLevelUpSkillSum']),
    ok: (a) => a?.o === undefined || usesList(a.o),
    landed: true,
  }),
  train: Object.freeze({
    keys: Object.freeze(['skillUses', 'timeOfLastSkillTraining']),
    ok: (a) => skillSlot(a?.k) && hallWord(a.g) && (a.r === undefined || sessionSeed(a.r)) && mentorLevel(a.u),
    landed: true,
  }),
  lesson: Object.freeze({
    keys: Object.freeze(['skillUses']),
    ok: (a) => skillSlot(a?.k) && (a.r === undefined || sessionSeed(a.r)) && mentorLevel(a.u),
    landed: true,
  }),
});
/** The acts whose answer the page writes before it shows anything: their words are made from what the answer moved. */
export const SET_FIRST = Object.freeze(['raise', 'train', 'lesson']);
/** The acts the mentor's level goes with (`u`): the page names its room with them, as with a checkpoint. */
export const PUPIL_ACTS = Object.freeze(['train', 'lesson']);

/** The home's ask at a checkout: every server field, as this build's restore and save write them. */
export const BOOT_KIND = 'boot';
/** The longest act frame a page may send, in characters. */
export const ACT_FRAME_MAX = 512;
/** Acts a character may ask in a minute; past it the home answers `busy`. */
export const ACTS_PER_MINUTE = 30;
/** The home's short answers that say an act was not kept: nothing changed, and the page may ask again. A judge's own
 *  refusal is words, and final. `unkept` answers a page that lost an act's answer and asks whether the home kept it.
 *  `unlanded` is the page's own: an act that reads the uses found no checkpoint of the save it asks on. */
export const ACT_NOT_KEPT = Object.freeze([
  'hello',
  'shape',
  'held',
  'leaving',
  'busy',
  'judge',
  'error',
  'save',
  'size',
  'unkept',
  'unlanded',
]);
/** Of those, the ones the page asks again on its own, after a backoff: they can change by the next ask. A frame, a save
 *  or a size the home refused is refused again, and the save goes whole with each ask. */
export const ACT_ASK_AGAIN = Object.freeze(['hello', 'held', 'leaving', 'busy', 'judge', 'unlanded']);
/** The page's mark on its acts: the home answers an act again only to the page that asked it. */
export const ACT_MARK_RE = /^[0-9a-f]{16}$/;
/** How long the home waits for the judge before it refuses the act. */
export const JUDGE_WAIT_MS = 4_000;
/** The header that carries the judge's key, from the relay to the game server. */
export const JUDGE_KEY_HEADER = 'x-dfo-judge-key';
/** The judge's path on the game server's internal port. */
export const JUDGE_PATH = '/v1/judge';
/** The judge's bound on a request's body: a save at its largest, and the act around it. */
export const JUDGE_BODY_MAX = REALM_TEXT_MAX_BYTES + 4096;

/** Whether `m` is an act this file knows, with arguments of the right shape. @param {any} m */
export const actValid = (m) =>
  !!m && typeof m.k === 'string' && Object.hasOwn(ACT_KINDS, m.k) && ACT_KINDS[m.k].ok(m.a ?? {});

/**
 * The fields of a judge's answer that act `k` may change, or null when the answer names another or holds a value
 * outside its field's bounds (saveOwners.js FIELD_LAWS): such a judge is not believed at all. A boot keeps the `act`
 * fields and the book. The page's restore moves the others with page fields (a gift's marker with its item), and their
 * rules take the page's word. @param {string} k @param {unknown} set
 */
export function actSetOf(k, set) {
  const s = serverSetOf(set);
  if (!s) return null;
  const kept = keptOf(k, s);
  return kept && lawfulSet(kept) ? kept : null;
}

/** The fields of `s` act `k` keeps, or null. @param {string} k @param {Record<string, unknown>} s */
function keptOf(k, s) {
  if (k === BOOT_KIND)
    return Object.fromEntries(Object.entries(s).filter(([key]) => ruleOf(key) === 'act' || ruleOf(key) === 'book'));
  if (!Object.hasOwn(ACT_KINDS, k)) return null;
  const keys = ACT_KINDS[k].keys;
  return Object.keys(s).every((key) => keys.includes(key) && (Object.hasOwn(SERVER_FIELDS, key) || slotField(key)))
    ? s
    : null;
}
