// @ts-check
// THE TOYBOX'S LADDER MARKS, PURE: the curse, the Damned mark, the Exalted line, the imprint, the sockets and the sigil's
// party and xp. Each is read against the piece as the game's own doors lay it (lootRarity.js cursePiece, damnPiece,
// exaltLegendary, setGem; lootCodex.js imprintPiece; sigil.js validSigil), so the item law passes the piece online.
// Not a DFU member: Daggerfall has none of these marks.
import {
  AFFIX_IDS,
  AFFIX_KINDS,
  AFFIX_RANGES,
  CURSE_DRAWBACKS,
  DAMNED_DRAWBACK,
  SOCKET_EMPTY,
  SOCKET_VALUES,
  affixesWorth,
  curseParams,
  exaltedWorth,
  kindParams,
  legendaryById,
  powerFits,
  powerOf,
  recordFitsGroup,
  isTechniqueAffix,
  setGem,
  socketCap,
} from '../loot/lootRarity.js';
import { SIGIL_XP_MAX } from '../sigil/sigil.js';
import { PARTY_MAX } from '../../net/wire.js';
import { specialRecord } from './toyboxSpecial.js';

const intIn = (/** @type {unknown} */ value, /** @type {number} */ lo, /** @type {number} */ hi) =>
  Number.isSafeInteger(value) && /** @type {number} */ (value) >= lo && /** @type {number} */ (value) <= hi;
const isObject = (/** @type {unknown} */ value) => !!value && typeof value === 'object' && !Array.isArray(value);
/** A line added after the mint stands before a technique's line and a set gem's, as the doors set it. */
function withLine(/** @type {any[]} */ affixes, /** @type {any} */ line) {
  const at = affixes.findIndex((a) => a?.gem != null || isTechniqueAffix(a));
  return at < 0 ? [...affixes, line] : [...affixes.slice(0, at), line, ...affixes.slice(at)];
}
/** Whether two lines are the same line: one kind, and for a kind with settings one setting. */
const sameLine = (/** @type {any} */ a, /** @type {any} */ b) =>
  a.id === b.id && (AFFIX_KINDS[a.id]?.params ? a.param === b.param : true);

/** The tier a spec's piece will carry: its record's, else the chosen tier, else none. @param {any} piece @param {any} read specialOf's answer */
function tierOf(piece, read) {
  const found = specialRecord(piece, read.special);
  if (found) return { found, tier: found.kind };
  return { found: null, tier: read.special.length ? (read.tier ?? 'magic') : null };
}

/** The Exalted or curse line read against the piece, or null. @param {any} piece @param {any} raw @param {string} tier
 *  @param {any[]} held the lines the piece already carries @param {boolean} exalted @param {boolean} damned */
function extraLineOf(piece, raw, tier, held, exalted, damned) {
  if (!isObject(raw) || !AFFIX_IDS.includes(raw.id) || !AFFIX_KINDS[raw.id].groups.includes(piece.group)) return null;
  const params = kindParams(raw.id, piece);
  if (params ? !params.includes(raw.param) : raw.param != null) return null;
  const [lo, hi] = AFFIX_RANGES[raw.id][tier];
  const top = Math.ceil((lo + hi) / 2);
  if (!intIn(raw.value, damned ? hi : top, hi)) return null;
  if (!exalted && AFFIX_KINDS[raw.id].proc) return null;
  const line = { id: raw.id, ...(params ? { param: raw.param } : {}), value: raw.value };
  return held.some((own) => sameLine(own, line)) ? null : line;
}

/**
 * THE MARKS A SPEC ASKS, READ AND CHECKED: `exalted` (a Legendary), `curse: { type, param }` or `damned` (a Rare or a
 * Legendary; Damned a Legendary weapon), each with `extra: { id, param?, value }` (its line, in the top half of the
 * tier's band, never a held line), `imprint` (a Legendary's id, on a Rare), `sockets` (each empty or a gem), `sigil:
 * { party, xp }` and `recordValues` (a Legendary's own lines, 1 up to the record's). Answers `{ extras }` or `{ error }`:
 * 'toybox-record', 'toybox-curse', 'toybox-imprint', 'toybox-socket', 'toybox-sigil'.
 * @param {{ group: string, templateIndex: number }} piece @param {any} raw @param {any} read specialOf's answer
 */
export function extrasOf(piece, raw, read) {
  const { found, tier } = tierOf(piece, read);
  /** @type {any} */
  const extras = {};
  if (raw.recordValues != null) {
    const rec = found?.kind === 'legendary' ? /** @type {any} */ (found.rec) : null;
    const values = raw.recordValues;
    if (!rec || !Array.isArray(values) || values.length !== rec.affixes.length) return { error: 'toybox-record' };
    if (!values.every((/** @type {unknown} */ value, /** @type {number} */ i) => intIn(value, 1, rec.affixes[i].value))) return { error: 'toybox-record' };
    extras.recordValues = values;
  }
  for (const key of /** @type {const} */ (['exalted', 'damned'])) {
    if (raw[key] != null && typeof raw[key] !== 'boolean') return { error: 'toybox-curse' };
    if (raw[key] === true) extras[key] = true;
  }
  const curse = raw.curse ?? null;
  if (curse !== null && !(isObject(curse) && Number.isInteger(curse.type) && Number.isInteger(curse.param))) return { error: 'toybox-curse' };
  if (curse) extras.curse = { type: curse.type, param: curse.param };
  if (curse || extras.exalted || extras.damned || raw.extra != null) {
    const marks = [curse, extras.exalted, extras.damned].filter(Boolean).length;
    if (marks !== 1 || raw.extra == null) return { error: 'toybox-curse' };
    if (tier !== 'rare' && tier !== 'legendary') return { error: 'toybox-curse' };
    if ((extras.exalted || extras.damned) && tier !== 'legendary') return { error: 'toybox-curse' };
    if (extras.damned && piece.group !== 'Weapons') return { error: 'toybox-curse' };
    const rec = found?.kind === 'legendary' ? /** @type {any} */ (found.rec) : null;
    const held = [...(rec?.affixes ?? []), ...read.special.filter((/** @type {any} */ e) => e.kind === 'line')];
    const line = extraLineOf(piece, raw.extra, tier, held, !!extras.exalted, !!extras.damned);
    if (!line) return { error: 'toybox-curse' };
    extras.extra = line;
  }
  if (raw.imprint != null) {
    const rec = typeof raw.imprint === 'string' ? legendaryById(raw.imprint) : null;
    if (tier !== 'rare' || !rec || !recordFitsGroup(rec, piece) || !powerFits(piece, powerOf(rec.id))) return { error: 'toybox-imprint' };
    extras.imprint = rec.id;
  }
  if (raw.sockets != null) {
    const list = raw.sockets;
    const cap = socketCap({ ...piece, rarity: tier });
    if (!Array.isArray(list) || list.length > cap || !list.every((/** @type {any} */ socket) => SOCKET_VALUES.includes(socket))) return { error: 'toybox-socket' };
    if (list.length) extras.sockets = [...list];
  }
  if (raw.sigil != null) {
    const sigil = raw.sigil;
    const ok = isObject(sigil) && intIn(sigil.party, 1, PARTY_MAX) && intIn(sigil.xp, 0, SIGIL_XP_MAX);
    if (!ok || !read.special.some((/** @type {any} */ e) => e.kind === 'set' || e.kind === 'blow')) return { error: 'toybox-sigil' };
    extras.sigil = { party: sigil.party, xp: sigil.xp };
  }
  return { extras };
}

/**
 * LAYS THE MARKS ON A MADE PIECE, in place, as the doors lay them: the extra line before a technique's and a gem's, the
 * drawback among the enchantments and named in `cursed`, the Exalted mark, the imprint, each socket and the gem set in
 * it, the sigil's party and xp, and the prices the lines and the mark add. Answers a refusal word, or null.
 * @param {any} item @param {any} spec
 */
export function layExtras(item, spec) {
  const line = spec.extra;
  if (line) {
    if (spec.curse || spec.damned) {
      const drawback = spec.damned ? { ...DAMNED_DRAWBACK } : { type: spec.curse.type, param: spec.curse.param };
      const row = CURSE_DRAWBACKS.find((curse) => curse.type === drawback.type);
      const lined = { ...item, affixes: [...(item.affixes ?? []), line] };
      if (!spec.damned && !(row && curseParams(row, lined).includes(drawback.param))) return 'toybox-curse';
      item.enchantments = [...(Array.isArray(item.enchantments) ? item.enchantments : []), { ...drawback }];
      item.cursed = { ...drawback };
      item.value += affixesWorth([line], item);
    } else {
      item.exalted = true;
      item.value += exaltedWorth(item) + affixesWorth([line], item);
    }
    item.affixes = withLine(item.affixes ?? [], line);
  }
  if (spec.imprint) item.imprint = spec.imprint;
  if (spec.sockets) {
    item.sockets = spec.sockets.map(() => SOCKET_EMPTY);
    spec.sockets.forEach((/** @type {string} */ socket, /** @type {number} */ i) => {
      if (socket !== SOCKET_EMPTY) setGem(item, socket, i);
    });
  }
  if (spec.sigil) item.sigil = { ...item.sigil, party: spec.sigil.party, xp: spec.sigil.xp };
  return null;
}
