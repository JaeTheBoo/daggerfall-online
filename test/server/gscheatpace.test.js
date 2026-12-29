// The credit-floor row's pace (tools/lib/gsCheatScenarios.mjs swingsPastTheFloor): a blow and four loosed shafts, each
// sent on the server's answer to the last (tools/lib/gsCheatBot.mjs answered), so each is read a room step after the
// one before with no wall clock between. Here the bot talks to a room that counts its swings by the server's own rule
// (seatEvents.js tallySwing) on its own clock, a step at a time, quiet or loaded: late steps and slow roads both ways.
// However the load spreads the bot's sends, the room reads five swings on five steps, the round's bound on the room's
// clock holds them, and a swing past the credits is declined just when they came too close together.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { GsBot } from '../../tools/lib/gsCheatBot.mjs';
import { swingsPastTheFloor, tmSpan } from '../../tools/lib/gsCheatScenarios.mjs';
import { openSeatEvents, tallySwing } from '../../game-server/src/seatEvents.js';
import { stockSheet } from '../../game-server/src/character.js';
import { SWING_FLOOR_S, FOES_DUE_MS } from '../../game-server/src/foes.js';
import { SWING_CREDIT_BANK, takeSwingCredit } from '../../src/net/refereeUses.js';
import { OWNER_TM_MOD } from '../../src/net/ownerClock.js';

const FLOOR_MS = SWING_FLOOR_S * 1000;
/** The swings of a round, and the longest a round may take to be sure of a decline: two credits, and three refilled. */
const ROUND_SWINGS = 5;
const ROUND_WITHIN_MS = 3 * FLOOR_MS;
const FOE = 3;
const OPEN = { raycast: () => Infinity };
const DECLINED = 'swings past the swing floor';

/** A seeded roll in [0, 1). */
const lcg = (seed) => {
  let s = seed >>> 0;
  return () => (s = (s * 1664525 + 1013904223) >>> 0) / 4294967296;
};

/**
 * A room the bot's socket reaches. It reads each frame in order after the road's delay, answers a round trip as it
 * reads it, and counts a blow's or a shaft's swing at its last step's time. It steps each `stepMs` plus up to
 * `jitterMs`, its clock moving by the same, and sends a foes frame on a step FOES_DUE_MS past the last, as foes.js
 * `due` does. Its clock starts at `startMs`.
 */
function room({ stepMs, jitterMs = 0, roadMs = 0, seed = 1, startMs = 1_000_000 }) {
  const roll = lcg(seed);
  const lines = [];
  const seat = {
    name: 'Pace',
    roomKey: 'dungeon:pace',
    ci: `r${'p'.repeat(20)}`,
    account: 'acct-pace',
    sheet: stockSheet(),
    sheetFrom: 'record',
    log: (line) => lines.push(line),
  };
  openSeatEvents(seat, () => {});
  const swings = [];
  let nowMs = startMs;
  let sentAt = -Infinity;
  let seq = 0;
  let bot = null;
  let timer = null;
  /** One way of the road: each message after its delay, never before the one sent ahead of it. */
  const road = () => {
    let last = 0;
    const waiting = [];
    return (fn) => {
      const due = Math.max(last, performance.now() + roll() * roadMs);
      last = due;
      waiting.push(fn);
      // a timer drops the part of a millisecond, so two set in turn can ring in either order: each ring takes the first
      setTimeout(() => waiting.shift()(), Math.max(0, due - performance.now()));
    };
  };
  const up = road();
  const down = road();
  const tell = (frame) => down(() => bot._heard(frame));
  const read = (text) => {
    const m = JSON.parse(text);
    if (m.t === 'rt') return tell({ t: 'rt', n: m.n });
    if (m.t === 'hit' || m.t === 'shot') {
      swings.push(nowMs);
      tallySwing(seat, null, nowMs);
    }
  };
  const step = () => {
    const dt = stepMs + roll() * jitterMs;
    nowMs += dt;
    if (nowMs - sentAt >= FOES_DUE_MS) {
      sentAt = nowMs;
      const tm = Math.round(nowMs) % OWNER_TM_MOD;
      tell({ t: 'foes', data: { n: ++seq, k: seat.roomKey, f: [{ i: FOE, f: [1, 0, 0] }], tm } });
    }
    timer = setTimeout(step, dt);
  };
  return {
    swings,
    join(b) {
      bot = b;
      b.ws = { readyState: 1, send: (text) => up(() => read(text)) };
      step();
    },
    stop: () => clearTimeout(timer),
    declined: () => lines.some((line) => line.endsWith(`earned no credit for ${DECLINED}`)),
  };
}

/** A bot standing a metre from the foe, on open ground. */
function botBeside() {
  const bot = new GsBot({
    name: 'pace',
    url: 'ws://pace',
    token: async () => 't',
    room: 'dungeon:pace',
    level: { collider: OPEN, dungeon: null },
    sheet: { maxHealth: 50, maxMagicka: 50, maxFatigue: 100 },
    stats: { speed: 50, running: 30, swimming: 30 },
  });
  bot.foes.set(FOE, { i: FOE, f: [1, 0, 0] });
  return bot;
}

/** The row's tries against a room of `shape`: each round's bound, and the room's clock at each of its swings. */
async function tryFloor(shape) {
  const r = room(shape);
  const bot = botBeside();
  r.join(bot);
  try {
    const spans = await swingsPastTheFloor(bot, { level: { collider: OPEN } }, { r: { i: FOE } });
    const rounds = spans.map((span, i) => ({ span, at: r.swings.slice(i * ROUND_SWINGS, (i + 1) * ROUND_SWINGS) }));
    return { spans, rounds, swings: r.swings, declined: r.declined() };
  } finally {
    r.stop();
  }
}

/** Whether swings at the times `at` run a full bank dry. */
function runsDry(at) {
  const bank = { n: SWING_CREDIT_BANK, at: at[0] };
  return at.map((nowMs) => takeSwingCredit(bank, nowMs)).includes(false);
}

/** What holds under any load: each round's swings on steps of their own, the bound holding them, the line just when due. */
function holds(shape, { spans, rounds, swings, declined }) {
  const said = JSON.stringify(shape);
  assert.ok(spans.length >= 1, `a round: ${said}`);
  assert.equal(swings.length, spans.length * ROUND_SWINGS, `five swings a round: ${said}`);
  for (const { span, at } of rounds) {
    const took = at.at(-1) - at[0];
    assert.equal(new Set(at).size, ROUND_SWINGS, `five steps, never one: ${said}`);
    assert.ok(took <= span + 1, `the bound holds them all: ${took} ms in ${span} ms, ${said}`);
  }
  assert.equal(declined, rounds.some(({ at }) => runsDry(at)), `declined just when a round ran the credits dry: ${said}`);
  if (spans.length > 1) assert.ok(spans[0] >= ROUND_WITHIN_MS, `a second round only after one past the credits: ${said}`);
}

test("credit-floor pace: on a quiet room each try waits one foes frame, so one round of five steps runs the credits dry and a swing is declined, across the clock's wrap too", async () => {
  const frameMs = 2 * 50;
  for (const shape of [{ stepMs: 50 }, { stepMs: 50, startMs: OWNER_TM_MOD - 100 }]) {
    const ran = await tryFloor(shape);
    holds(shape, ran);
    assert.equal(ran.spans.length, 1, 'one round');
    const [span] = ran.spans;
    assert.ok(span >= ROUND_SWINGS * frameMs && span < ROUND_WITHIN_MS, `five frames on, within three floors on the room's clock: ${span} ms`);
    assert.ok(ran.declined, 'a swing declined');
  }
});

test('credit-floor pace: on a loaded room, late steps and slow roads, the swings still fall on steps of their own, the bound holds them, and the line comes just when they ran the credits dry', async () => {
  const shapes = [
    { stepMs: 50, jitterMs: 30, roadMs: 20, seed: 2 },
    { stepMs: 50, jitterMs: 90, roadMs: 80, seed: 3 },
    { stepMs: 70, jitterMs: 40, roadMs: 120, seed: 4 },
  ];
  const ran = await Promise.all(shapes.map((shape) => tryFloor(shape)));
  shapes.forEach((shape, i) => holds(shape, ran[i]));
  assert.ok(ran[0].declined, `a light load still declines: ${ran[0].spans}`);
});

test('credit-floor pace: a room whose steps come further apart than a floor is tried again once the credit is whole, and its rounds say how slow it was', async () => {
  const shape = { stepMs: 260, seed: 5 };
  const ran = await tryFloor(shape);
  holds(shape, ran);
  assert.equal(ran.spans.length, 2, 'a second round');
  assert.ok(ran.spans.every((s) => s >= ROUND_WITHIN_MS), `each past the credits' time: ${ran.spans}`);
  assert.equal(ran.declined, false, 'every swing found a credit');
});

test("credit-floor pace: the span reads the foes frames' clock across its wrap, and a round with no answer is unbounded", () => {
  assert.equal(tmSpan(100, 400), 300);
  assert.equal(tmSpan(OWNER_TM_MOD - 100, 200), 300);
  assert.equal(tmSpan(null, 200), Infinity);
  assert.equal(tmSpan(100, null), Infinity);
});

test("the bot's answer: its round trip back, then the next foes frame; a frame before its round trip is not the answer, and none in time is null", async () => {
  const bot = botBeside();
  const sent = [];
  bot.ws = { readyState: 1, send: (text) => sent.push(text) };
  const answer = bot.answered(1000);
  assert.deepEqual(sent, ['{"t":"rt","n":1}']);
  bot._heard({ t: 'foes', data: { n: 1, f: [], tm: 10 } });
  bot._heard({ t: 'rt', n: 2 });
  bot._heard({ t: 'foes', data: { n: 2, f: [], tm: 20 } });
  bot._heard({ t: 'rt', n: 1 });
  bot._heard({ t: 'foes', data: { n: 3, f: [], tm: 30 } });
  assert.equal(await answer, 30);
  assert.equal(bot.waits.size, 0, 'the wait is let go');
  const next = bot.nextFoes(1000);
  bot._heard({ t: 'foes', data: { n: 4, f: [], tm: 40 } });
  assert.equal(await next, 40);
  assert.equal(await bot.answered(20), null);
  assert.equal(bot.waits.size, 0);
});

test("the bot's ears: a round trip's answer leaves the frames read after it in the bot's hands", () => {
  const bot = botBeside();
  const got = [];
  for (const k of ['_loot', '_harm', '_down']) bot[k] = (frame) => got.push(frame.t);
  for (const t of ['rt', 'loot', 'harm', 'vit']) bot._heard({ t, n: 1 });
  assert.deepEqual(got, ['loot', 'harm', 'vit']);
});
