// Reads live's D1 database on Cloudflare through its HTTP API with a D1 Read token, and carries each value's SQLite
// type across the API's JSON. The copy, the settle step and the load share the names and rules here.
import { setDefaultResultOrder } from 'node:dns';
import { setDefaultAutoSelectFamily } from 'node:net';

/** Cloudflare's account that holds live: the same one `server-account/wrangler.toml` deploys to. */
export const LIVE_ACCOUNT = 'a27adccb38c8e8b82fa32e5736274a94';
/** Live's account database. */
export const LIVE_DATABASE_NAME = 'daggerfall-accounts';
/** The first part of every key in live's save bucket. A column value that starts with one names an object. */
export const SAVE_KEY_PREFIXES = ['realm/', 'saves/', 'guild-logo/', 'poi/'];

const DATABASE_API = `https://api.cloudflare.com/client/v4/accounts/${LIVE_ACCOUNT}/d1/database`;
const MOST_RETRIES = 8;
const REQUEST_TIMEOUT_MILLISECONDS = 60_000;

/** Waits the given time. */
export const sleep = (milliseconds) => new Promise((resolve) => setTimeout(resolve, milliseconds));

/** Writes one line to the log, after the time. */
export const logLine = (...parts) => console.log(new Date().toISOString(), ...parts);

/** Whether a value is shaped like one of the save bucket's keys. */
export function looksLikeSaveKey(value) {
  return typeof value === 'string' && SAVE_KEY_PREFIXES.some((prefix) => value.startsWith(prefix));
}

/** An SQL identifier in double quotes, safe for any table or column name. */
export function quoteIdentifier(name) {
  return `"${name.replaceAll('"', '""')}"`;
}

/** Whether a table or index belongs to the game, not to SQLite or to Cloudflare's own bookkeeping. */
export function isGameObject(name) {
  return !name.startsWith('_cf_') && !name.startsWith('sqlite_');
}

/**
 * Sends every request over IPv4. A D1 token can be held to the box's IPv4 address, and a box that also has IPv6
 * would otherwise reach Cloudflare over that and be refused.
 */
export function preferIpv4() {
  setDefaultResultOrder('ipv4first');
  setDefaultAutoSelectFamily(false);
}

/** The address Cloudflare sees this box come from, for the log. */
export async function egressAddress() {
  const trace = await (await fetch('https://api.cloudflare.com/cdn-cgi/trace')).text();
  return /^ip=(.*)$/m.exec(trace)?.[1] ?? 'unknown';
}

/**
 * The select expression that carries one column's value and its type through JSON. A real comes back as a number.
 * Everything else comes back as SQLite's own literal for it, which `decodeCell` reads.
 */
export function typedColumn(column) {
  const quoted = quoteIdentifier(column);
  return `CASE typeof(${quoted}) WHEN 'real' THEN ${quoted} ELSE quote(${quoted}) END`;
}

/** Turns one value `typedColumn` selected back into what SQLite held: null, BigInt, number, string or Buffer. */
export function decodeCell(cell) {
  if (typeof cell === 'number') return cell;
  if (cell === 'NULL') return null;
  if (cell.startsWith("'")) return cell.slice(1, -1).replaceAll("''", "'");
  if (cell.startsWith("X'")) return Buffer.from(cell.slice(2, -1), 'hex');
  return BigInt(cell);
}

/**
 * Opens live's database for reading. Resolves to `rawRows(sql, parameters)`, which answers one statement's rows as
 * arrays in column order. A rate limit, a server error or a dropped connection is asked again, waiting longer each
 * time; any other refusal throws.
 * @param {string} token a D1 Read token for the account
 * @returns {Promise<(sql: string, parameters?: unknown[]) => Promise<unknown[][]>>}
 */
export async function openLiveDatabase(token) {
  async function callDatabaseApi(path, body) {
    for (let attempt = 0; ; attempt += 1) {
      const backoff = 2_000 * 2 ** Math.min(attempt, 5);
      let response;
      let text;
      try {
        response = await fetch(`${DATABASE_API}${path}`, {
          method: body ? 'POST' : 'GET',
          headers: { authorization: `Bearer ${token}`, 'content-type': 'application/json' },
          body: body ? JSON.stringify(body) : undefined,
          signal: AbortSignal.timeout(REQUEST_TIMEOUT_MILLISECONDS),
        });
        text = await response.text();
      } catch (e) {
        if (attempt >= MOST_RETRIES) throw e;
        await sleep(backoff);
        continue;
      }
      if (response.status === 429 || response.status >= 500) {
        if (attempt >= MOST_RETRIES) throw new Error(`${response.status} ${text.slice(0, 300)}`);
        await sleep(backoff);
        continue;
      }
      const answer = JSON.parse(text);
      if (!answer.success) throw new Error(`${response.status} ${JSON.stringify(answer.errors).slice(0, 500)}`);
      return answer.result;
    }
  }

  const databases = await callDatabaseApi(`?name=${encodeURIComponent(LIVE_DATABASE_NAME)}&per_page=100`);
  const databaseId = databases.find((database) => database.name === LIVE_DATABASE_NAME)?.uuid;
  if (!databaseId) throw new Error(`no database named ${LIVE_DATABASE_NAME}`);
  return async function rawRows(sql, parameters = []) {
    const result = await callDatabaseApi(`/${databaseId}/raw`, { sql, params: parameters });
    return result[0].results.rows;
  };
}
