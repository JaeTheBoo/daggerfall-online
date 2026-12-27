// @ts-check
// Where a room's bodies and piles lie, as the game server reads it for their loot (src/systems/loot/foeParts.js
// LootWhere), and the gathering tables in force: a container's herbs are that ground's, by the tables in force when
// its terms were minted. A dungeon's is the ground above it; a body in a cell of open country lies on its own pixel.
// A thread reads the tables from the account service (src/net/gsGatherTablesLaw.js) and keeps them as a page keeps
// them (src/net/regionalBook.js). Before a read lands, and with no grant key, the code's own tables stand.
import { createRegionalBook } from '../../src/net/regionalBook.js';
import { REGIONAL_DEFAULTS } from '../../src/net/regionalNodes.js';
import { dungeonWhere } from '../../src/scenes/dungeonIdentity.js';
import { mapPixelOfWire, worldPixelOk, CHAT_REGION_COUNT } from '../../src/net/wire.js';
import { STEP_UNITS_PER_M } from '../../src/net/realm/stepLaw.js';
import { inBay } from '../../src/world/tamriel/tamrielFrame.js';
import { sealGsGatherTables, GS_GATHER_TABLES_PATH, GS_GATHER_TABLES_SIG_HEADER } from '../../src/net/gsGatherTablesLaw.js';
import { gsGrantAudienceOf, GS_GRANT_AUDIENCE_LIVE } from '../../src/net/gsGrantLaw.js';
import { importReceiptKey } from '../../src/net/gate/gateReceipt.js';
import { pastTheBayMaps } from './madeDungeons.js';
import { tamrielInstalled } from './serverTamriel.js';

/** How long one read waits on the service. */
export const TABLES_WAIT_MS = 8000;
/** A failing read is said at most this often. */
const FAIL_SAID_MS = 60 * 60_000;

/** This thread's reader of the tables, or null: the code's own stand. @type {{ tablesAt: (startMs: number) => any } | null} */
let tablesRead = null;

/** Sets this thread's reader of the tables (createTablesRead), or none. @param {{ tablesAt: (startMs: number) => any } | null} read */
export function setLootTables(read) {
  tablesRead = read;
}

/** The tables in force at `startMs`, as this thread holds them. @param {number} startMs */
export const lootTablesAt = (startMs) => (tablesRead ? tablesRead.tablesAt(startMs) : REGIONAL_DEFAULTS);

/** A whole region index, else null. @param {unknown} region */
const regionOk = (region) => (Number.isInteger(region) && /** @type {number} */ (region) >= 0 && /** @type {number} */ (region) < CHAT_REGION_COUNT ? /** @type {number} */ (region) : null);

/**
 * The climate and region of map pixel (x, y) off `maps`, composed as the continent's past the Bay, or null where the
 * thread cannot read it: no maps, a pixel off the world, or one past the Bay before the continent is installed.
 * @param {any} maps @param {number} x @param {number} y @returns {{ climate: number, region: number | null } | null}
 */
export function pixelGround(maps, x, y) {
  if (!maps || !worldPixelOk(x) || !worldPixelOk(y)) return null;
  const continent = tamrielInstalled();
  if (!continent && !inBay(x, y)) return null;
  const view = continent ? pastTheBayMaps(maps) : maps;
  return { climate: view.getClimateIndex(x, y), region: regionOk(view.getRegionIndexAt(x, y)) };
}

/**
 * Where a room's container lies: a dungeon's ground above it, as its page names it (scenes/dungeonIdentity.js), an
 * abyss's pit read off the level's `groundMaps`, or the pixel under `pos` in a cell of open country, in the world's
 * metres. Null where it cannot be read.
 * @param {any} level the room's level (levels.js) @param {ArrayLike<number> | null} pos
 * @returns {{ climate: number, region: number | null } | null}
 */
export function containerGround(level, pos) {
  if (level?.field) {
    if (!pos) return null;
    const [x, y] = mapPixelOfWire(pos[0] * STEP_UNITS_PER_M, pos[2] * STEP_UNITS_PER_M);
    return pixelGround(level.maps, x, y);
  }
  const where = dungeonWhere(level?.location, (x, y) => pixelGround(level.groundMaps, x, y));
  return where && Number.isInteger(where.climate) ? { climate: /** @type {number} */ (where.climate), region: regionOk(where.region) } : null;
}

/**
 * The reader of the service at `url`, its asks signed with `key` (the grant key's private half) for `audience`: a
 * regional book (src/net/regionalBook.js) that asks again as a page's does.
 * @param {{ url: string, key: CryptoKey, audience?: string, fetch?: typeof globalThis.fetch, log?: (line: string) => void,
 *   nowMs?: () => number, subtle?: SubtleCrypto, waitMs?: number }} options
 */
export function createTablesRead({
  url,
  key,
  audience = GS_GRANT_AUDIENCE_LIVE,
  fetch = globalThis.fetch,
  log = console.log,
  nowMs = Date.now,
  subtle = globalThis.crypto.subtle,
  waitMs = TABLES_WAIT_MS,
}) {
  let saidAt = -Infinity;
  const fail = (/** @type {string} */ why) => {
    if (nowMs() - saidAt >= FAIL_SAID_MS) {
      saidAt = nowMs();
      log(`gathering tables: the account service gave none (${why}); the loot draws by the tables it last read`);
    }
    return { ok: false };
  };
  const ask = async () => {
    const sealed = await sealGsGatherTables(key, { subtle, nowMs: nowMs(), audience });
    if (!sealed) return fail('no key');
    try {
      const res = await fetch(`${url}${GS_GATHER_TABLES_PATH}`, {
        method: 'POST',
        headers: { 'content-type': 'application/json', [GS_GATHER_TABLES_SIG_HEADER]: sealed.sig },
        body: sealed.body,
        signal: globalThis.AbortSignal.timeout(waitMs),
      });
      const data = await res.json().catch(() => null);
      return res.ok && Number.isSafeInteger(data?.until) ? { ok: true, data } : fail(data?.error ?? `status ${res.status}`);
    } catch (e) {
      return fail(/** @type {any} */ (e)?.name ?? 'error');
    }
  };
  return createRegionalBook({ ask, now: nowMs });
}

/**
 * The reader the environment asks for: GS_GRANT_KEY signs for GS_GRANT_AUDIENCE (live when unset), to the service at
 * `url`. Null, said once, with no key or one that is no key.
 * @param {Record<string, string|undefined>} env @param {{ url: string, log?: (line: string) => void }} options
 */
export async function lootTablesFromEnv(env, { url, log = console.log }) {
  const raw = env.GS_GRANT_KEY ?? '';
  const audience = gsGrantAudienceOf(env);
  const key = raw && audience ? await importReceiptKey(raw, { subtle: globalThis.crypto.subtle }) : null;
  if (!key) {
    log("gathering tables: off (no GS_GRANT_KEY): a body's herb and a pile's draw by the code's own tables");
    return null;
  }
  return createTablesRead({ url, key, audience: /** @type {string} */ (audience), log });
}
