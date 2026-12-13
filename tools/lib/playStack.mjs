// The play fleet's local stack, stood as the beta stands its own (infra/realm/realm-stack.sh, vault-stack.sh): the account
// service under plain Node over one database file (infra/accounts/node/serve.mjs), the relay in workerd
// (infra/relay/relayRun.mjs), and the game server under Node (game-server/src/gameServer.js), each with the beta's
// strict settings (handoff section 18) and throwaway keys that never leave the run's state folder. Every line any of
// the three prints is kept with its time, for the judge. Every address is 127.0.0.1: no line of a config names a live
// or beta host (localToml).
import { spawn, execFileSync } from 'node:child_process';
import { randomBytes } from 'node:crypto';
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { request as httpRequest } from 'node:http';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';

import { startRelay } from '../../infra/relay/relayRun.mjs';
import { realmAccountToml, realmRelayToml, tideEnv } from '../../infra/realm/realmConfigs.mjs';
import { gatePublicKeyOf } from '../gatePublicKey.mjs';
import { devSpawnOptions, killTree } from './wranglerLaunch.mjs';

const ROOT = join(dirname(fileURLToPath(import.meta.url)), '..', '..');
const sleep = (/** @type {number} */ ms) => new Promise((r) => setTimeout(r, ms));

/** The beta's strict settings, by the side that reads each: a local stack plays under the rules the beta enforces. */
export const BETA_SETTINGS = Object.freeze({
  relay: Object.freeze({
    CLAIMS: 'on',
    MOVES: 'on',
    EVENT_KILLS: 'server',
    STOCK_LAW: 'all',
    HANDOVER: 'on',
    ARENA_PVP: 'queue',
    BOSS_BLOWS: 'server',
    GS_REACH: 'all',
    OWN_MODE: 'skills:server,guilds:server,fleet:server,law:server,standing:server',
    CHAR_HOME: 'on',
    GS_GRANT_AUDIENCE: 'beta',
  }),
  gs: Object.freeze({
    GS_VITALS: 'all',
    GS_VIT_BANK: 'off',
    GS_RISE: 'refuse',
    GS_DECLARED: 'refuse',
    GS_CELL_PACE: 'own',
    GS_EVENT_ASKS: 'server',
    GS_PLACES: 'on',
    GS_GRANTS: 'on',
    GS_MEMORY: 'on',
    GS_FOE_SPELLS: 'server',
    GS_HELD_SWINGS: 'log',
    GS_REACH: 'all',
    GS_ENFORCE: '1',
    GS_FOES: '1',
    GS_CHARACTERS: 'load',
    GS_GRANT_AUDIENCE: 'beta',
  }),
  accounts: Object.freeze({ HANDOVER: 'on', LOST_SPOILS: 'home', GATHER_SPAWNS: 'on' }),
});

/** The ports a stack at `base` takes: the account service's supervisor and its one process, the relay, the game server. */
export const stackPorts = (/** @type {number} */ base) => ({
  accountBase: base,
  account: base + 1,
  accountCtl: base + 2,
  relay: base + 3,
  relayDoor: base + 4,
  gs: base + 5,
  judge: base + 6,
});

/**
 * A config's text with every https address on a live or beta host put on this machine: the account service's own
 * routes at `accounts`, the relay's at `relay`. Answers the text and how many such hosts were left (must be 0).
 * @param {string} toml @param {{ accounts: string, relay: string }} at
 */
export function localToml(toml, at) {
  const text = toml
    .replace(
      /https:\/\/(?:daggerfall-accounts\.mackcothran\.workers\.dev|beta-accounts\.daggerfalljs\.dev)/g,
      at.accounts,
    )
    .replace(/https:\/\/(?:daggerfall-online\.mackcothran\.workers\.dev|beta-relay\.daggerfalljs\.dev)/g, at.relay)
    .replace(/wss:\/\/beta-gs\.daggerfalljs\.dev/g, 'ws://127.0.0.1:1')
    // the pages a player is sent to for a Discord sign-in, which a local stack's guests never open
    .replace(/https:\/\/(?:staff\.)?beta\.daggerfalljs\.dev/g, 'http://127.0.0.1:1');
  const left = text.split('\n').filter((l) => !/^\s*#/.test(l) && /workers\.dev|daggerfalljs\.dev/.test(l)).length;
  return { text, left };
}

/** Two lines a key tool prints with `--pipe`: the private half, then the public. @param {string} tool */
function keyPair(tool) {
  const out = execFileSync(process.execPath, [join(ROOT, 'tools', tool), '--pipe'], { encoding: 'utf8' });
  const [priv, pub] = out.split('\n').map((s) => s.trim());
  if (!priv || !pub) throw new Error(`${tool} gave no pair`);
  return { priv, pub };
}

const envText = (/** @type {Record<string, string>} */ e) =>
  Object.entries(e)
    .map(([k, v]) => `${k}=${v}\n`)
    .join('');

/** Whether 127.0.0.1:`port` answers `path` with 200. @param {number} port @param {string} path */
function answers(port, path) {
  return new Promise((resolve) => {
    const req = httpRequest({ host: '127.0.0.1', port, path, timeout: 1500 }, (r) => {
      r.resume();
      resolve(r.statusCode === 200);
    });
    req.on('timeout', () => {
      req.destroy();
      resolve(false);
    });
    req.on('error', () => resolve(false));
    req.end();
  });
}

/**
 * The stack, stood in `state`: answers its addresses, its build, the lines its servers printed (`lines`, each
 * `[ms, side, text]`, kept as they come and handed to `onLine`) and `stop()`. `build` is the commit the game server
 * plays (its page gate, GS_BUILD), `workers` its room workers, `spawns` the account service's GATHER_SPAWNS.
 * @param {{ state: string, base: number, arena2: string, build: string, workers?: number, spawns?: string, onLine?: (row: [number, string, string]) => void }} o
 */
export async function standStack({
  state,
  base,
  arena2,
  build,
  workers = 2,
  spawns = BETA_SETTINGS.accounts.GATHER_SPAWNS,
  onLine = () => {},
}) {
  const P = stackPorts(base);
  mkdirSync(state, { recursive: true });
  const lines = /** @type {[number, string, string][]} */ ([]);
  const hear = (/** @type {string} */ side) => {
    let rest = '';
    return (/** @type {Buffer|string} */ d) => {
      const parts = (rest + String(d)).split(/\r?\n/);
      rest = parts.pop() ?? '';
      for (const text of parts) {
        if (!text) continue;
        const row = /** @type {[number, string, string]} */ ([Date.now(), side, text]);
        lines.push(row);
        onLine(row);
      }
    };
  };
  const id = keyPair('mintIdentityKeys.mjs');
  const gate = keyPair('mintGateKeys.mjs');
  const grant = keyPair('mintGateKeys.mjs');
  const vaultKey = randomBytes(32).toString('hex');
  const judgeKey = randomBytes(32).toString('hex');
  const passKey = randomBytes(32).toString('hex');
  const at = { accounts: `http://127.0.0.1:${P.account}`, relay: `http://127.0.0.1:${P.relay}` };

  // the account service's config: the beta's (guests let in beside Discord, as a load test's hours run it), local
  const acctToml = localToml(
    realmAccountToml(readFileSync(join(ROOT, 'server-account/wrangler.toml'), 'utf8'), {
      signIn: 'on',
      ownMode: BETA_SETTINGS.relay.OWN_MODE,
      eventKills: BETA_SETTINGS.relay.EVENT_KILLS,
    }),
    at,
  );
  const relayToml = localToml(
    realmRelayToml(readFileSync(join(ROOT, 'server/wrangler.toml'), 'utf8'), id.pub, { gsFoes: true }),
    at,
  );
  if (acctToml.left || relayToml.left)
    throw new Error(`a config still names a remote host (${acctToml.left + relayToml.left} lines): nothing started`);
  const relayVars = relayToml.text.replace(/^GAME_SERVER_FOES = ".*"$/m, `GAME_SERVER_FOES = "ws://127.0.0.1:${P.gs}"`);
  const acctTomlFile = join(state, 'account.toml');
  const relayTomlFile = join(state, 'relay.toml');
  writeFileSync(acctTomlFile, acctToml.text);
  writeFileSync(relayTomlFile, relayVars);
  const acctEnvFile = join(state, 'account.env');
  writeFileSync(
    acctEnvFile,
    envText({
      IDENTITY_PRIVATE_KEY: id.priv,
      IDENTITY_PUBLIC_KEY: id.pub,
      GATE_PUBLIC_KEY: gate.pub,
      VAULT_KEY: vaultKey,
      GS_GRANT_PUBLIC_KEY: grant.pub,
      // the judge the account service asks a harvest's ground of, as the box's account unit has it (realm-stack.sh)
      GS_JUDGE_KEY: judgeKey,
      ...BETA_SETTINGS.accounts,
      GATHER_SPAWNS: spawns,
    }),
    { mode: 0o600 },
  );

  /** @type {import('node:child_process').ChildProcess[]} */
  const kids = [];
  let relay = /** @type {any} */ (null);
  const killKids = () => {
    for (const k of kids.splice(0)) {
      try {
        killTree(/** @type {number} */ (k.pid), 'SIGKILL');
      } catch {
        /* gone */
      }
    }
  };
  // each server leads its own process group, so a fleet that exits at once (a second Ctrl-C) still takes them with it
  process.once('exit', killKids);
  const stop = async () => {
    killKids();
    process.off('exit', killKids);
    if (relay) await relay.stop().catch(() => {});
    relay = null;
  };
  try {
    const acct = spawn(
      process.execPath,
      [join(ROOT, 'infra/accounts/node/serve.mjs')],
      devSpawnOptions({
        cwd: ROOT,
        env: {
          ...process.env,
          ACCOUNT_PROCS: '1',
          ACCOUNT_CONFIG: acctTomlFile,
          ACCOUNT_DATA: join(state, 'accounts'),
          ACCOUNT_ENV_FILE: acctEnvFile,
          ACCOUNT_PORT_BASE: String(P.accountBase),
          ACCOUNT_CTL_PORT: String(P.accountCtl),
          ACCOUNTS_RELAY_URL: at.relay,
          ACCOUNT_JUDGE_URL: `http://127.0.0.1:${P.judge}`,
        },
        stdio: ['ignore', 'pipe', 'pipe'],
      }),
    );
    kids.push(acct);
    acct.stdout?.on('data', hear('accounts'));
    acct.stderr?.on('data', hear('accounts'));
    for (let i = 0; i < 120 && !(await answers(P.account, '/v1/health')); i++) {
      if (acct.exitCode != null) throw new Error(`the account service exited ${acct.exitCode}`);
      await sleep(500);
    }
    if (!(await answers(P.account, '/v1/health'))) throw new Error('the account service never answered');

    const gsEnv = {
      ...BETA_SETTINGS.gs,
      IDENTITY_PUBLIC_KEY: id.pub,
      GS_ACCOUNT_URL: at.accounts,
      GS_PORT: String(P.gs),
      GS_HOST: '127.0.0.1',
      GS_JUDGE_PORT: String(P.judge),
      ARENA2_PATH: arena2,
      GS_PASS_KEY: passKey,
      GS_JUDGE_KEY: judgeKey,
      GS_GRANT_KEY: grant.priv,
      GS_GRANT_PUBLIC_KEY: grant.pub,
      GS_SPAWN_KEY: gatePublicKeyOf(gate.priv),
      GS_HOME_URL: at.relay,
      GS_FEED_DIR: join(state, 'gs-feed'),
      GS_WORKERS: String(workers),
      GS_BUILD: build,
      ...Object.fromEntries(tideEnv(acctToml.text).map((l) => l.split('='))),
    };
    const gs = spawn(
      process.execPath,
      [join(ROOT, 'game-server/src/gameServer.js')],
      devSpawnOptions({ cwd: ROOT, env: { ...process.env, ...gsEnv }, stdio: ['ignore', 'pipe', 'pipe'] }),
    );
    kids.push(gs);
    gs.stdout?.on('data', hear('gs'));
    gs.stderr?.on('data', hear('gs'));
    for (let i = 0; i < 600 && !lines.some(([, s, t]) => s === 'gs' && /listening on/.test(t)); i++) {
      if (gs.exitCode != null)
        throw new Error(
          `the game server exited ${gs.exitCode}: ${lines
            .filter(([, s]) => s === 'gs')
            .slice(-5)
            .map((r) => r[2])
            .join(' | ')}`,
        );
      await sleep(250);
    }

    const relayEnv = {
      ...BETA_SETTINGS.relay,
      IDENTITY_PUBLIC_KEY: id.pub,
      GATE_SIGNING_KEY: gate.priv,
      VAULT_KEY: vaultKey,
      GS_PASS_KEY: passKey,
      GS_JUDGE_KEY: judgeKey,
      GS_GRANT_PUBLIC_KEY: grant.pub,
    };
    relay = await startRelay({
      procs: 1,
      state: join(state, 'relay'),
      out: join(state, 'relay-run'),
      toml: relayTomlFile,
      env: relayEnv,
      publicPort: P.relay,
      doorPort: P.relayDoor,
      accounts: `127.0.0.1:${P.account}`,
      judge: `127.0.0.1:${P.judge}`,
      log: (_p, text) => hear('relay')(text),
    });
  } catch (e) {
    await stop();
    throw e;
  }
  return {
    targets: { accounts: at.accounts, relay: `ws://127.0.0.1:${P.relay}`, gs: `ws://127.0.0.1:${P.gs}` },
    build,
    lines,
    ports: P,
    stop,
  };
}
