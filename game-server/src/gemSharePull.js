// @ts-check
// The share of the enemies' gems, for the judge's threads (src/net/enemyGemShare.js): a pile, a search or a camp one of
// them rolls holds gems as often as a room's. The main thread reads it from the account service at start and then every
// GEM_SHARE_PULL_MS, on a timer of its own, and posts each read to every thread (actPool.js post). A read that fails
// leaves the threads the last share they were told.
import { tablesAskFromEnv } from './gatherTablesAsk.js';

/** How often the share is read: a change an Admin makes reaches the judge within this. */
const GEM_SHARE_PULL_MS = 5 * 60_000;

/**
 * Reads the share by `ask` (gatherTablesAsk.js) and hands it to `post`. `pull()` reads now, `close()` stops the timer.
 * @param {{ ask: () => Promise<{ ok: boolean, data?: any }>, post: (share: unknown) => void, pullMs?: number }} options
 */
export function createGemSharePull({ ask, post, pullMs = GEM_SHARE_PULL_MS }) {
  let closed = false;
  const pull = async () => {
    const { ok, data } = await ask();
    if (ok && !closed) post(data.gems?.enemyShare);
  };
  void pull();
  const timer = globalThis.setInterval(() => void pull(), pullMs);
  timer.unref();
  return {
    pull,
    close() {
      closed = true;
      globalThis.clearInterval(timer);
    },
  };
}

/** The pull the environment asks for, or null with no key to sign its reads.
 *  @param {Record<string, string|undefined>} env
 *  @param {{ url: string, post: (share: unknown) => void, log?: (line: string) => void }} options */
export async function gemSharePullFromEnv(env, { url, post, log }) {
  const ask = await tablesAskFromEnv(env, { url, log });
  return ask && createGemSharePull({ ask, post });
}
