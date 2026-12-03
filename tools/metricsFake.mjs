#!/usr/bin/env node
// A feeder of made-up measure for the staff's metrics page: plausible batches posted through the account service's
// two real doors, so the page can be built with no game running. The seed and the minute alone decide every number:
// two runs tell one story, and a minute told again is a batch the service knows.
//   --stand [--state DIR] [--port 8960] [--history 48]   stand a local service with the measure on, an admin and a
//       plain account (sign-in in DIR/metrics-dev.json), and hours of older minutes written into its database
//   --url http://host:port [--audience beta]   feed a service that is up, with METRICS_FAKE_GS_KEY (the private
//       half of its GS_GRANT_PUBLIC_KEY) and METRICS_FAKE_VAULT_KEY (its VAULT_KEY) in the environment
//   both: [--seed 7] [--procs 3] [--back 28] [--once]
import { spawn, execFileSync } from 'node:child_process';
import { randomBytes } from 'node:crypto';
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';

import { METRICS_VERSION, METRIC_MINUTE_MS, METRIC_MAX_AGE_MS, metricMinuteOf } from '../src/net/metricsLaw.js';
import { sealGsMetrics, GS_METRICS_PATH, GS_METRICS_SIG_HEADER, VAULT_METRICS_PATH } from '../src/net/gsMetricsLaw.js';
import { VAULT_KEY_HEADER } from '../src/net/realm/vaultWire.js';
import { importReceiptKey } from '../src/net/gate/gateReceipt.js';
import { isMain } from './lib/isMain.mjs';

const ROOT = join(dirname(fileURLToPath(import.meta.url)), '..');
const sleep = (/** @type {number} */ ms) => new Promise((r) => setTimeout(r, ms));

/** Real rooms with their pixel on the world's map: towns, shops in them, dungeons, open cells, and one past the Bay. */
export const FAKE_PLACES = Object.freeze([
  ['town:m4326545', 241, 132],
  ['interior:m4326545.197384', 241, 132],
  ['interior:m4326545.131855', 241, 132],
  ['dungeon:m131233', 233, 131],
  ['dungeon:m16912457', 241, 135],
  ['dungeon:m36840401', 241, 140],
  ['town:m1291010263', 207, 213],
  ['dungeon:m1155736040', 288, 205],
  ['town:m6634853', 397, 343],
  ['interior:m7384454.65792', 422, 44],
  ['town:m630439035', 859, 244],
  ['dungeon:m587628343', 783, 425],
  ['dungeon:m2484750.m', 598, 387],
  ['dungeon:m476210950.m', 446, 157],
  ['dungeon:m24268118.s', 870, 150],
  ['dungeon:m57968501.s', 821, 296],
  ['dungeon:m210842348', 572, 78],
  ['world:26,21', 429, 343],
  ['world:41,7', 668, 115],
  ['world:93,-36', 1491, -563],
]);

const FIRST = [
  'Ysolde',
  'Brannoc',
  'Mirelle',
  'Teodric',
  'Ashka',
  'Corwen',
  'Lirael',
  'Dunmar',
  'Sefa',
  'Orlaith',
  'Garrik',
  'Nimue',
];
const HOUSE = ['Hawkmoor', 'Ashcroft', 'Wickham', 'Copperby'];
/** Made-up characters, two an account: `c` and `a` the ids an event carries, `cn` and `an` the names a stand writes. */
export const FAKE_CAST = Object.freeze(
  Array.from({ length: 24 }, (_, i) => {
    const owner = i >> 1;
    return Object.freeze({
      c: `rfa4e${i.toString(16).padStart(16, '0')}`,
      a: `fake-account-${owner.toString(16).padStart(4, '0')}`,
      cn: `${FIRST[i % FIRST.length]} ${HOUSE[i % HOUSE.length]}`,
      an: `fake_${FIRST[owner].toLowerCase()}`,
    });
  }),
);

/** Why each kind of event happens, as the servers word it. */
const WHYS = Object.freeze({
  cheat: ['sale-seat', 'item-source', 'gold-forged', 'act-unlawful', 'quest-step', 'blow-reach'],
  watch: ['gold-rise', 'loot-pace', 'xp-pace'],
  move: ['wall', 'speed', 'jump', 'place'],
  vitals: ['health-cut', 'rise-refused', 'pool-cut'],
  death: ['foe', 'fall', 'spell', 'drown'],
  error: ['uncaught', 'worker-exit'],
});
/** Each kind's events a seat a minute, for the game server and for the homes. */
const RATES = Object.freeze({
  gs: { move: 0.02, vitals: 0.01, death: 0.015, cheat: 0.003, watch: 0.004 },
  home: { cheat: 0.004, watch: 0.008 },
});

/** A stream of numbers in [0, 1) from the words it is named by. @param {...(string | number)} words */
function stream(...words) {
  let h = 2166136261;
  for (const ch of words.join('|')) h = Math.imul(h ^ ch.charCodeAt(0), 16777619);
  let s = h >>> 0;
  return () => {
    s = (s + 0x6d2b79f5) >>> 0;
    let t = Math.imul(s ^ (s >>> 15), 1 | s);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}
const pick = (/** @type {() => number} */ rand, /** @type {readonly any[]} */ list) =>
  list[Math.floor(rand() * list.length)];
const round2 = (/** @type {number} */ v) => Math.round(v * 100) / 100;
/** How many of something happen at a mean of `mean`, at most `most`. */
function count(/** @type {() => number} */ rand, /** @type {number} */ mean, most = 12) {
  let n = 0;
  for (let i = 0; i < most; i++) if (rand() < mean / most) n++;
  return n;
}

/**
 * A minute's scene, the same for every teller: the players seated (a day's curve under a three-hour wave), whether a
 * tick spike is on (four minutes of every forty-seven) and the room that is crowded then.
 * @param {number} seed @param {number} minute
 */
export function fakeScene(seed, minute) {
  const t = Math.floor(minute / METRIC_MINUTE_MS);
  const day = Math.sin((2 * Math.PI * (t % 1440)) / 1440 - 2.2);
  const wave = Math.sin((2 * Math.PI * t) / 170);
  const ripple = Math.sin((2 * Math.PI * t) / 23);
  const seats = Math.max(
    3,
    Math.round(70 + 45 * day + 22 * wave + 6 * ripple + 8 * (stream(seed, 'scene', t)() - 0.5)),
  );
  const turn = Math.floor(t / 47);
  const dungeons = FAKE_PLACES.filter(([room]) => room.startsWith('dungeon:'));
  return { seats, spike: t % 47 >= 20 && t % 47 < 24, crowd: dungeons[turn % dungeons.length] };
}

/** A minute's events of `src`: a scatter by kind at real places with the cast, and the slow room of a spike. */
function fakeEvents(
  /** @type {() => number} */ rand,
  /** @type {'gs' | 'home'} */ src,
  /** @type {any} */ scene,
  /** @type {number} */ minute,
  /** @type {number} */ share,
) {
  /** @type {any[]} */ const ev = [];
  const at = () => minute + Math.floor(rand() * METRIC_MINUTE_MS);
  for (const [k, rate] of Object.entries(RATES[src])) {
    for (let i = count(rand, rate * scene.seats * share); i > 0; i--) {
      const who = pick(rand, FAKE_CAST);
      const [r, x, y] = scene.spike && rand() < 0.5 ? scene.crowd : pick(rand, FAKE_PLACES);
      const w = pick(rand, WHYS[/** @type {keyof typeof WHYS} */ (k)]);
      const n = k === 'move' && rand() < 0.3 ? 2 + Math.floor(rand() * 20) : 1;
      const d =
        k === 'cheat'
          ? { asked: 100 + Math.floor(rand() * 9000), paid: 0 }
          : k === 'vitals'
            ? { cut: 1 + Math.floor(rand() * 80) }
            : undefined;
      ev.push({ at: at(), k, w, c: who.c, a: who.a, r, x, y, ...(n > 1 ? { n } : {}), ...(d ? { d } : {}) });
    }
  }
  if (src === 'gs' && scene.spike) {
    const [r, x, y] = scene.crowd;
    ev.push({ at: at(), k: 'slow', w: 'tick-budget', r, x, y, d: { ms: 40 + Math.floor(rand() * 30), budget: 50 } });
  }
  if (src === 'gs' && rand() < 0.01) ev.push({ at: at(), k: 'error', w: pick(rand, WHYS.error) });
  return ev.sort((a, b) => a.at - b.at);
}

/** The counters a minute's events stand for: one a kind and why, and the deaths. */
function tallyOf(/** @type {any[]} */ ev) {
  /** @type {Map<string, number>} */ const out = new Map();
  for (const e of ev) {
    const key = e.k === 'death' ? 'deaths' : e.k === 'slow' || e.k === 'error' ? null : `${e.k}.${e.w}`;
    if (key) out.set(key, (out.get(key) ?? 0) + (e.n ?? 1));
  }
  return [...out.entries()];
}

/**
 * ONE TELLER'S BATCH for a minute, as the law shapes it: the game server's (`src` gs), or one of `procs` relay
 * processes' homes (`src` home, `proc` which). `at` is when it was sealed, the minute's end when unnamed.
 * @param {{ seed?: number, src: 'gs' | 'home', minute: number, proc?: number, procs?: number, at?: number }} o
 */
export function fakeBatch({ seed = 7, src, minute, proc = 0, procs = 3, at = minute + METRIC_MINUTE_MS }) {
  const rand = stream(seed, src, proc, minute);
  const scene = fakeScene(seed, minute);
  const id = Array.from({ length: 16 }, () => Math.floor(rand() * 16).toString(16)).join('');
  const jit = (/** @type {number} */ v, spread = 0.15) => v * (1 + spread * (rand() - 0.5));
  const { seats, spike } = scene;
  if (src === 'home') {
    const homes = Math.floor(seats / procs) + (proc < seats % procs ? 1 : 0);
    const ev = fakeEvents(rand, 'home', scene, minute, homes / Math.max(1, seats));
    const rows = [
      ['homes', homes],
      ['gold.in.bank', Math.round(jit(homes * 18, 0.6))],
      ['gold.out.bank', Math.round(jit(homes * 21, 0.6))],
      ['gold.out.train', Math.round(jit(homes * 12, 0.5))],
      ['acts.claims', Math.round(jit(homes * 3))],
      ['net.in.frames', Math.round(jit(homes * 40))],
      ['events.told', ev.length],
      ...tallyOf(ev),
    ];
    return { v: METRICS_VERSION, src, id, at, minute, rows, ev, rooms: [] };
  }
  const ev = fakeEvents(rand, 'gs', scene, minute, 1);
  const loot = Math.round(jit(seats * 40, 0.5));
  const takes = Math.round(jit(seats * 0.8, 0.4));
  const p99 = spike ? 45 + rand() * 25 : 6 + seats * 0.08 + rand() * 2;
  const open = Math.min(FAKE_PLACES.length, 4 + Math.round(seats / 12));
  const from = Math.floor(minute / (10 * METRIC_MINUTE_MS)) % FAKE_PLACES.length;
  const rooms = Array.from({ length: open }, (_, i) => {
    const [room, x, y] = FAKE_PLACES[(from + i) % FAKE_PLACES.length];
    const crowded = spike && room === scene.crowd[0];
    const inRoom = crowded ? 38 : Math.max(1, Math.round(jit(seats / open, 0.8)));
    const mean = crowded ? 38 + rand() * 8 : 0.4 + inRoom * 0.12 + rand() * 0.3;
    return [
      room,
      x,
      y,
      inRoom,
      crowded ? 300 : Math.round(jit(inRoom * 4, 0.9)),
      round2(mean * 1200),
      round2(mean * (crowded ? 4.5 : 3)),
      1200,
    ];
  });
  if (spike && !rooms.some(([room]) => room === scene.crowd[0])) {
    const [room, x, y] = scene.crowd;
    rooms.push([room, x, y, 38, 300, round2(42 * 1200), round2(180 + rand() * 40), 1200]);
  }
  const rows = [
    ['seats', seats],
    ['rooms', rooms.length],
    ['main.busy', round2(spike ? 88 + rand() * 9 : 18 + seats * 0.45 + rand() * 4)],
    ['tick.p50', round2(2 + seats * 0.03 + rand())],
    ['tick.p99', round2(p99)],
    ['tick.most', round2(p99 * (1.4 + rand() * 0.5))],
    ['mem.rss', Math.round(900 + seats * 4 + rand() * 20)],
    ['mem.heap', Math.round(420 + seats * 2.5 + rand() * 15)],
    ['gold.in.loot', loot],
    ['gold.in.quest', count(rand, seats / 40, 6) * 500],
    ['gold.in.sale', Math.round(jit(seats * 25, 0.6))],
    ['gold.out.shop', Math.round(jit(seats * 30, 0.6))],
    ['gold.out.repair', Math.round(jit(seats * 6, 0.6))],
    ['loot.takes', takes],
    ['loot.pieces', Math.round(jit(takes * 1.6, 0.3))],
    ['loot.gold', loot],
    ['acts.asked', Math.round(jit(seats * 14))],
    ['acts.refused', ev.filter((e) => e.k === 'cheat').length],
    ['net.in.bytes', Math.round(jit(seats * 52_000))],
    ['net.out.bytes', Math.round(jit(seats * 210_000))],
    ['net.in.frames', Math.round(jit(seats * 1150))],
    ['net.out.frames', Math.round(jit(seats * 2300))],
    ['events.told', ev.length],
    ...tallyOf(ev),
  ];
  return { v: METRICS_VERSION, src, id, at, minute, rows, ev, rooms };
}

/** Every teller's batch for a minute: the game server's and each relay process's homes'. */
export function fakeMinute(
  /** @type {number} */ seed,
  /** @type {number} */ minute,
  procs = 3,
  /** @type {number | undefined} */ at = undefined,
) {
  return [
    fakeBatch({ seed, src: 'gs', minute, at }),
    ...Array.from({ length: procs }, (_, proc) => fakeBatch({ seed, src: 'home', minute, proc, procs, at })),
  ];
}

/**
 * A poster through the real doors of the service at `url`: `post(batch)` answers `{ status, body }`. The game
 * server's batch is signed with `gsKey` for `audience`; the homes' rides under `vaultKey`.
 * @param {{ url: string, gsKey: CryptoKey | null, vaultKey: string, audience: string, fetch?: typeof fetch }} o
 */
export function fakePoster({ url, gsKey, vaultKey, audience, fetch: ask = fetch }) {
  const base = url.replace(/\/+$/, '');
  return async (/** @type {any} */ batch) => {
    let res = null;
    if (batch.src === 'gs') {
      const sealed = await sealGsMetrics(batch, gsKey, {
        subtle: globalThis.crypto.subtle,
        nowMs: Date.now(),
        audience,
      });
      if (!sealed) return { status: 0, body: { error: 'not-sealed' } };
      res = await ask(`${base}${GS_METRICS_PATH}`, {
        method: 'POST',
        headers: { [GS_METRICS_SIG_HEADER]: sealed.sig },
        body: sealed.body,
      });
    } else {
      res = await ask(`${base}${VAULT_METRICS_PATH}`, {
        method: 'POST',
        headers: { 'content-type': 'application/json', [VAULT_KEY_HEADER]: vaultKey },
        body: JSON.stringify(batch),
      });
    }
    return { status: res.status, body: await res.json().catch(() => null) };
  };
}

/**
 * THE FEED: the last `back` minutes told at once, then one minute a minute until `stop()` (or none with `once`).
 * `say` hears a line a pass. Answers `{ stop, done }`.
 * @param {{ post: (batch: any) => Promise<{ status: number, body: any }>, seed: number, procs: number, back: number, once?: boolean, say?: (line: string) => void }} o
 */
export function fakeFeed({ post, seed, procs, back, once = false, say = () => {} }) {
  let stopped = false;
  const tell = async (/** @type {number[]} */ minutes) => {
    const tally = { kept: 0, known: 0, refused: 0 };
    for (const minute of minutes)
      for (const batch of fakeMinute(seed, minute, procs, Math.min(Date.now(), minute + METRIC_MINUTE_MS))) {
        const r = await post(batch);
        if (r.status >= 200 && r.status < 300) tally[r.body?.known ? 'known' : 'kept']++;
        else {
          tally.refused++;
          say(`refused ${r.status} ${r.body?.error ?? ''} (${batch.src}, minute ${new Date(minute).toISOString()})`);
        }
      }
    return tally;
  };
  const done = (async () => {
    const last = metricMinuteOf(Date.now()) - METRIC_MINUTE_MS;
    const first = await tell(Array.from({ length: back }, (_, i) => last - (back - 1 - i) * METRIC_MINUTE_MS));
    say(
      `back-dated ${back} minutes: ${first.kept} batches kept, ${first.known} known already, ${first.refused} refused`,
    );
    let told = last;
    while (!once && !stopped) {
      await sleep(1000);
      const ended = metricMinuteOf(Date.now() - 2000) - METRIC_MINUTE_MS;
      if (ended <= told) continue;
      const t = await tell(
        Array.from({ length: (ended - told) / METRIC_MINUTE_MS }, (_, i) => told + (i + 1) * METRIC_MINUTE_MS).slice(
          -back,
        ),
      );
      told = ended;
      say(
        `${new Date(ended).toISOString().slice(11, 16)}: ${t.kept} kept, ${t.refused} refused, ${fakeScene(seed, ended).seats} seated${fakeScene(seed, ended).spike ? ', a tick spike' : ''}`,
      );
    }
  })();
  return {
    stop: () => {
      stopped = true;
    },
    done,
  };
}

/** Two lines a key tool prints with `--pipe`: the private half, then the public. @param {string} tool */
function keyPair(tool) {
  const [priv, pub] = execFileSync(process.execPath, [join(ROOT, 'tools', tool), '--pipe'], { encoding: 'utf8' })
    .split('\n')
    .map((s) => s.trim());
  if (!priv || !pub) throw new Error(`${tool} gave no pair`);
  return { priv, pub };
}

/**
 * A LOCAL ACCOUNT SERVICE with the measure on, in `state`, at 127.0.0.1:`port`+1: throwaway keys, the beta's config
 * with every address local, guests let in, and `developer` named a developer. Answers its address, the keys the
 * doors ask, its database file and `stop()`.
 * @param {{ state: string, port: number, developer: string, say?: (line: string) => void }} o
 */
export async function standMetricsService({ state, port, developer, ownerKey = '', say = () => {} }) {
  const { realmAccountToml } = await import('../infra/realm/realmConfigs.mjs');
  const { localToml } = await import('./lib/playStack.mjs');
  const { killTree } = await import('./lib/wranglerLaunch.mjs');
  mkdirSync(state, { recursive: true });
  const url = `http://127.0.0.1:${port + 1}`;
  const id = keyPair('mintIdentityKeys.mjs');
  const gate = keyPair('mintGateKeys.mjs');
  const grant = keyPair('mintGateKeys.mjs');
  const vaultKey = randomBytes(32).toString('hex');
  const toml = localToml(
    realmAccountToml(readFileSync(join(ROOT, 'server-account/wrangler.toml'), 'utf8'), {
      signIn: 'on',
      developers: [developer],
    }),
    { accounts: url, relay: `http://127.0.0.1:${port + 3}` },
  );
  if (toml.left) throw new Error(`the config still names a remote host (${toml.left} lines): nothing started`);
  // the developer is the stand's owner too, its config key the one a staff session is opened with (staffSessionOf)
  if (ownerKey) {
    toml.text = toml.text
      .replace(/^OWNER_HANDLES = ""$/m, `OWNER_HANDLES = "${developer}"`)
      .replace(/^OWNER_KEYS = ""$/m, `OWNER_KEYS = "${developer}:${ownerKey}"`);
  }
  const tomlFile = join(state, 'account.toml');
  const envFile = join(state, 'account.env');
  writeFileSync(tomlFile, toml.text);
  const env = {
    IDENTITY_PRIVATE_KEY: id.priv,
    IDENTITY_PUBLIC_KEY: id.pub,
    GATE_PUBLIC_KEY: gate.pub,
    VAULT_KEY: vaultKey,
    GS_GRANT_PUBLIC_KEY: grant.pub,
    STAFF_METRICS: 'on',
  };
  writeFileSync(
    envFile,
    Object.entries(env)
      .map(([k, v]) => `${k}=${v}\n`)
      .join(''),
    { mode: 0o600 },
  );
  const kid = spawn(process.execPath, [join(ROOT, 'infra/accounts/node/serve.mjs')], {
    cwd: ROOT,
    env: {
      ...process.env,
      ACCOUNT_PROCS: '1',
      ACCOUNT_CONFIG: tomlFile,
      ACCOUNT_DATA: join(state, 'accounts'),
      ACCOUNT_ENV_FILE: envFile,
      ACCOUNT_PORT_BASE: String(port),
      ACCOUNT_CTL_PORT: String(port + 2),
    },
    stdio: ['ignore', 'pipe', 'pipe'],
    windowsHide: true,
  });
  /** @type {string[]} */ const tail = [];
  for (const pipe of [kid.stdout, kid.stderr])
    pipe?.on(
      'data',
      (d) => tail.push(...String(d).split(/\r?\n/).filter(Boolean)) && tail.splice(0, Math.max(0, tail.length - 12)),
    );
  const stop = () => {
    try {
      killTree(/** @type {number} */ (kid.pid), 'SIGKILL');
    } catch {
      /* gone */
    }
  };
  for (let i = 0; i < 120; i++) {
    if (kid.exitCode != null) throw new Error(`the account service exited ${kid.exitCode}: ${tail.join(' | ')}`);
    const up = await fetch(`${url}/v1/health`).then(
      (r) => r.status === 200,
      () => false,
    );
    if (up) {
      say(`the account service answers at ${url}`);
      return {
        url,
        gsKeyText: grant.priv,
        vaultKey,
        audience: 'beta',
        database: join(state, 'accounts', 'game.sqlite'),
        stop,
      };
    }
    await sleep(500);
  }
  stop();
  throw new Error(`the account service never answered: ${tail.join(' | ')}`);
}

/** An account made at the service as a page makes one: a guest, then a handle and a password. Answers its secret. */
async function register(/** @type {string} */ url, /** @type {string} */ handle, /** @type {string} */ password) {
  const { ACCEPTED } = await import('../src/net/legalLaw.js');
  const call = async (
    /** @type {string} */ path,
    /** @type {any} */ body,
    /** @type {string | null} */ bearer = null,
  ) => {
    const res = await fetch(`${url}${path}`, {
      method: 'POST',
      headers: { 'content-type': 'application/json', ...(bearer ? { authorization: `Bearer ${bearer}` } : {}) },
      body: JSON.stringify(body),
    });
    const said = await res.json().catch(() => null);
    if (res.status !== 200) throw new Error(`${path} answered ${res.status} ${said?.error ?? ''}`);
    return said;
  };
  const guest = await call('/v1/auth/guest', { ...ACCEPTED });
  await call('/v1/auth/register', { handle, password, ...ACCEPTED }, guest.secret);
  return guest.secret;
}

/**
 * A staff session for `handle` at the stand, opened at the extension's door (server-account/src/staff.js staffLogin)
 * with the owner's config key, as the Metrics tab reads with one. Answers the session's token.
 * @param {string} url @param {string} handle @param {string} password @param {CryptoKey} privateKey @param {string} pub
 */
async function staffSessionOf(url, handle, password, privateKey, pub) {
  const { staffWords } = await import('../server-account/src/staff.js');
  const ts = Math.floor(Date.now() / 1000);
  const words = new TextEncoder().encode(staffWords('login', handle.toLowerCase(), ts));
  const sig = Buffer.from(new Uint8Array(await globalThis.crypto.subtle.sign({ name: 'Ed25519' }, privateKey, words))).toString('base64url');
  const res = await fetch(`${url}/v1/staff/login`, {
    method: 'POST',
    headers: { 'content-type': 'application/json' },
    body: JSON.stringify({ handle, password, pub, ts, sig }),
  });
  const said = await res.json().catch(() => null);
  if (res.status !== 200 || typeof said?.session !== 'string') throw new Error(`/v1/staff/login answered ${res.status} ${said?.error ?? ''}`);
  return said.session;
}

/**
 * What a stand writes straight into its own database, with the service's own keeping: the cast as accounts and
 * characters, so an event's names are joined, and `hours` of minutes before the `back` the doors are fed, rolled into
 * hours. A minute that has rows already is left as it is, so a second stand on the same state adds nothing twice.
 * @param {{ database: string, seed: number, procs: number, hours: number, back: number, say?: (line: string) => void }} o
 */
export async function fakeHistory({ database, seed, procs, hours, back, say = () => {} }) {
  const { openDatabase } = await import('../infra/accounts/node/database.mjs');
  const { keepMetricBatch, rollMetricHours } = await import('../server-account/src/staffMetrics.js');
  const db = openDatabase(database);
  try {
    const nowS = Math.floor(Date.now() / 1000);
    for (const who of FAKE_CAST) {
      db.raw
        .prepare(
          'INSERT OR IGNORE INTO players (id, handle, handle_lc, guest_name, created_at, last_seen) VALUES (?, ?, ?, ?, ?, ?)',
        )
        .run(who.a, who.an, who.an, `Fake ${who.an.slice(5)}`, nowS, nowS);
      db.raw
        .prepare(
          'INSERT OR IGNORE INTO realm_characters (id, player, name, created_at, updated_at) VALUES (?, ?, ?, ?, ?)',
        )
        .run(who.c, who.a, who.cn, nowS, nowS);
    }
    const end = metricMinuteOf(Date.now()) - back * METRIC_MINUTE_MS;
    const told = db.raw.prepare('SELECT 1 AS n FROM metric_minutes WHERE minute = ? LIMIT 1');
    const minutes = Math.round(hours * 60);
    let kept = 0;
    for (let i = minutes; i > 0; i--) {
      const minute = end - i * METRIC_MINUTE_MS;
      if (told.get(minute)) continue;
      for (const batch of fakeMinute(seed, minute, procs))
        if (!(await keepMetricBatch({ db }, batch, batch.at)).known) kept++;
    }
    const rolled = await rollMetricHours({ db }, Date.now(), { from: 0, most: minutes / 60 + 48 });
    say(
      `history: ${kept} batches over ${hours} hours written, ${rolled} hours rolled up, ${FAKE_CAST.length} characters named`,
    );
  } finally {
    db.close();
  }
}

/** `--name value` and bare `--name` flags over the defaults. @param {string[]} argv */
export function parseFakeArgs(argv) {
  /** @type {Record<string, any>} */
  const o = {
    stand: false,
    once: false,
    url: '',
    state: join(tmpdir(), 'dfo-metrics-fake'),
    port: 8960,
    seed: 7,
    procs: 3,
    back: 28,
    history: 48,
    audience: '',
  };
  for (let i = 0; i < argv.length; i++) {
    const name = argv[i].replace(/^--/, '');
    if (!argv[i].startsWith('--') || !(name in o)) throw new Error(`unknown option ${argv[i]}`);
    if (typeof o[name] === 'boolean') o[name] = true;
    else if (typeof o[name] === 'number') o[name] = Number(argv[++i]);
    else o[name] = String(argv[++i] ?? '');
  }
  const whole = (/** @type {string} */ k, /** @type {number} */ lo, /** @type {number} */ hi) => {
    if (!(Number.isSafeInteger(o[k]) && o[k] >= lo && o[k] <= hi))
      throw new Error(`--${k} is a whole number from ${lo} to ${hi}`);
  };
  whole('seed', 0, 1e9);
  whole('procs', 1, 16);
  whole('back', 0, METRIC_MAX_AGE_MS / METRIC_MINUTE_MS - 1);
  whole('history', 0, 24 * 35);
  whole('port', 1024, 65000);
  if (o.stand === !!o.url) throw new Error('name one of --stand or --url');
  return o;
}

async function main() {
  const o = parseFakeArgs(process.argv.slice(2));
  const say = (/** @type {string} */ line) => console.log(`[metrics-fake] ${line}`);
  let stand = null;
  let target = {
    url: o.url,
    gsKeyText: process.env.METRICS_FAKE_GS_KEY ?? '',
    vaultKey: process.env.METRICS_FAKE_VAULT_KEY ?? '',
    audience: o.audience || process.env.GS_GRANT_AUDIENCE || 'live',
  };
  if (o.stand) {
    const ownerPair = await globalThis.crypto.subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
    const ownerKey = Buffer.from(new Uint8Array(await globalThis.crypto.subtle.exportKey('raw', ownerPair.publicKey))).toString('base64url');
    stand = await standMetricsService({ state: o.state, port: o.port, developer: 'metricsdev', ownerKey, say });
    target = stand;
    const password = randomBytes(12).toString('hex');
    const dev = { handle: 'metricsdev', password, secret: await register(stand.url, 'metricsdev', password) };
    const plain = { handle: 'metricsplain', password, secret: await register(stand.url, 'metricsplain', password) };
    const staff = await staffSessionOf(stand.url, 'metricsdev', password, ownerPair.privateKey, ownerKey);
    const file = join(o.state, 'metrics-dev.json');
    writeFileSync(
      file,
      JSON.stringify({ accounts: stand.url, header: 'x-staff-session: <staff>', staff, developer: dev, plain }, null, 2),
      { mode: 0o600 },
    );
    say(`an admin (metricsdev) with a staff session, and a plain account (metricsplain): both are in ${file}`);
    if (o.history)
      await fakeHistory({
        database: stand.database,
        seed: o.seed,
        procs: o.procs,
        hours: o.history,
        back: o.back,
        say,
      });
  }
  const gsKey = target.gsKeyText
    ? await importReceiptKey(target.gsKeyText, { subtle: globalThis.crypto.subtle })
    : null;
  if (!gsKey || !target.vaultKey)
    throw new Error(
      'METRICS_FAKE_GS_KEY (an Ed25519 private key, base64 PKCS8) and METRICS_FAKE_VAULT_KEY must both be set',
    );
  const feed = fakeFeed({
    post: fakePoster({ url: target.url, gsKey, vaultKey: target.vaultKey, audience: target.audience }),
    seed: o.seed,
    procs: o.procs,
    back: o.back,
    once: o.once,
    say,
  });
  const end = () => {
    feed.stop();
    stand?.stop();
    process.exit(0);
  };
  process.on('SIGINT', end);
  process.on('SIGTERM', end);
  await feed.done;
  if (o.once && !o.stand) return;
  if (o.once) say('fed once; the service stays up until this is stopped (Ctrl-C)');
  await new Promise(() => {});
}

if (isMain(import.meta.url))
  main().catch((e) => {
    console.error(`[metrics-fake] ${e?.message ?? e}`);
    process.exit(1);
  });
