#!/usr/bin/env node
// The account service under plain Node, across the machine's cores: ACCOUNT_PROCS processes of host.mjs over the one
// database file, each at its own port for Caddy to balance. This supervisor is in no request's path. It brings the
// database up to date first, keeps the one sign-in line, fires the schedules, and restarts a process that dies.
//   node infra/accounts/node/serve.mjs              run until SIGTERM or SIGINT
//   node infra/accounts/node/serve.mjs fire CRON    fire one schedule now
//   node infra/accounts/node/serve.mjs metrics      every process's metrics, summed by route (--reset)
import { fork } from 'node:child_process';
import { randomBytes } from 'node:crypto';
import { createServer } from 'node:http';
import { chmodSync, mkdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { clearInterval, setInterval } from 'node:timers';
import { fileURLToPath } from 'node:url';

import { CRON_MINUTE, CRON_HOUR } from '../../../server-account/src/cron.js';
import { characterTables } from '../../../game-server/src/store/characterStore.js';
import { isMain } from '../../../tools/lib/isMain.mjs';
import { cronFires } from '../layout.mjs';
import { ctl, jobsLine, mergeMetrics, quantileMs, readRunInfo, RESTART_MS, RESTART_MAX_MS, CRON_TIMEOUT_MS } from '../run.mjs';
import { applyMigrations, openFile } from './database.mjs';
import { ownLine } from './host.mjs';
import { serviceVars, settingsOf } from './settings.mjs';

const HOST = fileURLToPath(new URL('./host.mjs', import.meta.url));
const CRONS = Object.freeze([CRON_MINUTE, CRON_HOUR]);
const KEY_HEADER = 'x-dfo-ctl';
/** A process that ran this long starts its next wait from the shortest again, ms. */
const RESTART_RESET_MS = 60_000;
/** How long a process has to listen after it starts, and to leave after it is told to, ms. */
const READY_MS = 60_000;
const LEAVE_MS = 10_000;
/** How often the log is synced into the file, ms: the most a power cut can lose (database.mjs SYNC_MODES). */
export const SYNC_EVERY_MS = 1_000;

const log = (/** @type {string} */ line) => process.stdout.write(`[accounts] ${line}\n`);

/**
 * The database brought up to date: every migration the ledger does not name, then the character tables. It runs
 * before any process opens the file. Answers the migrations applied. @param {ReturnType<typeof settingsOf>} s
 */
export function prepare(s) {
  mkdirSync(s.data, { recursive: true });
  mkdirSync(s.objects, { recursive: true });
  const raw = openFile(s.database, { sync: s.sync });
  try {
    const applied = applyMigrations(raw, s.migrations);
    characterTables(raw);
    return applied;
  } finally {
    raw.close();
  }
}

/** One host process kept running: started again after it dies, after a wait that doubles. */
class Kept {
  /** @param {string} name @param {number} port @param {NodeJS.ProcessEnv} env @param {(key: string) => Promise<any>} line */
  constructor(name, port, env, line) {
    this.name = name;
    this.port = port;
    this.env = env;
    this.line = line;
    this.child = null;
    this.up = false;
    this.stopping = false;
    this.wait = RESTART_MS;
    /** @type {Map<number, (said: any) => void>} */
    this.asked = new Map();
    this.asks = 0;
  }

  start() {
    const startedAt = Date.now();
    const child = fork(HOST, [], { env: { ...this.env, ACCOUNT_PORT: String(this.port) } });
    this.child = child;
    child.on('message', (/** @type {any} */ m) => {
      if (m?.t === 'up') this.up = true;
      else if (m?.t === 'admit') this.line(String(m.key)).then((said) => child.connected && child.send({ t: 'admit', id: m.id, said }));
      else if (m?.t === 'done') {
        this.asked.get(m.id)?.(m);
        this.asked.delete(m.id);
      }
    });
    child.once('exit', (code, signal) => {
      this.up = false;
      this.child = null;
      for (const done of this.asked.values()) done({ ok: false, error: 'the process left' });
      this.asked.clear();
      if (this.stopping) return;
      if (Date.now() - startedAt > RESTART_RESET_MS) this.wait = RESTART_MS;
      log(`${this.name} left (${signal ?? code}); again in ${this.wait} ms`);
      setTimeout(() => this.stopping || this.start(), this.wait);
      this.wait = Math.min(RESTART_MAX_MS, this.wait * 2);
    });
  }

  /** Asks the process and waits for its answer. @param {Record<string, unknown>} m @param {number} ms */
  ask(m, ms) {
    return new Promise((done) => {
      const child = this.child;
      if (!child?.connected) return done({ ok: false, error: 'the process is down' });
      const id = ++this.asks;
      const late = setTimeout(() => this.asked.delete(id) && done({ ok: false, error: `no answer in ${ms} ms` }), ms);
      this.asked.set(id, (said) => {
        clearTimeout(late);
        done(said);
      });
      child.send({ ...m, id });
    });
  }

  stop() {
    this.stopping = true;
    const child = this.child;
    if (!child) return Promise.resolve();
    return new Promise((done) => {
      const hard = setTimeout(() => child.kill('SIGKILL'), LEAVE_MS);
      child.once('exit', () => {
        clearTimeout(hard);
        done(undefined);
      });
      if (child.connected) child.send({ t: 'stop' });
      else child.kill('SIGTERM');
    });
  }
}

/** One schedule fired on the first process that is up. @param {Kept[]} hosts @param {string} cron @param {number} scheduledTime */
async function fireOn(hosts, cron, scheduledTime) {
  const host = hosts.find((h) => h.up);
  if (!host) return { on: 'none', ok: false, error: 'no process is up' };
  const said = /** @type {any} */ (await host.ask({ t: 'cron', cron, scheduledTime }, CRON_TIMEOUT_MS));
  return { on: host.name, ...said, error: said.error?.split('\n')[0] };
}

const firedLine = (/** @type {string} */ cron, /** @type {any} */ r) => `cron "${cron}" on ${r.on}: ${r.ok ? 'ok' : `failed ${r.error ?? ''}`} ${r.ms ?? ''} ms${jobsLine(r.jobs)}`;

/** Each schedule fires on one process each minute it is due; one still running when it is due again is skipped. */
function startCrons(/** @type {Kept[]} */ hosts) {
  const running = new Set();
  /** @type {NodeJS.Timeout|undefined} */
  let timer;
  const next = () => {
    const now = Date.now();
    const minute = Math.floor(now / 60_000) * 60_000 + 60_000;
    timer = setTimeout(() => {
      for (const cron of CRONS) {
        if (!cronFires(cron, new Date(minute))) continue;
        if (running.has(cron)) {
          log(`cron "${cron}" still running; this minute skipped`);
          continue;
        }
        running.add(cron);
        fireOn(hosts, cron, minute)
          .then((r) => log(firedLine(cron, r)))
          .finally(() => running.delete(cron));
      }
      next();
    }, minute - now + 50);
  };
  next();
  return () => clearTimeout(timer);
}

/** The supervisor's own door, for `fire` and `metrics`: this machine alone, and the run's key. */
function controlDoor(/** @type {Kept[]} */ hosts, /** @type {string} */ key) {
  return createServer(async (req, res) => {
    const send = (/** @type {number} */ status, /** @type {unknown} */ body) => {
      res.writeHead(status, { 'content-type': 'application/json' });
      res.end(JSON.stringify(body));
    };
    if (req.headers[KEY_HEADER] !== key) return send(403, { error: 'key' });
    const url = new URL(req.url ?? '/', 'http://ctl');
    if (url.pathname === '/metrics') {
      const takes = await Promise.all(hosts.map((h) => h.ask({ t: 'metrics', reset: url.searchParams.get('reset') === '1' }, 10_000)));
      return send(200, { rows: mergeMetrics(takes.map((/** @type {any} */ t) => t?.take)) });
    }
    if (url.pathname === '/cron' && req.method === 'POST') {
      let text = '';
      for await (const chunk of req) text += chunk;
      const cron = String(JSON.parse(text || '{}')?.cron ?? '');
      if (!CRONS.includes(cron)) return send(400, { error: 'cron' });
      const r = await fireOn(hosts, cron, Math.floor(Date.now() / 60_000) * 60_000);
      return send(r.ok ? 200 : 500, r);
    }
    return send(404, { error: 'route' });
  });
}

/** Runs the service. Answers `stop` and the processes. @param {ReturnType<typeof settingsOf>} [s] */
export async function serve(s = settingsOf()) {
  const applied = prepare(s);
  if (applied.length) log(`migrations applied: ${applied.length} (${applied[0]} to ${applied.at(-1)})`);
  const line = ownLine(serviceVars(s));
  // each process reads its settings as this one did, whatever this one was handed
  const env = { ...process.env, ACCOUNT_DATA: s.data, ACCOUNT_CONFIG: s.config, ACCOUNT_ENV_FILE: s.envFile ?? '', ACCOUNT_BIND: s.bind, ACCOUNTS_RELAY_URL: s.relay ?? '', ACCOUNT_DB_SYNC: s.sync };
  const hosts = Array.from({ length: s.procs }, (_, i) => new Kept(`p${i + 1}`, s.portBase + i + 1, env, line));
  for (const h of hosts) h.start();
  const until = Date.now() + READY_MS;
  while (!hosts.every((h) => h.up)) {
    if (Date.now() > until) {
      await Promise.all(hosts.map((h) => h.stop()));
      throw new Error(`the processes did not listen within ${READY_MS} ms`);
    }
    await new Promise((r) => setTimeout(r, 50));
  }
  const key = randomBytes(32).toString('hex');
  mkdirSync(s.run, { recursive: true });
  writeFileSync(join(s.run, 'procs.json'), JSON.stringify({ layout: 'node', workers: hosts.map((h) => ({ name: h.name, port: h.port })), ctl: s.ctlPort, crons: CRONS }, null, 2));
  writeFileSync(join(s.run, 'ctl.key'), key, { mode: 0o600 });
  chmodSync(join(s.run, 'ctl.key'), 0o600);
  const door = controlDoor(hosts, key);
  await new Promise((done, fail) => {
    door.once('error', fail);
    door.listen(s.ctlPort, '127.0.0.1', () => done(undefined));
  });
  log(`up: ${s.procs} process${s.procs > 1 ? 'es' : ''} at ${s.bind}:${s.portBase + 1}${s.procs > 1 ? `-${s.portBase + s.procs}` : ''}, database ${s.database}`);
  const stopCrons = s.crons ? startCrons(hosts) : () => {};
  // this handle only checkpoints: it never waits on a reader or a writer, and a second later it tries again
  const keeper = openFile(s.database, { sync: s.sync });
  const syncing = setInterval(() => {
    try {
      keeper.exec('PRAGMA wal_checkpoint(PASSIVE)');
    } catch (e) {
      log(`checkpoint: ${/** @type {any} */ (e)?.message ?? e}`);
    }
  }, SYNC_EVERY_MS);
  const stop = async () => {
    stopCrons();
    clearInterval(syncing);
    door.close();
    await Promise.all(hosts.map((h) => h.stop()));
    // the last handle on the file folds the log into it, so a stopped service leaves one whole file
    try {
      keeper.exec('PRAGMA wal_checkpoint(TRUNCATE)');
    } finally {
      keeper.close();
    }
  };
  return { stop, hosts, key, fire: (/** @type {string} */ cron) => fireOn(hosts, cron, Math.floor(Date.now() / 60_000) * 60_000) };
}

async function main() {
  const [cmd, arg] = process.argv.slice(2);
  const s = settingsOf();
  if (cmd === 'fire' || cmd === 'metrics') {
    const info = readRunInfo(s.run);
    if (cmd === 'fire') {
      const r = await ctl(info.ctl, info.key, '/cron', { method: 'POST', body: JSON.stringify({ cron: arg }) }, CRON_TIMEOUT_MS);
      console.log(r.body?.on ? firedLine(arg, r.body) : `cron "${arg}": refused ${r.status} ${r.body?.error ?? ''}`);
      process.exitCode = r.status === 200 ? 0 : 1;
      return;
    }
    const r = await ctl(info.ctl, info.key, `/metrics${process.argv.includes('--reset') ? '?reset=1' : ''}`);
    for (const row of r.body?.rows ?? []) {
      console.log(`${row.route.padEnd(28)} ${row.status.padEnd(4)} n=${String(row.n).padStart(7)} wall=${(row.wallMs / row.n).toFixed(1)}ms p95<=${quantileMs(row, 0.95)}ms db=${(row.d1Ms / row.n).toFixed(1)}ms stmts=${(row.statements / row.n).toFixed(1)}`);
    }
    return;
  }
  if (cmd) throw new Error(`unknown command ${cmd}`);
  const { stop } = await serve(s);
  for (const sig of ['SIGTERM', 'SIGINT']) {
    process.once(sig, () => {
      log(`${sig}: stopping`);
      stop().then(() => process.exit(0));
    });
  }
}

if (isMain(import.meta.url)) {
  main().catch((e) => {
    console.error(`[accounts] ${e?.stack ?? e}`);
    process.exit(1);
  });
}
