// The play tour, the server's sheet: the character the server rolls and counts is the character its page plays.
// Each scenario stands a bot on a real game server in this process (tools/lib/playStage.mjs) as a page of that
// character plays online, and reads the server's own copy of it: the health and magicka it allows, the powers its
// rolls read. What must hold for an honest player is checked after every tick and at each scenario's end.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { HOLD, CELL, CELL_HOME } from '../../tools/lib/playStage.mjs';
import { staged, skip, story, honest } from '../../tools/lib/playTour.mjs';
import { skyWith } from '../../tools/lib/playSky.mjs';
import { liveStat } from '../../src/systems/statMods.js';

/** Orc Strength: Fortify Strength on the caster, in SPELLS.STD. */
const ORC_STRENGTH = 82;

/** The server's count of a bot and what the bot's page shows, side by side. */
function side(stage, bot) {
  const seat = stage.seat(bot);
  const L = seat?.vitals;
  return { room: bot.room, max: L?.max, hp: L?.hp, pageMax: bot.entity.maxHealth, pageHp: Math.floor(bot.entity.health), mm: seat?.sheet?.maxMagicka, pageMm: bot.entity.maxMagicka };
}

test('play tour: a Renown 10 fighter whose rolls fell under its level’s floor walks through three rooms at full health, and the server allows the health and magicka its page shows', { skip, timeout: 120_000 }, async (t) => {
  const stage = await staged(t);
  // its stored maximum is under what its class and level hold online: the floor and Renown's share lie over it
  const bot = await stage.enter({ name: 'Brakka', room: HOLD, character: { kind: 'fighter', level: 10, health: 60, renown: 10 } });
  assert.ok(bot.entity.maxHealth > 60 + 27, `the page wears the online layer: ${bot.entity.maxHealth}`);
  const seen = [];
  for (const [room, home] of [[HOLD, null], [CELL, CELL_HOME], [HOLD, null]]) {
    if (room !== bot.room) await stage.move(bot, room, home ? { home } : {});
    await stage.until(() => bot.reported && stage.seat(bot)?.vitals?.heard, 60);
    await stage.tick(10);
    seen.push(side(stage, bot));
  }
  for (const s of seen) {
    assert.equal(s.max, s.pageMax, `the server allows the most health the page shows in ${s.room}: ${JSON.stringify(s)}\n${story(stage, bot)}`);
    assert.equal(s.hp, s.pageHp, `and counts the page's full health in ${s.room}: ${JSON.stringify(s)}`);
    assert.equal(s.mm, s.pageMm, `its sheet holds the most magicka the page shows in ${s.room}: ${JSON.stringify(s)}`);
  }
  honest(t, stage);
});

test('play tour: a Renown 30 fighter whose stars give it health and Speed walks the starting dungeon, and the server allows its health and keeps pace with it', { skip, timeout: 120_000 }, async (t) => {
  const stage = await staged(t);
  const firm = skyWith([['hp', 1], ['speed', 1], ['speed', 1], ['speed', 1]]);
  const bot = await stage.enter({ name: 'Brakka', room: HOLD, character: { kind: 'fighter', level: 10, renown: 30, firm } });
  const seat = stage.seat(bot);
  assert.equal(liveStat(seat.sheet, 'speed'), liveStat(bot.entity, 'speed'), 'the server\'s sheet plays under the page\'s sky');
  const welcome = bot.heardLog.find((h) => h.f.t === 'welcome')?.f;
  assert.equal(welcome?.stats?.speed, bot.stats.speed, `its body runs at the page's speed: ${JSON.stringify(welcome?.stats)} for ${JSON.stringify(bot.stats)}`);
  await stage.until(() => bot.reported && seat.vitals?.heard, 60);
  const s = side(stage, bot);
  assert.equal(s.max, s.pageMax, `the stars' health is allowed: ${JSON.stringify(s)}`);
  // it walks the dungeon's first hall toward the nearest foe, running as its stars let it
  const far = bot.hostile()[0];
  bot.goal = far ? bot.feetOf(far) : null;
  assert.ok(bot.goal, 'a foe to walk at');
  await stage.tick(80);
  bot.goal = null;
  await stage.tick(20);
  honest(t, stage, { allow: [/ fell \(/] });
});

test('play tour: a mage casts Orc Strength on itself in the starting dungeon, and the sheet the server rolls its blows on holds the Strength it gives until the spell ends', { skip, timeout: 120_000 }, async (t) => {
  const stage = await staged(t);
  const bot = await stage.enter({ name: 'Mirelle', room: HOLD, character: { kind: 'mage', level: 10, spells: [ORC_STRENGTH] } });
  const seat = stage.seat(bot);
  // a body just placed casts nothing yet, as no hand is that quick
  await stage.tick(30);
  const base = liveStat(seat.sheet, 'strength');
  assert.equal(liveStat(bot.entity, 'strength'), base, 'the two sheets agree before the cast');
  assert.ok(bot.cast(bot.spell(ORC_STRENGTH), null, stage.clock.now), `the cast goes\n${story(stage, bot)}`);
  assert.ok(await stage.until(() => liveStat(seat.sheet, 'strength') > base, 40), `the server's sheet holds the Fortify\n${story(stage, bot)}`);
  const buff = seat.sheet.activeEffects.find((a) => a.kind === 'fortifyAttribute');
  assert.ok(await stage.until(() => liveStat(seat.sheet, 'strength') === base, 2400), `and holds it no longer once its rounds ran out: ${JSON.stringify(buff)}`);
  honest(t, stage, { allow: [/ fell \(/] });
});
