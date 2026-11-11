// @ts-check
// The PDA's share of the service's clocks. Each minute: the Terminal kept, each module's own minute (news into the
// outbox, polls closed, revenants back), the mail's news, and then the outbox sent. Each hour: each module's sweep and
// the outbox's. A module's failure is logged and the next runs, so one broken part never stops the rest.
import { pdaModules } from './pdaRouter.js';
import { ensureTerminal } from './pdaTerminal.js';
import { sendNotices, sweepNotices, NOTICES_A_MINUTE } from './pdaNotices.js';
import { mailNotices } from './pdaMail.js';

/** @typedef {{ db: any, nowS: number, rand: (b: Uint8Array) => void, budget?: () => boolean, subtle?: SubtleCrypto }} ClockCtx */

const fetchOf = (/** @type {any} */ ctx) => ctx.fetchFn ?? ((u, i) => globalThis.fetch(u, i));

/** One step, its failure logged. */
async function step(/** @type {string} */ name, /** @type {() => Promise<number>} */ fn) {
  try {
    return Number(await fn()) || 0;
  } catch (e) {
    console.error(`[pda] ${name} failed:`, /** @type {any} */ (e)?.stack ?? e);
    return 0;
  }
}

/** The minute. @param {ClockCtx & { fetchFn?: any }} ctx @param {any} env */
export async function pdaMinute(ctx, env) {
  const fetchFn = fetchOf(ctx);
  const c = { ...ctx, subtle: ctx.subtle ?? globalThis.crypto.subtle };
  let n = 0;
  n += await step('terminal', () => ensureTerminal(c, env, fetchFn));
  n += await step('mail', () => mailNotices(c));
  for (const m of pdaModules()) {
    const minute = /** @type {any} */ (m).minute;
    if (typeof minute === 'function') n += await step(m.key, () => minute(c, env, fetchFn));
  }
  n += await step('send', () => sendNotices(c, env, fetchFn, NOTICES_A_MINUTE));
  return n;
}

/** The hour. @param {ClockCtx} ctx @param {any} env */
export async function pdaHour(ctx, env) {
  let n = await step('notices', () => sweepNotices(ctx));
  for (const m of pdaModules()) {
    const hour = /** @type {any} */ (m).hour;
    if (typeof hour === 'function') n += await step(`${m.key} sweep`, () => hour(ctx, env));
  }
  return n;
}
