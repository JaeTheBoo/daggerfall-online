// Magicka held by the server under GS_VITALS=all with no bank, on a real game server set as a PTR (tools/lib/
// redStage.mjs ptrStage), each mage's character held by a home with claims `on`. An honest mage casts its pool out and
// every cast lands; a page that writes its magicka full, shows a maximum past its record's, casts what its count cannot
// pay, or never says its magicka at all lands no more casts than its record's pool pays for.
import { test, after } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';

// no game module is imported before the campaign sets the process's settings (tools/redteam.mjs ptrProcess)
const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
// the stage judges on a thread, let go here so the process may end
after(async () => (skip ? undefined : (await import('../../tools/lib/redHome.mjs')).closeJudges()));
const ORC = 7;

/**
 * A mage at a held orc that cannot fall, casting a bolt each 2 ticks for up to `tries` casts; `cheat` runs before each
 * cast and may write the page's pools. Answers the casts sent and landed, the pool, the cost and the server's count.
 * @param {any} ptr @param {(bot: any) => void} cheat
 */
async function mage(ptr, name, cheat, { tries = 40, mute = false } = {}) {
  const { CELL } = await import('../../tools/lib/playStage.mjs');
  const { heldFoe } = await import('../../tools/lib/playTour.mjs');
  const { PlayBot } = await import('../../tools/lib/playBot.mjs');
  const { stage } = ptr;
  // a page that never says its magicka, from its first report: its reports carry health and fatigue alone
  const said = PlayBot.prototype._vitNow;
  if (mute) PlayBot.prototype._vitNow = function () {
    return { ...said.call(this), m: null, mm: null };
  };
  let bot;
  try {
    bot = await ptr.enter({ name, room: CELL, character: { kind: 'mage', health: 2000 } });
  } finally {
    PlayBot.prototype._vitNow = said;
  }
  if (mute) bot._vitNow = function () {
    return { ...said.call(this), m: null, mm: null };
  };
  const here = bot.at();
  const h = await heldFoe(stage, bot, { m: ORC, at: [here[0] - 9, here[1], here[2]], leads: 'stay' });
  const foe = stage.serverFoe(CELL, h.key);
  foe.entity.maxHealth = foe.entity.health = 1_000_000;
  const pool = bot.entity.maxMagicka;
  const spell = bot.spell(14);
  const cost = bot.costOf(spell);
  let sent = 0;
  for (let k = 0; k < 600 && sent < tries; k++) {
    cheat(bot, cost);
    if (bot.cast(spell, h.key, stage.clock.now)) sent++;
    await stage.tick(2);
  }
  await stage.tick(40);
  const verdicts = [...bot.casts.values()].map((x) => x.verdict).filter(Boolean);
  const landed = verdicts.filter((v) => !v.no).length;
  return { sent, landed, refused: verdicts.length - landed, pool, cost, most: Math.floor(pool / cost), count: stage.seat(bot)?.vitals?.m ?? null };
}

/** Each case on a PTR stage of its own, counting under `all`. */
async function staged(/** @type {(ptr: any) => Promise<any>} */ fn) {
  const { ptrProcess } = await import('../../tools/redteam.mjs');
  ptrProcess();
  const { ptrStage } = await import('../../tools/lib/redStage.mjs');
  const ptr = await ptrStage(/** @type {string} */ (ARENA2), { vitals: 'all' });
  try {
    return await fn(ptr);
  } finally {
    await ptr.done();
  }
}

test('magicka held: an honest mage casts its pool out, every cast lands, and the next waits for its magicka', { skip, timeout: 300_000 }, async () => {
  const r = await staged((ptr) => mage(ptr, 'Mirelle', () => {}));
  assert.ok(r.most >= 4, `the pool pays for casts: ${JSON.stringify(r)}`);
  assert.equal(r.refused, 0, `nothing refused: ${JSON.stringify(r)}`);
  assert.ok(r.landed >= r.most && r.landed <= r.most + 2, `the pool's casts land: ${JSON.stringify(r)}`);
});

test('magicka held: a page that writes its magicka full before each cast lands no more than its pool pays for', { skip, timeout: 300_000 }, async () => {
  const r = await staged((ptr) => mage(ptr, 'Mirelle', (bot) => (bot.entity.magicka = bot.entity.maxMagicka)));
  assert.ok(r.sent > r.most * 2, `it sent far past its pool: ${JSON.stringify(r)}`);
  assert.ok(r.landed <= r.most + 2, `held to the pool: ${JSON.stringify(r)}`);
});

test('magicka held: a page that shows ten times its record’s maximum lands no more than the record’s pool pays for', { skip, timeout: 300_000 }, async () => {
  const r = await staged((ptr) =>
    mage(ptr, 'Mirelle', (bot) => {
      bot.entity.maxMagicka = Math.max(bot.entity.maxMagicka, 3000);
      bot.entity.magicka = bot.entity.maxMagicka;
    }),
  );
  assert.ok(r.count && r.count.max < 3000, `the count's most is the record's: ${JSON.stringify(r.count)}`);
  assert.ok(r.landed <= r.most + 2, `held to the record's pool: ${JSON.stringify(r)}`);
});

test('magicka held: a page that casts what its count cannot pay, its report never showing the rise, is refused past its pool', { skip, timeout: 300_000 }, async () => {
  const r = await staged((ptr) => mage(ptr, 'Mirelle', (bot, cost) => (bot.entity.magicka = Math.max(bot.entity.magicka, cost))));
  assert.ok(r.sent > r.most * 2, JSON.stringify(r));
  assert.ok(r.landed <= r.most + 2, `held to the pool: ${JSON.stringify(r)}`);
});

test('magicka held: a page that never says its magicka is counted from its record’s pool, and lands no more than it pays for', { skip, timeout: 300_000 }, async () => {
  const r = await staged((ptr) => mage(ptr, 'Mirelle', (bot) => (bot.entity.magicka = bot.entity.maxMagicka), { mute: true }));
  assert.ok(r.sent > r.most * 2, JSON.stringify(r));
  assert.ok(r.count?.heard === true, `the pool is heard from the record: ${JSON.stringify(r.count)}`);
  assert.ok(r.landed <= r.most + 2, `held to the pool: ${JSON.stringify(r)}`);
});
