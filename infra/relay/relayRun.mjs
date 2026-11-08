#!/usr/bin/env node
// The relay's processes on this machine, for a test or a load run: one bundle, one config each, and
// `workerd serve` for each, watched until every door says it is the process it was told to be. On the
// box systemd runs each process instead (bible 11-Multiplayer/Hosting.md has the units).
//
//   node infra/relay/relayRun.mjs --procs 3 --state <dir>      ports 8400.. public, 8500.. doors
//
// --env-file names the relay's secrets (its values are read here, handed to each process's
// environment). A RELAY_PEER_KEY is minted for the run when the file has none.
import { spawn } from 'node:child_process';
import { randomBytes } from 'node:crypto';
import { mkdirSync, readFileSync, rmSync } from 'node:fs';
import { request as httpRequest } from 'node:http';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';

import { isMain } from '../../tools/lib/isMain.mjs';
import { bundleRelay, writeProc, workerdBin, PUBLIC_PORT, DOOR_PORT, ACCOUNTS_ADDRESS } from './relayConfig.mjs';
import { HEALTH_PATH, METRICS_PATH, KEY_HEADER } from './relayRooms.js';

/** How long a process may take to open its door. */
export const START_WAIT_MS = 60_000;
/** How long a stopped process may drain before it is killed. */
export const STOP_WAIT_MS = 3_000;

/** NAME=value pairs. @param {string} text */
export function envValues(text) {
  const out = /** @type {Record<string, string>} */ ({});
  for (const raw of text.split(/\r?\n/)) {
    const m = /^\s*(?:export\s+)?([A-Za-z_][A-Za-z0-9_]*)\s*=\s*(.*?)\s*$/.exec(raw);
    if (m && !raw.trim().startsWith('#')) out[m[1]] = m[2].replace(/^(["'])(.*)\1$/, '$2');
  }
  return out;
}

/** A GET on 127.0.0.1, its status and JSON body, or null when nothing answers. @param {number} port @param {string} path @param {Record<string, string>} [headers] */
export function getJson(port, path, headers = {}) {
  return new Promise((resolve) => {
    const req = httpRequest({ host: '127.0.0.1', port, path, headers, timeout: 3000 }, (res) => {
      const parts = [];
      res.on('data', (d) => parts.push(d));
      res.on('end', () => {
        let body = null;
        try {
          body = JSON.parse(Buffer.concat(parts).toString('utf8'));
        } catch {
          body = null;
        }
        resolve({ status: res.statusCode, body });
      });
    });
    req.on('timeout', () => req.destroy());
    req.on('error', () => resolve(null));
    req.end();
  });
}

const sleep = (/** @type {number} */ ms) => new Promise((r) => setTimeout(r, ms));

/**
 * Starts `procs` relay processes and resolves once each door answers as its own process.
 * `log(proc, text)` hears each process's output. The handle stops them all, or restarts one or all
 * on the same state, as a deploy restarts every room.
 * @param {{ procs?: number, state: string, out?: string, toml?: string, env?: Record<string, string>,
 *   publicPort?: number, doorPort?: number, accounts?: string, judge?: string | null, log?: (proc: number, text: string) => void }} o
 */
export async function startRelay({ procs = 1, state, out, toml, env = {}, publicPort = PUBLIC_PORT, doorPort = DOOR_PORT, accounts = ACCOUNTS_ADDRESS, judge = null, log = () => {} }) {
  const dir = out ?? join(tmpdir(), `dfo-relay-${process.pid}-${Date.now()}`);
  mkdirSync(dir, { recursive: true });
  const secrets = { ...env, RELAY_PEER_KEY: env.RELAY_PEER_KEY || randomBytes(32).toString('hex') };
  const bundled = await bundleRelay(join(dir, 'relay.js'));
  const tomlPath = toml ?? fileURLToPath(new URL('../../server/wrangler.toml', import.meta.url));
  const files = [];
  for (let proc = 0; proc < procs; proc++)
    files.push(await writeProc({ proc, procs, out: dir, state, toml: tomlPath, secrets: Object.keys(secrets), publicPort, doorPort, accounts, judge, bundled }));
  const bin = workerdBin();
  /** @type {(import('node:child_process').ChildProcess | null)[]} */
  const children = new Array(procs).fill(null);
  const launch = (/** @type {number} */ proc) => {
    const child = spawn(bin, ['serve', files[proc].configFile, '--verbose'], { env: { ...process.env, ...secrets }, stdio: ['ignore', 'pipe', 'pipe'], windowsHide: true });
    child.stdout.on('data', (d) => log(proc, String(d)));
    child.stderr.on('data', (d) => log(proc, String(d)));
    children[proc] = child;
    return child;
  };
  const door = (/** @type {number} */ proc, /** @type {string} */ path) => getJson(doorPort + proc, path, { [KEY_HEADER]: secrets.RELAY_PEER_KEY });
  const ready = async (/** @type {number} */ proc) => {
    for (const until = Date.now() + START_WAIT_MS; Date.now() < until; ) {
      if (children[proc]?.exitCode != null) throw new Error(`relay process ${proc} exited ${children[proc]?.exitCode}`);
      const said = await door(proc, HEALTH_PATH);
      if (said?.status === 200 && said.body?.proc === proc && said.body?.procs === procs) return;
      await sleep(250);
    }
    throw new Error(`relay process ${proc} never opened its door on ${doorPort + proc}`);
  };
  const stopOne = async (/** @type {number} */ proc) => {
    const child = children[proc];
    children[proc] = null;
    if (!child || child.exitCode != null) return;
    const gone = new Promise((r) => child.once('exit', r));
    // workerd drains on SIGTERM, and a peer's kept-alive connection to its door keeps the drain going
    child.kill('SIGTERM');
    if ((await Promise.race([gone.then(() => true), sleep(STOP_WAIT_MS).then(() => false)])) === false) {
      child.kill('SIGKILL');
      await Promise.race([gone, sleep(STOP_WAIT_MS)]);
    }
  };
  const handle = {
    procs,
    dir,
    key: secrets.RELAY_PEER_KEY,
    publicPorts: files.map((_, n) => publicPort + n),
    doorPorts: files.map((_, n) => doorPort + n),
    children,
    door,
    /** Every process's kept metric points after `after[n]`. @param {number[]} [after] */
    async points(after = []) {
      const all = [];
      for (let n = 0; n < procs; n++) all.push((await door(n, `${METRICS_PATH}?after=${after[n] ?? 0}`))?.body ?? null);
      return all;
    },
    async stop() {
      await Promise.all(children.map((_, n) => stopOne(n)));
    },
    /** One process, or every one, stopped and started on the same state. @param {number} [proc] */
    async restart(proc) {
      const which = proc == null ? [...children.keys()] : [proc];
      await Promise.all(which.map(stopOne));
      which.forEach(launch);
      await Promise.all(which.map(ready));
    },
    /** The output directory removed (the bundle and configs, not the state). */
    clean() {
      rmSync(dir, { recursive: true, force: true });
    },
  };
  for (let n = 0; n < procs; n++) launch(n);
  try {
    await Promise.all(children.map((_, n) => ready(n)));
  } catch (e) {
    await handle.stop();
    throw e;
  }
  return handle;
}

/** `--name value` pairs. @param {string[]} argv */
function argsOf(argv) {
  const out = /** @type {Record<string, string>} */ ({});
  for (let i = 0; i < argv.length; i++) {
    const m = /^--([a-z-]+)(?:=(.*))?$/.exec(argv[i]);
    if (!m) throw new Error(`unknown argument ${argv[i]}`);
    out[m[1]] = m[2] ?? argv[++i];
  }
  return out;
}

if (isMain(import.meta.url)) {
  const a = argsOf(process.argv.slice(2));
  if (!a.state) throw new Error('--state <dir> names where the rooms are stored');
  const relay = await startRelay({
    procs: Number(a.procs ?? process.env.RELAY_PROCS ?? 1),
    state: a.state,
    out: a.out,
    toml: a.toml,
    env: a['env-file'] ? envValues(readFileSync(a['env-file'], 'utf8')) : {},
    publicPort: Number(a.port ?? PUBLIC_PORT),
    doorPort: Number(a['door-port'] ?? DOOR_PORT),
    accounts: a.accounts ?? process.env.RELAY_ACCOUNTS ?? ACCOUNTS_ADDRESS,
    // --judge host:port binds JUDGE to a game server's judge of the realm acts.
    judge: a.judge || process.env.RELAY_JUDGE || null,
    log: (proc, text) => process.stdout.write(text.replace(/^(?=.)/gm, `[p${proc}] `)),
  });
  console.log(`relay: ${relay.procs} processes, public ${relay.publicPorts.join(' ')}, doors ${relay.doorPorts.join(' ')}`);
  const end = async () => {
    await relay.stop();
    relay.clean();
    process.exit(0);
  };
  process.on('SIGINT', end);
  process.on('SIGTERM', end);
}
