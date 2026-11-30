// @ts-check
// The home's law book where it holds the legal standing (`law:server`; src/net/realm/lawBook.js): the crimes the
// server saw, kept with the seat the character sat in (a town's street is the road's cell), and the court's acts
// (src/systems/courtActs.js) asked on them. A theft the stock caught is the home's own sight; a pocket that failed and
// a blow on a watchman are the game server's (`crime` events). A crime clears as its page's does: at a release, on a
// journey, and once the character sits down out of the place it was done in; an open trial does not, and is
// sentenced (homeSentence.js). The court's words in an act are the home's alone: the page's are dropped.
import { groupHeld } from '../../src/net/realm/heldGroups.js';
import { heldOf, newHeld, heldJourneyed } from '../../src/net/realm/heldClock.js';
import { lawBookOf, lawCrimeSeen, lawSeatLeaves, lawFollowedOut, lawCleared, lawLeft, lawTrialOpen, lawTrialOf, lawCrimeOk, LAW_MAPS, lawDrift } from '../../src/net/realm/lawBook.js';
import { sharedClassicMinutes } from '../../src/net/wire.js';
import { CRIMES } from '../../src/systems/crimes.js';
import { seatFor } from './homeSeats.js';
import { stolenSeized } from '../../src/net/realm/stolenSeized.js';

/** The law's acts: the court's, and the fine, the penance and the pardon (systems/lawActs.js). */
export const LAW_KINDS = Object.freeze(['arrest', 'plea', 'lawFine', 'penance', 'pardon']);
/** The world's minute now, as the page's shared clock reads it (wire.js). */
export const lawNow = () => Math.floor(sharedClassicMinutes(Date.now()));
/** Whether act `k` is the court's. @param {string} k */
export const lawKind = (k) => LAW_KINDS.includes(k);
/** Whether the home holds the legal standing now. */
export const lawHeld = () => groupHeld('law');

/** The law book home `h` keeps, or null. @param {any} h */
export const lawOf = (h) => lawBookOf(heldOf(h?.heldClock)?.lb);
/** `h`'s held clock with law book `lb`, or with none. @param {any} h @param {any} lb */
function lawSet(h, lb) {
  const rest = /** @type {any} */ ({ ...(heldOf(h.heldClock) ?? newHeld()) });
  delete rest.lb;
  const book = lawBookOf(lb);
  h.heldClock = book ? { ...rest, lb: book } : rest;
  return h.heldClock;
}

/**
 * A crime seen while home `h` sits where it does: kept with the newest street seat (a town, a building or the road's
 * cell, as a town's street is one), if the newest seat of all is one: a dungeon's is none. The page asks the court
 * only for a crime it holds, so one on the open road is never tried. Answers whether the book changed.
 * @param {any} h @param {number} crime @param {{ slain?: boolean }} [o]
 */
export function lawCrimeAt(h, crime, { slain = false } = {}) {
  if (!lawHeld() || !lawCrimeOk(crime)) return false;
  const rooms = h?.owned?.rooms ?? [];
  const seat = seatFor(rooms, 'street');
  if (!seat || seatFor(rooms, 'any') !== seat) return false;
  const was = JSON.stringify(lawOf(h));
  lawSet(h, lawCrimeSeen(lawOf(h), crime, seat, { slain }));
  return JSON.stringify(lawOf(h)) !== was;
}

/** The game server's crimes in a batch of events (`{ k: 'crime', c, w }`), kept. Answers whether the book changed. @param {any} h @param {any[]} evs */
export function lawEventsKept(h, evs) {
  let moved = false;
  for (const ev of evs) if (ev?.k === 'crime') moved = lawCrimeAt(h, ev.c, { slain: ev.w === 1 }) || moved;
  return moved;
}

/** A seat told at `room`: a crime done elsewhere clears, as its page's does on leaving the place, and one done in a
 *  building follows the character out into the street (lawBook.js lawFollowedOut); an open trial stays for the home's
 *  sentence (homeSentence.js). Answers whether the book changed. @param {any} h @param {string} room @param {boolean} on */
export function lawSeated(h, room, on) {
  const book = lawOf(h);
  if (!on || !book) return false;
  if (lawSeatLeaves(book, room)) {
    lawSet(h, lawLeft(book));
    return true;
  }
  const followed = lawFollowedOut(book, room);
  if (followed === book) return false;
  lawSet(h, followed);
  return true;
}

/** A journey kept: the crime clears, as its page's does at a fast travel's arrival; an open trial stays for the
 *  sentence the next seat out of its place brings. Answers whether the crime cleared. @param {any} h */
export function lawJourneyed(h) {
  const book = lawOf(h);
  if (!book?.c) return false;
  lawSet(h, lawLeft(book));
  return true;
}

/**
 * The law's words for a law act `k`'s arguments `own` (a copy of the page's), the home's alone: the page's are
 * dropped, and where the home holds the standing it writes `lh`, the world's minute, the book's maps, the crime kept
 * and its seat, the chase's fallen watchman and the trial open. Another act's arguments are its own. Answers the count the act's seed is drawn on. @param {string} k @param {any} own @param {any} book
 */
export function lawArgs(k, own, book) {
  if (!lawKind(k)) return 0;
  for (const key of ['lh', 'c', 'cs', 'w', 't', 'wn', ...LAW_MAPS]) delete own[key];
  if (!lawHeld()) return 0;
  own.lh = 1;
  own.wn = lawNow();
  const b = lawBookOf(book);
  // the book's banishments, pardons, penances and warnings, which the rule lays on the save (lawActs.js bookOnSheet)
  for (const key of LAW_MAPS) if (/** @type {any} */ (b)?.[key]) own[key] = /** @type {any} */ (b)[key];
  if (b?.t) own.t = b.t;
  else if (k === 'arrest' && b?.c) Object.assign(own, { c: b.c, cs: b.s }, b.w ? { w: 1 } : {});
  return k === 'plea' ? (b?.t?.n ?? 0) : (b?.n ?? 0);
}

/** The court's record and trial a judge may answer: a record of plain numbers and words, and a trial lawBook.js reads. @param {any} out */
export function lawAnswerOf(out) {
  const cr = out?.cr;
  const ok = !!cr && typeof cr === 'object' && !Array.isArray(cr) && Object.values(cr).every((v) => Number.isSafeInteger(v) || (typeof v === 'string' && v.length <= 16));
  const tr = out?.tr === undefined ? null : lawTrialOf(out.tr);
  if (!ok || (out.tr !== undefined && !tr)) return null;
  return { cr: { ...cr }, ...(tr ? { tr } : {}) };
}

/**
 * The court's act `k` kept on home `h`, with the judge's record `cr` and trial `tr`: an arrest opens its trial, or a
 * rescue releases at once; a plea releases. A release clears the crime and puts the court's minutes on the held clock,
 * as a journey's are put there. Answers the held clock after. @param {any} h @param {string} k @param {any} cr @param {any} tr
 */
export function lawKept(h, k, cr, tr) {
  if (k !== 'arrest' && k !== 'plea') return lawStood(h, cr);
  const book = lawOf(h);
  const n = k === 'plea' ? (book?.t?.n ?? 0) : (book?.n ?? 0);
  // a first offence warned: the crime goes, and the region's warning is kept
  if (k === 'arrest' && cr?.o === 'warned') return lawSet(h, counted(lawCleared(book), 'wr', cr.rg));
  if (k === 'arrest' && tr && !book?.t) lawSet(h, lawTrialOpen(book, { ...tr, n }));
  const released = k === 'plea' || cr?.o === 'rescued';
  if (!released) return h.heldClock;
  const after = { ...lawCleared(book), n: Math.max(book?.n ?? 0, n + 1) };
  lawSet(h, cr?.o === 'banished' && Number.isSafeInteger(cr.bu) ? marked(after, 'bn', cr.rg, cr.bu) : after);
  const minutes = Number.isSafeInteger(cr?.m) && cr.m > 0 ? cr.m : 0;
  if (minutes) h.heldClock = heldJourneyed(heldOf(h.heldClock) ?? newHeld(), minutes);
  return h.heldClock;
}

/** Book `b` with region `rg` of map `key` set to `v`, or taken out when `v` is 0. @param {any} b @param {string} key @param {unknown} rg @param {number} v */
function marked(b, key, rg, v) {
  if (!Number.isInteger(rg)) return b;
  const m = { ...(b?.[key] ?? {}) };
  if (v > 0) m[String(rg)] = v;
  else delete m[String(rg)];
  return { ...b, [key]: m };
}
/** Book `b` with region `rg` of map `key` counted once more. @param {any} b @param {string} key @param {unknown} rg */
const counted = (b, key, rg) => marked(b, key, rg, (b?.[key]?.[String(rg)] ?? 0) + 1);

/** A fine, a penance or a pardon kept: a penance's step and a pardon's step counted, and a pardon's banishment lifted.
 *  Answers the held clock after. @param {any} h @param {any} cr */
function lawStood(h, cr) {
  const book = lawOf(h) ?? {};
  if (cr?.o === 'penance') return lawSet(h, counted(book, 'pn', cr.rg));
  if (cr?.o === 'pardoned') return lawSet(h, counted(marked(book, 'bn', cr.rg, 0), 'pd', cr.rg));
  return h.heldClock;
}

/**
 * A fold's save and held clock (`f`) with the drift paid where the home holds the standing: each week of the world's
 * calendar since the last fold gives a standing below zero a point back, as the page's own clock does across an
 * absence. The first fold only marks the minute. Answers whether the standing moved. @param {{ save: any, held: any }} f
 */
export function lawDrifted(f) {
  if (!lawHeld() || !f?.held || !f.save || typeof f.save !== 'object') return false;
  const book = lawBookOf(f.held.lb) ?? {};
  const now = lawNow();
  const rep = f.save.legalRep && typeof f.save.legalRep === 'object' ? f.save.legalRep : {};
  const after = book.dm === undefined ? rep : lawDrift(rep, book.dm, now);
  f.held = { ...f.held, lb: { ...book, dm: now } };
  if (after === rep) return false;
  f.save = { ...f.save, legalRep: after };
  return true;
}

/** The court's exits that find the prisoner guilty (courtActs.js courtPlea): each takes the stolen goods. */
const GUILTY_EXITS = Object.freeze(['prison', 'released', 'banished', 'executed']);
/**
 * A court's record `cr` that finds guilty, where the home holds the law: save `save`, in place, with the stolen goods
 * taken as the court takes them (stolenSeized.js). Answers the ids taken, or null where nothing is.
 * @param {any} save @param {any} cr
 */
export function lawSeized(save, cr) {
  if (!lawHeld() || !GUILTY_EXITS.includes(cr?.o)) return null;
  const { ids, n } = stolenSeized(save);
  return n ? ids : null;
}

/** A theft the stock caught: Theft, at the building the character sits in. @param {any} h @param {boolean} caught */
export const lawCaught = (h, caught) => caught === true && lawCrimeAt(h, CRIMES.Theft);
