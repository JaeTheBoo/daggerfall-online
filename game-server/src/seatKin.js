// Mentor mode on the game server's seats, on the relay's word (src/systems/mentorMode.js, server/src/gsKin.js). Once a
// USES_SEND_MS a room reads each counted seat's owed level (advancement.js raisePriceLevel, on its record) and the
// counted seats whose replayed bodies stand within MENTOR_NEAR_METRES of it. A seat's partners are those of them the
// relay last said share its party on the hub. It asks again when they change, and each KIN_ASK_MS while any stand
// near. The mentor's profile and the pupil's factor go on the seat's tally, never on the sheet its blows roll on. A
// server with no relay to ask (no GS_HOME_URL or GS_PASS_KEY) gives no seat a partner.
import { raisePriceLevel } from '../../src/systems/advancement.js';
import { mentorProfile, pupilMentorLevel, MENTOR_NEAR_METRES } from '../../src/systems/mentorMode.js';
import { importGsPassKey } from '../../src/net/gsPass.js';
import { sealGsKin, GS_KIN_PATH, GS_KIN_SIG_HEADER, GS_KIN_ASKS_MAX, GS_KIN_NEAR_MAX } from '../../src/net/gsKinLaw.js';

/** How often a seat with partners near asks the relay again, for a party joined or left meanwhile. */
export const KIN_ASK_MS = 30_000;
/** How long one ask waits on the relay. */
export const KIN_WAIT_MS = 3000;

/** The level a seat's record owes by its skills, or null for a seat with no record. @param {any} seat */
export function owedLevelOf(seat) {
  if (seat?.sheetFrom !== 'record' || !seat.sheet) return null;
  const l = raisePriceLevel(seat.sheet);
  return Number.isSafeInteger(l) && l >= 1 ? l : null;
}

/** A seat's replayed feet, or null before its first position. @param {any} seat */
const feetOf = (seat) => (seat?.shadow?.anchored ? (seat.shadow.motor?.pos ?? null) : null);

/** The counted seats of `seats` with a record whose bodies stand within MENTOR_NEAR_METRES of `seat`'s, as `[account, owed level]`. */
function nearOf(/** @type {any} */ seat, /** @type {any[]} */ seats) {
  const mine = feetOf(seat);
  /** @type {[string, number][]} */
  const near = [];
  if (!mine) return near;
  for (const other of seats) {
    const at = feetOf(other);
    if (other === seat || !other.events.owed || !at || typeof other.account !== 'string') continue;
    if (Math.hypot(at[0] - mine[0], at[1] - mine[1], at[2] - mine[2]) > MENTOR_NEAR_METRES) continue;
    near.push([other.account, other.events.owed]);
    if (near.length >= GS_KIN_NEAR_MAX) break;
  }
  return near;
}

/** The seat's partners now: its near ones the relay said share its party. The profiles go on its tally. */
function lay(/** @type {any} */ seat, /** @type {[string, number][]} */ near) {
  const e = seat.events;
  const levels = e.kin && e.owed ? near.filter(([s]) => e.kin.has(s)).map(([, l]) => l) : [];
  e.partners = levels;
  // the mentor fights at the level its own skills owe, not the one its sheet names
  e.tally._mentor = e.owed ? mentorProfile(Object.create(e.tally, { level: { value: e.owed } }), levels) : null;
  const ml = e.owed ? pupilMentorLevel(e.owed, levels) : null;
  e.tally._pupil = ml == null ? null : { mentor: ml };
}

/** The relay's answer, laid on each seat asked: a seat it could not say keeps what it had. */
async function askKin(/** @type {(asks: any[]) => Promise<Map<string, Set<string>|null>|null>} */ ask, /** @type {any[]} */ seats) {
  const verdict = await ask(seats.map((seat) => ({ s: seat.account, ci: seat.ci, pl: seat.events.owed, near: seat.events.asked })));
  for (const seat of seats) {
    seat.events.asking = false;
    const kin = verdict?.get(seat.ci);
    if (kin) seat.events.kin = kin;
  }
}

/**
 * Mentor mode for each counted seat of `players`, as the header says. `ask` is the relay's (kinAskerOf), null when this
 * server has none. `nowMs` is the server's clock.
 * @param {Map<string, any>} players @param {((asks: any[]) => Promise<any>) | null} [ask] @param {number} [nowMs]
 */
export function mentorSeats(players, ask = null, nowMs = performance.now()) {
  const seats = [];
  for (const seat of players.values()) {
    if (!seat?.events) continue;
    seat.events.owed = owedLevelOf(seat);
    seats.push(seat);
  }
  const asking = [];
  for (const seat of seats) {
    const e = seat.events;
    const near = nearOf(seat, seats);
    const said = near.map((n) => n.join(':')).join(',');
    const due = said !== (e.said ?? '') || (near.length > 0 && nowMs - (e.askedMs ?? -Infinity) >= KIN_ASK_MS);
    if (ask && e.owed && typeof seat.account === 'string' && due && !e.asking && asking.length < GS_KIN_ASKS_MAX) {
      e.said = said;
      e.askedMs = nowMs;
      e.asked = near;
      e.asking = true;
      asking.push(seat);
    }
    lay(seat, near);
  }
  if (asking.length) void askKin(ask, asking);
}

/**
 * The relay's asker at `url` (GS_HOME_URL) under GS_PASS_KEY `secret`: each ask answers a map of realm character to
 * the accounts the relay said share its party, null for one it could not say, or null when the relay did not answer.
 * Null without a URL or a key. A relay that does not answer is said once until it answers again.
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
      /** @type {Map<string, Set<string>|null>} */
      const kin = new Map();
      for (const k of a.kin)
        if (Array.isArray(k) && typeof k[0] === 'string') kin.set(k[0], Array.isArray(k[1]) ? new Set(k[1].filter((s) => typeof s === 'string')) : null);
      return kin;
    } catch (e) {
      if (!said) log(`kin: the relay did not say the seats' parties (${e?.message ?? e}), so no seat mentors or learns from one`);
      said = true;
      return null;
    }
  };
}
