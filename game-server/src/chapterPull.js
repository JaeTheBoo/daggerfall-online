// The game server's chapter sheet, for its judge. The main thread reads the sheet from the account service at start
// and then every CHAPTER_PULL_MS, on a timer of its own and never on a room's tick, and posts each read to every judge
// thread (actPool.js post). An ask is signed with the grant key (src/net/gsChaptersLaw.js). A read that fails keeps
// the last sheet the threads hold; until a first read lands, the next ask comes after CHAPTER_RETRY_MS instead, and
// the threads answer a priced act `sheet`, which the page asks again. With no grant key there is no read: it says so.
import { sealGsChapters, GS_CHAPTERS_PATH, GS_CHAPTERS_SIG_HEADER } from '../../src/net/gsChaptersLaw.js';
import { gsGrantAudienceOf, GS_GRANT_AUDIENCE_LIVE } from '../../src/net/gsGrantLaw.js';
import { importReceiptKey } from '../../src/net/gate/gateReceipt.js';
import { chapterSheetWire } from '../../src/systems/chapterAct.js';

/** How often the sheet is read: the town reading's own beat. A band moves at a week's Turning, a patron at a Season's. */
export const CHAPTER_PULL_MS = 5 * 60_000;
/** How soon a read is asked again while no read has landed since the start. */
export const CHAPTER_RETRY_MS = 30_000;
/** How long one read waits on the service. */
export const CHAPTER_WAIT_MS = 8000;
/** A failing read is said at most this often. */
const FAIL_SAID_MS = 60 * 60_000;

/**
 * Reads the sheet from the service at `url` with `key` (the grant key's private half) for `audience`, and hands each
 * read to `post` as chapterSheetWire makes it, numbered from 1. Answers `{ pull, close, stats }`: `pull()` reads now
 * (one read at a time; answers whether a sheet was posted), `close()` stops the timer.
 * @param {{ url: string, key: CryptoKey, post: (wire: any) => void, audience?: string, fetch?: typeof globalThis.fetch,
 *   log?: (line: string) => void, nowMs?: () => number, subtle?: SubtleCrypto, pullMs?: number, retryMs?: number,
 *   waitMs?: number, start?: boolean }} options
 */
export function createChapterPull({
  url,
  key,
  post,
  audience = GS_GRANT_AUDIENCE_LIVE,
  fetch = globalThis.fetch,
  log = console.log,
  nowMs = Date.now,
  subtle = globalThis.crypto.subtle,
  pullMs = CHAPTER_PULL_MS,
  retryMs = CHAPTER_RETRY_MS,
  waitMs = CHAPTER_WAIT_MS,
  start = true,
}) {
  let rev = 0;
  let busy = false;
  let closed = false;
  let failed = 0;
  let saidAt = -Infinity;
  /** @type {ReturnType<typeof setTimeout> | null} */
  let timer = null;
  const fail = (/** @type {string} */ why) => {
    failed++;
    if (nowMs() - saidAt < FAIL_SAID_MS) return;
    saidAt = nowMs();
    log(`chapter sheet: the account service gave none (${why}); ${rev ? `the judge keeps revision ${rev}` : 'priced acts wait for one'}`);
  };
  const read = async () => {
    const sealed = await sealGsChapters(key, { subtle, nowMs: nowMs(), audience });
    if (!sealed) return fail('no key');
    const res = await fetch(`${url}${GS_CHAPTERS_PATH}`, {
      method: 'POST',
      headers: { 'content-type': 'application/json', [GS_CHAPTERS_SIG_HEADER]: sealed.sig },
      body: sealed.body,
      signal: globalThis.AbortSignal.timeout(waitMs),
    });
    const out = await res.json().catch(() => null);
    const wire = res.ok || out?.error === 'chapters-closed' ? chapterSheetWire(out, rev + 1) : null;
    if (!wire) return fail(out?.error ?? `status ${res.status}`);
    rev = wire.rev;
    failed = 0;
    post(wire);
    return true;
  };
  const arm = () => {
    if (closed) return;
    timer = setTimeout(tick, rev ? pullMs : retryMs);
    timer.unref?.();
  };
  const pull = async () => {
    if (busy || closed) return false;
    busy = true;
    try {
      return (await read()) === true;
    } catch (e) {
      fail(/** @type {any} */ (e)?.name ?? 'error');
      return false;
    } finally {
      busy = false;
    }
  };
  const tick = () => {
    timer = null;
    pull().finally(arm);
  };
  if (start) tick();
  return {
    pull,
    close() {
      closed = true;
      if (timer) clearTimeout(timer);
      timer = null;
    },
    /** The revision the threads were last posted, and the reads failed since. */
    stats: () => ({ rev, failed }),
  };
}

/**
 * The read the environment asks for: GS_GRANT_KEY signs it for GS_GRANT_AUDIENCE (live when unset), to the service at
 * `url`. Null, said once, with no key or one that is no key.
 * @param {Record<string, string|undefined>} env
 * @param {{ url: string, post: (wire: any) => void, log?: (line: string) => void }} options
 */
export async function chapterPullFromEnv(env, { url, post, log = console.log }) {
  const raw = env.GS_GRANT_KEY ?? '';
  const audience = gsGrantAudienceOf(env);
  const key = raw && audience ? await importReceiptKey(raw, { subtle: globalThis.crypto.subtle }) : null;
  if (!key) {
    log('chapter sheet: off (no GS_GRANT_KEY): the judge holds no sheet, and priced acts are asked again');
    return null;
  }
  return createChapterPull({ url, key, post, audience: /** @type {string} */ (audience), log });
}
