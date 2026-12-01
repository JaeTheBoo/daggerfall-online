#!/usr/bin/env node
// The one-box beta's settings door: the staff page's way to change a setting the servers read only at start. The
// account service reaches it on 127.0.0.1 through its SETTINGS_DOOR binding, with the shared key from account.env.
// It checks the setting and its value by the account service's own law (restartSettings.js), writes the value into
// each env file that holds it, answers, then restarts the units that read it. Run as dfo, which owns those files; the
// restarts go through sudo, which lets dfo restart those three units alone (beta-stack.sh writes the rule). The units
// are the box's realm's: SETTINGS_DOOR_UNIT_PREFIX names them (realm.sh's REALM_UNIT).
//
//   SETTINGS_DOOR_PORT=8792 SETTINGS_DOOR_DIR=/srv/dfo/beta/secrets SETTINGS_DOOR_UNIT_PREFIX=dfo-beta node infra/beta/settingsDoor.mjs
import { createServer } from 'node:http';
import { execFile } from 'node:child_process';
import { readFileSync, renameSync, existsSync, openSync, writeSync, fsyncSync, closeSync, rmSync } from 'node:fs';
import { join } from 'node:path';
import { TextEncoder } from 'node:util';
import { isMain } from '../../tools/lib/isMain.mjs';
import { timingSafeEqual } from '../../server-account/src/password.js';
import { RESTART_SETTINGS, RESTART_UNITS, restartValueRefusal, SETTINGS_DOOR_HEADER, SETTINGS_DOOR_KEY_VAR } from '../../server-account/src/restartSettings.js';

/** The door's own port on 127.0.0.1, and the folder of the env files it writes. */
export const DOOR_PORT = 8792;
export const DOOR_DIR = '/srv/dfo/beta/secrets';
/** The start of the units' names the door restarts, a box with no realm named being the beta's. */
export const DOOR_UNIT_PREFIX = 'dfo-beta';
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

/** The value `name` holds in an env file's text, or null when no line sets it. @param {string} text @param {string} name */
export function envValueOf(text, name) {
  let found = null;
  for (const line of String(text ?? '').split(/\r?\n/)) {
    const match = new RegExp(`^\\s*(?:export\\s+)?${name}\\s*=(.*)$`).exec(line);
    if (match && !line.trim().startsWith('#')) {
      const value = match[1].trim();
      found = /^(["']).*\1$/.test(value) ? value.slice(1, -1) : value;
    }
  }
  return found;
}

/**
 * The door's handler, apart from the network and the system, so a test can drive it. `unitPrefix` starts the names of
 * the units it restarts, the realm's own.
 * @param {{ dir: string, key: string, restart: (unit: string) => Promise<void>, unitPrefix?: string, later?: (work: () => void) => void, log?: (line: string) => void }} deps
 */
export function createSettingsDoor({ dir, key, restart, unitPrefix = DOOR_UNIT_PREFIX, later = (work) => setTimeout(work, RESTART_AFTER_MS), log = (line) => console.info(line) }) {
  let restarting = false;
  const read = (file) => (existsSync(join(dir, file)) ? readFileSync(join(dir, file), 'utf8') : '');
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

  /** Every setting's value as its first file holds it, and whether the last save's restarts are still running. */
  const look = () => ({
    ok: true,
    restarting,
    values: Object.fromEntries(RESTART_SETTINGS.filter((setting) => setting.files.length).map((setting) => [setting.name, envValueOf(read(setting.files[0]), setting.name)])),
  });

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
  const answer = createSettingsDoor({ dir, key, restart: systemRestart, unitPrefix });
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
