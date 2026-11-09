// @ts-check
// The home's way to the game server's judge (src/net/realm/actKinds.js). A page's act, and the home's own boot of a
// record at a checkout, are run there on the save the home holds: the judge answers the server fields the rule set,
// and the home keeps only the ones the act may change. A relay with no judge refuses every act and boots nothing.
import { ACT_FRAME_MAX, ACTS_PER_MINUTE, ACT_MARK_RE, JUDGE_WAIT_MS, JUDGE_KEY_HEADER, JUDGE_PATH, actValid, actSetOf } from '../../src/net/realm/actKinds.js';

/** Whether the relay can reach a judge: its binding (or address) and its key. @param {any} env */
export const judgeOn = (env) =>
  typeof env?.GS_JUDGE_KEY === 'string' &&
  env.GS_JUDGE_KEY.length > 0 &&
  (typeof env?.JUDGE?.fetch === 'function' || (typeof env?.GS_JUDGE_URL === 'string' && env.GS_JUDGE_URL.length > 0));

/** The longest refusal the home passes on from the judge, in characters. */
const WHY_MAX = 200;

/**
 * The judge's answer for act `k` on the save `text`: `{ ok: true, set }`, the set checked against the act, or
 * `{ ok: false, why }`. The body is built around the save's text, so a large save is not escaped a second time.
 * @param {any} env @param {string} id @param {string} k @param {unknown} a @param {string} text
 * @returns {Promise<{ ok: true, set: Record<string, unknown> } | { ok: false, why: string }>}
 */
export async function askJudge(env, id, k, a, text) {
  if (!judgeOn(env)) return { ok: false, why: 'judge' };
  const body = `{"id":${JSON.stringify(id)},"k":${JSON.stringify(k)},"a":${JSON.stringify(a ?? {})},"save":${text}}`;
  const init = {
    method: 'POST',
    headers: { 'content-type': 'application/json', [JUDGE_KEY_HEADER]: String(env.GS_JUDGE_KEY) },
    body,
    signal: AbortSignal.timeout(JUDGE_WAIT_MS),
  };
  try {
    const svc = env.JUDGE;
    const res =
      typeof svc?.fetch === 'function'
        ? await svc.fetch(new Request(`https://judge${JUDGE_PATH}`, init))
        : await fetch(`${env.GS_JUDGE_URL}${JUDGE_PATH}`, init);
    const out = await res.json().catch(() => null);
    if (!out || typeof out !== 'object') return { ok: false, why: 'judge' };
    if (out.ok !== true) return { ok: false, why: typeof out.why === 'string' && out.why ? out.why.slice(0, WHY_MAX) : 'judge' };
    const set = actSetOf(k, out.set);
    return set ? { ok: true, set } : { ok: false, why: 'judge' };
  } catch {
    return { ok: false, why: 'judge' };
  }
}

/** A page's act frame the home takes: short, numbered, a known act with arguments of the right shape, and the page's
 *  mark when it carries one. @param {string} raw @param {any} m */
export const actFrameOk = (raw, m) =>
  raw.length <= ACT_FRAME_MAX && Number.isSafeInteger(m?.n) && (m.m === undefined || (typeof m.m === 'string' && ACT_MARK_RE.test(m.m))) && actValid(m);

/** One home's acts in the last minute: whether one more may run now. */
export class ActGate {
  constructor(max = ACTS_PER_MINUTE, windowMs = 60_000) {
    this.max = max;
    this.windowMs = windowMs;
    /** @type {number[]} */
    this.times = [];
  }
  /** Takes one act's room at `now`, or answers false when the minute holds `max` already. */
  take(now = Date.now()) {
    while (this.times.length && this.times[0] <= now - this.windowMs) this.times.shift();
    if (this.times.length >= this.max) return false;
    this.times.push(now);
    return true;
  }
}
