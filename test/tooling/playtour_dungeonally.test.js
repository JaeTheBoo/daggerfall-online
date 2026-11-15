// The play tour under GS_DECLARED=refuse, for a dungeon's own ally: a summon in the starting dungeon, which the
// server once left to its page. The server holds it. A foe of the dungeon's layout, whose brain the server runs,
// hunts it and lands its blows on it by the server's roll, and its page is told each (`maul`). The summon's own
// blow at that foe goes up as its page's word that it came due (`swing` with `fo`), and the server rolls it.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { HOLD } from '../../tools/lib/playStage.mjs';
import { staged, skip, story, honest, heldFoe, recallTo, NAMES } from '../../tools/lib/playTour.mjs';

const ORC = 7;
const told = (stage) => stage.lines.map((l) => l.line).filter((l) => l.startsWith('declared: '));

test('play tour: under GS_DECLARED=refuse a summon in the starting dungeon is held: a layout foe hunts it and lands its blows on it by the server’s roll, and the summon’s blow at that foe is the server’s', { skip, timeout: 240_000 }, async (t) => {
  const stage = await staged(t, { declared: 'refuse' });
  const bot = await stage.enter({ name: NAMES.mage, room: HOLD, character: { kind: 'mage', level: 10, health: 2000 } });
  await stage.tick(10);
  const key = bot.hostile((k) => k[0] === 'l').find((k) => stage.spotBy(bot, k, 9) && stage.spotBy(bot, k, 1));
  assert.ok(key, `a layout foe with floor about it\n${story(stage, bot)}`);
  const foe = stage.serverFoe(HOLD, key);
  const at = stage.spotBy(bot, key, 1);
  assert.ok(recallTo(stage, bot, key, 9), 'the mage stands off');
  const summon = await heldFoe(stage, bot, { m: ORC, at, asks: false, leads: 'stay', marks: { al: 1 } });
  const theirs = stage.serverFoe(HOLD, summon.key);
  theirs.entity.maxHealth = theirs.entity.health = 500;
  const mauls = [];
  const seat = stage.seat(bot);
  const send = seat.send;
  seat.send = (frame) => (frame?.t === 'maul' && mauls.push(frame), send(frame));
  assert.ok(await stage.until(() => theirs.entity.health < 500, 1200), `the layout foe struck the summon\n${story(stage, bot)}`);
  assert.equal(foe.huntAlly, theirs, 'it hunts the summon');
  const struck = mauls.filter((m) => m.fo === foe.i && m.at === summon.i && m.d > 0);
  assert.ok(struck.length >= 1, 'the summon’s page is told of each blow');
  assert.equal(theirs.entity.health, 500 - mauls.filter((m) => m.at === summon.i).reduce((n, m) => n + m.d, 0), 'each the server’s roll on its copy');
  // the summon strikes back: its page says each blow came due, and the server rolls it
  const health = foe.entity.health;
  for (let k = 0; k < 40 && foe.entity.health === health && !foe.dead; k++) {
    bot._say({ t: 'swing', i: summon.i, fo: foe.i }, stage.clock.now);
    await stage.tick(20);
  }
  assert.ok(foe.entity.health < health || foe.dead, `the summon’s blow landed\n${story(stage, bot)}`);
  assert.ok(mauls.some((m) => m.i === summon.i && m.fo === foe.i && m.d > 0), 'its verdict came');
  assert.deepEqual([foe.by, foe.allyBy], [seat, theirs], 'the mage’s blow, and the foe turns on the summon');
  assert.deepEqual(told(stage), []);
  honest(t, stage);
});
