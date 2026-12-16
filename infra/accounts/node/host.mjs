#!/usr/bin/env node
// One process of the account service under plain Node: the service's own code, given the database, the saved objects,
// the sign-in line, the relay and a metrics sink, behind a web server. The supervisor (serve.mjs) starts as many as
// it is told and speaks to each over its channel; run alone, a process keeps its own sign-in line and fires nothing.
import { createServer } from 'node:http';
import { mkdirSync } from 'node:fs';
import { Readable } from 'node:stream';

import worker from '../../../server-account/src/index.js';
import { admitAsk, admitLine, ADMIT_RATE, ADMIT_BURST } from '../../../server-account/src/admit.js';
import { isMain } from '../../../tools/lib/isMain.mjs';
import { grantKeyOf } from '../../../server-account/src/gsGrants.js';
import { gsGrantAudienceOf } from '../../../src/net/gsGrantLaw.js';
import { openGsStore, GS_STORE_SIG_HEADER } from '../../../src/net/gsStoreLaw.js';
import { FORWARDED_PROTO_HEADER } from '../layout.mjs';
import { openDatabase } from './database.mjs';
import { storeDoor, STORE_PATHS } from './storeDoor.mjs';
import { objectFolder } from './objects.mjs';
import { serviceVars, settingsOf } from './settings.mjs';

/** A connection Caddy keeps idle is held longer than Caddy holds it, so Caddy never writes to one this side closed. */
const KEEP_ALIVE_MS = 125_000;
/** How long a stopping process waits for what its answers left running, ms. */
const DRAIN_MS = 5_000;
/** Wall-time buckets for the sink, ms: each bucket is twice the one before. */
const BUCKETS = 24;

/** A positive number a var may set, else the default. @param {unknown} v @param {number} d */
const numberOr = (v, d) => (Number(v) > 0 ? Number(v) : d);

/** The sign-in line kept in this process: `ask(key)` answers as the line does. @param {Record<string, string>} vars */
export function ownLine(vars) {
  const line = admitLine();
  const rate = numberOr(vars.ADMIT_RATE, ADMIT_RATE);
  const burst = numberOr(vars.ADMIT_BURST, ADMIT_BURST);
  return async (/** @type {string} */ key) => admitAsk(line, key, Date.now(), rate, burst);
}

/** The sign-in line as the service reaches one: a namespace whose one object answers `ask`. */
function lineBinding(/** @type {(key: string) => Promise<any>} */ ask) {
  const stub = {
    async fetch(/** @type {unknown} */ _url, /** @type {any} */ init) {
      const said = await ask(String(JSON.parse(String(init?.body ?? '{}'))?.key ?? ''));
      return { json: async () => said };
    },
  };
  return { idFromName: (/** @type {unknown} */ name) => String(name), get: () => stub };
}

/** A server the service reaches by a binding, the relay or the judge: the request as made, sent to its own address.
 *  @param {string} base */
function addressBinding(base) {
  return {
    fetch(/** @type {Request} */ request) {
      const url = new URL(request.url);
      return fetch(new Request(new URL(url.pathname + url.search, base), request));
    },
  };
}

/** Points kept as sums and a wall-time histogram per route and status: enough for a rate, a mean and percentiles. */
export function metricsSink() {
  /** @type {Map<string, any>} */
  let rows = new Map();
  let since = Date.now();
  return {
    writeDataPoint(/** @type {any} */ p) {
      const route = String(p?.blobs?.[0] ?? p?.indexes?.[0] ?? 'other');
      const status = String(p?.blobs?.[2] ?? '');
      const d = p?.doubles ?? [];
      const key = `${route} ${status}`;
      let row = rows.get(key);
      if (!row) {
        row = { route, status, n: 0, wallMs: 0, wallMax: 0, d1Ms: 0, statements: 0, rowsRead: 0, rowsWritten: 0, hist: new Array(BUCKETS).fill(0) };
        rows.set(key, row);
      }
      const wall = Number(d[0]) || 0;
      row.n += 1;
      row.wallMs += wall;
      row.wallMax = Math.max(row.wallMax, wall);
      row.statements += Number(d[2]) || 0;
      row.rowsWritten += Number(d[3]) || 0;
      row.d1Ms += Number(d[4]) || 0;
      row.rowsRead += Number(d[5]) || 0;
      row.hist[Math.min(BUCKETS - 1, wall < 1 ? 0 : Math.floor(Math.log2(wall)) + 1)] += 1;
    },
    /** The rows since the last reset, and optionally start again. @param {boolean} [reset] */
    take(reset) {
      const out = { since, until: Date.now(), rows: [...rows.values()] };
      if (reset) {
        rows = new Map();
        since = Date.now();
      }
      return out;
    },
  };
}

/**
 * The service's env: its vars and secrets, and what Cloudflare bound to it, each made here.
 * @param {ReturnType<typeof settingsOf>} s @param {{ vars?: Record<string, string>, ask?: (key: string) => Promise<any> }} [o]
 */
export function hostEnv(s, { vars = serviceVars(s), ask = ownLine(vars) } = {}) {
  mkdirSync(s.objects, { recursive: true });
  const db = openDatabase(s.database, { sync: s.sync });
  const sink = metricsSink();
  const env = { ...vars, DB: db, SAVES: objectFolder(s.objects), ADMIT: lineBinding(ask), METRICS: sink, ...(s.relay ? { RELAY: addressBinding(s.relay) } : {}), ...(s.judge ? { JUDGE: addressBinding(s.judge) } : {}) };
  // the game server's door to the characters: its requests are signed with the key its grants are, for this realm
  const subtle = globalThis.crypto.subtle;
  const allowed = async (/** @type {Uint8Array} */ body, /** @type {Request} */ request) =>
    (await openGsStore(body, request.headers.get(GS_STORE_SIG_HEADER), await grantKeyOf(vars, subtle), { subtle, nowMs: Date.now(), audience: gsGrantAudienceOf(vars) })).ok === true;
  const store = { raw: db.raw, objects: s.objects, allowed, writes: vars.STORE_WRITES === 'on' };
  return { env, db, sink, store };
}

/**
 * The address a request came in at, with the browser's scheme: Caddy asks this process over plain http and names the
 * scheme in X-Forwarded-Proto, as it does for the workerd workers (layout.mjs). Anything but `https` there is http.
 * @param {import('node:http').IncomingMessage} req
 */
function requestUrlOf(req) {
  const scheme = req.headers[FORWARDED_PROTO_HEADER.toLowerCase()] === 'https' ? 'https' : 'http';
  return `${scheme}://${req.headers.host || 'accounts'}${req.url}`;
}

/** One request answered: by the store's door where the path is its own, else by the service. `later` holds what an answer leaves running. */
async function answer(/** @type {import('node:http').IncomingMessage} */ req, /** @type {import('node:http').ServerResponse} */ res, /** @type {any} */ env, /** @type {any} */ later, /** @type {any} */ store = null) {
  const method = req.method ?? 'GET';
  const headers = new Headers();
  for (let i = 0; i < req.rawHeaders.length; i += 2) headers.append(req.rawHeaders[i], req.rawHeaders[i + 1]);
  const bodied = method !== 'GET' && method !== 'HEAD';
  /** @type {any} */
  const init = bodied ? { method, headers, body: Readable.toWeb(req), duplex: 'half' } : { method, headers };
  const request = new Request(requestUrlOf(req), init);
  const own = store && STORE_PATHS.has(String(req.url).split('?')[0]) ? await storeDoor(store, request) : null;
  const response = own ?? (await worker.fetch(request, env, later));
  const bytes = response.body ? Buffer.from(await response.arrayBuffer()) : Buffer.alloc(0);
  const out = [];
  for (const [k, v] of response.headers) if (k !== 'content-length' && k !== 'transfer-encoding') out.push(k, v);
  out.push('content-length', String(bytes.byteLength));
  res.writeHead(response.status, out);
  res.end(method === 'HEAD' ? undefined : bytes);
}

/**
 * The service listening at `port` (0 picks one). Answers the port, `cron` to fire a schedule here, `metrics`, and
 * `stop`, which lets the requests in hand finish.
 * @param {{ env: any, db: { close(): void }, sink: ReturnType<typeof metricsSink>, store?: any }} made
 * @param {{ port: number, bind?: string }} at
 */
export async function listen({ env, db, sink, store = null }, { port, bind = '127.0.0.1' }) {
  /** @type {Set<Promise<unknown>>} */
  const running = new Set();
  const later = {
    waitUntil(/** @type {unknown} */ p) {
      const t = Promise.resolve(p)
        .catch((e) => console.error(`[accounts] after an answer: ${e?.stack ?? e}`))
        .finally(() => running.delete(t));
      running.add(t);
    },
    passThroughOnException() {},
  };
  const server = createServer((req, res) => {
    answer(req, res, env, later, store).catch((e) => {
      console.error(`[accounts] ${req.method} ${req.url}: ${e?.stack ?? e}`);
      if (!res.headersSent) res.writeHead(500, { 'content-type': 'application/json' });
      res.end('{"error":"server"}');
    });
  });
  server.keepAliveTimeout = KEEP_ALIVE_MS;
  server.headersTimeout = KEEP_ALIVE_MS + 5_000;
  await new Promise((done, fail) => {
    server.once('error', fail);
    server.listen(port, bind, () => done(undefined));
  });
  return {
    port: /** @type {import('node:net').AddressInfo} */ (server.address()).port,
    /** @param {string} cron @param {number} [scheduledTime] */
    cron: (cron, scheduledTime = Date.now()) => worker.scheduled({ cron, scheduledTime, noRetry() {} }, env),
    metrics: (/** @type {boolean} */ reset) => sink.take(reset),
    async stop() {
      await new Promise((done) => {
        server.close(() => done(undefined));
        server.closeIdleConnections();
      });
      await Promise.race([Promise.allSettled([...running]), new Promise((r) => setTimeout(r, DRAIN_MS).unref())]);
      db.close();
    },
  };
}

/** This process under the supervisor: it listens, says so, and answers the supervisor's asks until told to stop. */
async function main() {
  const s = settingsOf();
  const port = Number(process.env.ACCOUNT_PORT);
  if (!(port > 0)) throw new Error('ACCOUNT_PORT: the port this process listens at');
  const vars = serviceVars(s);
  /** @type {Map<number, (said: any) => void>} */
  const asked = new Map();
  let asks = 0;
  const viaSupervisor = (/** @type {string} */ key) =>
    new Promise((done) => {
      asked.set(++asks, done);
      process.send?.({ t: 'admit', id: asks, key });
    });
  const host = await listen(hostEnv(s, { vars, ask: process.send ? viaSupervisor : ownLine(vars) }), { port, bind: s.bind });
  let stopping = false;
  const stop = () => {
    if (stopping) return;
    stopping = true;
    host.stop().then(() => process.exit(0));
  };
  process.on('message', (/** @type {any} */ m) => {
    if (m?.t === 'admit') {
      asked.get(m.id)?.(m.said);
      asked.delete(m.id);
    } else if (m?.t === 'cron') {
      const started = Date.now();
      Promise.resolve()
        .then(() => host.cron(m.cron, m.scheduledTime))
        .then(
          (jobs) => process.send?.({ t: 'done', id: m.id, ok: true, ms: Date.now() - started, jobs: Array.isArray(jobs) ? jobs : undefined }),
          (e) => process.send?.({ t: 'done', id: m.id, ok: false, ms: Date.now() - started, error: String(e?.stack ?? e) }),
        );
    } else if (m?.t === 'metrics') {
      process.send?.({ t: 'done', id: m.id, ok: true, take: host.metrics(m.reset === true) });
    } else if (m?.t === 'stop') {
      stop();
    }
  });
  process.on('disconnect', stop);
  // a promise nothing waited on is logged, as Cloudflare's runtime logs one: it must not take the requests in hand down
  process.on('unhandledRejection', (e) => console.error(`[accounts] unhandled: ${/** @type {any} */ (e)?.stack ?? e}`));
  for (const sig of ['SIGTERM', 'SIGINT']) process.on(sig, stop);
  process.send?.({ t: 'up', port: host.port });
  if (!process.send) console.log(`[accounts] one process at ${s.bind}:${host.port}`);
}

if (isMain(import.meta.url)) {
  main().catch((e) => {
    console.error(`[accounts] ${e?.stack ?? e}`);
    process.exit(1);
  });
}
