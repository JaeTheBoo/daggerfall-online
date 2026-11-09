#!/usr/bin/env node
// The beta deploy's check of the relay before it stops or restarts any unit. A relay whose homes are on with no judge
// to ask refuses every act and boots no record, so the deploy stops here instead. Run from the repository's root as
// the beta's user, once the configs and keys are written:
//
//   node infra/beta/relayPreflight.mjs --toml server/wrangler.beta.toml --env-file /srv/dfo/beta/secrets/relay.env \
//     --judge 127.0.0.1:8791
//
// It reads the relay's settings as its units hand them on, and says names, never values.
import { readFileSync } from 'node:fs';

import { isMain } from '../../tools/lib/isMain.mjs';
import { charHomesOn } from '../../server/src/characterHome.js';
import { judgeOn } from '../../server/src/homeActs.js';
import { wranglerConfig } from '../relay/relayConfig.mjs';

/**
 * An env file's names and values as systemd hands them to a unit: NAME=value, with one pair of quotes taken off.
 * @param {string} text @returns {Record<string, string>}
 */
export function envValues(text) {
  const out = /** @type {Record<string, string>} */ ({});
  for (const raw of text.split(/\r?\n/)) {
    const line = raw.trim();
    if (!line || line.startsWith('#') || line.startsWith(';')) continue;
    const m = /^(?:export\s+)?([A-Za-z_][A-Za-z0-9_]*)\s*=(.*)$/.exec(line);
    if (!m) throw new Error('an env file line that is not NAME=value');
    const value = m[2].trim();
    out[m[1]] = /^(["']).*\1$/.test(value) ? value.slice(1, -1) : value;
  }
  return out;
}

/**
 * Why the beta's relay would not start, or null: its homes on (characterHome.js charHomesOn) with no judge to ask
 * (homeActs.js judgeOn). A relay process reads the toml's vars with the env file's names over them, and binds JUDGE
 * to `address`, relay.conf's RELAY_JUDGE, unless the env file names a RELAY_JUDGE of its own.
 * @param {string} toml @param {string} envText @param {string | null} address
 */
export function relayStartRefusal(toml, envText, address) {
  const env = envValues(envText);
  const settings = /** @type {Record<string, unknown>} */ ({ ...wranglerConfig(toml).vars, ...env });
  const judge = (env.RELAY_JUDGE ?? address) || null;
  const keyed = typeof settings.GS_JUDGE_KEY === 'string' && settings.GS_JUDGE_KEY.length > 0;
  if (!charHomesOn(settings) || judgeOn(settings) || (keyed && judge)) return null;
  const wants = [...(keyed ? [] : ['GS_JUDGE_KEY']), ...(judge || settings.GS_JUDGE_URL ? [] : ['a judge address (RELAY_JUDGE or GS_JUDGE_URL)'])];
  return `the relay's homes are on (CHAR_HOME on, VAULT_KEY set) with no judge to ask: set ${wants.join(' and ')}`;
}

/** `--name value` pairs. @param {string[]} argv */
function argsOf(argv) {
  const out = /** @type {Record<string, string>} */ ({});
  for (let i = 0; i < argv.length; i++) if (argv[i].startsWith('--')) out[argv[i].slice(2)] = argv[++i] ?? '';
  return out;
}

if (isMain(import.meta.url)) {
  const a = argsOf(process.argv.slice(2));
  if (!a['env-file']) throw new Error("--env-file names the relay's env file");
  const toml = readFileSync(a.toml || 'server/wrangler.beta.toml', 'utf8');
  const refused = relayStartRefusal(toml, readFileSync(a['env-file'], 'utf8'), a.judge || null);
  if (refused) {
    console.error(`the relay would not start, so no unit is stopped: ${refused}`);
    process.exit(1);
  }
  console.log('-- the relay has a judge to ask, or its homes are off');
}
