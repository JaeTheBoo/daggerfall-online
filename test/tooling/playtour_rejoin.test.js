// The play tour, a socket that drops and joins again: a fighter, a ranger and a mage (tools/lib/playKinds.mjs) on
// a real game server in this process (tools/lib/playStage.mjs). Each loses its socket in the middle of a fight
// with a held foe in the open country, with a take in the air over the foe's body, in the middle of a dungeon's
// fight and of a take there, in a hold, and as it lies dead, and joins again a few seconds on, as a page's own
// retry does. What it held, what it had taken and what the server counts of it must be as it left them.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { CELL, CELL_HOME, HOLD } from '../../tools/lib/playStage.mjs';
import { PLAYS, SPELL } from '../../tools/lib/playKinds.mjs';
import { VIT_RISE_MS } from '../../game-server/src/seatVitals.js';
import { staged, skip, story, honest, heldFoe, untilFell, lootsHeld, loots, recallTo, foeOfKind, foeCasts, claimLine, NAMES, KIND_NAMES } from '../../tools/lib/playTour.mjs';

const ORC = 7;
const SPELLSWORD = 129;
/** What a container's word says is gone of it. */
const goneOf = (word) => JSON.stringify([[...(word?.x ?? [])].sort(), [...(word?.c ?? [])].sort()]);

/** The socket drops, `ticks` pass with no socket, and the page joins its room again. */
async function dropsAndJoins(stage, bot, ticks = 60) {
  await stage.drop(bot);
  await stage.tick(ticks);
  await stage.knock(bot);
  await stage.tick(2);
}

for (const kind of KIND_NAMES) {
  test(`play tour: a ${kind}’s socket drops in a fight with a held foe and with a take in the air, and it joins again to the same foe, wounded, and the same body`, { skip, timeout: 240_000 }, async (t) => {
    const stage = await staged(t, { heldSwings: 'server' });
    const bot = await stage.enter({ name: NAMES[kind], room: CELL, character: { kind, health: 1500 }, home: CELL_HOME });
    const here = bot.at();
    const orc = await heldFoe(stage, bot, { m: ORC, at: [here[0] - 6, here[1], here[2]] });
    stage.serverFoe(CELL, orc.key).entity.maxHealth = stage.serverFoe(CELL, orc.key).entity.health = 1200;
    const did = {};
    bot.brain = PLAYS[kind](() => orc.key, did, { ward: false, closes: true });
    assert.ok(await stage.until(() => bot.verdicts.length >= 4 && bot.verdicts.some((v) => v.d > 0), 800), `the ${kind} wounded the orc\n${story(stage, bot)}`);
    // the socket drops in the middle of it: a swing, a shaft or a spell may be in the air
    const wounded = stage.serverFoe(CELL, orc.key).entity.health;
    const health = bot.entity.health;
    const was = orc.i;
    await dropsAndJoins(stage, bot);
    assert.ok(await stage.until(() => orc.i != null && orc.health != null, 200), `the orc is held again after the join\n${story(stage, bot)}`);
    const again = stage.serverFoe(CELL, orc.key);
    t.diagnostic(`${kind}: the orc was x${was} at ${wounded} of 1200; after the join it is x${orc.i} at ${again.entity.health}; the bot ${health} then ${bot.entity.health}, the server counts ${stage.seat(bot).vitals.hp}`);
    assert.equal(again.entity.health, wounded, 'the foe kept its wounds');
    assert.equal(again.entity.maxHealth, 1200, 'and its health at most');
    assert.equal(stage.foes(CELL).rest.size, 1, 'and the room holds the one foe');
    // the fight goes on to its end, and each act after the join is answered
    const before = bot.verdicts.length;
    again.entity.health = Math.min(again.entity.health, 60);
    assert.ok(await untilFell(stage, orc, 1200), `the orc fell after the join: ${JSON.stringify(did)}\n${story(stage, bot)}`);
    bot.brain = null;
    bot.goal = null;
    assert.ok(bot.verdicts.length > before, 'the acts after the join were answered');
    // a take goes up as the socket drops: whatever the server made of it, the body says the same after the join
    await stage.tick(20);
    const canon = `enc:${orc.i}`;
    const pieces = orc.pieces;
    const grants = stage.grants.length;
    if (pieces > 0) {
      const here2 = bot.at();
      if (Math.hypot(here2[0] - orc.at[0], here2[2] - orc.at[2]) > 2) {
        bot.goal = orc.at;
        await stage.until(() => Math.hypot(bot.at()[0] - orc.at[0], bot.at()[2] - orc.at[2]) < 1.5, 200);
        bot.goal = null;
        await stage.tick(4);
      }
      assert.ok(bot.claim(canon, stage.clock.now), 'the take went up');
      bot.link.flush(stage.clock.now + 1);
    }
    await dropsAndJoins(stage, bot);
    assert.ok(await stage.until(() => orc.i != null && orc.pieces != null, 200), `the body lies here again after the join\n${story(stage, bot)}`);
    const word = bot.lootWords.get(`enc:${orc.i}`);
    const took = stage.grants.length - grants;
    t.diagnostic(`${kind}: a body of ${pieces} pieces; the take in the air was ${took ? 'granted before the socket closed' : 'never judged'}; after the join the body is x${orc.i} with ${orc.pieces} pieces, gone ${goneOf(word)}`);
    assert.equal(orc.pieces, pieces, 'the body kept its list');
    assert.equal(goneOf(word) !== '[[],[]]', took > 0, 'and what is gone of it is what the server granted');
    const rest = await lootsHeld(stage, bot, orc);
    assert.ok(rest, 'the bot stands by the body');
    assert.deepEqual(rest.filter((c) => !(c.verdict?.granted > 0)).map(claimLine), [], `every piece left on it was granted\n${story(stage, bot)}`);
    assert.ok(bot.letGo(orc, stage.clock.now));
    await stage.tick(10);
    honest(t, stage);
  });

  test(`play tour: a ${kind}’s socket drops in a dungeon’s fight and with a take in the air, and it joins again to the same room, count and body`, { skip, timeout: 240_000 }, async (t) => {
    const stage = await staged(t);
    const bot = await stage.enter({ name: NAMES[kind], room: HOLD, character: { kind, health: 900 } });
    const did = {};
    const plays = PLAYS[kind](null, did);
    bot.brain = plays;
    const fell = () => [...bot.foes.values()].filter((f) => !f.xs && f.d);
    const hurt = () => bot.harms.some((h) => h.took > 0);
    assert.ok(await stage.until(() => fell().length >= 1 && (hurt() || fell().length >= 2), 2400), `the ${kind} fought in the dungeon's first room: ${JSON.stringify(did)}\n${story(stage, bot)}`);
    // the socket drops in the fight, with foes about, and the page joins again three seconds on
    const health = bot.entity.health;
    const dead = fell().length;
    await dropsAndJoins(stage, bot);
    await stage.tick(20);
    t.diagnostic(`${kind}: dropped at ${health} health with ${dead} foes down; after the join it holds ${bot.entity.health}, the server counts ${stage.seat(bot).vitals.hp}, ${fell().length} foes down; ${JSON.stringify(did)}`);
    assert.ok(fell().length >= dead, 'the room kept its dead');
    assert.ok(Math.abs(stage.seat(bot).vitals.hp - bot.entity.health) < 1 || !bot.reported, `the count goes on from where it was: the server ${stage.seat(bot).vitals.hp}, the bot ${bot.entity.health}`);
    const before = bot.verdicts.length + [...bot.casts.values()].filter((c) => c.verdict).length;
    await stage.until(() => bot.verdicts.length + [...bot.casts.values()].filter((c) => c.verdict).length > before + 1 || !bot.hostile((k) => bot.sees(k)).length, 400);
    bot.brain = null;
    bot.goal = null;
    // a take goes up as the socket drops; after the join it is said again under its own id, and answered
    const body = fell().find((f) => bot.farOf(`l${f.i}`) < 14 && Math.abs(f.feet[1] - bot.at()[1]) < 1.5 && bot.seesAt(f.feet) && bot.lootLists.get(`corpse:${f.i}`)?.pieces.length > 0);
    if (!body) {
      t.diagnostic(`${kind}: no body with a piece lies in its sight: the take in the air was not played`);
      return honest(t, stage);
    }
    const canon = `corpse:${body.i}`;
    bot.goal = body.feet;
    await stage.until(() => bot.farOf(`l${body.i}`) < 1.5, 200);
    bot.goal = null;
    await stage.tick(6);
    const grants = stage.grants.length;
    assert.ok(bot.claim(canon, stage.clock.now), 'the take went up');
    bot.link.flush(stage.clock.now + 1);
    await dropsAndJoins(stage, bot, 40);
    await stage.until(() => bot.lootWords.has(canon), 60);
    const resaid = bot.resayClaims(stage.clock.now);
    await stage.until(() => bot.claims.every((c) => c.verdict), 80);
    const claim = bot.claims.at(-1);
    t.diagnostic(`${kind}: the take in the air on ${canon}: ${stage.grants.length - grants} grant before the socket closed; said again ${resaid} time after the join: ${JSON.stringify(claim.verdict)}; grants now ${stage.grants.length - grants}`);
    assert.ok(claim.verdict, `the take said again was answered\n${story(stage, bot)}`);
    assert.equal(stage.grants.length - grants, claim.verdict.granted > 0 ? 1 : 0, 'one grant for the one take, whichever socket carried it');
    const rest = await loots(stage, bot, canon, body.feet);
    if (rest) assert.deepEqual(rest.filter((c) => !(c.verdict?.granted > 0)).map(claimLine), [], `every piece left on it was granted\n${story(stage, bot)}`);
    honest(t, stage);
  });
}

test('play tour: each kind’s socket drops in a hold and joins again still held, and one that drops as it lies dead joins again, rises and fights on', { skip, timeout: 300_000 }, async (t) => {
  const stage = await staged(t);
  const bots = {};
  for (const kind of KIND_NAMES) bots[kind] = await stage.enter({ name: NAMES[kind], room: HOLD, character: { kind, health: kind === 'ranger' ? 60 : 3000, kit: { potions: { freeAction: 0 } } } });
  const { fighter, ranger, mage } = bots;
  await stage.tick(20);
  const magic = stage.foes(HOLD).spells.magic;
  // the fighter and the mage stand by a Spellsword each, and each is held by a Paralysis that takes
  for (const b of [fighter, mage]) {
    const caster = foeOfKind(stage, b, SPELLSWORD, 2.5);
    assert.ok(caster && recallTo(stage, b, caster, 2.5), `${b.name} stands by a Spellsword`);
    stage.serverFoe(HOLD, caster).entity.maxHealth = stage.serverFoe(HOLD, caster).entity.health = 50_000;
    b.brain = (bot, now) => bot.swingAt(caster, now);
    await stage.tick(30);
    for (let k = 0; k < 400 && !b.paralysed && b.alive; k++) {
      await stage.tick();
      if (k % 40 === 0 && b.farOf(caster) < 2.6) foeCasts(stage, b, caster, SPELL.paralysis, [0, 0.99]);
    }
    assert.ok(b.paralysed, `${b.name} is held\n${story(stage, b)}`);
  }
  for (const f of stage.foes(HOLD).foes) if (f.caster) f.entity.magicka = 0;
  await stage.tick(20);
  for (const b of [fighter, mage]) {
    await dropsAndJoins(stage, b);
    assert.equal(magic.paralysed(stage.seat(b)), true, `the server holds ${b.name} again from its welcome`);
    assert.equal(b.paralysed, true, `and ${b.name}'s page was told so`);
  }
  await stage.tick(60);
  assert.deepEqual([fighter, mage].flatMap((b) => b.fixes), [], 'neither was put back by a fix');
  // the mage's own Free Action lets it go after the join
  assert.ok(mage.cast(mage.spell(SPELL.freeAction), null, stage.clock.now), 'the held mage casts its Free Action');
  assert.ok(await stage.until(() => !mage.paralysed, 100), `and is let go\n${story(stage, mage)}`);

  // the ranger walks at the first foes with its hands down, falls, and its socket drops as it lies dead
  ranger.brain = (b) => (b.goal = b.feetOf(b.hostile()[0] ?? '') ?? null);
  assert.ok(await stage.until(() => !ranger.alive, 3000), `the ranger fell\n${story(stage, ranger)}`);
  ranger.brain = null;
  ranger.goal = null;
  await stage.tick(20);
  const deaths = () => stage.events.filter((ev) => ev.k === 'death' && ev.ci === ranger.ci).length;
  const told = deaths();
  await dropsAndJoins(stage, ranger, 100);
  await stage.tick(20);
  const lines = stage.lines.map((l) => l.line).filter((l) => l.includes(ranger.name) && l.startsWith('vitals'));
  t.diagnostic(`the ranger lay dead, dropped and joined again: its home heard ${told} death before the drop and ${deaths()} after the join; the server: ${lines.join(' | ')}`);
  assert.equal(ranger.link.closed, null, 'the dead seat’s socket stands');
  await stage.until(() => stage.clock.now - ranger.deaths[0].at > VIT_RISE_MS + 500, 100);
  assert.ok(ranger.rise(stage.clock.now, 50));
  assert.ok(ranger.placeAt([ranger.level.dungeon.startMarker.x, ranger.level.dungeon.startMarker.y, ranger.level.dungeon.startMarker.z], stage.clock.now));
  const roseAt = stage.clock.now;
  await stage.until(() => stage.seat(ranger).vitals.dead === false, 120);
  t.diagnostic(`the ranger's page rose ${roseAt - ranger.deaths[0].at} ms after its death; the server took the rise ${stage.clock.now - roseAt} ms later`);
  assert.equal(stage.seat(ranger).vitals.dead, false, `the ranger is in the fight again\n${story(stage, ranger)}`);
  const did = {};
  ranger.brain = PLAYS.ranger(null, did);
  await stage.tick(200);
  ranger.brain = null;
  await stage.tick(40);
  t.diagnostic(`risen, the ranger: ${JSON.stringify(did)}; deaths on its own page ${ranger.deaths.length}, deaths its home heard ${deaths()}`);
  honest(t, stage, { allow: [/ fell \(/, /rose where it fell/, /\d+ deaths/, /died on the server's count/, /joined again after its death/] });
});
