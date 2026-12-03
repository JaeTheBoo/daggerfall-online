#!/usr/bin/env node
// The account service's hot routes, measured under each way the box can run it, on a fresh copy of one migrated
// database each time:
//
//   node infra/accounts/bench.mjs --layouts solo,store1,store4 --users 400 --conc 64
//   node infra/accounts/bench.mjs --layouts dev,solo --conc 1 --users 40     what one request costs, alone
//   node infra/accounts/bench.mjs --target http://127.0.0.1:8787 --users 200  a service already running
//
// `dev` is `wrangler dev` as the beta ran it, `solo` is production workerd in one process, `storeN` is the store and N
// worker processes, `nodeN` is N processes of plain Node over one database file (infra/accounts/node; --sync says how
// its commits reach the disk). Each phase reports its rate and the caller's latency, the service's own wall and D1 wait per
// route (the metrics sink), and each process's CPU: worker CPU is the Worker's JavaScript, store CPU is SQLite and
// miniflare's D1 and R2 objects. The sign-in line is opened wide for the bench, so it measures capacity, not the line.
import { execFileSync, spawn } from 'node:child_process';
import { cpSync, existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { ACCEPTED } from '../../src/net/legalLaw.js';
import { ctl, mergeMetrics, quantileMs, serve, settingsOf, toolsOf } from './run.mjs';
import { serve as serveNode } from './node/serve.mjs';
import { settingsOf as nodeSettingsOf } from './node/settings.mjs';

/** A save's blob as the bench writes it: a mid-sized save, bytes. */
export const SAVE_BYTES = 192 * 1024;

/**
 * A caller of the account service, as one player's tab: its own address, and each request to the next base in turn,
 * so one player's calls cross every process. Answers `{ status, ms, json }`.
 * @param {string[]} bases @param {string} ip
 */
export function caller(bases, ip) {
  let turn = Math.floor(Math.random() * bases.length);
  return async (/** @type {string} */ method, /** @type {string} */ path, /** @type {{ secret?: string, body?: any, raw?: Uint8Array }} */ o = {}) => {
    const base = bases[turn++ % bases.length];
    const headers = { 'cf-connecting-ip': ip, ...(o.secret ? { authorization: `Bearer ${o.secret}` } : {}), ...(o.body !== undefined ? { 'content-type': 'application/json' } : {}) };
    const started = performance.now();
    const res = await fetch(`${base}${path}`, { method, headers, body: o.raw ?? (o.body === undefined ? undefined : JSON.stringify(o.body)) });
    const text = await res.text();
    const ms = performance.now() - started;
    let json = null;
    try {
      json = JSON.parse(text);
    } catch {
      json = null;
    }
    return { status: res.status, ms, json, bytes: text.length };
  };
}

/** The requests a player's tab makes, each one call. @param {ReturnType<typeof caller>} call */
export const flows = {
  guest: (call) => call('POST', '/v1/auth/guest', { body: { label: 'bench', ...ACCEPTED } }),
  token: (call, secret) => call('POST', '/v1/auth/token', { secret, body: {} }),
  heartbeat: (call, secret, registered) => call('POST', '/v1/heartbeat', { secret, body: { beat: true, board: 1, ...(registered ? { mail: true, post: true } : {}) } }),
  register: (call, secret, handle, password) => call('POST', '/v1/auth/register', { secret, body: { handle, password, ...ACCEPTED } }),
  login: (call, handle, password) => call('POST', '/v1/auth/login', { body: { handle, password, label: 'bench' } }),
  saveCard: (call, secret, char, name) => call('PUT', `/v1/saves/${char}/${encodeURIComponent(name)}`, { secret, body: { characterName: 'Bench', gameTime: 1, realTime: 1, dfuVersion: 'bench', saveVersion: 1 } }),
  saveData: (call, secret, char, name, bytes) => call('PUT', `/v1/saves/${char}/${encodeURIComponent(name)}/data`, { secret, raw: bytes }),
  saveRead: (call, secret, char, name) => call('GET', `/v1/saves/${char}/${encodeURIComponent(name)}/data`, { secret }),
  account: (call, secret) => call('GET', '/v1/account', { secret }),
  realm: (call, secret) => call('GET', '/v1/realm', { secret }),
};

/** Runs `jobs` with at most `conc` in flight; answers each job's result in order. */
async function pool(/** @type {(() => Promise<any>)[]} */ jobs, /** @type {number} */ conc) {
  const out = new Array(jobs.length);
  let next = 0;
  await Promise.all(
    Array.from({ length: Math.min(conc, jobs.length) }, async () => {
      while (next < jobs.length) {
        const i = next++;
        out[i] = await jobs[i]().catch((e) => ({ status: 0, ms: 0, error: String(e?.message ?? e) }));
      }
    }),
  );
  return out;
}

/** CPU seconds each pid has used: /proc on Linux, the process table elsewhere. @param {number[]} pids */
export function cpuOf(pids) {
  /** @type {Record<number, number>} */
  const out = {};
  if (!pids.length) return out;
  if (process.platform === 'linux') {
    const hz = 100;
    for (const pid of pids) {
      try {
        const f = readFileSync(`/proc/${pid}/stat`, 'utf8').split(') ')[1].split(' ');
        out[pid] = (Number(f[11]) + Number(f[12])) / hz;
      } catch {
        out[pid] = NaN;
      }
    }
    return out;
  }
  const ps = execFileSync('powershell', ['-NoProfile', '-Command', `Get-Process -Id ${pids.join(',')} | ForEach-Object { "$($_.Id) $($_.CPU)" }`], { encoding: 'utf8' });
  for (const line of ps.trim().split(/\r?\n/)) {
    const [pid, cpu] = line.trim().split(/\s+/);
    out[Number(pid)] = Number(cpu);
  }
  return out;
}

/** A config the bench runs: the service's own, with absolute paths and the sign-in line opened wide. */
function benchConfig(/** @type {string} */ source, /** @type {string} */ dir) {
  const root = resolve(source, '..').replaceAll('\\', '/');
  let toml = readFileSync(source, 'utf8');
  toml = toml.replace(/^main = "(.*)"$/m, (_, p) => `main = "${root}/${p}"`);
  toml = toml.replace(/^migrations_dir = "(.*)"$/m, (_, p) => `migrations_dir = "${root}/${p}"`);
  toml = toml.replace(/^\[vars\]$/m, '[vars]\nADMIT_RATE = "1000000"\nADMIT_BURST = "1000000"');
  const out = join(dir, 'wrangler.bench.toml');
  writeFileSync(out, toml);
  return out;
}

/** A migrated database to copy for each run, made once. */
function template(/** @type {string} */ dir, /** @type {string} */ config, /** @type {string} */ serverDir) {
  if (existsSync(join(dir, 'v3', 'd1'))) return dir;
  const tools = toolsOf(serverDir);
  execFileSync(process.execPath, [tools.wrangler, 'd1', 'migrations', 'apply', 'DB', '--local', '--persist-to', dir, '--config', config], {
    env: { ...process.env, WRANGLER_SEND_METRICS: 'false', CI: '1' },
    stdio: ['ignore', 'ignore', 'inherit'],
  });
  return dir;
}

/** One layout up on a fresh database: its bases, its pids by role, and a stop. */
async function bring(/** @type {string} */ layout, /** @type {any} */ o) {
  const state = join(o.work, `s-${layout}`);
  rmSync(state, { recursive: true, force: true });
  if (layout.startsWith('node')) {
    const s = nodeSettingsOf({ ...process.env, ACCOUNT_PROCS: layout.slice('node'.length), ACCOUNT_DATA: state, ACCOUNT_CONFIG: o.config, ACCOUNT_ENV_FILE: o.envFile, ACCOUNT_PORT_BASE: String(o.portBase), ACCOUNT_CTL_PORT: String(o.ctlBase), ACCOUNT_CRONS: 'off', ACCOUNT_DB_SYNC: o.sync });
    const run = await serveNode(s);
    return {
      bases: run.hosts.map((h) => `http://127.0.0.1:${h.port}`),
      pids: () => ({ worker: run.hosts.map((h) => h.child?.pid).filter(Boolean), store: [] }),
      metrics: async (reset = true) => mergeMetrics((await Promise.all(run.hosts.map((h) => h.ask({ t: 'metrics', reset }, 10_000)))).map((/** @type {any} */ r) => r?.take)),
      stop: run.stop,
    };
  }
  cpSync(o.template, state, { recursive: true });
  if (layout === 'dev') {
    const tools = toolsOf(o.server);
    const port = o.portBase + 1;
    const args = [tools.wrangler, 'dev', '--config', o.config, '--local', '--persist-to', state, '--port', String(port), '--ip', '127.0.0.1', '--inspector-port', String(o.portBase + 99), '--env-file', o.envFile, '--show-interactive-dev-session=false'];
    const child = spawn(process.execPath, args, { env: { ...process.env, WRANGLER_SEND_METRICS: 'false', CI: '1' }, stdio: ['ignore', 'ignore', 'inherit'] });
    const base = `http://127.0.0.1:${port}`;
    for (let i = 0; i < 600; i++) {
      if (await fetch(`${base}/v1/health`).then((r) => r.ok).catch(() => false)) break;
      await new Promise((r) => setTimeout(r, 200));
    }
    const pids = () => ({ worker: devPids(child.pid), store: [] });
    return { bases: [base], pids, metrics: null, stop: () => killTree(child) };
  }
  const procs = layout === 'solo' ? 1 : Number(layout.slice('store'.length));
  const s = settingsOf({
    ...process.env,
    ACCOUNT_PROCS: String(procs),
    ACCOUNT_LAYOUT: layout === 'solo' ? 'solo' : 'store',
    ACCOUNT_CONFIG: o.config,
    ACCOUNT_STATE: state,
    ACCOUNT_RUN_DIR: join(o.work, `r-${layout}`),
    ACCOUNT_ENV_FILE: o.envFile,
    ACCOUNT_PORT_BASE: String(o.portBase),
    ACCOUNT_CTL_BASE: String(o.ctlBase),
    ACCOUNT_STORE_PORT: String(o.storePort),
    ACCOUNT_CRONS: 'off',
  });
  const run = await serve(s);
  const store = run.kept.find((k) => k.name === 'store');
  return {
    bases: run.workers.map((w) => `http://127.0.0.1:${w.port}`),
    pids: () => ({ worker: run.workers.map((w) => w.child?.pid).filter(Boolean), store: store?.child ? [store.child.pid] : [] }),
    metrics: async (reset = true) =>
      mergeMetrics(await Promise.all(run.workers.map((w) => ctl(w.ctlPort, run.key, `/metrics${reset ? '?reset=1' : ''}`).then((r) => r.body)))),
    stop: run.stop,
  };
}

/** wrangler dev's workerd, the process that runs the Worker: a workerd anywhere below `parent`. */
function devPids(/** @type {number|undefined} */ parent) {
  const rows =
    process.platform === 'win32'
      ? execFileSync('powershell', ['-NoProfile', '-Command', 'Get-CimInstance Win32_Process | ForEach-Object { "$($_.ProcessId) $($_.ParentProcessId) $($_.Name)" }'], { encoding: 'utf8' })
      : execFileSync('ps', ['-eo', 'pid=,ppid=,comm='], { encoding: 'utf8' });
  const table = rows
    .trim()
    .split(/\r?\n/)
    .map((l) => l.trim().split(/\s+/));
  const below = new Set([String(parent)]);
  let grew = true;
  while (grew) {
    grew = false;
    for (const [pid, ppid] of table) {
      if (below.has(ppid) && !below.has(pid)) {
        below.add(pid);
        grew = true;
      }
    }
  }
  return table.filter(([pid, , name]) => below.has(pid) && /^workerd/.test(name ?? '')).map(([pid]) => Number(pid));
}

function killTree(/** @type {any} */ child) {
  if (process.platform === 'win32') execFileSync('taskkill', ['/pid', String(child.pid), '/T', '/F'], { stdio: 'ignore' });
  else child.kill('SIGTERM');
  return new Promise((r) => setTimeout(r, 1_000));
}

/** One phase: its jobs run, its numbers read. */
async function phase(/** @type {string} */ name, /** @type {any} */ up, /** @type {(() => Promise<any>)[]} */ jobs, /** @type {number} */ conc) {
  const pids = up.pids();
  const all = [...pids.worker, ...pids.store];
  if (up.metrics) await up.metrics(true);
  const before = cpuOf(all);
  const started = performance.now();
  const results = (await pool(jobs, conc)).flat();
  const seconds = (performance.now() - started) / 1000;
  const after = cpuOf(all);
  const cpu = (/** @type {number[]} */ ps) => ps.reduce((sum, p) => sum + (after[p] - before[p]), 0);
  const ms = results.map((r) => r.ms).sort((a, b) => a - b);
  const pick = (/** @type {number} */ q) => ms[Math.min(ms.length - 1, Math.floor(q * ms.length))] ?? 0;
  // a phase that mixes kinds of request reports each kind's latency apart
  const kinds = {};
  for (const kind of new Set(results.map((r) => r.kind).filter(Boolean))) {
    const k = results.filter((r) => r.kind === kind).map((r) => r.ms).sort((a, b) => a - b);
    kinds[kind] = { n: k.length, p50: k[Math.floor(0.5 * k.length)], p95: k[Math.min(k.length - 1, Math.floor(0.95 * k.length))] };
  }
  const statuses = {};
  for (const r of results) statuses[r.status] = (statuses[r.status] ?? 0) + 1;
  const server = up.metrics ? await up.metrics(true) : [];
  return {
    phase: name,
    n: results.length,
    seconds,
    rate: results.length / seconds,
    p50: pick(0.5),
    p95: pick(0.95),
    statuses,
    kinds,
    workerCpuMs: (cpu(pids.worker) * 1000) / results.length,
    storeCpuMs: (cpu(pids.store) * 1000) / results.length,
    workerCpuShare: cpu(pids.worker) / seconds,
    storeCpuShare: cpu(pids.store) / seconds,
    server: server.map((r) => ({ route: r.route, status: r.status, n: r.n, wall: r.wallMs / r.n, d1: r.d1Ms / r.n, statements: r.statements / r.n, p95: quantileMs(r, 0.95) })),
  };
}

/** Every phase, in a player's order: a guest, its token, its beats; a name, a sign-in, a save and its read; the reads. */
async function runPhases(/** @type {any} */ up, /** @type {any} */ o) {
  const tag = Math.random().toString(36).slice(2, 7);
  const users = Array.from({ length: o.users }, (_, i) => ({ i, call: caller(up.bases, `10.${(i >> 16) & 255}.${(i >> 8) & 255}.${i & 255}`) }));
  const named = users.slice(0, Math.max(1, Math.floor(o.users * o.registered)));
  const blob = new Uint8Array(SAVE_BYTES).map((_, i) => (i * 31) & 255);
  const out = [];
  out.push(await phase('guest', up, users.map((u) => async () => {
    const r = await flows.guest(u.call);
    u.secret = r.json?.secret;
    return r;
  }), o.conc));
  out.push(await phase('token', up, users.map((u) => () => flows.token(u.call, u.secret)), o.conc));
  out.push(await phase('register', up, named.map((u) => async () => {
    u.handle = `B${tag}${u.i}`;
    u.password = `bench-password-${u.i}`;
    return flows.register(u.call, u.secret, u.handle, u.password);
  }), o.conc));
  out.push(await phase('login', up, named.map((u) => () => flows.login(u.call, u.handle, u.password)), o.conc));
  // heartbeats while players sign in: what a sign-in's hashing costs everyone else
  const kind = (/** @type {string} */ k) => (/** @type {any} */ r) => ({ ...r, kind: k });
  const beat = (/** @type {any} */ u) => () => flows.heartbeat(u.call, u.secret, named.includes(u)).then(kind('heartbeat'));
  const signIn = (/** @type {any} */ u) => () => flows.login(u.call, u.handle, u.password).then(kind('login'));
  out.push(await phase('mixed', up, users.flatMap((u, i) => [beat(u), beat(u), ...(i < named.length ? [signIn(u)] : [])]), o.conc));
  out.push(await phase('heartbeat', up, users.flatMap((u) => Array.from({ length: o.beats }, () => () => flows.heartbeat(u.call, u.secret, named.includes(u)))), o.conc));
  out.push(await phase('save', up, named.map((u) => async () => [await flows.saveCard(u.call, u.secret, `char${u.i}`, 'Bench save'), await flows.saveData(u.call, u.secret, `char${u.i}`, 'Bench save', blob)]), o.conc));
  out.push(await phase('save-read', up, named.map((u) => async () => {
    const r = await flows.saveRead(u.call, u.secret, `char${u.i}`, 'Bench save');
    return { ...r, status: r.status === 200 && r.bytes > 0 ? 200 : r.status };
  }), o.conc));
  out.push(await phase('reads', up, users.flatMap((u) => [() => flows.account(u.call, u.secret), () => flows.realm(u.call, u.secret)]), o.conc));
  return out;
}

function report(/** @type {string} */ layout, /** @type {any[]} */ phases) {
  console.log(`\n## ${layout}`);
  console.log('| phase | n | req/s | p50 ms | p95 ms | worker CPU ms/req | store CPU ms/req | worker cores | store cores | statuses |');
  console.log('|---|---|---|---|---|---|---|---|---|---|');
  for (const p of phases) {
    for (const [k, v] of Object.entries(p.kinds ?? {})) console.log(`| ${p.phase}: ${k} | ${v.n} | | ${v.p50.toFixed(1)} | ${v.p95.toFixed(1)} | | | | | |`);
    console.log(`| ${p.phase} | ${p.n} | ${p.rate.toFixed(0)} | ${p.p50.toFixed(1)} | ${p.p95.toFixed(1)} | ${p.workerCpuMs.toFixed(2)} | ${p.storeCpuMs.toFixed(2)} | ${p.workerCpuShare.toFixed(2)} | ${p.storeCpuShare.toFixed(2)} | ${JSON.stringify(p.statuses)} |`);
  }
  const rows = phases.flatMap((p) => p.server.map((r) => ({ ...r, phase: p.phase })));
  if (!rows.length) return;
  console.log('\n| phase | route | status | n | wall ms | D1 wait ms | statements | p95 <= ms |');
  console.log('|---|---|---|---|---|---|---|---|');
  for (const r of rows) console.log(`| ${r.phase} | ${r.route} | ${r.status} | ${r.n} | ${r.wall.toFixed(2)} | ${r.d1.toFixed(2)} | ${r.statements.toFixed(1)} | ${r.p95} |`);
}

function argsOf(/** @type {string[]} */ argv) {
  const o = { layouts: 'solo,store1,store2', users: 200, conc: 32, beats: 3, registered: 0.25, target: '', json: '', work: '', portBase: 8600, ctlBase: 8700, storePort: 8570, envFile: '', sync: 'normal' };
  for (let i = 0; i < argv.length; i += 2) {
    const k = argv[i].replace(/^--/, '');
    if (!(k in o)) throw new Error(`unknown option --${k}`);
    o[k] = typeof o[k] === 'number' ? Number(argv[i + 1]) : argv[i + 1];
  }
  return o;
}

async function main() {
  const o = argsOf(process.argv.slice(2));
  if (o.target) {
    const up = { bases: o.target.split(','), pids: () => ({ worker: [], store: [] }), metrics: null };
    report(o.target, await runPhases(up, o));
    return;
  }
  const s = settingsOf();
  o.work = resolve(o.work || join(s.state, 'b'));
  o.server = s.server;
  if (!o.envFile) throw new Error('--envFile: the secrets file the service signs with');
  o.envFile = resolve(o.envFile);
  mkdirSync(o.work, { recursive: true });
  o.config = benchConfig(s.config, o.work);
  if (o.layouts.split(',').some((l) => !l.startsWith('node'))) o.template = template(join(o.work, 't'), o.config, o.server);
  const all = {};
  for (const layout of o.layouts.split(',')) {
    const up = await bring(layout, o);
    try {
      all[layout] = await runPhases(up, o);
      report(layout, all[layout]);
    } finally {
      await up.stop();
    }
  }
  if (o.json) writeFileSync(o.json, JSON.stringify({ options: { ...o }, results: all }, null, 2));
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  main().catch((e) => {
    console.error(e?.stack ?? e);
    process.exit(1);
  });
}

