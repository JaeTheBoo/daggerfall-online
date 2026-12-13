// The account host's settings, from the environment, and the service's own: the `[vars]` of its config file and the
// secrets file beside it.
import { readFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { parseEnvFile, PORT_BASE, CTL_BASE } from '../layout.mjs';
import { SYNC_MODES } from './database.mjs';

export const APP = resolve(dirname(fileURLToPath(import.meta.url)), '..', '..', '..');
/** The database's file and the objects' folder, inside the data folder. */
export const DATABASE_FILE = 'game.sqlite';
export const OBJECTS_DIR = 'objects';

/**
 * The settings. Every path resolves against the app's root. The names: ACCOUNT_PROCS, ACCOUNT_CONFIG, ACCOUNT_DATA,
 * ACCOUNT_RUN_DIR, ACCOUNT_ENV_FILE, ACCOUNT_PORT_BASE, ACCOUNT_CTL_PORT, ACCOUNT_BIND, ACCOUNTS_RELAY_URL,
 * ACCOUNT_JUDGE_URL (the game server's judge, none unless named), ACCOUNT_CRONS (off), ACCOUNT_DB_SYNC (normal or full).
 * @param {NodeJS.ProcessEnv} [env]
 */
export function settingsOf(env = process.env) {
  const at = (/** @type {string|undefined} */ p, /** @type {string} */ d) => resolve(APP, p || d);
  const procs = Math.trunc(Number(env.ACCOUNT_PROCS || 1));
  if (!(procs >= 1 && procs <= 256)) throw new Error(`ACCOUNT_PROCS=${env.ACCOUNT_PROCS}: 1 to 256`);
  const sync = env.ACCOUNT_DB_SYNC || 'normal';
  if (!SYNC_MODES.includes(sync)) throw new Error(`ACCOUNT_DB_SYNC=${sync}: ${SYNC_MODES.join(' or ')}`);
  const data = at(env.ACCOUNT_DATA, '.data/accounts');
  return {
    procs,
    sync,
    data,
    database: join(data, DATABASE_FILE),
    objects: join(data, OBJECTS_DIR),
    config: at(env.ACCOUNT_CONFIG, 'server-account/wrangler.toml'),
    migrations: join(APP, 'server-account', 'migrations'),
    run: at(env.ACCOUNT_RUN_DIR, join(data, 'run')),
    envFile: env.ACCOUNT_ENV_FILE ? resolve(APP, env.ACCOUNT_ENV_FILE) : null,
    bind: env.ACCOUNT_BIND || '127.0.0.1',
    portBase: Number(env.ACCOUNT_PORT_BASE || PORT_BASE),
    ctlPort: Number(env.ACCOUNT_CTL_PORT || CTL_BASE),
    relay: env.ACCOUNTS_RELAY_URL || null,
    judge: env.ACCOUNT_JUDGE_URL || null,
    crons: env.ACCOUNT_CRONS !== 'off',
  };
}

/**
 * The `[vars]` table of a wrangler config's text: each name and its value. It reads what that table holds here: one
 * line strings in either quote, and a string over many lines in three double quotes. @param {string} toml
 */
export function varsOf(toml) {
  /** @type {Record<string, string>} */
  const out = {};
  const lines = toml.split(/\r?\n/);
  let i = lines.findIndex((l) => l.trim() === '[vars]');
  if (i < 0) return out;
  for (i++; i < lines.length && !/^\s*\[/.test(lines[i]); i++) {
    const m = /^\s*([A-Za-z_][A-Za-z0-9_]*)\s*=\s*(.*)$/.exec(lines[i]);
    if (!m) continue;
    const [, name, said] = m;
    if (said.startsWith('"""')) {
      const held = [said.slice(3)];
      while (!held.at(-1).includes('"""')) {
        if (++i >= lines.length) throw new Error(`${name}: a string that never ends`);
        held.push(lines[i]);
      }
      held[held.length - 1] = held.at(-1).slice(0, held.at(-1).indexOf('"""'));
      const text = held.join('\n').replace(/^\n/, '');
      if (text.includes('\\')) throw new Error(`${name}: an escape in a string over many lines is not read here`);
      out[name] = text;
    } else if (said[0] === '"') {
      const end = /^"(?:[^"\\]|\\.)*"/.exec(said);
      if (!end) throw new Error(`${name}: a string that never ends`);
      out[name] = JSON.parse(end[0]);
    } else if (said[0] === "'") {
      const end = said.indexOf("'", 1);
      if (end < 0) throw new Error(`${name}: a string that never ends`);
      out[name] = said.slice(1, end);
    } else {
      out[name] = said.replace(/\s+#.*$/, '').trim();
    }
  }
  return out;
}

/** The service's vars and secrets: the config's `[vars]`, then the secrets file's names over them. */
export function serviceVars(/** @type {ReturnType<typeof settingsOf>} */ s) {
  const vars = varsOf(readFileSync(s.config, 'utf8'));
  const secrets = s.envFile ? parseEnvFile(readFileSync(s.envFile, 'utf8')) : {};
  for (const [k, v] of Object.entries(secrets)) if (!k.startsWith('DFO_')) vars[k] = v;
  return vars;
}
