// @ts-check
// The shell's own code from a release: the release's key list is taken first, then its code pack is fetched, checked
// and kept for the next start, when the loader runs it (app/lib/shellStart.cjs).
//
// Each file comes from the release host alone (the fetch handed in), and is size-capped before it is read. A pack must
// be the one the release's signed statement lists, verify with the keys this copy holds, and be built for this copy's
// fixed part (app/lib/codeStore.cjs check). A key list must be signed by an installed key marked `signsKeyLists`.
'use strict';

const {
  CODE_PACK_RELEASE_FILE,
  KEY_LIST_RELEASE_FILE,
  CODE_PACK_MAX_BYTES,
  KEY_LIST_MAX_BYTES,
} = require('./codePack.cjs');
const { trustedKeysOf } = require('./signingKeys.cjs');
const { checkSignedBytes } = require('./releaseSignature.cjs');
const { releaseAssetUrl } = require('./downloads.cjs');

/** How long one download of a pack or a key list may take. */
const CODE_FETCH_TIMEOUT_MS = 30000;

/**
 * The links to a release's code pack and key list, as the release lists them, or null for each it does not carry.
 * @param {any} release GitHub's answer for one release
 * @returns {{ code: string | null, keyList: string | null }}
 */
function codeAssetsOf(release) {
  return {
    code: releaseAssetUrl(release, CODE_PACK_RELEASE_FILE),
    keyList: releaseAssetUrl(release, KEY_LIST_RELEASE_FILE),
  };
}

/**
 * The bytes at `url`, or a throw when the answer is not OK or runs past `maxBytes`.
 * @param {(url: string, init?: object) => Promise<any>} fetch
 * @param {string} url
 * @param {number} maxBytes
 * @param {number} timeoutMs
 * @returns {Promise<Buffer>}
 */
async function fetchCapped(fetch, url, maxBytes, timeoutMs) {
  const answer = await fetch(url, {
    headers: { 'User-Agent': 'daggerfall-js-app' },
    signal: AbortSignal.timeout(timeoutMs),
  });
  if (!answer.ok) throw new Error(`HTTP ${answer.status}`);
  const declared = Number(answer.headers?.get?.('content-length'));
  if (declared > maxBytes) throw new Error(`${declared} bytes, more than ${maxBytes}`);
  const bytes = Buffer.from(await answer.arrayBuffer());
  if (bytes.length > maxBytes) throw new Error(`${bytes.length} bytes, more than ${maxBytes}`);
  return bytes;
}

/**
 * The code channel over this copy's code store.
 * @param {{ store: ReturnType<typeof import('./codeStore.cjs').openCodeStore>,
 *   fetch: (url: string, init?: object) => Promise<any>, installedVersion: string, fixed: string | null,
 *   installedKeyList: ReadonlyArray<{ name: string, publicKey: string, signsKeyLists?: boolean }>,
 *   timeoutMs?: number }} channel `fixed` is the installed copy's fixed part from its code seed, or null when it has
 *   none; `fetch` reaches only the release host's downloads
 */
function createCodeChannel({ store, fetch, installedVersion, fixed, installedKeyList, timeoutMs = CODE_FETCH_TIMEOUT_MS }) {
  /** The key lists already taken this run, by link, so a check does not fetch one again. */
  const takenKeyLists = new Set();

  /** The keys packs are checked with now, or null when the held list does not verify. */
  const currentKeyList = () => store.keyListFor(installedKeyList)?.keyList ?? null;

  /** @returns {{ installedVersion: string, fixed: string, keys: ReturnType<typeof trustedKeysOf> }} */
  function installed() {
    const keyList = currentKeyList();
    if (!fixed) throw new Error('this copy has no code seed');
    if (!keyList) throw new Error('the key list this copy holds does not verify');
    return { installedVersion, fixed, keys: trustedKeysOf(keyList) };
  }

  return {
    /** Can this copy take a code pack at all? Only one whose installer wrote a code seed. */
    carries: () => fixed !== null,

    /** The keys releases and packs are checked with: a signed key list's when this copy took one, else the
     *  installed keys. */
    keyList: () => currentKeyList() ?? installedKeyList,

    /**
     * The release's key list at `url`, taken when it is newer than the one this copy holds.
     * @param {string} url
     * @returns {Promise<boolean>} whether the keys changed
     */
    async takeKeyList(url) {
      if (takenKeyLists.has(url)) return false;
      const before = store.state().keySerial;
      const bytes = await fetchCapped(fetch, url, KEY_LIST_MAX_BYTES, timeoutMs);
      const serial = store.acceptKeyList(bytes, installedKeyList);
      takenKeyLists.add(url);
      return serial !== before;
    },

    /**
     * The release's code pack at `url`, fetched and checked, not yet kept: its bytes must be the ones the release's
     * statement lists, and the pack must pass the store's checks.
     * @param {string} url
     * @param {ReturnType<typeof import('./releaseSignature.cjs').readReleaseStatement>} statement
     */
    async fetchPack(url, statement) {
      const checks = installed();
      const bytes = await fetchCapped(fetch, url, CODE_PACK_MAX_BYTES, timeoutMs);
      checkSignedBytes(statement, CODE_PACK_RELEASE_FILE, bytes);
      return { pack: store.check(bytes, checks), bytes };
    },

    /**
     * A fetched pack kept for the next start, checked once more as it is written.
     * @param {Buffer} bytes
     * @returns {string} the version kept
     */
    keep: (bytes) => store.stage(bytes, installed()),
  };
}

module.exports = { CODE_FETCH_TIMEOUT_MS, codeAssetsOf, createCodeChannel };
