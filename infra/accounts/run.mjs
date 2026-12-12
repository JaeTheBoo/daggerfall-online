#!/usr/bin/env node
// The account service across the box's cores: one store process that owns the database, the saves and the Durable
// Objects, and ACCOUNT_PROCS worker processes that run the Worker, all production `workerd serve`.
//
//   node infra/accounts/run.mjs              bundle, write the configs, run and watch every process, fire the crons
//   node infra/accounts/run.mjs fire CRON    fire one cron now, on one worker process
//   node infra/accounts/run.mjs metrics      every worker's metrics since the last read, summed by route (--reset)
//
// Settings come from the environment (settingsOf); secrets come from ACCOUNT_ENV_FILE and reach the worker processes
// alone. The supervisor is in no request's path: Caddy balances the worker ports.
import { spawn, execFileSync } from 'node:child_process';
import { randomBytes } from 'node:crypto';
import { existsSync, mkdirSync, readFileSync, writeFileSync, chmodSync } from 'node:fs';
import { createRequire } from 'node:module';
import { connect } from 'node:net';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { cronFires, hostPort, parseEnvFile, planOf, soloConfig, storeConfig, storePorts, workerConfig, CTL_BASE, CTL_KEY_VAR, PORT_BASE, RELAY_URL, STORE_PORT } from './layout.mjs';

const HERE = dirname(fileURLToPath(import.meta.url));
export const APP = resolve(HERE, '..', '..');

/** A crashed process waits this long before it runs again, doubling to the cap; a run this long resets it. */
export const RESTART_MS = 1_000;
export const RESTART_MAX_MS = 30_000;
const RESTART_RESET_MS = 60_000;
/** How long a process has to answer after it starts. */
const READY_MS = 60_000;
/** How long one cron may run before the supervisor stops waiting for it. */
export const CRON_TIMEOUT_MS = 600_000;
/** The environment names a workerd process keeps from the supervisor's; everything else it gets is named. */
const PASS_ENV = ['PATH', 'SYSTEMROOT', 'SystemRoot', 'WINDIR', 'TEMP', 'TMP', 'HOME', 'LANG', 'TZ'];

/**
 * The settings, from the environment. Every path resolves against the app's root. The names: ACCOUNT_PROCS,
 * ACCOUNT_LAYOUT (store or solo), ACCOUNT_CONFIG, ACCOUNT_STATE, ACCOUNT_RUN_DIR, ACCOUNT_ENV_FILE, ACCOUNT_PORT_BASE,
 * ACCOUNT_CTL_BASE, ACCOUNT_STORE_PORT, ACCOUNTS_RELAY_URL, ACCOUNT_CRONS (off), ACCOUNT_MIGRATE (on), ACCOUNT_SERVER_DIR,
 * ACCOUNT_SETTINGS_DOOR_URL (the box's settings door, bound as SETTINGS_DOOR; none unless named), ACCOUNT_JUDGE_URL
 * (the game server's judge, bound as JUDGE; none unless named).
 * @param {NodeJS.ProcessEnv} [env]
 */
export function settingsOf(env = process.env) {
  const at = (/** @type {string|undefined} */ p, /** @type {string} */ d) => resolve(APP, p || d);
  const state = at(env.ACCOUNT_STATE, '.wrangler/state');
  const procs = Math.trunc(Number(env.ACCOUNT_PROCS || 1));
  if (!(procs >= 1 && procs <= 256)) throw new Error(`ACCOUNT_PROCS=${env.ACCOUNT_PROCS}: 1 to 256`);
  const layout = env.ACCOUNT_LAYOUT || 'store';
  if (layout !== 'store' && layout !== 'solo') throw new Error(`ACCOUNT_LAYOUT=${layout}: store or solo`);
  if (layout === 'solo' && procs !== 1) throw new Error('ACCOUNT_LAYOUT=solo runs one process');
  return {
    procs,
    layout,
    config: at(env.ACCOUNT_CONFIG, 'server-account/wrangler.toml'),
    state,
    run: at(env.ACCOUNT_RUN_DIR, join(state, 'run', 'accounts')),
    envFile: env.ACCOUNT_ENV_FILE ? resolve(APP, env.ACCOUNT_ENV_FILE) : null,
    portBase: Number(env.ACCOUNT_PORT_BASE || PORT_BASE),
    ctlBase: Number(env.ACCOUNT_CTL_BASE || CTL_BASE),
    storePort: Number(env.ACCOUNT_STORE_PORT || STORE_PORT),
    relay: env.ACCOUNTS_RELAY_URL || RELAY_URL,
    crons: env.ACCOUNT_CRONS !== 'off',
    migrate: env.ACCOUNT_MIGRATE === 'on',
    server: at(env.ACCOUNT_SERVER_DIR, 'server'),
    settingsDoor: env.ACCOUNT_SETTINGS_DOOR_URL || null,
    judge: env.ACCOUNT_JUDGE_URL || null,
  };
}

/** The settings door's service, bound as SETTINGS_DOOR (server-account/src/restartSettings.js). */
export const SETTINGS_DOOR_SERVICE = 'dfo-settings-door';

/**
 * The plan with the box's settings door bound as SETTINGS_DOOR when the box names one: the Worker reaches it as it
 * reaches the relay, through a service binding, since its own fetch reaches public addresses alone.
 * @param {ReturnType<typeof planOf>} plan @param {string|null} door
 */
export function withSettingsDoor(plan, door) {
  if (!door) return plan;
  hostPort(door);
  return { ...plan, services: { ...plan.services, SETTINGS_DOOR: SETTINGS_DOOR_SERVICE } };
}

/** The game server's judge, bound as JUDGE (server-account/src/judgeAsk.js). */
export const JUDGE_SERVICE = 'dfo-judge';

/**
 * The plan with the game server's judge bound as JUDGE when the box names it: the account service asks it what
 * ground a harvest's pixel stands on, a region's land and the day's Motherlode sites, and reaches it as it reaches the
 * settings door.
 * @param {ReturnType<typeof planOf>} plan @param {string|null} judge
 */
export function withJudge(plan, judge) {
  if (!judge) return plan;
  hostPort(judge);
  return { ...plan, services: { ...plan.services, JUDGE: JUDGE_SERVICE } };
}

/** Where the pinned wrangler, miniflare and workerd live: server/'s own install. @param {string} serverDir */
export function toolsOf(serverDir) {
  const req = createRequire(join(serverDir, 'package.json'));
  const miniflare = req.resolve('miniflare');
  const workers = join(dirname(miniflare), 'workers');
  return {
    wrangler: join(dirname(req.resolve('wrangler/package.json')), 'bin', 'wrangler.js'),
    wranglerApi: req.resolve('wrangler'),
    miniflare,
    workerd: /** @type {string} */ (req('workerd').default),
    modules: {
      d1: join(workers, 'd1', 'database.worker.js'),
      r2: join(workers, 'r2', 'bucket.worker.js'),
      shared: join(workers, 'shared', 'index.worker.js'),
      zod: join(workers, 'shared', 'zod.worker.js'),
    },
  };
}

/** wrangler's own bundle of the Worker, as `wrangler deploy` would upload it. */
function bundle(/** @type {ReturnType<typeof toolsOf>} */ tools, /** @type {string} */ config, /** @type {string} */ outDir) {
  execFileSync(process.execPath, [tools.wrangler, 'deploy', '--dry-run', '--outdir', outDir, '--config', config], {
    cwd: dirname(config),
    env: { ...process.env, WRANGLER_SEND_METRICS: 'false', CI: '1' },
    stdio: ['ignore', 'ignore', 'inherit'],
  });
  return readFileSync(join(outDir, 'index.js'), 'utf8');
}

/**
 * Applies each D1 binding's pending migrations with wrangler, as `wrangler d1 migrations apply --local` would. It runs
 * before the store starts, so no other process has the database open while its schema changes.
 */
function migrate(/** @type {ReturnType<typeof toolsOf>} */ tools, /** @type {ReturnType<typeof settingsOf>} */ s, /** @type {string[]} */ bindings) {
  for (const binding of bindings) {
    log(`migrations for ${binding}`);
    execFileSync(process.execPath, [tools.wrangler, 'd1', 'migrations', 'apply', binding, '--local', '--persist-to', s.state, '--config', s.config], {
      cwd: dirname(s.config),
      env: { ...process.env, WRANGLER_SEND_METRICS: 'false', CI: '1' },
      stdio: ['ignore', 'ignore', 'inherit'],
    });
  }
}

/** The secrets file: its names and values, or none. */
function secretsOf(/** @type {string|null} */ envFile) {
  if (!envFile) return {};
  const all = parseEnvFile(readFileSync(envFile, 'utf8'));
  return Object.fromEntries(Object.entries(all).filter(([k]) => !k.startsWith('DFO_')));
}

/**
 * Bundle, read the config, and write the store's and the workers' configs into the run directory.
 * @param {ReturnType<typeof settingsOf>} s @param {Record<string, string>} secrets
 */
export async function prepare(s, secrets) {
  const tools = toolsOf(s.server);
  mkdirSync(s.run, { recursive: true });
  const bundled = bundle(tools, s.config, join(s.run, 'bundle'));
  const wrangler = await import(pathToFileURL(tools.wranglerApi).href);
  const config = wrangler.unstable_readConfig({ config: s.config });
  const { workerOptions } = wrangler.unstable_getMiniflareWorkerOptions(config);
  const plan = withJudge(withSettingsDoor(planOf(workerOptions, config, Object.keys(secrets)), s.settingsDoor), s.judge);
  // workerd opens each disk directory and never makes one, as miniflare does before it starts
  const kinds = { d1: plan.d1, r2: plan.r2, do: plan.objects };
  for (const [dir, bound] of Object.entries(kinds)) if (Object.keys(bound).length) mkdirSync(join(s.state, 'v3', dir), { recursive: true });
  if (s.migrate) migrate(tools, s, Object.keys(plan.d1));
  const read = (/** @type {string} */ p) => readFileSync(p, 'utf8');
  const src = {
    entry: read(join(HERE, 'entry.js')),
    storeHop: read(join(HERE, 'storeHop.js')),
    bundle: bundled,
    ...Object.fromEntries(Object.entries(tools.modules).map(([k, p]) => [k, read(p)])),
  };
  // each bound service at its own address: the box's settings door and judge where it names them, else the relay
  const boxAddresses = { [SETTINGS_DOOR_SERVICE]: s.settingsDoor, [JUDGE_SERVICE]: s.judge };
  const services = Object.fromEntries(Object.values(plan.services).map((name) => [name, boxAddresses[name] ?? s.relay]));
  const { serializeConfig } = await import(pathToFileURL(tools.miniflare).href);
  const files = {};
  const write = (/** @type {string} */ name, /** @type {any} */ cfg) => {
    const path = join(s.run, name);
    writeFileSync(path, serializeConfig(cfg));
    files[name] = path;
  };
  if (s.layout === 'solo') {
    write('solo.bin', soloConfig(plan, { state: s.state, services, port: s.portBase + 1, ctl: s.ctlBase + 1 }, src));
  } else {
    write('store.bin', storeConfig(plan, { state: s.state, storePort: s.storePort }, src));
    write('worker.bin', workerConfig(plan, { storePort: s.storePort, services }, src));
  }
  return { plan, tools, files };
}

/** True once something listens at host:port. */
function listening(/** @type {number} */ port, host = '127.0.0.1') {
  return new Promise((done) => {
    const sock = connect({ port, host });
    sock.once('connect', () => {
      sock.destroy();
      done(true);
    });
    sock.once('error', () => done(false));
  });
}

const sleep = (/** @type {number} */ ms) => new Promise((r) => setTimeout(r, ms));

/** Asks one worker's control socket. @param {number} port @param {string} key */
export async function ctl(port, key, path, init = {}, timeoutMs = 10_000) {
  const res = await fetch(`http://127.0.0.1:${port}${path}`, {
    ...init,
    headers: { 'content-type': 'application/json', 'x-dfo-ctl': key, ...(init.headers ?? {}) },
    signal: AbortSignal.timeout(timeoutMs),
  });
  return { status: res.status, body: await res.json().catch(() => null) };
}

/** One workerd process kept running: started again after a crash, after a wait that doubles. */
class Kept {
  constructor(/** @type {string} */ name, /** @type {string} */ bin, /** @type {string[]} */ args, /** @type {Record<string, string>} */ env, /** @type {() => Promise<boolean>} */ ready) {
    Object.assign(this, { name, bin, args, env, ready });
    this.child = null;
    this.wait = RESTART_MS;
    this.stopping = false;
    this.up = false;
    this.starts = 0;
  }

  start() {
    const startedAt = Date.now();
    this.starts += 1;
    this.up = false;
    const child = spawn(this.bin, this.args, { env: this.env, stdio: ['ignore', 'pipe', 'pipe'], windowsHide: true });
    this.child = child;
    for (const stream of [child.stdout, child.stderr]) prefixLines(stream, `[${this.name}] `, stream === child.stderr ? process.stderr : process.stdout);
    child.once('exit', (code, signal) => {
      this.up = false;
      this.child = null;
      if (this.stopping) return;
      if (Date.now() - startedAt > RESTART_RESET_MS) this.wait = RESTART_MS;
      log(`${this.name} exited (${signal ?? code}); again in ${this.wait} ms`);
      setTimeout(() => this.start(), this.wait);
      this.wait = Math.min(RESTART_MAX_MS, this.wait * 2);
    });
    this.whenReady(child);
  }

  async whenReady(/** @type {any} */ child) {
    const until = Date.now() + READY_MS;
    while (this.child === child && Date.now() < until) {
      if (await this.ready().catch(() => false)) {
        this.up = true;
        return;
      }
      await sleep(200);
    }
    if (this.child === child) log(`${this.name} did not answer within ${READY_MS} ms`);
  }

  stop() {
    this.stopping = true;
    const child = this.child;
    if (!child) return Promise.resolve();
    return new Promise((done) => {
      const hard = setTimeout(() => child.kill('SIGKILL'), 5_000);
      child.once('exit', () => {
        clearTimeout(hard);
        done(undefined);
      });
      child.kill('SIGTERM');
    });
  }
}

function prefixLines(/** @type {any} */ stream, /** @type {string} */ prefix, /** @type {any} */ out) {
  let held = '';
  stream.setEncoding('utf8');
  stream.on('data', (/** @type {string} */ chunk) => {
    const lines = (held + chunk).split('\n');
    held = lines.pop() ?? '';
    for (const line of lines) out.write(`${prefix}${line}\n`);
  });
  stream.on('end', () => held && out.write(`${prefix}${held}\n`));
}

const log = (/** @type {string} */ line) => process.stdout.write(`[accounts] ${line}\n`);

/** Each cron the plan names fires on one worker per due minute; a cron still running when it is due again is skipped. */
function startCrons(/** @type {string[]} */ crons, /** @type {Kept[]} */ workers, /** @type {string} */ key) {
  const running = new Set();
  let timer = null;
  const fireDue = (/** @type {number} */ minute) => {
    for (const cron of crons) {
      if (!cronFires(cron, new Date(minute))) continue;
      if (running.has(cron)) {
        log(`cron "${cron}" still running; this minute skipped`);
        continue;
      }
      running.add(cron);
      fireOn(workers, key, cron, minute)
        .then((r) => log(`cron "${cron}" on ${r.on}: ${r.status === 200 ? 'ok' : `failed ${r.status} ${r.error ?? ''}`} ${r.ms ?? ''} ms${jobsLine(r.jobs)}`))
        .finally(() => running.delete(cron));
    }
  };
  const next = () => {
    const now = Date.now();
    const minute = Math.floor(now / 60_000) * 60_000 + 60_000;
    timer = setTimeout(() => {
      fireDue(minute);
      next();
    }, minute - now + 50);
  };
  next();
  return () => clearTimeout(timer);
}

/** Fires one cron on the first worker that is up, in order. */
async function fireOn(/** @type {Kept[]} */ workers, /** @type {string} */ key, /** @type {string} */ cron, /** @type {number} */ scheduledTime) {
  for (const w of workers) {
    if (!w.up) continue;
    try {
      const r = await ctl(w.ctlPort, key, '/cron', { method: 'POST', body: JSON.stringify({ cron, scheduledTime }) }, CRON_TIMEOUT_MS);
      return { on: w.name, status: r.status, ms: r.body?.ms, jobs: r.body?.jobs, error: r.body?.error?.split('\n')[0] };
    } catch (e) {
      return { on: w.name, status: 0, error: String(/** @type {any} */ (e)?.message ?? e) };
    }
  }
  return { on: 'none', status: 0, error: 'no worker is up' };
}

/** A firing's jobs in a few words: how many ran, and the names of any that failed. @param {any[]|undefined} jobs */
export function jobsLine(jobs) {
  if (!Array.isArray(jobs)) return '';
  const failed = jobs.filter((j) => !j?.ok).map((j) => j?.name);
  return ` (${jobs.length} job${jobs.length === 1 ? '' : 's'}${failed.length ? `, failed: ${failed.join(', ')}` : ''})`;
}

/** The run's addresses, for `fire`, `metrics` and the bench. The key file is the owner's alone. */
function writeRunInfo(/** @type {ReturnType<typeof settingsOf>} */ s, /** @type {string} */ key, /** @type {any} */ plan) {
  const workers = Array.from({ length: s.procs }, (_, i) => ({ name: `w${i + 1}`, port: s.portBase + i + 1, ctl: s.ctlBase + i + 1 }));
  writeFileSync(join(s.run, 'procs.json'), JSON.stringify({ layout: s.layout, workers, store: s.layout === 'store' ? storePorts(plan, s.storePort) : null, crons: plan.crons }, null, 2));
  const keyFile = join(s.run, 'ctl.key');
  writeFileSync(keyFile, key, { mode: 0o600 });
  chmodSync(keyFile, 0o600);
}

/** The run directory's addresses and key, as `serve` wrote them. */
export function readRunInfo(/** @type {string} */ run) {
  return { ...JSON.parse(readFileSync(join(run, 'procs.json'), 'utf8')), key: readFileSync(join(run, 'ctl.key'), 'utf8').trim() };
}

/**
 * Each process's environment: a few names from the supervisor's own, and the secrets and control key for the worker
 * processes alone. The store reads no secret, so it is handed none.
 * @param {NodeJS.ProcessEnv} env @param {Record<string, string>} secrets @param {string} key
 */
export function envsOf(env, secrets, key) {
  const base = Object.fromEntries(PASS_ENV.filter((k) => env[k] !== undefined).map((k) => [k, /** @type {string} */ (env[k])]));
  return { store: base, worker: { ...base, ...secrets, [CTL_KEY_VAR]: key } };
}

/** Runs the service until SIGTERM or SIGINT. Answers a stop function. */
export async function serve(s = settingsOf()) {
  const secrets = secretsOf(s.envFile);
  const { plan, tools, files } = await prepare(s, secrets);
  const key = randomBytes(32).toString('hex');
  writeRunInfo(s, key, plan);
  const envs = envsOf(process.env, secrets, key);
  /** @type {Kept[]} */
  const kept = [];
  if (s.layout === 'store') {
    const ports = storePorts(plan, s.storePort);
    const all = [...Object.values(ports.d1), ...Object.values(ports.r2), ...(Object.keys(plan.objects).length ? [ports.objects] : [])];
    const store = new Kept('store', tools.workerd, ['serve', '--binary', '--experimental', files['store.bin']], envs.store, async () => (await Promise.all(all.map((p) => listening(p)))).every(Boolean));
    kept.push(store);
    store.start();
    await until(() => store.up, READY_MS, 'the store');
  }
  const bin = s.layout === 'solo' ? files['solo.bin'] : files['worker.bin'];
  const workers = Array.from({ length: s.procs }, (_, i) => {
    const port = s.portBase + i + 1;
    const ctlPort = s.ctlBase + i + 1;
    const args = ['serve', '--binary', ...(s.layout === 'solo' ? ['--experimental'] : []), bin, `--socket-addr=http=127.0.0.1:${port}`, `--socket-addr=ctl=127.0.0.1:${ctlPort}`];
    const w = new Kept(`w${i + 1}`, tools.workerd, args, envs.worker, async () => (await ctl(ctlPort, key, '/ping', {}, 2_000)).status === 200);
    Object.assign(w, { port, ctlPort });
    return w;
  });
  kept.push(...workers);
  for (const w of workers) w.start();
  await until(() => workers.every((w) => w.up), READY_MS, 'the workers');
  log(`up: ${s.procs} worker${s.procs > 1 ? 's' : ''} at 127.0.0.1:${s.portBase + 1}${s.procs > 1 ? `-${s.portBase + s.procs}` : ''}${s.layout === 'store' ? `, store at ${s.storePort}` : ''}`);
  const stopCrons = s.crons && plan.crons.length ? startCrons(plan.crons, workers, key) : () => {};
  const stop = async () => {
    stopCrons();
    await Promise.all([...workers, ...kept.filter((k) => !workers.includes(k))].map((k) => k.stop()));
  };
  return { stop, workers, kept, plan, key };
}

async function until(/** @type {() => boolean} */ test, /** @type {number} */ ms, /** @type {string} */ what) {
  const end = Date.now() + ms;
  while (!test()) {
    if (Date.now() > end) throw new Error(`${what} did not come up within ${ms} ms`);
    await sleep(100);
  }
}

/** Sums worker metrics rows by route and status. @param {{ rows: any[] }[]} takes */
export function mergeMetrics(takes) {
  const by = new Map();
  for (const take of takes) {
    for (const r of take?.rows ?? []) {
      const key = `${r.route} ${r.status}`;
      const row = by.get(key) ?? { route: r.route, status: r.status, n: 0, wallMs: 0, wallMax: 0, d1Ms: 0, statements: 0, rowsRead: 0, rowsWritten: 0, hist: r.hist.map(() => 0) };
      for (const f of ['n', 'wallMs', 'd1Ms', 'statements', 'rowsRead', 'rowsWritten']) row[f] += r[f];
      row.wallMax = Math.max(row.wallMax, r.wallMax);
      r.hist.forEach((/** @type {number} */ n, /** @type {number} */ i) => (row.hist[i] += n));
      by.set(key, row);
    }
  }
  return [...by.values()].sort((a, b) => b.n - a.n);
}

/** The wall time under which a share `q` of a row's requests fell, ms (the top of its histogram bucket). */
export function quantileMs(/** @type {{ n: number, hist: number[] }} */ row, /** @type {number} */ q) {
  let seen = 0;
  for (let i = 0; i < row.hist.length; i++) {
    seen += row.hist[i];
    if (seen >= q * row.n) return i === 0 ? 1 : 2 ** i;
  }
  return Infinity;
}

async function main() {
  const [cmd, arg] = process.argv.slice(2);
  const s = settingsOf();
  if (cmd === 'fire' || cmd === 'metrics') {
    const info = readRunInfo(s.run);
    if (cmd === 'fire') {
      if (!arg) throw new Error('fire needs a cron string');
      const r = await fireOn(info.workers.map((w) => ({ ...w, up: true, ctlPort: w.ctl })), info.key, arg, Math.floor(Date.now() / 60_000) * 60_000);
      console.log(`cron "${arg}" on ${r.on}: ${r.status === 200 ? 'ok' : `failed ${r.status} ${r.error ?? ''}`} ${r.ms ?? ''} ms${jobsLine(r.jobs)}`);
      process.exitCode = r.status === 200 ? 0 : 1;
      return;
    }
    const reset = process.argv.includes('--reset');
    const takes = await Promise.all(info.workers.map((w) => ctl(w.ctl, info.key, `/metrics${reset ? '?reset=1' : ''}`).then((r) => r.body).catch(() => null)));
    for (const r of mergeMetrics(takes)) {
      console.log(`${r.route.padEnd(28)} ${r.status.padEnd(4)} n=${String(r.n).padStart(7)} wall=${(r.wallMs / r.n).toFixed(1)}ms p95<=${quantileMs(r, 0.95)}ms d1=${(r.d1Ms / r.n).toFixed(1)}ms stmts=${(r.statements / r.n).toFixed(1)}`);
    }
    return;
  }
  if (cmd) throw new Error(`unknown command ${cmd}`);
  if (!existsSync(s.config)) throw new Error(`no config at ${s.config}`);
  const { stop } = await serve(s);
  for (const sig of ['SIGTERM', 'SIGINT']) {
    process.once(sig, () => {
      log(`${sig}: stopping`);
      stop().then(() => process.exit(0));
    });
  }
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  main().catch((e) => {
    console.error(`[accounts] ${e?.stack ?? e}`);
    process.exit(1);
  });
}
