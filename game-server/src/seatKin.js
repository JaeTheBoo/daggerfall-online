// Mentor mode on the game server's seats, on the relay's word (src/systems/mentorMode.js, server/src/gsKin.js). A
// seat's partners are the room's other counted seats the relay last said share its party on the hub: a dungeon or a
// building is the bound, as on the page. A room lays the profiles again only when its seats, their owed levels or a
// party the relay names change, each seat at the cost of its party; the mentor's profile and the pupil's factor go on
// the seat's tally, never on the sheet its blows roll on. A seat asks when the seats it names change and each
// KIN_ASK_MS while others stand beside it, saying the pupil state its home took last, so the relay tells the home only a
// change; a home that lost it is told again. A server with no relay (no GS_HOME_URL or GS_PASS_KEY) gives no partner.
import { raisePriceLevel } from '../../src/systems/advancement.js';
import { mentorProfile, pupilMentorLevel } from '../../src/systems/mentorMode.js';
import { importGsPassKey } from '../../src/net/gsPass.js';
import { sealGsKin, gsKinPupilOk, GS_KIN_PATH, GS_KIN_SIG_HEADER, GS_KIN_ASKS_MAX, GS_KIN_NEAR_MAX, GS_KIN_MAX_BYTES } from '../../src/net/gsKinLaw.js';

/** How often a seat with others beside it asks the relay again, for a party joined or left meanwhile. */
export const KIN_ASK_MS = 30_000;
/** How long one ask waits on the relay. */
export const KIN_WAIT_MS = 3000;
/** The asks one read of a room sends at most. A crowded room's seats are asked over a few reads. */
export const KIN_ASKS_A_READ = 4;
/**
 * The bytes of seats one ask holds: the relay's door reads no more than GS_KIN_MAX_BYTES and answers a longer ask
 * 413, so thirty-two seats that each name sixteen accounts go as two asks. The rest is the ask's own frame.
 */
export const KIN_ASK_ROOM = GS_KIN_MAX_BYTES - 128;

/** The bytes a seat takes in an ask that names `near`, its comma counted. */
const askBytes = (/** @type {any} */ seat, /** @type {any[]} */ near) =>
  Buffer.byteLength(JSON.stringify({ s: seat.account, ci: seat.ci, pl: seat.events.owed, near, ...(seat.events.pu ? { pu: seat.events.pu } : {}) })) + 1;

/**
 * The level a seat's record owes by its skills, held to the level its token signs (sheet.js sheetLevel), or null for a
 * seat with no record. The record's skills are the page's word; the signed level is the judge's.
 * @param {any} seat
 */
export function owedLevelOf(seat) {
  if (seat?.sheetFrom !== 'record' || !seat.sheet) return null;
  const l = Math.min(raisePriceLevel(seat.sheet), seat.signedLevel ?? 1);
  return Number.isSafeInteger(l) && l >= 1 ? l : null;
}

/** What each room's seats were last laid on: its counted seats in order, by account, and whether the relay moved a party since. */
const laid = new WeakMap();

/**
 * The seats a seat names to the relay, `[account, owed level]`: its partners first, then the room's others, at most
 * GS_KIN_NEAR_MAX. A larger room names its others in turn from `turn`, which each periodic ask moves on.
 */
function namesOf(/** @type {any} */ seat, /** @type {any[]} */ seats, /** @type {Map<string, any>} */ byAccount, /** @type {number} */ turn) {
  const e = seat.events;
  /** @type {any[]} */
  const near = [];
  for (const a of e.kin ?? []) {
    const other = byAccount.get(a);
    if (other && other !== seat && near.length < GS_KIN_NEAR_MAX) near.push(other);
  }
  const from = seats.length - 1 > GS_KIN_NEAR_MAX ? turn : 0;
  for (let k = 0; k < seats.length && near.length < GS_KIN_NEAR_MAX; k++) {
    const other = seats[(from + k) % seats.length];
    if (other !== seat && !near.includes(other)) near.push(other);
  }
  return near.map((other) => [other.account, other.events.owed]);
}

/** The seat's partners now, its party in the room: the profiles go on its tally. */
function lay(/** @type {any} */ seat, /** @type {Map<string, any>} */ byAccount) {
  const e = seat.events;
  /** @type {number[]} */
  const levels = [];
  for (const a of e.kin ?? []) {
    const other = byAccount.get(a);
    if (!other) e.kin.delete(a);
    else if (other !== seat && e.owed) levels.push(other.events.owed);
  }
  e.partners = levels;
  // the mentor fights at the level its own skills owe, not the one its sheet names
  e.tally._mentor = e.owed ? mentorProfile(Object.create(e.tally, { level: { value: e.owed } }), levels) : null;
  const ml = e.owed ? pupilMentorLevel(e.owed, levels) : null;
  e.tally._pupil = ml == null ? null : { mentor: ml };
}

/**
 * The relay's answer, laid on each seat asked: of the accounts it named, those the relay kept share its party, and so
 * it shares theirs. A seat the relay could not say keeps what it had. The room lays again only when a party moved.
 */
async function askKin(/** @type {any} */ ask, /** @type {any[]} */ seats, /** @type {Map<string, any>} */ players) {
  const verdict = await ask(
    seats.map(({ account, ci, events: e }) => ({ s: account, ci, pl: e.owed, near: e.asked, ...(e.pu ? { pu: e.pu } : {}) })),
  );
  let moved = false;
  for (const seat of seats) {
    const e = seat.events;
    e.asking = false;
    const said = verdict?.get(seat.ci);
    if (!said) continue;
    if (!e.retell) e.pu = said.pu;
    e.kin ??= new Set();
    for (const [a] of e.asked) {
      const other = players.get(a)?.events;
      const kin = said.kin.has(a);
      if (kin !== e.kin.has(a) || (other && kin !== !!other.kin?.has(seat.account))) moved = true;
      if (kin) {
        e.kin.add(a);
        if (other) (other.kin ??= new Set()).add(seat.account);
      } else {
        e.kin.delete(a);
        other?.kin?.delete(seat.account);
      }
    }
  }
  const state = laid.get(players);
  if (state && moved) state.heard = true;
}

/**
 * Mentor mode for each counted seat of `players`, as the header says, read each USES_SEND_MS. `ask` is the relay's
 * (kinAskerOf), null when this server has none. `nowMs` is the server's clock.
 * @param {Map<string, any>} players @param {((asks: any[]) => Promise<any>) | null} [ask] @param {number} [nowMs]
 */
export function mentorSeats(players, ask = null, nowMs = performance.now()) {
  let state = laid.get(players);
  if (!state) laid.set(players, (state = { seats: /** @type {any[]} */ ([]), byAccount: new Map(), heard: false }));
  // The cheap read, every room each second: the counted seats, and an owed level read again only for a new sheet.
  let owed = false;
  /** @type {any[]} */
  const seats = [];
  for (const seat of players.values()) {
    const e = seat?.events;
    if (!e) continue;
    if (e.owedSheet !== seat.sheet || e.owedFrom !== seat.sheetFrom) {
      e.owedSheet = seat.sheet;
      e.owedFrom = seat.sheetFrom;
      const l = owedLevelOf(seat);
      owed ||= l !== e.owed;
      e.owed = l;
    }
    if (e.owed && typeof seat.account === 'string') seats.push(seat);
    else owed ||= !!(e.tally._mentor || e.tally._pupil);
  }
  const moved = owed || seats.length !== state.seats.length || seats.some((seat, i) => seat !== state.seats[i]);
  if (moved || state.heard) {
    state.seats = seats;
    state.byAccount = new Map(seats.map((seat) => [seat.account, seat]));
    state.heard = false;
    for (const seat of players.values()) if (seat?.events) lay(seat, state.byAccount);
  }
  if (!ask) return;
  /** The asks of this read: each holds at most GS_KIN_ASKS_MAX seats and KIN_ASK_ROOM bytes of them. @type {any[][]} */
  const asks = [[]];
  let bytes = 0;
  seats.forEach((seat, i) => {
    const e = seat.events;
    e.turn ??= i;
    if (moved) e.stale = true;
    const due = seats.length > 1 && nowMs - (e.askedMs ?? -Infinity) >= KIN_ASK_MS;
    if (e.asking || !(e.stale || due || e.retell)) return;
    // What it would say is read before anything of the seat's is spent: one this read has no room for is asked
    // at the next, as it stood.
    const turn = due && e.said != null ? e.turn + GS_KIN_NEAR_MAX : e.turn;
    const near = namesOf(seat, seats, state.byAccount, turn);
    const said = near.map((n) => n.join(':')).join(',');
    const again = due || e.retell || said !== (e.said ?? '');
    if (again) {
      const size = askBytes(seat, near);
      let one = asks[asks.length - 1];
      if (one.length >= GS_KIN_ASKS_MAX || (one.length > 0 && bytes + size > KIN_ASK_ROOM)) {
        if (asks.length >= KIN_ASKS_A_READ) return;
        asks.push((one = []));
        bytes = 0;
      }
      bytes += size;
      one.push(seat);
    }
    e.turn = turn;
    e.stale = false;
    if (!again) return;
    e.retell = false;
    e.said = said;
    e.askedMs = nowMs;
    e.asked = near;
    e.asking = true;
  });
  for (const one of asks) if (one.length) void askKin(ask, one, players);
}

/**
 * The seat's home holds no pupil state, as its answer to the home feed says (homeFeed.js): the seat forgets the one it
 * said the home took and asks at the next step, so the relay tells the home again. An answer still out keeps the state
 * forgotten. A seat that said none asks nothing more.
 * @param {any} seat
 */
export function pupilLost(seat) {
  const e = seat?.events;
  if (!e?.pu) return;
  e.pu = undefined;
  e.retell = true;
}

/**
 * The relay's asker at `url` (GS_HOME_URL) under GS_PASS_KEY `secret`: each ask answers a map of realm character to
 * `{ kin, pu }`, the accounts the relay said share its party and the pupil state its home holds (null when the relay
 * did not say one), or null for one it could not say; or null when the relay did not answer. Null without a URL or a
 * key. A relay that does not answer is said once until it answers again.
 * @param {{ url?: string|null, secret?: string|null, fetch?: typeof globalThis.fetch, log?: (line: string) => void }} opts
 */
export async function kinAskerOf({ url = null, secret = null, fetch = globalThis.fetch, log = () => {} }) {
  if (!url || !secret) return null;
  const key = await importGsPassKey(secret);
  if (!key) return null;
  let said = false;
  return async (/** @type {any[]} */ asks) => {
    try {
      const { body, sig } = await sealGsKin(key, asks, Date.now());
      const res = await fetch(`${url}${GS_KIN_PATH}`, {
        method: 'POST',
        headers: { 'content-type': 'application/json', [GS_KIN_SIG_HEADER]: sig },
        body,
        signal: globalThis.AbortSignal.timeout(KIN_WAIT_MS),
      });
      if (!res.ok) throw new Error(`it answered ${res.status}`);
      const a = await res.json();
      if (!Array.isArray(a?.kin)) throw new Error('it named no parties');
      said = false;
      /** @type {Map<string, { kin: Set<string>, pu: number[] | null } | null>} */
      const kin = new Map();
      for (const k of a.kin) {
        if (!Array.isArray(k) || typeof k[0] !== 'string') continue;
        const pu = gsKinPupilOk(k[2]) ? [k[2][0], k[2][1]] : null;
        kin.set(k[0], Array.isArray(k[1]) ? { kin: new Set(k[1].filter((s) => typeof s === 'string')), pu } : null);
      }
      return kin;
    } catch (e) {
      if (!said) log(`kin: the relay did not say the seats' parties (${e?.message ?? e}), so no seat mentors or learns from one`);
      said = true;
      return null;
    }
  };
}
