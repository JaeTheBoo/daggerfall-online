#!/usr/bin/env node
// A one-box realm's settings door: the staff page's way to change a setting the servers read only at start. The
// account service reaches it on 127.0.0.1 through its SETTINGS_DOOR binding, with the shared key from account.env.
// It checks the setting and its value by the account service's own law (restartSettings.js), writes the value into
// each env file that holds it, answers, then restarts the units that read it. Run as dfo, which owns those files; the
// restarts go through sudo, which lets dfo restart those three units alone (realm-stack.sh writes the rule). The units
// are the box's realm's: SETTINGS_DOOR_UNIT_PREFIX names them (realm.sh's REALM_UNIT), and SETTINGS_DOOR_RELAY_TOML
// the realm's relay config. Its look also reads what the page only shows (shownSettings.js), and sends no secret's
// value.
//
//   SETTINGS_DOOR_PORT=8792 SETTINGS_DOOR_DIR=/srv/dfo/beta/secrets SETTINGS_DOOR_UNIT_PREFIX=dfo-beta \
//     SETTINGS_DOOR_RELAY_TOML=server/wrangler.beta.toml node infra/realm/settingsDoor.mjs
import { createServer } from 'node:http';
import { execFile } from 'node:child_process';
import { readFileSync, renameSync, existsSync, openSync, writeSync, fsyncSync, closeSync, rmSync } from 'node:fs';
import { join } from 'node:path';
import { TextEncoder } from 'node:util';
import { isMain } from '../../tools/lib/isMain.mjs';
import { timingSafeEqual } from '../../server-account/src/password.js';
import { RESTART_SETTINGS, RESTART_UNITS, restartValueRefusal, SETTINGS_DOOR_HEADER, SETTINGS_DOOR_KEY_VAR } from '../../server-account/src/restartSettings.js';
import { SHOWN_SETTINGS, NOT_SETTINGS } from '../../server-account/src/shownSettings.js';
import { RELAY_CFG_VARS } from '../../src/net/relayCfg.js';
import { wranglerConfig } from '../relay/relayConfig.mjs';

/** The door's own port on 127.0.0.1, and the folder of the env files it writes. */
export const DOOR_PORT = 8792;
export const DOOR_DIR = '/srv/dfo/beta/secrets';
/** The start of the units' names the door restarts and reads, a box with no realm named being the beta's. */
export const DOOR_UNIT_PREFIX = 'dfo-beta';
/**
 * Where the box's units are, and the relay's Worker config the stack writes in the checkout (the beta's, unless the
 * stack names its realm's). The account service reads its own config's values itself, so the door reads only its env
 * file and its supervisor's unit.
 */
export const UNIT_DIR = '/etc/systemd/system';
export const RELAY_TOML = 'server/wrangler.beta.toml';
/** The server whose env file each is. */
const SERVER_OF_FILE = Object.freeze({ 'account.env': 'accounts', 'relay.env': 'relay', 'gs.env': 'gs' });
/** Every name some list on the page describes, or knows is no setting. */
const DESCRIBED = new Set([...RESTART_SETTINGS.map((setting) => setting.name), ...SHOWN_SETTINGS.map((setting) => setting.name), ...Object.values(RELAY_CFG_VARS), ...NOT_SETTINGS]);
/** How long the door waits after its answer before it restarts, so the account service hears the answer first. */
export const RESTART_AFTER_MS = 1_500;
/** The largest body the door reads. */
const BODY_MAX = 4_096;

const encoder = new TextEncoder();

/**
 * One env file's lines with `name` set to `value`: its old lines for that name dropped and one new line added at the
 * end, or none when `value` is null. Every other line stays as it was.
 * @param {string} text @param {string} name @param {string|null} value
 */
export function envWithValue(text, name, value) {
  const kept = String(text ?? '')
    .split('\n')
    .filter((line) => !new RegExp(`^\\s*(?:export\\s+)?${name}\\s*=`).test(line));
  while (kept.length && kept.at(-1) === '') kept.pop();
  return [...kept, ...(value === null ? [] : [`${name}=${value}`]), ''].join('\n');
}

/** Each name an env file's text sets and its value, the last line winning, one pair of quotes off. @param {string} text */
export function envPairsOf(text) {
  const pairs = new Map();
  for (const line of String(text ?? '').split(/\r?\n/)) {
    const match = /^\s*(?:export\s+)?([A-Za-z_][A-Za-z0-9_]*)\s*=(.*)$/.exec(line);
    if (!match) continue;
    const value = match[2].trim();
    pairs.set(match[1], /^(["']).*\1$/.test(value) ? value.slice(1, -1) : value);
  }
  return pairs;
}

/** The value `name` holds in an env file's text, or null when no line sets it. @param {string} text @param {string} name */
export const envValueOf = (text, name) => envPairsOf(text).get(name) ?? null;

/**
 * Each name a systemd unit's text sets on an Environment line and its value, one pair a line as realm-stack.sh
 * writes them. The unit's env files stand over these, as systemd lets them.
 * @param {string} text
 */
export function unitEnvironmentOf(text) {
  const pairs = new Map();
  for (const line of String(text ?? '').split(/\r?\n/)) {
    const match = /^\s*Environment=(.*)$/.exec(line);
    if (!match) continue;
    const assignment = match[1].trim().replace(/^"(.*)"$/, '$1');
    const equals = assignment.indexOf('=');
    if (equals > 0) pairs.set(assignment.slice(0, equals), assignment.slice(equals + 1));
  }
  return pairs;
}

/** A Worker config's [vars], each as text, or none where the relay's own reader refuses the file. @param {string} text */
function tomlVarsOf(text) {
  if (!text) return new Map();
  try {
    return new Map(Object.entries(wranglerConfig(text).vars).map(([name, value]) => [name, typeof value === 'string' ? value : JSON.stringify(value)]));
  } catch {
    return new Map();
  }
}

/**
 * The door's handler, apart from the network and the system, so a test can drive it. `unitPrefix` starts the names of
 * the units it restarts and reads, the realm's own. `unitDir`, `appDir` (the checkout the stack writes the relay's
 * Worker config in), `relayToml` (that config, in the checkout) and `confDir` (relay.conf's folder) are where its
 * look reads the values under the env files.
 * @param {{ dir: string, key: string, restart: (unit: string) => Promise<void>, unitPrefix?: string, later?: (work: () => void) => void,
 *   log?: (line: string) => void, unitDir?: string, appDir?: string, relayToml?: string, confDir?: string }} deps
 */
export function createSettingsDoor({ dir, key, restart, unitPrefix = DOOR_UNIT_PREFIX, later = (work) => setTimeout(work, RESTART_AFTER_MS), log = (line) => console.info(line), unitDir = UNIT_DIR, appDir = process.cwd(), relayToml = RELAY_TOML, confDir = join(dir, '..') }) {
  let restarting = false;
  const readAt = (/** @type {string} */ path) => (existsSync(path) ? readFileSync(path, 'utf8') : '');
  const read = (/** @type {string} */ file) => readAt(join(dir, file));
  /**
   * Each server's values on the box as it reads them now: its env file over the box's own lines (its unit's
   * Environment lines, or relay.conf) over the relay's Worker config [vars].
   */
  const sourcesOf = () => ({
    accounts: { file: envPairsOf(read('account.env')), box: unitEnvironmentOf(readAt(join(unitDir, `${unitPrefix}-${RESTART_UNITS.accounts}`))), toml: new Map() },
    relay: { file: envPairsOf(read('relay.env')), box: envPairsOf(readAt(join(confDir, 'relay.conf'))), toml: tomlVarsOf(readAt(join(appDir, relayToml))) },
    gs: { file: envPairsOf(read('gs.env')), box: unitEnvironmentOf(readAt(join(unitDir, `${unitPrefix}-${RESTART_UNITS.gs}`))), toml: new Map() },
  });
  /** The value a server runs `name` with under its env file, or null. @param {{ box: Map<string, string>, toml: Map<string, string> }} sources @param {string} name */
  const underFile = (sources, name) => sources.box.get(name) ?? sources.toml.get(name) ?? null;
  /**
   * Each file's new text, written in full and synced beside it before any is renamed over its file, so a failed write
   * changes none of them and a power cut leaves each whole. A setting several files hold moves in all or in none.
   * @param {Array<[string, string]>} texts
   */
  const writeAll = (texts) => {
    const staged = [];
    try {
      for (const [file, text] of texts) {
        const path = join(dir, file);
        const handle = openSync(`${path}.door`, 'w', 0o600);
        staged.push(path);
        try {
          writeSync(handle, text);
          fsyncSync(handle);
        } finally {
          closeSync(handle);
        }
      }
    } catch (e) {
      for (const path of staged) rmSync(`${path}.door`, { force: true });
      throw e;
    }
    for (const path of staged) renameSync(`${path}.door`, path);
  };
  const keyOk = (got) => key.length > 0 && typeof got === 'string' && timingSafeEqual(encoder.encode(got), encoder.encode(key));

  /**
   * Whether the last save's restarts still run, and what the page reads: each restart setting as its first file holds
   * it (`values`) and the deploy's value under that file (`deploy`); each shown setting as its first server runs it, a
   * secret only as set or not (`shown`); and each name the box's files and units set that no list describes, without
   * its value (`unlisted`).
   */
  const look = () => {
    const sources = sourcesOf();
    const withFile = RESTART_SETTINGS.filter((setting) => setting.files.length);
    const serverOf = (/** @type {string} */ file) => sources[/** @type {keyof typeof sources} */ (SERVER_OF_FILE[/** @type {keyof typeof SERVER_OF_FILE} */ (file)])];
    return {
      ok: true,
      restarting,
      values: Object.fromEntries(withFile.map((setting) => [setting.name, serverOf(setting.files[0]).file.get(setting.name) ?? null])),
      deploy: Object.fromEntries(withFile.map((setting) => [setting.name, underFile(serverOf(setting.files[0]), setting.name)])),
      shown: Object.fromEntries(
        SHOWN_SETTINGS.map((setting) => {
          const serverSources = sources[setting.servers[0]];
          const value = serverSources.file.get(setting.name) ?? underFile(serverSources, setting.name);
          return [setting.name, setting.secret ? { set: !!value } : { value }];
        }),
      ),
      unlisted: Object.entries(sources).flatMap(([server, { file, box }]) =>
        [...new Set([...file.keys(), ...box.keys()])].filter((name) => !DESCRIBED.has(name)).sort().map((name) => ({ name, server })),
      ),
    };
  };

  /**
   * Writes one setting into each of its files, or takes it out of them (`value` null: back to the deploy's word),
   * answers, then restarts the units that read it.
   */
  function set(body) {
    const setting = RESTART_SETTINGS.find((each) => each.name === body?.name);
    if (!setting) return { status: 400, body: { ok: false, error: 'config-key' } };
    const value = body.value === null ? null : body.value;
    const refusal = restartValueRefusal(setting.name, value);
    if (refusal) return { status: 400, body: { ok: false, error: 'config-value', refused: refusal } };
    if (restarting) return { status: 409, body: { ok: false, error: 'config-busy' } };
    // the stack writes every file first, so one missing is a box this door must not change
    if (!setting.files.every((file) => existsSync(join(dir, file)))) return { status: 409, body: { ok: false, error: 'config-door' } };
    try {
      writeAll(setting.files.map((file) => [file, envWithValue(read(file), setting.name, value)]));
    } catch (e) {
      log(`[settings] ${setting.name} was not written: ${/** @type {any} */ (e)?.message ?? e}`);
      return { status: 500, body: { ok: false, error: 'config-door' } };
    }
    const units = setting.units.map((unit) => `${unitPrefix}-${RESTART_UNITS[unit]}`);
    log(`[settings] ${setting.name}=${value ?? "(the deploy's word)"} by ${String(body.by ?? '?').slice(0, 40)}; restarting ${units.join(', ')}`);
    restarting = true;
    later(async () => {
      try {
        for (const unit of units) await restart(unit);
      } catch (e) {
        log(`[settings] a restart failed: ${/** @type {any} */ (e)?.message ?? e}`);
      } finally {
        restarting = false;
      }
    });
    return { status: 200, body: { ok: true, name: setting.name, value, restarting: setting.units } };
  }

  /** @param {{ method: string, path: string, key: string|null, body: any }} request */
  return function answer(request) {
    if (request.method !== 'POST' || !keyOk(request.key)) return { status: 404, body: { error: 'not-found' } };
    if (request.path === '/look') return { status: 200, body: look() };
    if (request.path === '/set') return set(request.body);
    return { status: 404, body: { error: 'not-found' } };
  };
}

/** Restarts one unit through sudo, which lets dfo restart the realm's three units and nothing else. @param {string} unit */
const systemRestart = (unit) =>
  new Promise((done, fail) => {
    execFile('sudo', ['-n', '/usr/bin/systemctl', 'restart', unit], { timeout: 120_000 }, (error) => (error ? fail(error) : done(undefined)));
  });

if (isMain(import.meta.url)) {
  const dir = process.env.SETTINGS_DOOR_DIR || DOOR_DIR;
  const port = Number(process.env.SETTINGS_DOOR_PORT || DOOR_PORT);
  const key = envValueOf(existsSync(join(dir, 'account.env')) ? readFileSync(join(dir, 'account.env'), 'utf8') : '', SETTINGS_DOOR_KEY_VAR) ?? '';
  if (!key) {
    console.error(`no ${SETTINGS_DOOR_KEY_VAR} in ${join(dir, 'account.env')}: the door stays shut`);
    process.exit(1);
  }
  const unitPrefix = process.env.SETTINGS_DOOR_UNIT_PREFIX || DOOR_UNIT_PREFIX;
  const relayToml = process.env.SETTINGS_DOOR_RELAY_TOML || RELAY_TOML;
  const answer = createSettingsDoor({ dir, key, restart: systemRestart, unitPrefix, relayToml });
  createServer((request, response) => {
    let size = 0;
    const parts = [];
    request.on('data', (part) => {
      size += part.length;
      if (size > BODY_MAX) request.destroy();
      else parts.push(part);
    });
    request.on('end', () => {
      let body = null;
      try {
        body = JSON.parse(Buffer.concat(parts).toString('utf8') || '{}');
      } catch {
        // a body that is no JSON reads as none
      }
      const header = request.headers[SETTINGS_DOOR_HEADER];
      let said;
      try {
        said = answer({ method: request.method ?? '', path: new URL(request.url ?? '/', 'http://door').pathname, key: typeof header === 'string' ? header : null, body });
      } catch (e) {
        // a fault answers its one request and leaves the door up for the next
        console.error('[settings] a request failed:', /** @type {any} */ (e)?.message ?? e);
        said = { status: 500, body: { ok: false, error: 'config-door' } };
      }
      response.writeHead(said.status, { 'content-type': 'application/json' });
      response.end(JSON.stringify(said.body));
    });
  }).listen(port, '127.0.0.1', () => console.info(`[settings] the door listens on 127.0.0.1:${port}`));
}
