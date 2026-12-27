// What the play tour's scenarios share (test/tooling/playtour_*.test.js): a stage that closes with its test, each
// bot's story for a failed scenario's message, and the scenario's end, where every breach the stage noted and the
// end's own audit found fails the test together.
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { openStage } from './playStage.mjs';
import { loadGameFiles } from '../../game-server/src/levels.js';

export const ARENA2 = process.env.ARENA2_PATH;
export const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const TRACE = process.env.PLAYBOTS_TRACE === '1';
let files = null;

/** A stage for test `t`, closed when the test ends. The game's files are read once a process. */
export async function staged(t, opts = {}) {
  files ??= loadGameFiles(ARENA2);
  const stage = await openStage({ arena2: ARENA2, files, ...opts });
  t.after(() => stage.close());
  return stage;
}

function count(list, key) {
  const m = {};
  for (const x of list) m[key(x)] = (m[key(x)] ?? 0) + 1;
  return m;
}
export const seconds = (at) => ((at - 100_000) / 1000).toFixed(2);

/** What a bot did and heard, for a failed scenario's message and a traced run. */
export function story(stage, bot) {
  const seat = stage.seat(bot);
  const claims = count(bot.claims, (c) =>
    c.verdict ? (c.verdict.granted > 0 ? 'granted' : `refused:${c.verdict.refused ?? 0}`) : c.lost ? 'lost' : 'no word',
  );
  const casts = [...bot.casts.values()].map(
    (c) =>
      `${c.spell.name}${c.gift ? `>${c.gift}` : ''}${c.verdict ? (c.verdict.no ? ':refused' : `:${c.blows.length}`) : ':no word'}`,
  );
  // each kind of line once, its numbers left out, so a long run's story stays a story
  const lines = [...new Set(stage.linesOf(bot).map((l) => l.replace(/-?\d+(\.\d+)?/g, 'N')))];
  return [
    `${bot.name} (${bot.kind ?? 'plain'}) in ${bot.room}: health ${bot.entity.health} of ${bot.entity.maxHealth} (server ${seat?.vitals?.hp}), magicka ${bot.entity.magicka}, alive ${bot.alive}, deaths ${bot.deaths.length}, room moves ${bot.moves ?? 0}`,
    `  heard ${JSON.stringify(count(bot.heardLog, (h) => h.f.t))}`,
    `  sent ${JSON.stringify(count(bot.sentLog, (s) => s.f.t))}`,
    `  skips ${JSON.stringify(bot.skips)}`,
    `  verdicts ${JSON.stringify(count(bot.verdicts, (v) => `${v.kind}${v.no ? ':refused' : v.d > 0 ? ':hit' : ':miss'}`))}`,
    `  harms ${JSON.stringify(count(bot.harms, (h) => `${h.how}${h.arrow ? ':arrow' : ''}${h.held ? (h.asked ? ':asked' : ':unasked') : ''}`))}`,
    `  foe spells ${bot.harms
      .filter((h) => h.sp != null)
      .map((h) => `${seconds(h.at)}s sp${h.sp} dmg${h.dmg} o${h.sv?.o} ${JSON.stringify(h.sv?.fx ?? null)}`)
      .join('; ')}`,
    `  claims ${JSON.stringify(claims)}; held foes ${bot.held.size}: ${[...bot.held.values()]
      .slice(-6)
      .map(
        (h) =>
          `${h.key ?? `ask ${h.n}`}${h.dead ? ' dead' : ''}${h.gone ? ' gone' : ''}${h.lost != null ? ' lost' : ''} pieces ${h.pieces}`,
      )
      .join(', ')}`,
    `  casts ${casts.length}: ${casts.slice(-12).join(', ')}`,
    `  server lines (${lines.length}): ${lines.slice(0, 12).join(' | ') || 'none'}`,
  ].join('\n');
}

/**
 * The scenario's end: the end's audit runs, and nothing was breached, or every breach is in one message. `but`
 * names the kinds of breach a scenario allows, and `allow` the server's lines it expects of an honest bot.
 */
export function honest(t, stage, { but = [], allow = [] } = {}) {
  stage.audit({ allow });
  const left = stage.violations.filter((v) => !but.includes(v.kind));
  if (TRACE || left.length) for (const bot of stage.bots) t.diagnostic(story(stage, bot));
  if (TRACE) t.diagnostic(`server log:\n${stage.lines.map((l) => `[${seconds(l.at)}] ${l.line}`).join('\n')}`);
  assert.equal(
    left.length,
    0,
    `${left.length} breaches:\n${left.map((v) => `[${seconds(v.at)} s] ${v.kind}${v.bot ? ` (${v.bot})` : ''}: ${v.detail}`).join('\n')}\n${stage.bots.map((b) => story(stage, b)).join('\n')}`,
  );
}

/** The breaches a scenario's end finds, as lines, where the scenario itself reports them and does not fail on them. */
export function breaches(stage, { but = [], allow = [] } = {}) {
  stage.audit({ allow });
  return stage.violations
    .filter((v) => !but.includes(v.kind))
    .map((v) => `[${seconds(v.at)} s] ${v.kind}${v.bot ? ` (${v.bot})` : ''}: ${v.detail}`);
}

/**
 * The lines a bot's blows refused for `reason` leave, for `honest`'s allow: its leave line's count, every refusal
 * that reason's, and its log line. A scenario names the refusal it expects, so a blow refused for another reason
 * stays a breach. A reason is plain words (game-server/src/refusalTally.js), which a pattern reads as written.
 * @param {string} reason one of BLOW_REFUSALS
 * @param {number} [count] how many, where the scenario knows; any number when left out
 * @returns {RegExp[]}
 */
export function refusedBlowsFor(reason, count) {
  const counted = count == null ? '(\\d+)' : String(count);
  const sameCount = count == null ? '\\1' : String(count);
  return [
    new RegExp(`^${counted} refused \\(${sameCount} for ${reason}\\) \\(in `),
    new RegExp(`^blows: .+ in \\S+ refused a blow for ${reason}[ ,]`),
  ];
}

/** The body is placed beside a foe as a Recall would place it: `metres` off, on a floor, the foe in sight. */
export function recallTo(stage, bot, key, metres) {
  const spot = stage.spotBy(bot, key, metres);
  return !!spot && bot.placeAt(spot, stage.clock.now) !== false;
}

/** The nearest hostile foe of species `t` (any, when null) that a body can be placed `metres` beside. */
export function foeOfKind(stage, bot, t, metres) {
  return bot.hostile((_key, f) => t == null || f.t === t).find((key) => stage.spotBy(bot, key, metres)) ?? null;
}

/** The three kinds' names, one a kind, so the server's lines name each. */
export const NAMES = Object.freeze({ fighter: 'Brakka', ranger: 'Sylvane', mage: 'Mirelle' });
export const KIND_NAMES = Object.freeze(['fighter', 'ranger', 'mage']);

/**
 * The bot takes every piece of container `canon`, which lies at `feet`: it walks up to it, as a player does, or
 * is placed beside it where no straight walk reaches it, waits until the server trusts where it stands, opens it
 * and takes all. Answers its claims on it, or null where it could not come near.
 */
export async function loots(stage, bot, canon, feet) {
  const off = () => Math.hypot(bot.at()[0] - feet[0], bot.at()[2] - feet[2]);
  const level = () => Math.abs(bot.at()[1] - feet[1]) <= 1.5;
  const brain = bot.brain;
  bot.brain = null;
  if (off() > 1.5 && level()) {
    bot.goal = [feet[0], feet[1], feet[2]];
    await stage.until(() => off() <= 1.5 || !bot.alive, 120);
    bot.goal = null;
  }
  if (off() > 2.5 || !level()) {
    const spot = stage.spotNear(bot, feet, 1.2);
    if (!spot || bot.placeAt(spot, stage.clock.now) === false) {
      bot.brain = brain;
      return null;
    }
    await stage.tick(26);
  }
  // what the bot's own eyes do not see past a wall or a door it does not take, and a body just placed takes nothing
  const sees = bot.seesAt(feet) || bot.seesAt([feet[0], feet[1] - 0.5, feet[2]]);
  if (!sees || off() > 2.5 || !level() || !bot.alive) {
    bot.brain = brain;
    return null;
  }
  await stage.until(() => stage.clock.now - (bot.placedAt ?? -Infinity) > 1200, 30);
  await stage.until(() => bot.lootWords.has(canon) && bot.lootLists.has(canon), 60);
  bot.openBox(canon, stage.clock.now);
  await stage.tick(4);
  bot.takeAll(canon, stage.clock.now);
  await stage.until(() => bot.takesOf(canon).every((c) => c.verdict), 80);
  bot.brain = brain;
  return bot.takesOf(canon);
}

/** A claim as a line: what it asked for and what came of it. */
export const claimLine = (c) =>
  `${c.k} ${JSON.stringify(c.place)} x${c.n}: ${c.verdict ? (c.verdict.granted > 0 ? `granted ${c.verdict.granted}` : `refused (${c.verdict.refused ?? 'no reason said'})`) : 'no verdict'}`;

/**
 * The bot stands a foe of species `m` on `at` for the server to hold, and the scenario waits until the server
 * holds it and has said its health. Fails the scenario where the server never does.
 */
export async function heldFoe(stage, bot, { m, at, asks = true, leads = 'come', marks = {} }) {
  const h = bot.standHeld({ m, at, asks, leads, marks }, stage.clock.now);
  const stood = await stage.until(() => h.i != null && h.health != null, 300);
  assert.ok(stood, `the server holds ${bot.name}'s foe of species ${m}\n${story(stage, bot)}`);
  return h;
}

/** Ticks until the held foe `h` lies dead by the server's word and its body's list came, `most` ticks at the most. */
export async function untilFell(stage, h, most = 1600) {
  await stage.until(() => h.dead, most);
  if (h.dead) await stage.until(() => h.pieces != null, 100);
  return h.dead;
}

/** Every piece of a held foe's body, taken from where the bot stands or after a walk up to it. Answers its claims. */
export async function lootsHeld(stage, bot, h) {
  return loots(stage, bot, `enc:${h.i}`, h.at);
}

/**
 * The foe `key` casts the stock spell `spell` at the bot, by the server's own cast (spells.js _foeCast): the
 * test's hand chooses the spell where the foe's brain would roll for one. With `dice` the room's next rolls are
 * those: a low roll passes a chance, a high one fails a save.
 */
export function foeCasts(stage, bot, key, spell, dice = null) {
  const foes = stage.foes(bot.room);
  const f = stage.serverFoe(bot.room, key);
  const rolls = foes.rolls;
  const next = dice ? [...dice] : [];
  foes.rolls = () => (next.length ? next.shift() : rolls());
  try {
    foes.spells._foeCast(f, foes.spells.book.get(spell), stage.seat(bot));
  } finally {
    foes.rolls = rolls;
  }
}

/** The room's dice for the next spell a seat lands on a foe: the chance passes and the save fails, once. */
export function nextStrikeTakes(stage, room) {
  const spells = stage.foes(room).spells;
  const strike = spells._strike;
  spells._strike = function (...args) {
    spells._strike = strike;
    const rolls = this.room.rolls;
    const dice = [0, 0.99];
    this.room.rolls = () => (dice.length ? dice.shift() : rolls());
    try {
      return strike.apply(this, args);
    } finally {
      this.room.rolls = rolls;
    }
  };
}
