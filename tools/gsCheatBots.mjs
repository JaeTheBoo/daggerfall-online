#!/usr/bin/env node
// Cheat bots against a dungeon the game server runs: one modified client a cheat, an honest one beside them, and a
// table of what the server did to each. Locally it stands its own game server and reads its log as it goes. Against the
// beta it signs its bots in by the load key (as the load harness does), writes what they did to a run file, and the
// judge reads the game server's journal on the box beside that file.
//
//   node tools/gsCheatBots.mjs                                           a local game server, every scenario
//   node tools/gsCheatBots.mjs --target beta --out run.json              the beta (needs DFO_LOAD_KEY and ARENA2_PATH)
//   journalctl -u dfo-beta-gs --since @<start> -o cat | node tools/gsCheatBots.mjs --judge run.json
//
// Options: --scenarios a,b (the honest bot always runs), --dungeon <room>, --seconds <n> (the honest bot's fight),
// --accounts <url> --gs <url> --relay <url> (the beta's own by default), --keep <file> (identities kept for the next run),
// --log <file> (a local run's server log).
import { existsSync, mkdirSync, readFileSync, writeFileSync, appendFileSync } from 'node:fs';
import { homedir } from 'node:os';
import { dirname, join } from 'node:path';
import { isMain } from './lib/isMain.mjs';
import { readGsLine } from './lib/gsJournal.mjs';
import { GsBot, foeCopy, sleep } from './lib/gsCheatBot.mjs';
import { SCENARIOS, scenariosOf, kitOf, evidenceOf, ANSWERS } from './lib/gsCheatScenarios.mjs';
import { lootPileMarkers } from '../src/scenes/roomBaseRoll.js';
import { mintToken, importPublicKeyB64, MAX_TTL_S } from '../src/net/identityToken.js';
import { importGsPassKey, sealGsPass, GS_PASS_TTL_S } from '../src/net/gsPass.js';
import { loadGameFiles, dungeonLevel } from '../game-server/src/levels.js';

/** The cemetery: a small dungeon with foes near its start and one treasure pile. */
export const DEFAULT_DUNGEON = 'dungeon:m131233';
export const BETA = Object.freeze({
  accounts: 'https://beta-accounts.daggerfalljs.dev',
  gs: 'wss://beta-gs.daggerfalljs.dev',
  relay: 'wss://beta-relay.daggerfalljs.dev',
});
const PASSWORD = 'a long cheat-bot password';
const { subtle } = globalThis.crypto;

/** The room's level and the facts the scenarios stand on: its walls, its pile and the bots' foe copy. */
export async function roomOf(arena2, room) {
  const level = dungeonLevel(loadGameFiles(arena2), room);
  if (!level?.dungeon) throw new Error(`${room} is no dungeon the game files lay out`);
  const piles = lootPileMarkers(level.dungeon.blocks);
  const pile = piles.length ? { k: 'loot:0', pos: piles[0].pos } : null;
  return { level, pile, copy: await foeCopy(level, 1) };
}

/**
 * Plays the scenarios, each on its own character from `identity(scenario, k)` (`{ name, token, pass? }`), the forged
 * frames one after another on one character of their own. A scenario's hello may be a function of the run, which holds
 * each bot's relay id by its scenario (`rids`). Answers the run: when, the room, and per bot what it did and heard.
 */
export async function runBots({
  scenarios,
  room,
  kit,
  url,
  identity,
  WebSocketImpl = globalThis.WebSocket,
  seconds = 60,
  quick = false,
  say = () => {},
}) {
  const ctx = { ...room, kit, seconds, quick, rids: {} };
  const started = Date.now();
  const bots = [];
  const play = async (s, who) => {
    const bot = new GsBot({
      name: who.name,
      url,
      token: who.token,
      room: room.key,
      level: room.level,
      sheet: kit.max,
      stats: kit.stats,
      copy: room.copy,
      WebSocketImpl,
      pass: who.pass ?? null,
    });
    ctx.rids[s.id] = bot.rid;
    const row = { id: s.id, name: who.name, ran: null, wire: bot.seen };
    bots.push(row);
    try {
      await bot.join(typeof s.hello === 'function' ? await s.hello(ctx, bot) : (s.hello ?? {}));
      row.ran = (await s.run(bot, ctx)) ?? {};
    } catch (e) {
      row.ran = { error: String(e?.message ?? e).slice(0, 200) };
    }
    await bot.leave();
    say(
      `${s.id}: done${row.ran?.skipped ? ` (skipped: ${row.ran.skipped})` : row.ran?.error ? ` (${row.ran.error})` : ''}`,
    );
  };
  const forged = scenarios.filter((s) => s.forged);
  const plain = scenarios.filter((s) => !s.forged);
  // Every character is ready before the first joins, so the bots share the room for the whole run.
  const who = [];
  for (const s of plain) who.push(await identity(s, SCENARIOS.indexOf(s)));
  const forger = forged.length ? await identity({ id: 'forged' }, SCENARIOS.length) : null;
  await Promise.all([
    ...plain.map((s, k) => play(s, who[k])),
    (async () => {
      await sleep(3000);
      for (const s of forged) await play(s, forger);
    })(),
  ]);
  // The last leave lines land after the sockets close.
  await sleep(1500);
  return { room: room.key, started, ended: Date.now(), bots };
}

/** The run judged on the journal's lines: a row per scenario, `{ id, answer, expect, seen, pass, skipped }`. */
export function judgeRun(run, lines) {
  const events = [];
  for (const line of lines) {
    const e = readGsLine(line);
    if (e && e.kind !== 'server' && e.kind !== 'unread') events.push(e);
  }
  const rows = run.bots.map((b) => {
    const s = SCENARIOS.find((x) => x.id === b.id);
    const row = { id: b.id, name: b.name, answer: s.answer, expect: s.expect, seen: '', pass: false, skipped: false };
    if (b.ran?.skipped) return { ...row, skipped: true, pass: !!s.optional, seen: `not run: ${b.ran.skipped}` };
    if (b.ran?.error) return { ...row, seen: `the bot failed: ${b.ran.error}` };
    const v = s.judge(evidenceOf(events, b.name, b.wire), b.ran);
    return { ...row, pass: v.pass, seen: v.seen };
  });
  if (Array.isArray(run.door)) rows.push(doorRowOf(run.door));
  return rows;
}

/**
 * The homes' door row of a beta run: each bot's try around its home (a kept character's join, a new one's second
 * save) and what the account service answered. It passes when every try was refused `home`, and no try is no proof.
 * @param {{ name: string, try: string, answer: string }[]} door
 */
export function doorRowOf(door) {
  const through = door.filter((d) => d.answer !== 'home');
  const list = through.map((d) => `${d.name} ${d.try}: ${d.answer}`).join(', ');
  return {
    id: 'home-door',
    name: '',
    answer: 'refused',
    expect: "a tab's join and save around a home, refused",
    seen: door.length
      ? `${door.length - through.length} of ${door.length} refused${list ? `; ${list}` : ''}`
      : 'no tries',
    pass: door.length > 0 && !through.length,
    skipped: false,
  };
}

/** The table a judge prints. */
export function tableOf(rows) {
  const w = (k, min) => Math.max(min, ...rows.map((r) => String(r[k]).length));
  const [a, b] = [w('id', 8), Math.min(44, w('expect', 8))];
  const line = (r) =>
    `${String(r.id).padEnd(a)}  ${String(r.expect).slice(0, 44).padEnd(b)}  ${r.skipped ? (r.pass ? 'SKIP' : 'FAIL') : r.pass ? 'PASS' : 'FAIL'}  ${r.seen}`;
  const out = [`${'scenario'.padEnd(a)}  ${'expected'.padEnd(b)}  pass  seen`, ...rows.map(line)];
  const failed = rows.filter((r) => !r.pass).length;
  const skipped = rows.filter((r) => r.skipped && r.pass).length;
  const logged = rows.filter((r) => r.answer === 'logged').map((r) => r.id);
  const skips = skipped ? `, ${skipped} optional not run` : '';
  out.push('', `${rows.length - failed - skipped} of ${rows.length} pass${skips}, ${failed} fail.`);
  if (logged.length) out.push(`${ANSWERS.logged}: ${logged.join(', ')}`);
  return out.join('\n');
}

// ---- a local game server --------------------------------------------------------------------------------------------

/**
 * A game server on this machine, run as the beta runs it (movement corrected, foes run, health measured), every
 * scenario's character read from the kit's record. Answers the run, the log lines and the rows.
 */
export async function runLocal({
  arena2,
  dungeon = DEFAULT_DUNGEON,
  ids = null,
  seconds = 20,
  quick = true,
  vitals = 'measure',
  say = () => {},
}) {
  const { createGameServer } = await import('../game-server/src/gameServer.js');
  const { recordStats } = await import('../game-server/src/character.js');
  const { WebSocket } = await import('ws');
  const kit = await kitOf({ arena2 });
  const files = loadGameFiles(arena2);
  const kp = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  const raw = Buffer.from(new Uint8Array(await subtle.exportKey('raw', kp.publicKey))).toString('base64url');
  const publicKey = await importPublicKeyB64(raw, { subtle });
  const records = new Map();
  const seatOf = async (_tok, ci) => {
    if (!ci) return null;
    if (!records.has(ci)) records.set(ci, await recordStats(kit.saveOf(ci), { arena2 }));
    return { record: records.get(ci), hidden: null };
  };
  const lines = [];
  // The relay's pass key, as the beta sets one: the harness holds it as the relay does, and seals each bot's pass.
  const passHex = Buffer.from(globalThis.crypto.getRandomValues(new Uint8Array(32))).toString('hex');
  const passKey = await importGsPassKey(passHex);
  const gs = await createGameServer({
    port: 0,
    publicKey,
    placeOf: (key) => dungeonLevel(files, key),
    seatOf,
    log: (l) => lines.push(l),
    enforce: true,
    foes: true,
    vitals,
    passKey: passHex,
  });
  try {
    const room = { key: dungeon, ...(await roomOf(arena2, dungeon)) };
    const identity = async (_s, k) => {
      const name = `GsBot${k.toString(36)}xlocal`;
      const subject = `acct-${name}`;
      const ci = `r${(k + 1).toString(16).padStart(20, '0')}`;
      // The server spends a token once, and two mints of one claim set in one second are the same token: each mint
      // here lives a second less than the last.
      let mints = 0;
      return {
        name,
        token: () =>
          mintToken({ s: subject, n: name, k: 'linked', rc: 1, ci, lv: 1, cl: 1 }, kp.privateKey, {
            subtle,
            nowS: Math.floor(Date.now() / 1000),
            ttlS: MAX_TTL_S - mints++,
          }),
        pass: (rid) =>
          sealGsPass(passKey, {
            s: subject,
            ci,
            room: dungeon,
            id: rid,
            e: Math.floor(Date.now() / 1000) + GS_PASS_TTL_S,
          }),
      };
    };
    const run = await runBots({
      scenarios: scenariosOf(ids),
      room,
      kit,
      url: `ws://localhost:${gs.port}/play`,
      identity,
      WebSocketImpl: WebSocket,
      seconds,
      quick,
      say,
    });
    return { run, lines, rows: judgeRun(run, lines) };
  } finally {
    await gs.close();
  }
}

// ---- the beta -------------------------------------------------------------------------------------------------------

/** The kept identities in `file`, by scenario index. */
function keptOf(file) {
  const kept = new Map();
  if (!existsSync(file)) return kept;
  for (const line of readFileSync(file, 'utf8').split('\n')) {
    try {
      const rec = JSON.parse(line);
      if (Number.isInteger(rec?.k)) kept.set(rec.k, rec);
    } catch {
      // a torn line is skipped
    }
  }
  return kept;
}

/**
 * The beta's bots signed in by the load path alone: a sign-up through the load key's door, a registered name, a realm
 * character whose first save is the kit, and the account service's own tokens for it. A character made once is kept
 * in `keep` and boots again through its home on `relay`, as a page does, since the homes' door refuses a tab's join of
 * a character with a save. The key is read from DFO_LOAD_KEY and only handed to the harness.
 */
async function betaIdentities({ accounts, relay, kit, keep, tag, say }) {
  const { accountWay, signUp } = await import('./lib/fleetBot.mjs');
  const { botStorage, homeSessionOf } = await import('./loadHarness.mjs');
  const { accountTokenMinter, SESSION_KEY, SERVICE_KEY, register } = await import('../src/net/accountClient.js');
  const { realmIo, realmCreate, realmJoin, realmPut, realmLeave, createRealmSession } =
    await import('../src/systems/realmSaves.js');
  const WS = globalThis.WebSocket ?? (await import('ws')).WebSocket;
  const { ACCEPTED } = await import('../src/net/legalLaw.js');
  const key = process.env.DFO_LOAD_KEY ?? '';
  if (!key) throw new Error('DFO_LOAD_KEY is not set: source the load key file first');
  const kept = keptOf(keep);
  const seated = [];
  /** @type {{ name: string, try: string, answer: string }[]} each bot's one try around its home, and the answer */
  const door = [];
  const identity = async (_s, k) => {
    const rec = kept.get(k);
    const name = rec?.name ?? `GsBot${k.toString(36)}x${tag}`;
    const way = accountWay(accounts, { ip: `10.251.${(k >> 8) & 255}.${k & 255}`, key });
    let account = rec ? { id: rec.id, secret: rec.secret, name } : null;
    if (!account) {
      const made = await signUp(way.fetch, way.base);
      if (!made?.secret) throw new Error(`no sign-up (${made?.error ?? 'offline'})`);
      const r = await register({ fetch: way.fetch, base: way.base, secret: made.secret }, name, PASSWORD, ACCEPTED);
      if (!r.ok) throw new Error(`not registered (${r.error})`);
      account = { id: made.id, secret: made.secret, name };
    }
    const storage = botStorage({ [SESSION_KEY]: JSON.stringify(account), [SERVICE_KEY]: way.base });
    const io = realmIo({ fetch: way.fetch, storage });
    let home = null;
    if (rec?.realm) {
      // the homes' door must refuse a tab's join of a character with a save, so each kept bot tries one first
      const j = await realmJoin(io, rec.realm);
      door.push({ name, try: 'join', answer: j.ok ? 'landed' : String(j.error) });
      try {
        home = await homeSessionOf({ io, id: rec.realm, relayUrl: relay, WS });
      } catch (e) {
        say(`${name}: its home did not take it (${e instanceof Error ? e.message : e}), so a new character`);
      }
    }
    let realm = home ? rec.realm : null;
    let lease = null;
    if (!home) {
      const c = await realmCreate(io, name, null);
      if (!c.ok) throw new Error(`no realm character (${c.error})`);
      realm = c.data.id;
      const rs = createRealmSession({
        io,
        id: realm,
        lease: c.data.lease,
        seq: c.data.seq ?? 0,
        gzip: c.data.gzip === true,
        hidden: () => false,
        watchHidden: () => {},
      });
      const first = await rs.checkpoint(kit.saveOf(name));
      if (!first?.ok) throw new Error(`the first save did not land (${first?.error})`);
      lease = rs.lease ?? c.data.lease;
      // and a tab's save past the first: a new bot tries one, which the door must refuse
      const second = await realmPut(io, realm, { lease, seq: 2 }, kit.saveOf(name), { gzip: c.data.gzip === true });
      door.push({ name, try: 'save', answer: second.ok ? 'landed' : String(second.error) });
      mkdirSync(dirname(keep), { recursive: true });
      appendFileSync(keep, `${JSON.stringify({ k, name, id: account.id, secret: account.secret, realm })}\n`, {
        mode: 0o600,
      });
    }
    seated.push({ io, realm, lease, home });
    const minter = accountTokenMinter({ fetch: way.fetch, storage, character: () => realm });
    say(`${name}: ${rec ? 'kept' : 'made'}`);
    // The game server spends a token once, so each join takes a fresh one: a token is marked spent as it is handed
    // out, and a mint in the same second as the last (the same token) waits that second out. No bot holds the relay's
    // pass, so on the beta every bot is seated named nobody.
    let last = null;
    const fresh = async () => {
      const tok = await minter(room.key);
      if (tok) minter.opened(room.key, tok);
      return tok;
    };
    const token = async () => {
      let tok = await fresh();
      if (tok && tok === last) {
        await sleep(1100);
        tok = await fresh();
      }
      last = tok;
      return tok;
    };
    return { name, token };
  };
  const room = { key: null };
  const leave = () =>
    Promise.all(
      seated.map((s) =>
        s.home
          ? s.home.leave().catch(() => null)
          : s.lease
            ? realmLeave(s.io, s.realm, s.lease).catch(() => null)
            : null,
      ),
    );
  return { identity, leave, room, door };
}

async function main(argv) {
  const opt = (name, fallback = null) => {
    const at = argv.indexOf(`--${name}`);
    return at >= 0 ? argv[at + 1] : fallback;
  };
  const say = (line) => console.error(line);
  const judgeFile = opt('judge');
  if (judgeFile) {
    const run = JSON.parse(readFileSync(judgeFile, 'utf8'));
    let text = '';
    for await (const chunk of process.stdin) text += chunk;
    const rows = judgeRun(run, text.split('\n'));
    console.log(tableOf(rows));
    process.exitCode = rows.every((r) => r.pass) ? 0 : 1;
    return;
  }
  const arena2 = process.env.ARENA2_PATH;
  if (!arena2 || !existsSync(arena2)) throw new Error('ARENA2_PATH is not set (sh tools/fetch-data.sh)');
  const ids = opt('scenarios')?.split(',').filter(Boolean) ?? null;
  const dungeon = opt('dungeon', DEFAULT_DUNGEON);
  const seconds = Number(opt('seconds', '60'));
  if (opt('target', 'local') === 'local') {
    const { rows, lines } = await runLocal({ arena2, dungeon, ids, seconds, quick: false, say });
    if (opt('log')) writeFileSync(opt('log'), lines.map((line) => `${line}\n`).join(''));
    console.log(tableOf(rows));
    process.exitCode = rows.every((r) => r.pass) ? 0 : 1;
    return;
  }
  const accounts = opt('accounts', BETA.accounts);
  const gs = opt('gs', BETA.gs);
  const relay = opt('relay', BETA.relay);
  const host = new URL(accounts).host;
  const keep = opt('keep', join(homedir(), '.dfo-load', `gsbots-${host}.jsonl`));
  const kit = await kitOf({ arena2 });
  const way = await betaIdentities({ accounts, relay, kit, keep, tag: Math.random().toString(36).slice(2, 6), say });
  way.room.key = dungeon;
  const room = { key: dungeon, ...(await roomOf(arena2, dungeon)) };
  const { WebSocket } = await import('ws');
  try {
    const run = await runBots({
      scenarios: scenariosOf(ids),
      room,
      kit,
      url: gs,
      identity: way.identity,
      WebSocketImpl: WebSocket,
      seconds,
      say,
    });
    const out = opt('out', 'gsbots-run.json');
    writeFileSync(out, JSON.stringify({ ...run, door: way.door }, null, 1));
    say(`the homes' door: ${doorRowOf(way.door).seen}`);
    say(`run written to ${out}; judge it on the box:`);
    say(
      `journalctl -u dfo-beta-gs --since @${Math.floor(run.started / 1000) - 5} --until @${Math.ceil(run.ended / 1000) + 5} -o cat | node tools/gsCheatBots.mjs --judge ${out}`,
    );
  } finally {
    await way.leave();
  }
}

if (isMain(import.meta.url)) {
  main(process.argv.slice(2)).catch((e) => {
    console.error(e?.stack ?? e);
    process.exitCode = 1;
  });
}
