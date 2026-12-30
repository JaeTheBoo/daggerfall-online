// @ts-check
// What the Jewelcrafting switches say, for the judge's threads: the share of the enemies' gems, whether gear and tools
// may roll the newer affixes and imprint gems be made and set, and which special gems do nothing. So a pile, a stock or a reforge one of them rolls
// follows an Admin as a room's does. The main thread reads it from the account service at start and then every
// GEM_WORD_PULL_MS, on a timer of its own, and posts each read to every thread (actPool.js post). A read that fails
// leaves the threads the last word they were told.
import { setEnemyGemShare } from '../../src/net/enemyGemShare.js';
import { setImprintGemSwitch } from '../../src/net/imprintGemSwitch.js';
import { setNewAffixBook } from '../../src/net/newAffixSwitch.js';
import { setSpecialGemWord } from '../../src/net/specialGemSwitch.js';
import { tablesAskFromEnv } from './gatherTablesAsk.js';

/** How often the word is read: a change an Admin makes reaches the judge within this. */
const GEM_WORD_PULL_MS = 5 * 60_000;

/**
 * Holds the word on this thread, where the rules read it. A switch an older service does not say stays as it is with no
 * word at all.
 * @param {any} gems the service's `gems` (server-account/src/gatherTables.js gsGatherTables)
 */
export function holdGemWord(gems) {
  setEnemyGemShare(gems?.enemyShare);
  setNewAffixBook({
    newAffixesOpen: () => gems?.newAffixes !== false,
    toolAffixesOpen: () => gems?.toolAffixes === true,
  });
  setImprintGemSwitch(() => gems?.imprintGems !== false);
  setSpecialGemWord(gems);
}

/**
 * Reads the word by `ask` (gatherTablesAsk.js) and hands it to `post`. `pull()` reads now, `close()` stops the timer.
 * @param {{ ask: () => Promise<{ ok: boolean, data?: any }>, post: (gems: unknown) => void, pullMs?: number }} options
 */
export function createGemWordPull({ ask, post, pullMs = GEM_WORD_PULL_MS }) {
  let closed = false;
  const pull = async () => {
    const { ok, data } = await ask();
    if (ok && !closed) post(data.gems);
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
 *  @param {{ url: string, post: (gems: unknown) => void, log?: (line: string) => void }} options */
export async function gemWordPullFromEnv(env, { url, post, log }) {
  const ask = await tablesAskFromEnv(env, { url, log });
  return ask && createGemWordPull({ ask, post });
}
