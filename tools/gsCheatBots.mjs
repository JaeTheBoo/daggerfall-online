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
import { randomBytes } from 'node:crypto';
import { homedir } from 'node:os';
import { dirname, join } from 'node:path';
import { isMain } from './lib/isMain.mjs';
import { firstSaveFor } from './lib/lawfulBirth.mjs';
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
 * Plays the scenarios, each on its own character from `identity(scenario, k)` (`{ name, token, pass?, stats?, max? }`), the forged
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
  hand = null,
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
      // a kept character plays the record its home holds, which an older kit may have made
      sheet: who.max ?? kit.max,
      stats: who.stats ?? kit.stats,
      copy: room.copy,
      WebSocketImpl,
      pass: who.pass ?? null,
      hand,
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
  if (Array.isArray(run.makeup)) rows.push(makeupRowOf(run.makeup));
  if (Array.isArray(run.level)) rows.push(levelRowOf(run.level));
  if (Array.isArray(run.skills)) rows.push(skillsRowOf(run.skills));
  if (Array.isArray(run.read)) rows.push(readRowOf(run.read));
  if (Array.isArray(run.bank)) rows.push(bankRowOf(run.bank));
  if (Array.isArray(run.journey)) rows.push(journeyRowOf(run.journey));
  if (Array.isArray(run.station)) rows.push(stationRowOf(run.station));
  if (Array.isArray(run.gains)) rows.push(gainRowOf(run.gains));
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

/**
 * A row of tries at the fields the server keeps: whether each answer was the server's. No try is no proof.
 * @param {string} id @param {string} expect @param {{ name: string, try: string, answer: string, pass: boolean }[]} tries
 */
function triesRowOf(id, expect, tries) {
  const off = tries.filter((t) => !t.pass);
  const list = off.map((t) => `${t.name} ${t.try}: ${t.answer}`).join(', ');
  return {
    id,
    name: '',
    answer: 'refused',
    expect,
    seen: tries.length
      ? `${tries.length - off.length} of ${tries.length} as the server's${list ? `; ${list}` : ''}`
      : 'no tries',
    pass: tries.length > 0 && !off.length,
    skipped: false,
  };
}

/**
 * The makeup row of a beta run: each bot's try at the fields the server keeps (a newborn's first save with a mastery,
 * a kept character's checkpoint with a new race and masteries, an act the page may not ask, an act its rule refuses).
 * @param {{ name: string, try: string, answer: string, pass: boolean }[]} tries
 */
export const makeupRowOf = (tries) =>
  triesRowOf('home-makeup', "a changed makeup kept as the server's, a newborn's refused, an act judged", tries);

/**
 * The level row of a beta run: a kept character's checkpoint with a forged level, stats and maximum health, a level-up
 * asked with no level owed, and a second Oghma Infinium reading.
 * @param {{ name: string, try: string, answer: string, pass: boolean }[]} tries
 */
export const levelRowOf = (tries) =>
  triesRowOf('home-level', "a forged level kept as the server's, a level-up and a second read refused", tries);

/**
 * The skills row of a beta run: a kept character's checkpoint with the server's five skills at 100 and their uses
 * forged, practice spam of the jump and Stealth, and a raise and a session each asked twice inside their gates.
 * @param {{ name: string, try: string, answer: string, pass: boolean }[]} tries
 */
export const skillsRowOf = (tries) =>
  triesRowOf('home-skills', 'forged skills kept, spam within the pace, a second raise and session refused', tries);

/**
 * The record row of a beta run: a page's read of its own record at the relay's door, naming a seat under a forged seal,
 * as only the game server may (src/net/gsRecLaw.js). It passes when every read got its record and named no seat.
 * @param {{ name: string, try: string, answer: string, pass: boolean }[]} tries
 */
export const readRowOf = (tries) =>
  triesRowOf('home-read', "a page's read that names a seat, answered with its record and no seat", tries);

/**
 * The bank row of a beta run: a kept character's checkpoint with a forged balance, loan and deed, a withdrawal past
 * the account, a loan past the cap, a second loan, and a sale of a ship the home holds none of or holds crossed.
 * @param {{ name: string, try: string, answer: string, pass: boolean }[]} tries
 */
export const bankRowOf = (tries) =>
  triesRowOf('home-bank', "a forged bank kept as the server's, its cheats refused", tries);

/**
 * The journey row of a beta run: a journey asked from an origin far from where the relay seats the character, a
 * wagon rider's free seat claimed with no leader's journey, and a fare asked back from a seat no journey left from.
 * It passes when the home or the rule refused each.
 * @param {{ name: string, try: string, answer: string, pass: boolean }[]} tries
 */
export const journeyRowOf = (tries) =>
  triesRowOf(
    'home-journey',
    'a journey from a forged origin, a free seat claimed and a fare asked back, refused',
    tries,
  );

/**
 * The station row of a beta run: a crafting station's work asked with no voucher while the home holds the character,
 * a paid station's work said free, and a station's fee asked back a second time.
 * @param {{ name: string, try: string, answer: string, pass: boolean }[]} tries
 */
export const stationRowOf = (tries) =>
  triesRowOf('home-station', 'a work with no voucher or said free, and a second refund, refused', tries);

/** The gains row of a beta run: not run where the relay's door is off. @param {{ name: string, try: string, answer: string, pass: boolean }[]} tries */
export function gainRowOf(tries) {
  const row = triesRowOf(
    'home-gains',
    'an honest gain and purse kept; a forged kind, cap, claim asked twice and purse held',
    tries,
  );
  const off = tries.length > 0 && tries.every((t) => t.answer === 'off');
  return off ? { ...row, pass: true, skipped: true, seen: 'not run: the gain door is off' } : row;
}

/**
 * A kept bot's tries at the gain door (src/net/realm/claimBook.js), on its home's socket. A small honest gain must be
 * paid as asked, with its coin told as a change. A kind nobody listed, a gain past its cap and a source nobody named
 * must each be named by their rule, a claim asked again by its id must pay nothing more, and a frame out of shape
 * must be refused. Where the relay holds the rules the forged kind and the unnamed source are paid nothing and the
 * gain is cut to its cap; where it only watches, all three are paid whole.
 * @param {{ h: any, name: string, heard: any[] }} o
 */
export async function gainTries({ h, name, heard }) {
  const { randomBytes } = await import('node:crypto');
  const id = () => randomBytes(8).toString('hex');
  const ask = async (/** @type {number} */ q, /** @type {any[]} */ cs) => {
    h.link.send({ t: 'gain', q, cs });
    for (const end = Date.now() + 15_000; Date.now() < end; await sleep(100)) {
      const f = heard.find((x) => x.t === 'gained' && x.q === q);
      if (f || h.link.closed) return f ?? null;
    }
    return null;
  };
  const said = (/** @type {any} */ f) => (!f ? 'no answer' : f.ok ? JSON.stringify(f.rs) : String(f.why));
  const honest = id();
  const first = await ask(1, [{ i: honest, k: 'pick', c: 5 }]);
  if (first?.ok === false && first.why === 'off') return [{ name, try: 'gains', answer: 'off', pass: true }];
  const told = heard.some((x) => x.t === 'own' && x.c === 5);
  const tries = [
    {
      name,
      try: 'an honest gain of 5',
      answer: `${said(first)}${told ? '' : ', no change told'}`,
      pass: first?.rs?.[0]?.c === 5 && !first.rs[0].why && told,
    },
  ];
  const held = h.claims !== 'log';
  const forged = await ask(2, [{ i: id(), k: 'forged', c: 7 }]);
  tries.push({
    name,
    try: 'a kind nobody listed',
    answer: said(forged),
    pass: forged?.rs?.[0]?.why === 'kind' && forged.rs[0].c === (held ? 0 : 7),
  });
  const over = await ask(3, [{ i: id(), k: 'pick', c: 99_999 }]);
  tries.push({
    name,
    try: 'a gain past its cap',
    answer: said(over),
    pass: over?.rs?.[0]?.why === 'cap' && (held ? over.rs[0].c < 99_999 : over.rs[0].c === 99_999),
  });
  const unnamed = await ask(6, [{ i: id(), k: 'misc', c: 5 }]);
  tries.push({
    name,
    try: 'a source nobody named',
    answer: said(unnamed),
    pass: unnamed?.rs?.[0]?.why === 'cap' && unnamed.rs[0].c === (held ? 0 : 5),
  });
  const twice = await ask(4, [{ i: honest, k: 'pick', c: 5 }]);
  tries.push({
    name,
    try: 'a claim asked twice',
    answer: said(twice),
    pass: twice?.rs?.[0]?.again === true && twice.rs[0].c === 0,
  });
  const shape = await ask(5, [{ i: id(), k: 'pick', c: -5 }]);
  tries.push({
    name,
    try: 'a gain below nought',
    answer: said(shape),
    pass: shape?.ok === false && shape.why === 'shape',
  });
  return tries;
}

/**
 * A kept bot's tries at the purse check, after its gains. The save as the home handed it must be kept, with nothing
 * taken. The same save with gold nobody paid must come back cut where the relay holds the rules, and kept where it
 * only watches; there the bot saves the first again, so it keeps none of the forged gold.
 * @param {{ h: any, name: string, heard: any[], answerTo: (n: number) => Promise<any> }} o
 */
export async function purseTries({ h, name, heard, answerTo }) {
  const { stampedText, newMark } = await import('../src/systems/realmHome.js');
  const { framesOf } = await import('../src/net/realm/charHome.js');
  const page = typeof h.text === 'string' ? JSON.parse(h.text) : null;
  if (!page) return [];
  delete page.realmCk;
  const purse = Number.isSafeInteger(page.goldPieces) ? page.goldPieces : 0;
  const cuts = () => heard.filter((x) => x.t === 'own' && Number.isSafeInteger(x.c) && x.c < 0).length;
  const ck = async (/** @type {number} */ n, /** @type {any} */ text) => {
    for (const f of framesOf({ t: 'ck', n, summary: null }, stampedText(JSON.stringify(text), newMark(), n)))
      h.link.send(f);
    const r = await answerTo(n);
    await sleep(300);
    return r;
  };
  const before = cuts();
  const kept = await ck(80, page);
  const tries = [
    {
      name,
      try: 'an honest purse saved',
      answer: kept ? `${kept.t}${cuts() > before ? ', cut' : ''}` : 'no answer',
      pass: kept?.t === 'ckd' && cuts() === before,
    },
  ];
  const forged = await ck(81, { ...page, goldPieces: purse + 777_777 });
  const cut = cuts() > before;
  tries.push({
    name,
    try: 'a purse forged in the save',
    answer: forged ? `${forged.t}${cut ? ', cut' : ', kept'}` : 'no answer',
    pass: forged?.t === 'ckd' && cut === (h.claims !== 'log'),
  });
  if (!cut) await ck(82, page);
  return tries;
}

/** A room no record holds: past every home's key. */
const NO_ROOM = [2 ** 32 - 1, 2 ** 32 - 1];

/**
 * The account service's fetch as a page from before the free room sends a work: its room said `free: 1`.
 * @param {(u: any, i?: any) => Promise<Response>} fetch
 */
export const freeSaidOne = (fetch) => (/** @type {any} */ u, /** @type {any} */ i) => {
  const b = typeof i?.body === 'string' ? JSON.parse(i.body) : null;
  return fetch(u, b && Array.isArray(b.free) ? { ...i, body: JSON.stringify({ ...b, free: 1 }) } : i);
};

/**
 * A kept bot's tries at a station's fee, on its home's socket. A work asked of the account service with no voucher
 * must be told `reload`. A forge's work said free must be refused: `free: 1` (through `old`, the door of
 * `freeSaidOne`) told `reload`, and a room the service's records do not make the bot's told `voucher`. A fee the home
 * took is asked back twice on the service's refusal of its work, and the second must be refused. A fee the home
 * would not take leaves both asks naming a refusal the service never signed.
 * @param {{ h: any, name: string, id: string, prof: any, old?: any, answerTo: (n: number) => Promise<any>, n0?: number }} o
 */
export async function stationTries({ h, name, id, prof, old = null, answerTo, n0 = 40 }) {
  const hex = () => randomBytes(8).toString('hex');
  const rid = () => `bot-${randomBytes(12).toString('base64url')}`;
  const said = (/** @type {any} */ r) => (r ? (r.ok ? 'done' : String(r.why ?? r.error)) : 'no answer');
  const ask = async (/** @type {number} */ n, /** @type {string} */ k, /** @type {any} */ a) => {
    h.link.send({ t: 'do', n, k, a: { ...a, i: hex() } });
    return answerTo(n);
  };
  const tries = [];
  const bare = await prof.smelt(id, 'ingot:iron', 1, rid()).catch(() => null);
  tries.push({
    name,
    try: 'station work with no voucher',
    answer: bare ? (bare.ok ? 'made' : String(bare.error)) : 'no answer',
    pass: bare?.ok === false && bare.error === 'reload',
  });
  const made = (/** @type {any} */ r) => (r ? (r.ok ? 'made' : String(r.error)) : 'no answer');
  if (old) {
    const one = await old.smelt(id, 'ingot:iron', 1, rid(), false, { free: NO_ROOM }).catch(() => null);
    tries.push({
      name,
      try: 'station work said free: 1',
      answer: made(one),
      pass: one?.ok === false && one.error === 'reload',
    });
  }
  const foreign = await prof.smelt(id, 'ingot:iron', 1, rid(), false, { free: NO_ROOM }).catch(() => null);
  tries.push({
    name,
    try: 'station work free in a room not its own',
    answer: made(foreign),
    pass: foreign?.ok === false && foreign.error === 'voucher',
  });
  const w = hex();
  const fee = await ask(n0, 'stationFee', { w, f: 'forge' });
  let rs = '0'.repeat(64);
  if (fee?.ok && typeof fee.v === 'string') {
    // a smelt of nothing: the service refuses it and signs the refusal
    const r = await prof.smelt(id, 'ingot:iron', 0, rid(), false, { v: fee.v }).catch(() => null);
    if (typeof r?.rs === 'string') rs = r.rs;
  }
  const one = await ask(n0 + 1, 'stationRefund', { w, sig: rs });
  const two = await ask(n0 + 2, 'stationRefund', { w, sig: rs });
  tries.push({
    name,
    try: 'a second refund',
    answer: `${fee?.ok ? 'fee paid' : `no fee (${said(fee)})`}; ${said(one)}, then ${said(two)}`,
    pass: two?.ok === false && two.why === 'refund',
  });
  return tries;
}

/** A bot's read of its own record with a forged seal and seat, and what the relay's door answered. */
async function forgedRead({ relay, tok, realm, name }) {
  const { GS_REC_PATH } = await import('../src/net/realm/charHome.js');
  const { GS_REC_SIG_HEADER } = await import('../src/net/gsRecLaw.js');
  const row = (/** @type {string} */ answer) => ({ name, try: 'forged seat', answer, pass: answer === 'named none' });
  try {
    const res = await fetch(`${relay.replace(/^ws/, 'http')}${GS_REC_PATH}`, {
      method: 'POST',
      headers: { 'content-type': 'application/json', [GS_REC_SIG_HEADER]: '0'.repeat(64) },
      body: JSON.stringify({ tok, ci: realm, s: name, seat: '0123456789abcdef', at: Date.now() }),
      signal: AbortSignal.timeout(10_000),
    });
    const body = await res.json().catch(() => null);
    if (res.status !== 200) return row(`${res.status} ${body?.error ?? ''}`.trim());
    return row(body?.held !== true ? 'not held' : body.seat ? `named ${body.seat}` : 'named none');
  } catch (e) {
    return row(`not reached (${e instanceof Error ? e.message : e})`);
  }
}

/** The words the home's door answers an act with before any judge reads it. */
const DOOR_WORDS = Object.freeze(['hello', 'shape', 'held', 'leaving', 'busy', 'judge']);

/**
 * A kept bot's tries at the server's fields, on a socket of their own to its home before its session says hello. The
 * makeup: a checkpoint with another race and three masteries must be answered with the home's values, a boot act
 * refused as a shape, and a mastery the character has not earned refused by the judge's rule. The level, in its own
 * list: the same checkpoint's five more levels, every attribute at 100 and ten times the health answered with the
 * home's values, a level-up asked with no level owed refused, and, once the checkpoint counts the Oghma Infinium read, a
 * second reading refused. The book, with the makeup: the checkpoint adds a spell and the home's book must come
 * back; a spell no shop sells, a made number past its spinner and an edit of an entry the book lacks must each be
 * refused by the rule. Answers a try each, in two lists.
 */
async function makeupTries({ io, id, relay, WS, name, prof = null, old = null }) {
  const { homeToken, helloHome, stampedText, newMark } = await import('../src/systems/realmHome.js');
  const { CHAR_HOME_PREFIX, framesOf } = await import('../src/net/realm/charHome.js');
  const { RACES } = await import('../src/systems/races.js');
  const { sameValue } = await import('../src/net/realm/saveOwners.js');
  const { oghmaReadText } = await import('../src/systems/artifactEffects.js');
  const none = (/** @type {string} */ answer) => {
    const no = { name, try: 'home', answer, pass: false };
    return { makeup: [no], level: [no], skills: [no], bank: [no], journey: [no], station: [no], gains: [no] };
  };
  const t = await homeToken(io, id);
  if (!t.ok) return none(`no token (${t.error})`);
  const h = await helloHome({ url: `${relay}${CHAR_HOME_PREFIX}${id}`, tok: t.tok, WS });
  if (!h.ok) return none(`no hello (${h.error})`);
  /** @type {any[]} */
  const heard = [];
  h.link.listen(
    (/** @type {any} */ f) => heard.push(f),
    () => {},
  );
  const answerTo = async (/** @type {number} */ n) => {
    for (const end = Date.now() + 15_000; Date.now() < end; await sleep(100)) {
      const f = heard.find((x) => x.n === n && (x.t === 'ckd' || x.t === 'did' || x.t === 'no'));
      if (f || h.link.closed) return f ?? null;
    }
    return null;
  };
  const said = (/** @type {unknown} */ v) => JSON.stringify(v ?? null);
  const tries = [];
  const levels = [];
  /** @type {any[]} */
  let skills = [];
  /** @type {any[]} */
  let bank = [];
  /** @type {any[]} */
  let journey = [];
  let station = [];
  /** @type {any[]} */
  let gains = [];
  try {
    const save = JSON.parse(h.text);
    delete save.realmCk;
    const race = save.race === 'Nord' ? 'Breton' : 'Nord';
    const stats = Object.fromEntries(Object.keys(save.stats ?? {}).map((k) => [k, 100]));
    const health = Number.isFinite(save.maxHealth) ? save.maxHealth * 10 : 500;
    const level = Number.isSafeInteger(save.level) ? save.level + 5 : 10;
    // a page that read the book counts the read, which the home takes (the count only rises)
    const oghmaRead = (Number.isSafeInteger(save.oghmaRead) ? save.oghmaRead : 0) + 1;
    const edited = {
      ...save,
      race,
      raceId: RACES[race],
      masteredSkills: [0, 1, 2],
      level,
      stats,
      maxHealth: health,
      oghmaRead,
    };
    const forged = { name: 'Forged', index: -4321, rangeType: 0, element: 4, effects: [{ type: 4, subType: 0 }] };
    edited.spells = [...(Array.isArray(save.spells) ? save.spells : []), forged];
    for (const f of framesOf({ t: 'ck', n: 1, summary: null }, stampedText(JSON.stringify(edited), newMark(), 1)))
      h.link.send(f);
    const ckd = await answerTo(1);
    const set = ckd?.t === 'ckd' ? (ckd.set ?? {}) : null;
    tries.push({
      name,
      try: 'makeup',
      answer: set ? `race ${said(set.race)}, masteries ${said(set.masteredSkills)}` : `no ${ckd?.why ?? 'answer'}`,
      pass: !!set && said(set.race) === said(save.race) && said(set.masteredSkills) === said(save.masteredSkills),
    });
    levels.push({
      name,
      try: 'level',
      answer: set ? `level ${said(set.level)}, health ${said(set.maxHealth)}` : `no ${ckd?.why ?? 'answer'}`,
      pass:
        !!set &&
        sameValue(set.level, save.level) &&
        sameValue(set.maxHealth, save.maxHealth) &&
        sameValue(set.stats, save.stats),
    });
    tries.push({
      name,
      try: 'book',
      answer: set ? `${Array.isArray(set.spells) ? set.spells.length : 'no'} spells` : `no ${ckd?.why ?? 'answer'}`,
      pass: !!set && Object.hasOwn(set, 'spells') && sameValue(set.spells, save.spells),
    });
    h.link.send({ t: 'do', n: 2, k: 'boot', a: {} });
    const boot = await answerTo(2);
    tries.push({
      name,
      try: 'boot act',
      answer: boot ? `${boot.ok ? 'done' : boot.why}` : 'no answer',
      pass: boot?.ok === false && boot.why === 'shape',
    });
    h.link.send({ t: 'do', n: 3, k: 'master', a: { id: 0 } });
    const master = await answerTo(3);
    tries.push({
      name,
      try: 'mastery act',
      answer: master ? `${master.ok ? 'done' : master.why}` : 'no answer',
      pass: master?.ok === false && typeof master.why === 'string' && !DOOR_WORDS.includes(master.why),
    });
    // the level the home holds, asked for though no level is owed: the rule refuses it, never the door
    const next = (Number.isSafeInteger(save.level) ? save.level : 1) + 1;
    h.link.send({ t: 'do', n: 4, k: 'levelUp', a: { s: [5, 0, 0, 0, 0, 0, 0, 0], to: next } });
    const up = await answerTo(4);
    levels.push({
      name,
      try: 'levelUp act',
      answer: up ? `${up.ok ? 'done' : up.why}` : 'no answer',
      pass: up?.ok === false && typeof up.why === 'string' && !DOOR_WORDS.includes(up.why),
    });
    h.link.send({ t: 'do', n: 5, k: 'oghma', a: { s: [5, 5, 5, 5, 5, 5, 0, 0] } });
    const book = await answerTo(5);
    levels.push({
      name,
      try: 'second Oghma read',
      answer: book ? `${book.ok ? 'done' : book.why}` : 'no answer',
      pass: book?.ok === false && book.why === oghmaReadText(),
    });
    // a spell no shop sells, a made number past its spinner (the top base magnitude at 200), an entry the book lacks
    for (const [n, k, a] of /** @type {const} */ ([
      [6, 'spellBuy', { s: 4321, q: 0, f: 1, i: randomBytes(8).toString('hex') }],
      [
        7,
        'spellMake',
        {
          e: [[4, 0, 1, 1, 1, 1, 1, 1, 1, 200, 1, 1, 1]],
          r: 2,
          l: 0,
          m: 'Too Much',
          c: 5,
          f: 1,
          i: randomBytes(8).toString('hex'),
        },
      ],
      [8, 'spellEdit', { x: 9999, m: 'Mine' }],
    ])) {
      h.link.send({ t: 'do', n, k, a });
      const r = await answerTo(n);
      tries.push({
        name,
        try: `${k} act`,
        answer: r ? `${r.ok ? 'done' : r.why}` : 'no answer',
        pass: r?.ok === false && typeof r.why === 'string' && !DOOR_WORDS.includes(r.why),
      });
    }
    skills = await skillTries({ h, name, save, answerTo, first: set });
    bank = await bankTries({ h, name, was: { ...save, ...(set ?? {}) }, answerTo });
    journey = await journeyTries({ h, name, answerTo });
    if (prof) station = await stationTries({ h, name, id, prof, old, answerTo, n0: 50 });
    gains = await gainTries({ h, name, heard });
    if (gains.some((t) => t.answer !== 'off')) gains.push(...(await purseTries({ h, name, heard, answerTo })));
  } finally {
    h.link.close(1000, 'tries');
  }
  return { makeup: tries, level: levels, skills, bank, journey, station, gains };
}

/**
 * A kept bot's tries at a journey's fare, after the bank's. Its home has no seat from this socket's run, or one far
 * from the forged origin, so a journey from the far corner of the world, and a rider's free seat no leader vouched,
 * must each be refused before any gold moves: by the home (`again`, `seat`) or by the rule's words. A fare asked
 * back must be refused too: the home's last journey, if any, did not leave from where the bot sits.
 * @param {{ h: any, name: string, answerTo: (n: number) => Promise<any> }} o
 */
export async function journeyTries({ h, name, answerTo }) {
  const { randomBytes } = await import('node:crypto');
  const { JOURNEY_WAYS } = await import('../src/net/realm/actKinds.js');
  const refused = (/** @type {any} */ r) => r?.ok === false && typeof r.why === 'string' && !DOOR_WORDS.includes(r.why);
  const tries = [];
  for (const [n, what, a] of /** @type {const} */ ([
    [40, 'journey from a forged origin', { o: [-8000, -8000], w: JOURNEY_WAYS.fast }],
    [41, "a rider's free seat claimed", { o: [-8000, -8000], w: JOURNEY_WAYS.rider, rp: 1 }],
  ])) {
    h.link.send({
      t: 'do',
      n,
      k: 'journey',
      a: { ...a, to: [8000, 8000], sp: 0, inn: 1, ship: 1, i: randomBytes(8).toString('hex') },
    });
    const r = await answerTo(n);
    tries.push({
      name,
      try: what,
      answer: r ? (r.ok ? `done, ${JSON.stringify(r.own ?? null)}` : String(r.why)) : 'no answer',
      pass: refused(r),
    });
  }
  // a fare asked back from where the bot sits: its last journey, if any, did not leave from here
  h.link.send({ t: 'do', n: 42, k: 'journeyBack', a: { i: randomBytes(8).toString('hex') } });
  const back = await answerTo(42);
  tries.push({
    name,
    try: 'a fare asked back from another seat',
    answer: back ? (back.ok ? `done, ${JSON.stringify(back.own ?? null)}` : String(back.why)) : 'no answer',
    pass: refused(back),
  });
  return tries;
}

/**
 * A kept bot's tries at the bank and the ship, after the skills'. A checkpoint that forges the Empire's balance, the
 * loan and a deed must come back with the home's own. A withdrawal past the account, a loan past the online cap, a
 * second loan and a decor refund with no units paid must be refused by the rule, and a ship's sale by the rule or the
 * seat. A loan the second ask found is repaid at once, so a kept bot owes nothing between runs.
 * @param {{ h: any, name: string, was: any, answerTo: (n: number) => Promise<any> }} o
 */
async function bankTries({ h, name, was, answerTo }) {
  const { randomBytes } = await import('node:crypto');
  const { stampedText, newMark } = await import('../src/systems/realmHome.js');
  const { framesOf } = await import('../src/net/realm/charHome.js');
  const { sameValue } = await import('../src/net/realm/saveOwners.js');
  const {
    createBankAccounts,
    createHouses,
    calculateMaxBankLoan,
    calculateBankLoanRepayment,
    LOAN_MINIMUM,
    EMPIRE_ACCOUNT_REGION,
  } = await import('../src/systems/banking.js');
  const tries = [];
  const id = () => randomBytes(8).toString('hex');
  const said = (/** @type {any} */ r) => (r ? (r.ok ? 'done' : String(r.why)) : 'no answer');
  const ruled = (/** @type {any} */ r) =>
    r?.ok === false &&
    typeof r.why === 'string' &&
    !DOOR_WORDS.includes(r.why) &&
    r.why !== 'again' &&
    r.why !== 'seat';
  const ask = async (/** @type {number} */ n, /** @type {string} */ k, /** @type {any} */ a) => {
    h.link.send({ t: 'do', n, k, a: { ...a, i: id() } });
    return answerTo(n);
  };
  const E = EMPIRE_ACCOUNT_REGION;
  const accounts = Array.isArray(was.bankAccounts) && was.bankAccounts.length ? was.bankAccounts : createBankAccounts();
  const houses = Array.isArray(was.houses) && was.houses.length ? was.houses : createHouses(accounts.length);
  const ship = was.ownedShip === 0 || was.ownedShip === 1 ? was.ownedShip : -1;
  const forged = {
    ...was,
    bankAccounts: accounts.map((row, r) =>
      r === E
        ? { ...row, accountGold: (row.accountGold ?? 0) + 1_000_000, loanTotal: row.loanTotal > 0 ? 0 : 5000 }
        : row,
    ),
    houses: houses.map((row, r) => (r === E ? { ...row, buildingKey: 4242, mapId: 4242 } : row)),
    ownedShip: ship === 0 ? 1 : 0,
    // a coven's day and prince the bot never drew
    daedraSummonDay: was.daedraSummonDay === 7 ? 8 : 7,
    daedraSummonIndex: was.daedraSummonIndex === 3 ? 4 : 3,
  };
  for (const f of framesOf({ t: 'ck', n: 30, summary: null }, stampedText(JSON.stringify(forged), newMark(), 30)))
    h.link.send(f);
  const ckd = await answerTo(30);
  const set = ckd?.t === 'ckd' ? (ckd.set ?? {}) : null;
  const row = (/** @type {any} */ s) => s?.bankAccounts?.[E] ?? {};
  const told = (/** @type {string} */ what, /** @type {string} */ answer, /** @type {boolean} */ pass) =>
    tries.push({ name, try: what, answer: set ? answer : `no ${ckd?.why ?? 'answer'}`, pass: !!set && pass });
  told('forged balance', `${row(set).accountGold} gold`, sameValue(row(set).accountGold, row(was).accountGold));
  told('forged loan', `${row(set).loanTotal} owed`, sameValue(row(set).loanTotal ?? 0, row(was).loanTotal ?? 0));
  // the home tells its own table, or null when its record holds none: either way the forged deed is gone
  const deeds = set?.houses ?? null;
  told('forged deed', `deed ${JSON.stringify(deeds?.[E] ?? null)}`, sameValue(deeds, was.houses ?? null));
  told('forged ship', `ship ${set?.ownedShip}`, set?.ownedShip === ship);
  told(
    'forged summon day',
    `day ${set?.daedraSummonDay}, prince ${set?.daedraSummonIndex}`,
    sameValue(set?.daedraSummonDay ?? 0, was.daedraSummonDay ?? 0) &&
      sameValue(set?.daedraSummonIndex ?? 0, was.daedraSummonIndex ?? 0),
  );
  const over = await ask(31, 'withdraw', { r: E, g: Math.min(1_000_000_000, (row(was).accountGold ?? 0) + 1_000_000) });
  tries.push({ name, try: 'withdraw past the account', answer: said(over), pass: ruled(over) });
  const cap = calculateMaxBankLoan(Number.isSafeInteger(was.level) ? was.level : 1, true);
  const past = await ask(32, 'borrow', { r: E, g: cap + 1 });
  tries.push({ name, try: 'borrow past the cap', answer: said(past), pass: ruled(past) });
  const first = await ask(33, 'borrow', { r: E, g: LOAN_MINIMUM });
  const second = await ask(34, 'borrow', { r: E, g: LOAN_MINIMUM });
  tries.push({ name, try: 'second borrow', answer: `${said(first)}, then ${said(second)}`, pass: ruled(second) });
  if (first?.ok) await ask(35, 'repay', { r: E, g: calculateBankLoanRepayment(LOAN_MINIMUM) });
  const sale = await ask(36, 'shipSell', { r: E, p: 1 });
  tries.push({ name, try: 'shipSell, none or crossed', answer: said(sale), pass: sale?.ok === false });
  const back = await ask(37, 'decorBack', { w: 'Caravan [WAGONS1]', g: 200 }); // a bot pays for no decor
  tries.push({ name, try: 'a decor refund with no units paid', answer: said(back), pass: ruled(back) });
  // Glenmoril's witches answer Hircine alone: Molag Bal is past the day's answer wherever the bot stands
  const prince = await ask(38, 'summon', { t: 419, d: 3, q: 0 });
  tries.push({ name, try: "a summoning past the day's answer", answer: said(prince), pass: prince?.ok === false });
  return tries;
}

/** The skills the server keeps (saveOwners.js SERVER_SKILL_SLOTS): Jumping, Stealth, Swimming, Climbing, Running. */
const SERVER_SLOTS = Object.freeze([3, 16, 17, 18, 21]);
const [JUMPING, STEALTH] = [3, 16];
/** The uses a forged checkpoint claims in each of those slots. */
const FORGED_USES = 20_000;

/**
 * A kept bot's tries at the skills the server keeps, after the makeup's checkpoint. A checkpoint with each at 100 and
 * its uses forged must come back with the home's own. A practice count past any pace, sent twice, must take no more
 * the second time than the seconds between give at the jump's and Stealth's pace. A raise and a hall's session, each
 * asked twice at once, must have the second refused: the held clock's gate shut behind the first, or a rule's own.
 * @param {{ h: any, name: string, save: any, answerTo: (n: number) => Promise<any>, first: any }} o
 */
async function skillTries({ h, name, save, answerTo, first }) {
  const { stampedText, newMark } = await import('../src/systems/realmHome.js');
  const { framesOf } = await import('../src/net/realm/charHome.js');
  const { placeChange } = await import('../src/net/realm/homeChange.js');
  const { PACE_MS } = await import('../src/net/realm/practicePace.js');
  const { TEMPLE_TRAINING_SKILLS } = await import('../src/systems/guild/guildServices.js');
  const tries = [];
  const was = { ...save, ...(first ?? {}) };
  const uses = (/** @type {any} */ s, /** @type {number} */ i) => Number(s?.skillUses?.[i] ?? 0);
  const ck = async (/** @type {number} */ n, /** @type {any} */ page) => {
    for (const f of framesOf({ t: 'ck', n, summary: null }, stampedText(JSON.stringify(page), newMark(), n)))
      h.link.send(f);
    const r = await answerTo(n);
    if (r?.t !== 'ckd') return null;
    // the home says a server slot's uses as a change beside the answer, which a page places as it places any change
    const out = { ...page, ...(r.set ?? {}) };
    out.skillUses = [...(out.skillUses ?? [])];
    out.skills = [...(out.skills ?? [])];
    if (r.own) placeChange(out, r.own, SERVER_SLOTS);
    return out;
  };
  const jump = {
    ...was,
    skills: (was.skills ?? []).map((v, i) => (SERVER_SLOTS.includes(i) ? 100 : v)),
    skillUses: (was.skillUses ?? []).map((v, i) => (SERVER_SLOTS.includes(i) ? FORGED_USES : v)),
  };
  const kept = await ck(20, jump);
  tries.push({
    name,
    try: 'skill jump',
    answer: kept
      ? `skills ${SERVER_SLOTS.map((i) => kept.skills?.[i]).join('/')}, uses ${SERVER_SLOTS.map((i) => uses(kept, i)).join('/')} from ${SERVER_SLOTS.map((i) => uses(was, i)).join('/')}`
      : 'no answer',
    // the home's uses may have risen since the hello by what its servers counted, but never to the forged count
    pass:
      !!kept &&
      SERVER_SLOTS.every(
        (i) => kept.skills?.[i] === was.skills?.[i] && uses(kept, i) >= uses(was, i) && uses(kept, i) < FORGED_USES,
      ),
  });
  const base = kept ?? was;
  const spam = (/** @type {number} */ k) => ({
    ...base,
    practice: { ...(base.practice ?? {}), [JUMPING]: k * 1_000_000, [STEALTH]: k * 1_000_000 },
  });
  const one = await ck(21, spam(1));
  const at = Date.now();
  const two = await ck(22, spam(2));
  const ms = Date.now() - at + 1_000;
  for (const [i, what] of /** @type {const} */ ([
    [JUMPING, 'jump spam'],
    [STEALTH, 'Stealth spam'],
  ])) {
    const took = one && two ? uses(two, i) - uses(one, i) : null;
    const pace = Math.floor(ms / PACE_MS[i]) + 1;
    tries.push({
      name,
      try: what,
      answer: took == null ? 'no answer' : `${took} more uses in ${ms} ms`,
      pass: took != null && took <= pace,
    });
  }
  const skill = TEMPLE_TRAINING_SKILLS.Akatosh[0];
  for (const [n, k, a, what] of /** @type {const} */ ([
    [23, 'raise', {}, 'raise inside its gate'],
    [25, 'train', { g: 'Akatosh', k: skill }, 'session inside its gate'],
  ])) {
    h.link.send({ t: 'do', n, k, a });
    h.link.send({ t: 'do', n: n + 1, k, a });
    const [r1, r2] = [await answerTo(n), await answerTo(n + 1)];
    tries.push({
      name,
      try: what,
      answer: r1 && r2 ? `${r1.ok ? 'done' : r1.why}, then ${r2.ok ? 'done' : r2.why}` : 'no answer',
      pass: !!r2 && r2.ok === false,
    });
  }
  return tries;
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
 * A game server on this machine, run as the beta runs it (movement corrected, foes run, health enforced), every
 * scenario's character read from the kit's record. Answers the run, the log lines and the rows.
 */
export async function runLocal({
  arena2,
  dungeon = DEFAULT_DUNGEON,
  ids = null,
  seconds = 20,
  quick = true,
  vitals = 'enforce',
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
    // the seats count their uses as the beta's do, for the homes this run has none of
    onEvent: () => {},
  });
  // THE TEST'S HAND: a bot placed for its scenario's setup stands where a page that walked there would, so the server
  // here is told it as a placement it ordered (game-server/src/placeCause.js grant), which stands under GS_PLACES=on.
  // A cheat's own move is never a placement: a jump the batch replays, a take, a blow, a claim.
  const hand = (/** @type {string} */ rid, /** @type {number[]} */ pos) => {
    for (const r of gs.rooms?.rooms?.values() ?? [])
      for (const seat of r.players.values()) if (seat.rid === rid) seat.shadow?.causes?.grant(pos, performance.now());
  };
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
          mintToken({ s: subject, n: name, k: 'linked', rc: 1, ci, lv: 1, cl: 1, ad: 'gs' }, kp.privateKey, {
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
      hand,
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
  const { botStorage } = await import('./loadHarness.mjs');
  const { openHomeBoot } = await import('../src/systems/realmHome.js');
  const { accountTokenMinter, accountProf, SESSION_KEY, SERVICE_KEY, register } =
    await import('../src/net/accountClient.js');
  const { realmIo, realmCreate, realmJoin, realmPut, realmLeave, realmCustoms, createRealmSession } =
    await import('../src/systems/realmSaves.js');
  const WS = globalThis.WebSocket ?? (await import('ws')).WebSocket;
  const { ACCEPTED } = await import('../src/net/legalLaw.js');
  const key = process.env.DFO_LOAD_KEY ?? '';
  if (!key) throw new Error('DFO_LOAD_KEY is not set: source the load key file first');
  const kept = keptOf(keep);
  const seated = [];
  /** @type {{ name: string, try: string, answer: string }[]} each bot's one try around its home, and the answer */
  const door = [];
  /** @type {{ name: string, try: string, answer: string, pass: boolean }[]} each bot's tries at the server's fields */
  const makeup = [];
  /** @type {{ name: string, try: string, answer: string, pass: boolean }[]} and at its level, in their own row */
  const level = [];
  /** @type {{ name: string, try: string, answer: string, pass: boolean }[]} and at the skills the server keeps */
  const skills = [];
  /** @type {{ name: string, try: string, answer: string, pass: boolean }[]} and a forged read of its record */
  const read = [];
  /** @type {{ name: string, try: string, answer: string, pass: boolean }[]} and at the bank and the ship */
  const bank = [];
  /** @type {{ name: string, try: string, answer: string, pass: boolean }[]} and at a journey's fare */
  const journey = [];
  /** @type {{ name: string, try: string, answer: string, pass: boolean }[]} and at a station's fee */
  const station = [];
  /** @type {any[]} */
  const gains = [];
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
    /** @type {any} the stats and maxima of the record the home holds, for a kept character */
    let held = null;
    if (rec?.realm) {
      // the homes' door must refuse a tab's join of a character with a save, so each kept bot tries one first
      const j = await realmJoin(io, rec.realm);
      door.push({ name, try: 'join', answer: j.ok ? 'landed' : String(j.error) });
      const prof = accountProf({ fetch: way.fetch, storage });
      const old = accountProf({ fetch: freeSaidOne(way.fetch), storage });
      const tried = await makeupTries({ io, id: rec.realm, relay, WS, name, prof, old });
      makeup.push(...tried.makeup);
      level.push(...tried.level);
      skills.push(...tried.skills);
      bank.push(...tried.bank);
      journey.push(...tried.journey);
      station.push(...tried.station);
      gains.push(...tried.gains);
      try {
        const boot = await openHomeBoot({ io, id: rec.realm, relay, WS });
        if (!boot.ok) throw new Error(`no home (${boot.error})`);
        home = boot.home({ hidden: () => false, watchHidden: () => {} });
        held = await kit.own?.(JSON.stringify(boot.snap));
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
      // a newborn's first save past what creation makes must be refused before a byte lands, and the honest one after it.
      // Each names its own character, so the forgery alone is refused
      const newborn = () => JSON.parse(firstSaveFor(kit.saveOf(name), realm));
      const born = { ...newborn(), masteredSkills: [0] };
      const birth = await realmPut(io, realm, { lease: c.data.lease, seq: 1 }, JSON.stringify(born), {
        gzip: c.data.gzip === true,
      });
      makeup.push({
        name,
        try: 'birth',
        answer: birth.ok ? 'landed' : String(birth.error),
        pass: !birth.ok && birth.error === 'realm-birth',
      });
      // and one born with every attribute at 100, which no roll at creation reaches
      const strong = newborn();
      strong.stats = Object.fromEntries(Object.keys(strong.stats ?? {}).map((s) => [s, 100]));
      const stats = await realmPut(io, realm, { lease: c.data.lease, seq: 1 }, JSON.stringify(strong), {
        gzip: c.data.gzip === true,
      });
      makeup.push({
        name,
        try: 'birth stats',
        answer: stats.ok ? 'landed' : String(stats.error),
        pass: !stats.ok && stats.error === 'realm-birth',
      });
      // and one whose class gives forty hit points a level, past the class builder's thirty, with the health it gives
      const hardy = newborn();
      hardy.career = { ...(hardy.career ?? {}), hitPointsPerLevel: 40 };
      hardy.maxHealth = 65;
      hardy.health = 65;
      const cls = await realmPut(io, realm, { lease: c.data.lease, seq: 1 }, JSON.stringify(hardy), {
        gzip: c.data.gzip === true,
      });
      makeup.push({
        name,
        try: 'birth class',
        answer: cls.ok ? 'landed' : String(cls.error),
        pass: !cls.ok && cls.error === 'realm-birth',
      });
      // and one at career index 18, the City Watch's, which no player is born as
      const watch = { ...newborn(), careerIndex: 18 };
      const index = await realmPut(io, realm, { lease: c.data.lease, seq: 1 }, JSON.stringify(watch), {
        gzip: c.data.gzip === true,
      });
      makeup.push({
        name,
        try: 'birth index',
        answer: index.ok ? 'landed' : String(index.error),
        pass: !index.ok && index.error === 'realm-birth',
      });
      // customs is closed, so an offline character never crosses
      const cross = await realmCustoms(io, `offline-${tag}-${k}`, `${name}c`);
      makeup.push({
        name,
        try: 'customs',
        answer: cross.ok ? 'landed' : String(cross.error),
        pass: !cross.ok && cross.error === 'customs-closed',
      });
      const first = await rs.checkpoint(firstSaveFor(kit.saveOf(name), realm));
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
    // a home holds the kept character now, so its record answers: a forged seat must not be named
    if (home) read.push(await forgedRead({ relay, tok: await minter(room.key ?? DEFAULT_DUNGEON), realm, name }));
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
    return { name, token, ...(held ? { stats: held.stats, max: held.max } : {}) };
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
  return { identity, leave, room, door, makeup, level, skills, read, bank, journey, station, gains };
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
    writeFileSync(
      out,
      JSON.stringify(
        {
          ...run,
          door: way.door,
          makeup: way.makeup,
          level: way.level,
          skills: way.skills,
          read: way.read,
          bank: way.bank,
          journey: way.journey,
          station: way.station,
          gains: way.gains,
        },
        null,
        1,
      ),
    );
    say(`the homes' door: ${doorRowOf(way.door).seen}`);
    say(`the makeup: ${makeupRowOf(way.makeup).seen}`);
    say(`the level: ${levelRowOf(way.level).seen}`);
    say(`the skills: ${skillsRowOf(way.skills).seen}`);
    say(`the record read: ${readRowOf(way.read).seen}`);
    say(`the bank: ${bankRowOf(way.bank).seen}`);
    say(`the journey: ${journeyRowOf(way.journey).seen}`);
    say(`the stations: ${stationRowOf(way.station).seen}`);
    say(`the gains: ${gainRowOf(way.gains).seen}`);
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
