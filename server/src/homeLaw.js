// @ts-check
// The home's law book where it holds the legal standing (`law:server`; src/net/realm/lawBook.js): the crimes the
// server saw, kept with the seat the character sat in, and the court's acts (src/systems/courtActs.js) asked on them.
// A theft the stock caught is the home's own sight; a pocket that failed and a blow on a watchman are the game
// server's (`crime` events). A crime clears as its page's does: at a release, on a journey, and once the character sits
// down out of the place it was done in. The court's words in an act are the home's alone: the page's are dropped.
import { groupHeld } from '../../src/net/realm/heldGroups.js';
import { heldOf, newHeld, heldJourneyed } from '../../src/net/realm/heldClock.js';
import { lawBookOf, lawCrimeSeen, lawSeatLeaves, lawCleared, lawTrialOpen, lawTrialOf, lawCrimeOk } from '../../src/net/realm/lawBook.js';
import { CRIMES } from '../../src/systems/crimes.js';
import { seatFor } from './homeSeats.js';

/** The court's acts. */
export const LAW_KINDS = Object.freeze(['arrest', 'plea']);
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
 * A crime seen while home `h` sits where it does: kept with the newest town seat, if the newest seat of all is one,
 * as a crime on the road is none (talk.js's roadside pocket). Answers whether the book changed.
 * @param {any} h @param {number} crime @param {{ slain?: boolean }} [o]
 */
export function lawCrimeAt(h, crime, { slain = false } = {}) {
  if (!lawHeld() || !lawCrimeOk(crime)) return false;
  const rooms = h?.owned?.rooms ?? [];
  const seat = seatFor(rooms, 'town');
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

/** A seat told at `room`: a crime done elsewhere clears, as its page's does on leaving the place. Answers whether it did. @param {any} h @param {string} room @param {boolean} on */
export function lawSeated(h, room, on) {
  const book = lawOf(h);
  if (!on || !book || !lawSeatLeaves(book, room)) return false;
  lawSet(h, lawCleared(book));
  return true;
}

/** A journey kept: the crime clears, as its page's does at a fast travel's arrival. Answers whether it did. @param {any} h */
export function lawJourneyed(h) {
  const book = lawOf(h);
  if (!book?.c) return false;
  lawSet(h, lawCleared(book));
  return true;
}

/**
 * The court's words for a court act `k`'s arguments `own` (a copy of the page's), the home's alone: the page's are
 * dropped, and where the home holds the standing it writes `lh`, the crime kept and its seat, the chase's fallen
 * watchman and the trial open. Another act's arguments are its own. Answers the count the act's seed is drawn on. @param {string} k @param {any} own @param {any} book
 */
export function lawArgs(k, own, book) {
  if (!lawKind(k)) return 0;
  for (const key of ['lh', 'c', 'cs', 'w', 't']) delete own[key];
  if (!lawHeld()) return 0;
  own.lh = 1;
  const b = lawBookOf(book);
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
  const book = lawOf(h);
  const n = k === 'plea' ? (book?.t?.n ?? 0) : (book?.n ?? 0);
  if (k === 'arrest' && tr && !book?.t) lawSet(h, lawTrialOpen(book, { ...tr, n }));
  const released = k === 'plea' || cr?.o === 'rescued';
  if (!released) return h.heldClock;
  lawSet(h, { ...lawCleared(book), n: Math.max(book?.n ?? 0, n + 1) });
  const minutes = Number.isSafeInteger(cr?.m) && cr.m > 0 ? cr.m : 0;
  if (minutes) h.heldClock = heldJourneyed(heldOf(h.heldClock) ?? newHeld(), minutes);
  return h.heldClock;
}

/** A theft the stock caught: Theft, at the building the character sits in. @param {any} h @param {boolean} caught */
export const lawCaught = (h, caught) => caught === true && lawCrimeAt(h, CRIMES.Theft);
