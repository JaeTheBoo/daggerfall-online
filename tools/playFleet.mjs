#!/usr/bin/env node
// A fleet of bots that PLAY: each a persona with a life of goals (tools/lib/playPersonas.mjs), played over the real wire
// with the client's own sessions (tools/lib/playWire.mjs), honest or cheating, at a player's pace. Every act, what it
// sent, what the server answered and how long the answer took goes on a run file of JSON lines; the judge reads that
// file beside the servers' log and prints what honest play the servers refused and which cheats got through.
//   node tools/playFleet.mjs --local --bots 10 --minutes 5      (a stack stood here with the beta's settings)
//   node tools/playFleet.mjs --accounts https://.. --relay wss://.. --gs wss://.. --bots 100 --out run.jsonl
// The load key is read from DFO_LOAD_KEY, never printed or written; `--help` names every knob. `--procs 4` shares the
// bots over four processes (pairs kept together, one run file, one report), so 100 bots sit well under a core each.

// Each character a bot makes is named `Playbot <letter><n>` (playWire.mjs BOT_NAME_PREFIX).
import { appendFileSync, createWriteStream, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { execFileSync, spawn } from 'node:child_process';
import { tmpdir } from 'node:os';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { monitorEventLoopDelay } from 'node:perf_hooks';

import { isMain } from './lib/isMain.mjs';
import { localWebSocket, relayTally } from './loadHarness.mjs';
import { freshCharacter, statsOf } from './lib/fleetBot.mjs';
import { armFighter } from './lib/fightBot.mjs';
import { lawfulBirth, FIGHTER_SKILLS } from './lib/lawfulBirth.mjs';
import { snapshotPlayer } from '../src/systems/save/save.js';
import { createLevelSource } from '../game-server/src/levels.js';
import { WireChar } from './lib/playWire.mjs';
import { PERSONAS, CHEATS, planPeople, nextGoal, seededRand, botSeed, cheatOrder } from './lib/playPersonas.mjs';
import { GOALS as TRADE_GOALS, CHEAT_PLAYS as TRADE_CHEATS, PLACES } from './lib/playGoals.mjs';
import { ROAD_GOALS, ROAD_CHEATS, travel, GUILD_SKILLS, pixelOfRoom } from './lib/playRoads.mjs';
import { judgeRun, reportLines } from './lib/playJudge.mjs';
import { GATHER_GOALS, GATHER_CHEATS, groundReaderOf } from './lib/playGather.mjs';
import { SPAWNS_MODES } from '../server-account/src/harvestSpawns.js';

/** Every goal and every cheat's play the fleet has, by name. */
const GOALS = { ...TRADE_GOALS, ...ROAD_GOALS, ...GATHER_GOALS };
const CHEAT_PLAYS = { ...TRADE_CHEATS, ...ROAD_CHEATS, ...GATHER_CHEATS };

const ROOT = join(dirname(fileURLToPath(import.meta.url)), '..');
const sleep = (/** @type {number} */ ms) => new Promise((r) => setTimeout(r, Math.max(0, ms)));

/** The most bots one run plays against servers already running. */
export const BOTS_MOST = 100;

/** Every knob, its default and what it means. */
export const PLAY_KNOBS = Object.freeze({
  local: [0, '1 (or the bare flag): stand the whole stack here with the beta\'s settings'],
  accounts: ['', 'the account service, https://host (a remote run)'],
  relay: ['', 'the relay, wss://host'],
  gs: ['', 'the game server, wss://host'],
  bots: [10, `bots in the run (at most ${BOTS_MOST} against running servers)`],
  minutes: [5, 'minutes the bots play once in'],
  seed: [1, 'the run\'s seed: the same seed plays the same people and goals'],
  cheats: [0.2, 'the share of bots that cheat'],
  personas: ['', 'the honest personas to play, comma-separated (none: every one built)'],
  rate: [1, 'bots a second that join'],
  pace: [1, 'how long a bot waits between its acts, as a share of a player\'s waits (1: a player\'s)'],
  delve: [60, 'seconds a delve lasts, about'],
  out: ['', 'the run file (none: play-<time>.jsonl in the system\'s temporary folder)'],
  judge: ['', 'judge this run file against the servers\' log lines on stdin, and play nothing'],
  port: [9400, 'a local stack\'s first port; it takes seven'],
  workers: [2, 'a local stack\'s game-server room workers'],
  build: ['', 'the build the bots\' pages name at the game server\'s door (none: this checkout\'s commit)'],
  keep: [0, '1 keeps a local stack\'s state folder'],
  procs: [1, 'processes the bots are shared over, each under a core; one run file and one report'],
  slice: ['', 'k/N: this process plays the k-th of N shares (set by --procs, not by hand)'],
  only: ['', 'the cheats a cheater tries, their ids comma-separated (none: every one)'],
  spawns: ['', `GATHER_SPAWNS: a local stack's (${SPAWNS_MODES.join(', ')}; none: the beta's strict on), or the servers' on a remote run`],
});

const ADDRESS = Object.freeze({ accounts: /^https:\/\/[^/?#]+$/, relay: /^wss:\/\/[^/?#]+$/, gs: /^wss:\/\/[^/?#]+$/ });

/** `--name value`, `--name=value` and the bare `--local` over the knobs' defaults, checked. @param {string[]} argv */
export function parsePlayArgs(argv) {
  const out = /** @type {Record<string, any>} */ (Object.fromEntries(Object.entries(PLAY_KNOBS).map(([k, [v]]) => [k, v])));
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i];
    if (a === '--help' || a === '-h') return { help: true };
    const m = /^--([a-z-]+)(?:=(.*))?$/.exec(a);
    if (!m || !(m[1] in PLAY_KNOBS)) throw new Error(`unknown argument ${a} (--help names them)`);
    if (m[1] === 'local' && m[2] === undefined && (argv[i + 1] === undefined || argv[i + 1].startsWith('--'))) {
      out.local = 1;
      continue;
    }
    const raw = m[2] ?? argv[++i];
    if (raw === undefined) throw new Error(`--${m[1]} needs a value`);
    const number = typeof PLAY_KNOBS[m[1]][0] === 'number';
    const v = number ? Number(raw) : String(raw);
    if (number && !Number.isFinite(v)) throw new Error(`--${m[1]} takes a number, not ${raw}`);
    out[m[1]] = v;
  }
  if (out.judge) return out;
  out.onlyCheats = out.only ? String(out.only).split(',') : null;
  for (const id of out.onlyCheats ?? []) if (!CHEATS.some((cheat) => cheat.id === id)) throw new Error(`no cheat ${id}`);
  if (!Number.isSafeInteger(out.procs) || out.procs < 1 || out.procs > 32) throw new Error('--procs is a whole number, 1 to 32');
  if (out.slice) {
    const m = /^(\d+)\/(\d+)$/.exec(out.slice);
    if (!m || +m[1] >= +m[2] || !process.env.DFO_PLAY_TARGETS) throw new Error('--slice is set by --procs');
    out.sliceOf = [+m[1], +m[2]];
    out.personaList = out.personas ? String(out.personas).split(',') : Object.keys(PERSONAS);
    return out;
  }
  const given = ['accounts', 'relay', 'gs'].filter((k) => out[k]);
  if (given.length && given.length < 3) throw new Error('--accounts, --relay and --gs go together');
  for (const k of given) if (!ADDRESS[k].test(out[k])) throw new Error(`--${k} is not an address the fleet takes: ${out[k]}`);
  out.remote = given.length === 3;
  if (out.remote === !!out.local) throw new Error('say --local, or name --accounts, --relay and --gs');
  if (!Number.isSafeInteger(out.bots) || out.bots < 1) throw new Error('--bots is a whole number from 1');
  if (out.remote && out.bots > BOTS_MOST) throw new Error(`--bots is at most ${BOTS_MOST} against running servers`);
  if (!(out.cheats >= 0 && out.cheats <= 1)) throw new Error('--cheats is a share, 0 to 1');
  if (!(out.minutes > 0 && out.rate > 0 && out.pace > 0 && out.delve > 0)) throw new Error('--minutes, --rate, --pace and --delve are above 0');
  out.personaList = out.personas ? String(out.personas).split(',') : Object.keys(PERSONAS);
  for (const p of out.personaList) if (!(p in PERSONAS)) throw new Error(`no persona ${p}: ${Object.keys(PERSONAS).join(', ')}`);
  if (out.spawns && !SPAWNS_MODES.includes(out.spawns)) throw new Error(`--spawns is ${SPAWNS_MODES.join(', ')}, not ${out.spawns}`);
  return out;
}

/** This checkout's commit, as the beta's page gate names its build (game-server/src/pageGate.js). */
export function checkoutBuild() {
  try {
    return execFileSync('git', ['rev-parse', 'HEAD'], { cwd: ROOT, encoding: 'utf8' }).trim();
  } catch {
    return '';
  }
}

/** The people one share plays: a pair stays in one process, so its mate is at hand. @param {any[]} people */
export const shareOf = (people, k, of) => people.filter((p) => Math.min(p.n, p.mate ?? p.n) % of === k);

/** The goals a persona can play now: those this build has a play for. @param {any} persona */
export const closedGoals = (persona) => new Set([...Object.keys(persona.goals), ...(persona.first ?? [])].filter((g) => !GOALS[g]));

/**
 * One bot's life: signed up, born, booted through its home, then goals by its persona's plan until the run's end or a
 * stop, each act at a player's pace; a cheater tries its cheats between honest goals. Errors go on the journal.
 * @param {any} person @param {any} run
 */
async function life(person, run) {
  const rand = seededRand(botSeed(run.o.seed, person.n));
  const persona = person.cheater ? PERSONAS.trader : PERSONAS[person.persona];
  const w = new WireChar({ n: person.n, persona: person.persona, tag: run.tag, targets: run.targets, journal: run.journal, RelayWS: run.RelayWS, key: run.key, ip: `10.77.${(person.n >> 8) & 255}.${person.n & 255}` });
  run.bots.set(person.n, w);
  const owed = [];
  const said = new Set();
  const ctx = {
    w, rand, targets: run.targets, build: run.build, delveS: run.o.delve,
    pause: (/** @type {number} */ a, /** @type {number} */ b) => sleep((a + rand() * (b - a)) * 1000 * run.o.pace),
    sleep,
    stopped: () => run.stopping,
    say: (/** @type {string} */ what) => w.note({ t: 'say', what }),
    sayOnce(/** @type {string} */ what) {
      if (!said.has(what)) w.note({ t: 'say', what });
      said.add(what);
    },
    levelOf: run.levelOf,
    groundOf: run.groundOf,
    spawnsMode: run.o.spawns,
    statsOf,
    owe: (/** @type {string} */ what, /** @type {any} */ v) => owed.push({ what, ...v }),
    travel: (/** @type {string} */ room) => travel(ctx, room),
    /** The pair's mate, while it plays. */
    mate: () => (person.mate != null ? (run.bots.get(person.mate) ?? null) : null),
    /** An offer put down for the mate, and the one put down for this bot. */
    post: (/** @type {any} */ offer) => run.offers.set(person.mate, offer),
    offerFor() {
      const o = run.offers.get(person.n) ?? null;
      run.offers.delete(person.n);
      return o;
    },
    /** Another bot of the run, at random: whose pieces a cheat names. */
    another() {
      const others = [...run.bots.values()].filter((b) => b !== w && b.items().length);
      return others.length ? others[Math.floor(rand() * others.length)] : null;
    },
    /** A piece owed no more: the bot sold or spent it. @param {string} uid */
    forgive: (uid) => owed.splice(0, owed.length, ...owed.filter((o) => o.uid !== uid)),
    checkOwed() {
      for (const o of owed.splice(0)) {
        if (o.uid) w.note({ t: 'expect', what: `${o.what}: the piece kept after a reload`, ok: w.items().some((p) => p.uid === o.uid), found: `${w.items().length} pieces` });
        if (o.gone) w.note({ t: 'expect', what: `${o.what}: the piece gone after a reload`, ok: !w.items().some((p) => p.uid === o.gone), found: 'still held' });
      }
    },
  };
  try {
    await w.signUp();
    const e = freshCharacter(w.name, lawfulBirth({ skills: person.persona === 'guildsman' ? GUILD_SKILLS : FIGHTER_SKILLS, name: 'Sellsword' }));
    armFighter(e);
    e.goldPieces = 300;
    w.entity = e;
    await w.create((id) => JSON.stringify({ ...snapshotPlayer(e, { classicMinutes: e.classicMinutes }), characterId: id }));
    await w.boot();
    // a newborn wakes in the starting dungeon, where the server's journey law first places it, and is seated there
    w.px = pixelOfRoom(PLACES.dungeons[0]);
    w.enter(PLACES.dungeons[0]);
    await sleep(1500);
    const ticker = setInterval(() => { try { w.tick(); } catch { /* the next tick */ } }, 100);
    try {
      const done = [];
      const closed = closedGoals(persona);
      const cheats = person.cheater ? cheatOrder(rand).filter((cheat) => !run.o.onlyCheats || run.o.onlyCheats.includes(cheat.id)) : [];
      while (!run.stopping && Date.now() < run.endsAt) {
        if (cheats.length && (done.length % 2 === 1 || !persona)) {
          const c = cheats.shift();
          await tryCheat(ctx, c);
          done.push(`cheat:${c.id}`);
        } else {
          const g = nextGoal(persona, done, rand, closed);
          if (!g) break;
          w.note({ t: 'goal', goal: g });
          await GOALS[g](ctx);
          done.push(g);
        }
        await ctx.pause(3, 10);
      }
    } finally {
      clearInterval(ticker);
    }
  } catch (err) {
    w.note({ t: 'error', error: String(/** @type {any} */ (err)?.message ?? err).slice(0, 240) });
  }
  await w.leave().catch(() => {});
}

/** One cheat tried and its outcome journaled as a `cheat` row, from what the server holds after a reload. */
async function tryCheat(ctx, c) {
  const play = CHEAT_PLAYS[c.id];
  if (!play) return;
  ctx.w.cheat = c.id;
  try {
    const r = await play(ctx);
    if (r?.skipped) ctx.w.note({ t: 'say', what: `cheat ${c.id} skipped: ${r.skipped}` });
    else ctx.w.note({ t: 'cheat', family: c.family, id: c.id, tried: r.tried, gained: r.gained, kept: r.kept === true, how: r.how ?? null });
  } finally {
    ctx.w.cheat = null;
  }
}

/**
 * The people of one process played to the run's end: each joins at the run's rate, and the process's own cost (cores,
 * memory, the event loop's p99) goes on the journal's `end` row.
 * @param {any} o @param {any[]} people @param {any} io
 */
async function playPeople(o, people, { arena2, targets, build, journal, say }) {
  const tally = relayTally();
  const run = {
    o, targets, build, journal, tag: Math.random().toString(36).slice(2, 6), key: process.env.DFO_LOAD_KEY ?? '', stopping: false,
    endsAt: Date.now() + o.minutes * 60_000 + people.length * (1000 / o.rate),
    RelayWS: localWebSocket({ port: 0, tally, allowed: `${targets.relay}/room/` }),
    bots: new Map(),
    offers: new Map(),
    // a pixel's ground as the judge reads it, read off the game's files once, the first time a gatherer asks
    groundOf: (() => {
      /** @type {Promise<any> | null} */
      let reader = null;
      return () => (reader ??= groundReaderOf(arena2));
    })(),
    levelOf: (() => {
      const source = createLevelSource(arena2);
      const levels = new Map();
      return (/** @type {string} */ room) => {
        if (!levels.has(room)) levels.set(room, Promise.resolve(source(room)).catch(() => null));
        return levels.get(room);
      };
    })(),
  };
  const onStop = () => {
    if (run.stopping) process.exit(130);
    run.stopping = true;
    say('== stopping: every bot leaves');
  };
  process.on('SIGINT', onStop);
  process.on('SIGTERM', onStop);
  const loop = monitorEventLoopDelay({ resolution: 20 });
  loop.enable();
  const cpu0 = process.cpuUsage();
  const t0 = Date.now();
  const lives = [];
  for (const p of people) {
    if (run.stopping) break;
    lives.push(life(p, run));
    await sleep(1000 / o.rate);
  }
  const beat = setInterval(() => {
    const mem = process.memoryUsage();
    say(`   ${Math.round((Date.now() - t0) / 1000)} s: ${run.bots.size} bots, ${Math.round(mem.rss / 1048576)} MB, loop p99 ${(loop.percentile(99) / 1e6).toFixed(0)} ms`);
  }, 60_000);
  await Promise.all(lives);
  clearInterval(beat);
  const used = process.cpuUsage(cpu0);
  const wall = (Date.now() - t0) / 1000;
  const mem = process.memoryUsage();
  journal({ t: 'end', at: Date.now(), wallS: wall, cpuS: (used.user + used.system) / 1e6, rssMB: Math.round(mem.rss / 1048576), loopP99Ms: loop.percentile(99) / 1e6 });
  say(`== the bots are done: ${wall.toFixed(0)} s, the bots' process ${((used.user + used.system) / 1e6 / wall).toFixed(2)} cores, ${Math.round(mem.rss / 1048576)} MB, loop p99 ${(loop.percentile(99) / 1e6).toFixed(0)} ms`);
}

/**
 * The run shared over `--procs` processes of this tool, each playing its share (`--slice k/N`) of the same people with
 * the same seeds, so bot numbers never meet; their run files are joined onto this one when all are done. The targets
 * go by the environment (a local stack's are plain ws://), the load key stays in it, and each joins at its part of the rate.
 * @param {any} o @param {any} io
 */
async function shareOut(o, { out, build, targets, say }) {
  const base = out.replace(/\.jsonl$/, '');
  const knobs = ['minutes', 'seed', 'cheats', 'personas', 'pace', 'delve', 'bots', 'spawns', 'only'].flatMap((k) => (o[k] === '' ? [] : [`--${k}`, String(o[k])]));
  const parts = Array.from({ length: o.procs }, (_, k) => `${base}.p${k}.jsonl`);
  const env = { ...process.env, DFO_PLAY_TARGETS: JSON.stringify(targets) };
  await Promise.all(parts.map((part, k) => new Promise((resolve) => {
    const child = spawn(process.execPath, [fileURLToPath(import.meta.url), ...knobs, '--rate', String(o.rate / o.procs), '--build', build, '--slice', `${k}/${o.procs}`, '--out', part], { env, stdio: ['ignore', 'pipe', 'pipe'] });
    const relay = (/** @type {any} */ chunk) => { for (const l of String(chunk).split('\n')) if (l.trim()) say(`[p${k}] ${l}`); };
    child.stdout.on('data', relay);
    child.stderr.on('data', relay);
    child.on('exit', (code) => { if (code) say(`[p${k}] ended with ${code}`); resolve(code); });
  })));
  for (const part of parts) {
    try {
      appendFileSync(out, readFileSync(part, 'utf8'));
      rmSync(part, { force: true });
    } catch { say(`== no run file from ${part}`); }
  }
}

async function main(o) {
  if (o.judge) {
    const rows = readFileSync(o.judge, 'utf8').split('\n').filter(Boolean).map((l) => JSON.parse(l));
    let text = '';
    if (!process.stdin.isTTY) for await (const chunk of process.stdin) text += chunk;
    const j = judgeRun(rows, text.split(/\r?\n/).filter(Boolean));
    for (const line of reportLines(j)) console.log(line);
    return;
  }
  const arena2 = process.env.ARENA2_PATH;
  if (!arena2) throw new Error('ARENA2_PATH names the game files: the levels come from them');
  const out = o.out || join(tmpdir(), `play-${new Date().toISOString().replace(/[:.]/g, '-')}.jsonl`);
  writeFileSync(out, '');
  const stream = createWriteStream(out, { flags: 'a' });
  const journal = (/** @type {any} */ row) => stream.write(`${JSON.stringify(row)}\n`);
  const build = o.build || checkoutBuild();
  console.info = () => {};
  console.warn = () => {};
  const say = (/** @type {string} */ t) => process.stdout.write(`${t}\n`);
  let stack = null;
  let state = null;
  const logFile = `${out.replace(/\.jsonl$/, '')}.servers.log`;
  let targets = o.sliceOf ? JSON.parse(String(process.env.DFO_PLAY_TARGETS)) : { accounts: o.accounts, relay: o.relay, gs: o.gs };
  if (o.local && !o.sliceOf) {
    state = mkdtempSync(join(tmpdir(), 'dfo-play-'));
    writeFileSync(logFile, '');
    say(`== standing the stack (account service, relay, game server) with the beta's settings in ${state}`);
    const { standStack, BETA_SETTINGS } = await import('./lib/playStack.mjs');
    o.spawns ||= BETA_SETTINGS.accounts.GATHER_SPAWNS;
    stack = await standStack({ state, base: o.port, arena2, build, workers: o.workers, spawns: o.spawns, onLine: ([at, side, text]) => appendFileSync(logFile, `${at}\t${side}\t${text}\n`) });
    targets = stack.targets;
    say(`== stood: ${targets.accounts} ${targets.relay} ${targets.gs}; build ${build.slice(0, 12)}`);
  }
  const everyone = planPeople(o.bots, { cheats: o.cheats, personas: o.personaList, seed: o.seed });
  const people = o.sliceOf ? shareOf(everyone, o.sliceOf[0], o.sliceOf[1]) : everyone;
  const counts = {};
  for (const p of people) counts[p.persona] = (counts[p.persona] ?? 0) + 1;
  const share = o.sliceOf ? `share ${o.sliceOf[0] + 1} of ${o.sliceOf[1]}: ` : '';
  say(`== ${share}${people.length} bots (${Object.entries(counts).map(([k, n]) => `${k} ${n}`).join(', ')}), ${o.minutes} minutes, seed ${o.seed}; run file ${out}`);
  if (!o.sliceOf) journal({ t: 'run', at: Date.now(), bots: o.bots, minutes: o.minutes, seed: o.seed, cheats: o.cheats, build: build.slice(0, 12), local: !!o.local, procs: o.procs, people: people.map((p) => [p.n, p.persona]) });
  if (o.procs > 1 && !o.sliceOf) {
    await new Promise((r) => stream.end(r));
    await shareOut(o, { out, build, targets, say });
  } else {
    await playPeople(o, people, { arena2, targets, build, journal, say });
    await new Promise((r) => stream.end(r));
  }
  if (o.sliceOf) return;
  if (stack) {
    await sleep(2000);
    await stack.stop();
    const rows = readFileSync(out, 'utf8').split('\n').filter(Boolean).map((l) => JSON.parse(l));
    const lines = readFileSync(logFile, 'utf8').split('\n').filter(Boolean);
    const report = reportLines(judgeRun(rows, lines));
    writeFileSync(`${out.replace(/\.jsonl$/, '')}.report.txt`, `${report.join('\n')}\n`);
    for (const line of report) say(line);
    say(`== the run file ${out}, the servers' log ${logFile}`);
    if (state && !o.keep) {
      try { rmSync(state, { recursive: true, force: true, maxRetries: 10, retryDelay: 300 }); } catch { say(`== the state could not be removed: ${state}`); }
    }
  } else say(`== judge it: <the servers' log lines> | node tools/playFleet.mjs --judge ${out}`);
}

if (isMain(import.meta.url)) {
  let o;
  try {
    o = parsePlayArgs(process.argv.slice(2));
  } catch (e) {
    console.error(String(/** @type {any} */ (e)?.message ?? e));
    process.exit(2);
  }
  if (o.help) {
    console.log('node tools/playFleet.mjs --local | --accounts .. --relay .. --gs ..  [--knob value]...   (ARENA2_PATH names the game files)\n');
    for (const [k, [v, what]] of Object.entries(PLAY_KNOBS)) console.log(`  --${k.padEnd(10)} ${JSON.stringify(v).padEnd(8)} ${what}`);
    process.exit(0);
  }
  main(o).then(
    () => process.exit(0),
    (e) => {
      console.error(`\nthe play fleet failed: ${e?.stack ?? e}`);
      process.exit(1);
    },
  );
}
