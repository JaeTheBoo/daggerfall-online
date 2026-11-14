// The play tour, the starting dungeon: a fighter, a ranger and a mage (tools/lib/playKinds.mjs), each sent through
// Privateer's Hold from its first room on a real game server in this process (tools/lib/playStage.mjs). Each plays
// to its kind against the dungeon's own foes, takes every piece from the bodies it leaves and from a pile, leaves
// by the way out into the open country and comes back in. Three newcomers of the three kinds die there and stand
// again at the way in. What must hold for an honest player is checked after every tick and at each scenario's end.
// No bot finds its way through a dungeon's halls: it walks straight at what it sees, and is placed by the next foe
// as a Recall would place it, as seldom as a page may be placed.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { HOLD, CELL, CELL_HOME } from '../../tools/lib/playStage.mjs';
import { PLAYS } from '../../tools/lib/playKinds.mjs';
import { staged, skip, story, honest, recallTo, loots, claimLine, NAMES, KIND_NAMES, seconds } from '../../tools/lib/playTour.mjs';
import { VIT_RISE_MS } from '../../game-server/src/seatVitals.js';

/** How near each kind is placed to the next foe it hunts: the fighter in reach, the other two at their range. */
const HUNT_M = Object.freeze({ fighter: 2, ranger: 8, mage: 7 });

for (const kind of KIND_NAMES) {
  test(`play tour: a ${kind} fights through the starting dungeon from its first room, takes every piece of its bodies and of a pile, and leaves by the way out and comes back`, { skip, timeout: 240_000 }, async (t) => {
    const stage = await staged(t);
    const bot = await stage.enter({ name: NAMES[kind], room: HOLD, character: { kind } });
    assert.deepEqual([bot.served, bot.counted, bot.enforce], [true, true, true]);
    const did = {};
    let idle = 0;
    let recalls = 0;
    const plays = PLAYS[kind](null, did);
    bot.brain = (b, now) => {
      idle = b.hostile((key) => b.sees(key)).length ? 0 : idle + 1;
      plays(b, now);
    };
    const acts = () => Object.values(did).reduce((n, v) => n + v, 0);
    const fell = () => [...bot.foes.values()].filter((f) => !f.xs && f.d).length;
    /** Each body and pile it took from, and its claims there. @type {[string, any[]][]} */
    const taken = [];
    const tried = new Set();
    // a body it left that lies in sight on its own floor, with no foe at its back
    const bodyNear = () => [...bot.foes].find(([key, f]) => !f.xs && f.d && !tried.has(key) && bot.farOf(key) < 12 && Math.abs(f.feet[1] - bot.at()[1]) < 1.5 && bot.sees(key) && !bot.hostile((k) => bot.farOf(k) < 5).length);
    for (let k = 0; k < 2400 && bot.alive && !(fell() >= 3 && acts() >= 14 && taken.length >= 2); k++) {
      await stage.tick();
      const body = bodyNear();
      if (body) {
        tried.add(body[0]);
        const claims = await loots(stage, bot, `corpse:${body[1].i}`, body[1].feet);
        if (claims) taken.push([`corpse:${body[1].i}`, claims]);
      }
      // nothing in sight for two seconds: the next foe is hunted, as a player walks on to it
      if (idle >= 40 && recalls < 8) {
        const next = bot.hostile().find((key) => stage.spotBy(bot, key, HUNT_M[kind]));
        if (next && recallTo(stage, bot, next, HUNT_M[kind])) recalls++;
        idle = 0;
      }
    }
    bot.brain = null;
    bot.goal = null;
    await stage.tick(40);
    t.diagnostic(`${kind}: did ${JSON.stringify(did)} in ${seconds(stage.clock.now)} s, ${fell()} foes fell, hunted on ${recalls} times, health ${bot.entity.health} of ${bot.entity.maxHealth}, magicka ${bot.entity.magicka}`);
    assert.ok(bot.alive, `the ${kind} lives\n${story(stage, bot)}`);
    assert.ok(fell() >= 1 && acts() >= 8, `the ${kind} fought: ${JSON.stringify(did)}\n${story(stage, bot)}`);

    // the first pile of the dungeon, once the bot may be placed by it
    const pile = stage.pileFeet(bot, 0);
    if (pile && bot.lootWords.has('loot:0')) {
      await stage.until(() => stage.clock.now - (bot.places?.at ?? 0) > 16_000, 340);
      const claims = await loots(stage, bot, 'loot:0', pile);
      if (claims) taken.push(['loot:0', claims]);
    }
    const claims = taken.flatMap(([, list]) => list);
    t.diagnostic(`${kind}: took from ${taken.map(([k, c]) => `${k} ${c.filter((x) => x.verdict?.granted > 0).length}/${c.length}`).join(', ')}; ${stage.grants.length} grants reached the feed`);
    assert.ok(taken.length >= 1, `a container was looted\n${story(stage, bot)}`);
    assert.deepEqual(claims.filter((c) => !(c.verdict?.granted > 0)).map(claimLine), [], `every piece asked for alone was granted\n${stage.lines.map((l) => l.line).filter((l) => l.startsWith('loot: ')).join('\n')}\n${story(stage, bot)}`);
    assert.equal(stage.grants.length, claims.length, 'each grant went to the feed once');

    // out by the way out into the open country, and in again: the room kept its dead and the count goes on
    const dead = fell();
    const health = bot.entity.health;
    await stage.move(bot, CELL, { home: CELL_HOME });
    await stage.tick(40);
    assert.ok(bot.open && bot.served && bot.room === CELL, 'the cell outside welcomed it');
    await stage.move(bot, HOLD);
    await stage.tick(40);
    assert.equal(fell(), dead, 'the dungeon kept its dead while it was away');
    assert.equal(bot.entity.health, health, 'and its health is what it left with');
    bot.brain = plays;
    const before = acts();
    await stage.until(() => acts() >= before + 3, 300);
    bot.brain = null;
    bot.goal = null;
    await stage.tick(40);
    t.diagnostic(`${kind}: back in, ${acts() - before} more acts`);
    honest(t, stage);
  });
}

test('play tour: three newcomers of the three kinds die in the starting dungeon, stand again at its way in, and fight on', { skip, timeout: 240_000 }, async (t) => {
  const stage = await staged(t);
  const bots = [];
  for (const kind of KIND_NAMES) bots.push(await stage.enter({ name: NAMES[kind], room: HOLD, character: { kind, level: 1, health: 28 } }));
  const start = bots[0].at();
  // each walks at the nearest foe with its hands down, as a newcomer who has not found the keys
  for (const b of bots) b.brain = (bot) => (bot.goal = bot.feetOf(bot.hostile()[0] ?? '') ?? null);
  assert.ok(await stage.until(() => bots.every((b) => !b.alive), 3000), `the dungeon's first foes felled all three\n${bots.map((b) => story(stage, b)).join('\n')}`);
  await stage.until(() => bots.every((b) => stage.clock.now - b.deaths[0].at > VIT_RISE_MS + 500), 200);
  for (const b of bots) {
    b.brain = null;
    b.goal = null;
    assert.ok(b.rise(stage.clock.now, 50));
    assert.ok(b.placeAt(start, stage.clock.now));
  }
  await stage.tick(30);
  const rose = stage.lines.map((l) => l.line).filter((l) => l.includes('rose where it fell'));
  assert.equal(rose.length, 3, rose.join('\n'));
  assert.ok(rose.every((l) => l.endsWith(', the starting dungeon')), rose.join('\n'));
  for (const b of bots) assert.equal(stage.seat(b).vitals.dead, false, `${b.name} is in the fight again`);
  // risen, each plays to its kind: its blows are answered again
  const did = Object.fromEntries(bots.map((b) => [b.name, {}]));
  for (const b of bots) b.brain = PLAYS[b.kind](null, did[b.name]);
  await stage.tick(400);
  for (const b of bots) b.brain = null;
  await stage.tick(40);
  t.diagnostic(`after the rise: ${bots.map((b) => `${b.kind} ${JSON.stringify(did[b.name])} deaths ${b.deaths.length}`).join('; ')}`);
  honest(t, stage, { allow: [/ fell \(/, /rose where it fell/, /\d+ deaths/, /died on the server's count/] });
});
