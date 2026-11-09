#!/usr/bin/env node
// One relay process's files: the Worker bundled as wrangler bundles it (esbuild, from server/'s own
// node_modules) and a workerd config for that process. Run it before each process starts:
//
//   node infra/relay/relayConfig.mjs --proc 3 --procs 16 --out /srv/dfo/beta/relay \
//     --state /srv/dfo/beta/state/relay --toml server/wrangler.beta.toml --env-file /srv/dfo/beta/secrets/relay.env
//
// It writes <out>/p<proc>/relay.js and <out>/p<proc>/relay.capnp. The config holds no secret: each
// name in --env-file becomes a binding read from the process's environment, and only names are written.
// A process whose homes are on with no judge to ask writes nothing and exits 1 (startRefusal).
import { copyFileSync, existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { basename, dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

import { isMain } from '../../tools/lib/isMain.mjs';
import { charHomesOn } from '../../server/src/characterHome.js';
import { judgeOn } from '../../server/src/homeActs.js';
import { KEY_HEADER } from './relayRooms.js';

const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), '../..');
const fromServer = createRequire(join(ROOT, 'server/package.json'));

/** Where Caddy reaches process 0; process n listens on the next n ports. */
export const PUBLIC_PORT = 8400;
/** Where the processes reach each other's doors. Never proxied. */
export const DOOR_PORT = 8500;
/** The account service's address, until RELAY_ACCOUNTS says another. */
export const ACCOUNTS_ADDRESS = '127.0.0.1:8787';
/** The class the relay's rooms run. */
export const ROOM_CLASS = 'Room';
/** Each Durable Object binding the relay has, by its class. */
export const DO_CLASSES = Object.freeze({ ROOMS: ROOM_CLASS, CHARACTERS: 'Character', VAULT_LINES: 'VaultLine' });

/** A TOML value as wrangler.toml writes one: a string, a boolean, a number or a list of strings. @param {string} text */
function tomlValue(text) {
  const s = text.trim();
  if (s.startsWith('"""') || s.startsWith("'''")) throw new Error('multi-line strings are not read here');
  if (s.startsWith('"') || s.startsWith("'")) {
    const quote = s[0];
    let out = '';
    let i = 1;
    for (; i < s.length && s[i] !== quote; i++) {
      if (quote === '"' && s[i] === '\\') {
        const c = s[++i];
        const simple = { b: '\b', t: '\t', n: '\n', f: '\f', r: '\r', '"': '"', '\\': '\\' }[c];
        if (simple !== undefined) out += simple;
        else if (c === 'u' || c === 'U') {
          const width = c === 'u' ? 4 : 8;
          out += String.fromCodePoint(parseInt(s.slice(i + 1, i + 1 + width), 16));
          i += width;
        } else throw new Error(`bad escape \\${c}`);
      } else out += s[i];
    }
    if (i >= s.length) throw new Error(`unclosed string: ${s}`);
    const rest = s.slice(i + 1).trim();
    if (rest && !rest.startsWith('#')) throw new Error(`text after a string: ${s}`);
    return out;
  }
  const bare = s.replace(/\s+#.*$/, '');
  if (bare === 'true' || bare === 'false') return bare === 'true';
  if (/^[+-]?\d[\d_]*(\.\d+)?$/.test(bare)) return Number(bare.replaceAll('_', ''));
  if (bare.startsWith('[') && bare.endsWith(']')) {
    const inner = bare.slice(1, -1).trim();
    return inner ? inner.split(',').map((part) => tomlValue(part)) : [];
  }
  throw new Error(`a value this reader does not take: ${s}`);
}

/**
 * What a process needs of wrangler.toml: the Worker's name, its compatibility date and flags, and
 * its [vars]. Every other table is read by the config below, not from the file.
 * @param {string} toml
 */
export function wranglerConfig(toml) {
  const top = /** @type {Record<string, any>} */ ({});
  const vars = /** @type {Record<string, any>} */ ({});
  let table = '';
  for (const raw of toml.split(/\r?\n/)) {
    const line = raw.trim();
    if (!line || line.startsWith('#')) continue;
    const head = /^(\[\[?)\s*([^\]]+?)\s*\]\]?$/.exec(line);
    if (head) {
      table = head[1] === '[[' ? `[[${head[2]}]]` : head[2];
      continue;
    }
    if (table !== '' && table !== 'vars') continue;
    const pair = /^([A-Za-z0-9_-]+)\s*=\s*(.+)$/.exec(line);
    if (!pair) throw new Error(`cannot read this line of wrangler.toml: ${line}`);
    (table === 'vars' ? vars : top)[pair[1]] = tomlValue(pair[2]);
  }
  if (typeof top.name !== 'string' || typeof top.compatibility_date !== 'string')
    throw new Error('wrangler.toml names no Worker or no compatibility_date');
  return { name: top.name, compatibilityDate: top.compatibility_date, compatibilityFlags: top.compatibility_flags ?? [], vars };
}

/** The names an env file sets, never its values. @param {string} text */
export function envNames(text) {
  const names = [];
  for (const raw of text.split(/\r?\n/)) {
    const line = raw.trim();
    if (!line || line.startsWith('#')) continue;
    const m = /^(?:export\s+)?([A-Za-z_][A-Za-z0-9_]*)\s*=/.exec(line);
    if (!m) throw new Error('an env file line that is not NAME=value');
    names.push(m[1]);
  }
  return names;
}

/**
 * The values a process's Worker reads, as far as its start is checked: the toml's vars, with each name the env file
 * sets read from `environ` instead, as workerd reads it.
 * @param {ReturnType<typeof wranglerConfig>} config @param {string[]} names @param {Record<string, string | undefined>} environ
 * @returns {Record<string, unknown>}
 */
export const workerSettings = (config, names, environ) => ({ ...config.vars, ...Object.fromEntries(names.map((n) => [n, environ[n]])) });

/**
 * Why a relay process with `settings` must not start, or null. Homes that are on (characterHome.js charHomesOn) ask
 * the game server's judge for every act and every record they boot (homeActs.js), and with no judge they refuse them
 * all. `judge` is the address bound as JUDGE, or null.
 * @param {Record<string, unknown>} settings @param {string | null} judge
 */
export function startRefusal(settings, judge) {
  const keyed = typeof settings.GS_JUDGE_KEY === 'string' && settings.GS_JUDGE_KEY.length > 0;
  if (!charHomesOn(settings) || judgeOn(settings) || (keyed && judge)) return null;
  const wants = [...(keyed ? [] : ['GS_JUDGE_KEY']), ...(judge || settings.GS_JUDGE_URL ? [] : ['a judge address (--judge, RELAY_JUDGE or GS_JUDGE_URL)'])];
  return `the homes are on (CHAR_HOME on, VAULT_KEY set) with no judge to ask: set ${wants.join(' and ')}`;
}

/** A capnp text string. @param {string} s */
const cap = (s) =>
  `"${String(s).replace(/[\\"]/g, (c) => `\\${c}`).replace(/[\u0000-\u001f]/g, (c) => `\\x${c.charCodeAt(0).toString(16).padStart(2, '0')}`)}"`;

/** An address as `host:port`, from either that or an http URL. @param {string} address */
export function hostPort(address) {
  const s = String(address).replace(/^https?:\/\//, '').replace(/\/+$/, '');
  if (!/^[A-Za-z0-9.[\]:-]+:\d+$/.test(s)) throw new Error(`not host:port: ${address}`);
  return s;
}

/**
 * The workerd config of process `proc` of `procs`, as capnp text. Each namespace keeps wrangler
 * dev's unique key (`<name>-<class>`), so every process derives the ids the old files carry.
 * Each process stores its rooms under its own `stateDir`, alarms included. `judge`, a game server's judge
 * of the realm acts at host:port, is bound as JUDGE; a relay with none has no JUDGE at all.
 * @param {{ proc: number, procs: number, publicPort?: number, doorPort?: number, accounts?: string, judge?: string | null,
 *   config: ReturnType<typeof wranglerConfig>, secrets?: string[], stateDir: string, bundle?: string }} o
 */
export function procConfig({ proc, procs, publicPort = PUBLIC_PORT, doorPort = DOOR_PORT, accounts = ACCOUNTS_ADDRESS, judge = null, config, secrets = [], stateDir, bundle = 'relay.js' }) {
  if (!(Number.isSafeInteger(procs) && procs >= 1 && Number.isSafeInteger(proc) && proc >= 0 && proc < procs))
    throw new Error(`bad process ${proc} of ${procs}`);
  if (procs > 1 && !secrets.includes('RELAY_PEER_KEY')) throw new Error('the env file sets no RELAY_PEER_KEY');
  const own = new Set([...Object.keys(DO_CLASSES), 'ACCOUNTS', 'JUDGE', 'METRICS', 'RELAY_PROC', 'RELAY_PROCS', ...secrets]);
  const bindings = [
    ...Object.entries(DO_CLASSES).map(([name, cls]) => `(name = ${cap(name)}, durableObjectNamespace = ${cap(cls)})`),
    `(name = "ACCOUNTS", service = "accounts")`,
    `(name = "RELAY_PROC", text = ${cap(String(proc))})`,
    `(name = "RELAY_PROCS", text = ${cap(String(procs))})`,
  ];
  if (judge) bindings.push(`(name = "JUDGE", service = "judge")`);
  for (const [name, value] of Object.entries(config.vars)) {
    if (own.has(name) || name.startsWith('RELAY_PEER_')) continue;
    bindings.push(typeof value === 'string' ? `(name = ${cap(name)}, text = ${cap(value)})` : `(name = ${cap(name)}, json = ${cap(JSON.stringify(value))})`);
  }
  for (const name of secrets) bindings.push(`(name = ${cap(name)}, fromEnvironment = ${cap(name)})`);
  const services = [
    `(name = "relay", worker = .relayWorker)`,
    `(name = "rooms-disk", disk = (path = ${cap(stateDir)}, writable = true))`,
    `(name = "accounts", external = (address = ${cap(hostPort(accounts))}, http = ()))`,
  ];
  if (judge) services.push(`(name = "judge", external = (address = ${cap(hostPort(judge))}, http = ()))`);
  for (let n = 0; n < procs; n++) {
    if (n === proc) continue;
    services.push(`(name = "peer-${n}", external = (address = ${cap(`127.0.0.1:${doorPort + n}`)}, http = ()))`);
    bindings.push(`(name = "RELAY_PEER_${n}", service = "peer-${n}")`);
  }
  const flags = config.compatibilityFlags.map(cap).join(', ');
  return `# Relay process ${proc} of ${procs}, written by infra/relay/relayConfig.mjs. Do not edit: it is rewritten at each start.
using Workerd = import "/workerd/workerd.capnp";

const config :Workerd.Config = (
  services = [
    ${services.join(',\n    ')},
  ],
  sockets = [
    (name = "public", address = ${cap(`127.0.0.1:${publicPort + proc}`)}, service = "relay",
      http = (forwardedProtoHeader = "x-forwarded-proto", injectRequestHeaders = [(name = ${cap(KEY_HEADER)})])),
    (name = "door", address = ${cap(`127.0.0.1:${doorPort + proc}`)}, service = "relay", http = ()),
  ],
);

const relayWorker :Workerd.Worker = (
  modules = [(name = "relay.js", esModule = embed ${cap(bundle)})],
  compatibilityDate = ${cap(config.compatibilityDate)},
  compatibilityFlags = [${flags}],
  bindings = [
    ${bindings.join(',\n    ')},
  ],
  durableObjectNamespaces = [${Object.values(DO_CLASSES).map((cls) => `(className = ${cap(cls)}, uniqueKey = ${cap(`${config.name}-${cls}`)}, enableSql = true)`).join(', ')}],
  durableObjectStorage = (localDisk = "rooms-disk"),
);
`;
}

/** The Worker bundled from infra/relay/relayEntry.js into `outfile`, with wrangler's own esbuild settings. @param {string} outfile */
export async function bundleRelay(outfile) {
  const esbuild = fromServer('esbuild');
  await esbuild.build({
    entryPoints: [join(ROOT, 'infra/relay/relayEntry.js')],
    outfile,
    bundle: true,
    format: 'esm',
    target: 'es2024',
    platform: 'neutral',
    conditions: ['workerd', 'worker', 'browser'],
    keepNames: true,
    logLevel: 'warning',
  });
  return outfile;
}

/** The workerd binary that server/'s wrangler runs, for this machine. */
export const workerdBin = () => fromServer('workerd').default;

/** The file that says how many processes the rooms under a state directory are laid out for. */
export const LAYOUT_FILE = 'layout.json';
/** A room's stored file, by its id. */
export const ROOM_FILE = /^([0-9a-f]{64})\.sqlite(-wal|-shm|-journal)?$/;

/** The count the rooms under `state` are laid out for, or null. @param {string} state */
export function readLayout(state) {
  try {
    return JSON.parse(readFileSync(join(state, LAYOUT_FILE), 'utf8'));
  } catch {
    return null;
  }
}

/** @param {string} state @param {number} procs */
export function writeLayout(state, procs) {
  mkdirSync(state, { recursive: true });
  writeFileSync(join(state, LAYOUT_FILE), `${JSON.stringify({ procs })}\n`);
}

/**
 * Refuses a count the stored rooms are not laid out for: a room's owner is its id modulo the count,
 * so a process started with another count would open rooms another process holds. A state with no
 * rooms yet is laid out for `procs` now.
 * @param {string} state @param {number} procs
 */
export function checkLayout(state, procs) {
  const was = readLayout(state);
  if (was) {
    if (was.procs === procs) return;
    throw new Error(`the rooms under ${state} are laid out for ${was.procs} processes, not ${procs}: stop the relay and run infra/relay/relayMigrate.mjs --to ${state} --procs ${procs}`);
  }
  const holds = (/** @type {string} */ dir) => readdirSync(dir, { recursive: true }).some((name) => ROOM_FILE.test(basename(String(name))));
  if (existsSync(state) && readdirSync(state).some((name) => /^p\d+$/.test(name) && holds(join(state, name))))
    throw new Error(`the rooms under ${state} say no count: run infra/relay/relayMigrate.mjs --to ${state} --procs ${procs}`);
  writeLayout(state, procs);
}

/**
 * Process `proc`'s two files under `<out>/p<proc>/`, and its state directory made. `bundled` is a
 * bundle already built, copied instead of built again (a runner starting many at once).
 * @param {{ proc: number, procs: number, out: string, state: string, toml: string, envFile?: string, secrets?: string[],
 *   publicPort?: number, doorPort?: number, accounts?: string, judge?: string | null, bundled?: string }} o
 */
export async function writeProc({ proc, procs, out, state, toml, envFile, secrets, publicPort, doorPort, accounts, judge, bundled }) {
  checkLayout(state, procs);
  const dir = join(out, `p${proc}`);
  const stateDir = resolve(state, `p${proc}`);
  mkdirSync(dir, { recursive: true });
  mkdirSync(stateDir, { recursive: true });
  const bundle = join(dir, 'relay.js');
  if (bundled) copyFileSync(bundled, bundle);
  else await bundleRelay(bundle);
  const names = secrets ?? (envFile ? envNames(readFileSync(envFile, 'utf8')) : []);
  const text = procConfig({ proc, procs, publicPort, doorPort, accounts, judge, config: wranglerConfig(readFileSync(toml, 'utf8')), secrets: names, stateDir });
  const configFile = join(dir, 'relay.capnp');
  writeFileSync(configFile, text);
  return { dir, configFile, stateDir };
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
  const procs = Number(a.procs ?? process.env.RELAY_PROCS ?? 1);
  const toml = a.toml ?? join(ROOT, 'server/wrangler.toml');
  const envFile = a['env-file'];
  // --judge host:port binds JUDGE to a game server's judge of the realm acts; with neither, the relay has none.
  const judge = a.judge || process.env.RELAY_JUDGE || null;
  // workerd reads the env file's names from this process's environment, as systemd hands both the same file.
  const names = envFile ? envNames(readFileSync(envFile, 'utf8')) : [];
  const refused = startRefusal(workerSettings(wranglerConfig(readFileSync(toml, 'utf8')), names, process.env), judge);
  if (refused) {
    console.error(`relay process ${a.proc ?? 0} does not start: ${refused}`);
    process.exit(1);
  }
  const written = await writeProc({
    proc: Number(a.proc ?? 0),
    procs,
    out: a.out ?? join(ROOT, 'infra/relay/.run'),
    state: a.state ?? join(ROOT, 'infra/relay/.run/state'),
    toml,
    envFile,
    publicPort: Number(a.port ?? PUBLIC_PORT),
    doorPort: Number(a['door-port'] ?? DOOR_PORT),
    accounts: a.accounts ?? process.env.RELAY_ACCOUNTS ?? ACCOUNTS_ADDRESS,
    judge,
  });
  console.log(`relay process ${a.proc ?? 0} of ${procs}: ${written.configFile}`);
}
