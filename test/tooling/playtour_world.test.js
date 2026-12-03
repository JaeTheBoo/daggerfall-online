// The play tour, the open country and a building: a fighter, a ranger and a mage (tools/lib/playKinds.mjs), each
// in a cell of the open world on a real game server in this process (tools/lib/playStage.mjs). Each stands foes
// for the server to hold, fights them to its kind (a blade, arrows that name the foe they met, each range of
// spell), takes every piece of every body with its own bonus, lets a body go, and walks over the cell's edge and
// back, twice each way, with a wounded foe at its heels and a half-taken body behind. Then the same indoors.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { CELL, CELL_EAST, CELL_EDGE_X, CELL_HOME, SHOP } from '../../tools/lib/playStage.mjs';
import { PLAYS } from '../../tools/lib/playKinds.mjs';
import { staged, skip, story, honest, heldFoe, untilFell, lootsHeld, claimLine, NAMES, KIND_NAMES } from '../../tools/lib/playTour.mjs';

/** The foes the bots stand: an orc, a rat, a giant bat and a wolf-like beast of the wilds. */
const ORC = 7;
const RAT = 0;
const SPIDER = 3;
/** A place twenty-five metres west of the line between CELL and the cell east of it. */
const BY_EDGE = Object.freeze([CELL_EDGE_X - 25, 0, CELL_HOME[2]]);
/** The clock's line for a blow nobody asked for, which a page that asks for none expects. */
const UNASKED = /took a held foe's blow its page did not ask for/;

const sum = (did) => Object.values(did).reduce((n, v) => n + v, 0);
/** What a container's word says is gone of it: the places taken whole and the counts left of the rest. */
const goneOf = (word) => JSON.stringify([[...(word?.x ?? [])].sort(), [...(word?.c ?? [])].sort()]);
const granted = (claims) => claims.filter((c) => c.verdict?.granted > 0).length;

for (const kind of KIND_NAMES) {
  test(`play tour: a ${kind} in the open country fights held foes to its kind, is hit when its page asks and when it does not, and takes every piece of each body with its bonus`, { skip, timeout: 240_000 }, async (t) => {
    const stage = await staged(t, { heldSwings: 'server' });
    const bot = await stage.enter({ name: NAMES[kind], room: CELL, character: { kind, renown: 45 }, home: BY_EDGE });
    const here = bot.at();
    // an orc that comes at the bot, its swings asked for as they come due
    const orc = await heldFoe(stage, bot, { m: ORC, at: [here[0] - 10, here[1], here[2]] });
    const did = {};
    bot.brain = PLAYS[kind](() => orc.key, did, { ward: false });
    assert.ok(await untilFell(stage, orc), `the orc fell to the ${kind}: ${JSON.stringify(did)}\n${story(stage, bot)}`);
    bot.brain = null;
    bot.goal = null;
    const blows = bot.harms.filter((h) => h.held);
    t.diagnostic(`${kind}: did ${JSON.stringify(did)}; the orc swung ${blows.length} times (${blows.filter((h) => h.asked).length} asked for), health ${bot.entity.health} of ${bot.entity.maxHealth}; its body holds ${orc.pieces} pieces`);
    assert.ok(blows.every((h) => h.asked), `each of the orc's blows was asked for\n${story(stage, bot)}`);
    assert.equal(stage.serverFoe(CELL, orc.key).killedBy, stage.seat(bot), 'the kill is the bot’s');
    // every piece of its body, and the bot's own bonus on it
    const claims = await lootsHeld(stage, bot, orc);
    assert.ok(claims, 'the bot stood by the body');
    const bonus = bot.lootBonus.get(`enc:${orc.i}`);
    t.diagnostic(`${kind}: claimed ${claims.length} pieces (${claims.filter((c) => 'bp' in c.place).length} of its bonus of ${bonus?.pieces.length ?? 'none told'}), ${granted(claims)} granted`);
    assert.deepEqual(claims.filter((c) => !(c.verdict?.granted > 0)).map(claimLine), [], `every piece was granted\n${story(stage, bot)}`);
    const lodged = claims.filter((c) => 'sp' in c.place).length;
    assert.equal(claims.length - lodged, orc.pieces + (bonus?.pieces.length ?? 0), 'each place of the list and of the bonus was asked for');
    if (kind === 'ranger') assert.ok(lodged >= 1, 'and a shaft that lodged in the orc was taken back off its body');
    assert.ok(bonus, 'the server told the bot its own bonus on the body');
    assert.equal(stage.grants.length, claims.length, 'each grant went to the feed once');
    assert.ok(bot.letGo(orc, stage.clock.now));
    await stage.tick(10);
    assert.equal(stage.serverFoe(CELL, `x${orc.i}`), null, 'the server let the body go');

    // a rat that stands where it was put and whose page never asks for its swings: the clock swings it
    const at = bot.at();
    const rat = await heldFoe(stage, bot, { m: RAT, at: [at[0] + 1.5, at[1], at[2]], asks: false, leads: 'stay' });
    const before = bot.harms.length;
    stage.serverFoe(CELL, rat.key).entity.maxHealth = stage.serverFoe(CELL, rat.key).entity.health = 4000;
    const did2 = {};
    bot.brain = PLAYS.fighter(() => rat.key, did2);
    await stage.tick(400);
    const unasked = bot.harms.slice(before).filter((h) => h.held);
    t.diagnostic(`${kind}: ${sum(did2)} blade blows on the rat that never asks; it swung ${unasked.length} times by the clock in 20 s`);
    assert.ok(unasked.length >= 1 && unasked.every((h) => !h.asked), `the clock swung the rat\n${story(stage, bot)}`);
    stage.serverFoe(CELL, rat.key).entity.health = 1;
    assert.ok(await untilFell(stage, rat, 200), 'the rat fell');
    bot.brain = null;
    const more = await lootsHeld(stage, bot, rat);
    assert.deepEqual(more.filter((c) => !(c.verdict?.granted > 0)).map(claimLine), [], 'and every piece of its body was granted');
    honest(t, stage, { allow: [UNASKED] });
  });

  test(`play tour: a ${kind} walks over a cell’s edge and back, twice each way, with a wounded foe at its heels and a half-taken body behind`, { skip, timeout: 240_000 }, async (t) => {
    const stage = await staged(t, { heldSwings: 'server' });
    const bot = await stage.enter({ name: NAMES[kind], room: CELL, character: { kind, health: 2000 }, home: BY_EDGE });
    const here = bot.at();
    // a body to leave behind: an orc felled here whose body holds two pieces or more, one of them taken
    let rat = null;
    for (let tries = 0; tries < 8 && !(rat?.pieces >= 2); tries++) {
      if (rat) bot.letGo(rat, stage.clock.now);
      rat = await heldFoe(stage, bot, { m: ORC, at: [here[0] + 1.5, here[1], here[2]] });
      stage.serverFoe(CELL, rat.key).entity.health = 1;
      bot.brain = PLAYS.fighter(() => rat.key);
      assert.ok(await untilFell(stage, rat, 400), `the orc fell\n${story(stage, bot)}`);
      bot.brain = null;
    }
    assert.ok(bot.lootLists.get(`enc:${rat.i}`) && rat.pieces >= 2, `an orc's body holds two pieces: ${rat.pieces}`);
    await stage.tick(24);
    assert.ok(bot.claim(`enc:${rat.i}`, stage.clock.now));
    assert.ok(await stage.until(() => bot.claims[0].verdict, 80) && bot.claims[0].verdict.granted > 0, `one piece of it was granted: ${JSON.stringify(bot.claims[0].verdict)}`);
    // a foe to lead: a spider that comes, wounded by a blow or two and made to last the walk
    const spider = await heldFoe(stage, bot, { m: SPIDER, at: [here[0] - 6, here[1], here[2]] });
    const theirs = stage.serverFoe(CELL, spider.key);
    theirs.entity.maxHealth = theirs.entity.health = 3000;
    bot.brain = PLAYS.fighter(() => spider.key);
    await stage.until(() => [...bot.swings.values()].filter((s) => s.key === spider.key && s.verdict?.d > 0).length >= 2, 600);
    bot.brain = null;
    await stage.tick(10);
    const crossings = [];
    for (const [to, x] of [[CELL_EAST, CELL_EDGE_X + 14], [CELL, CELL_EDGE_X - 14], [CELL_EAST, CELL_EDGE_X + 14], [CELL, CELL_EDGE_X - 14]]) {
      const from = bot.room;
      const wounded = stage.serverFoe(from, spider.key).entity.health;
      const taken = goneOf(bot.lootWords.get(`enc:${rat.i}`));
      const signature = bot.lootLists.get(`enc:${rat.i}`)?.h;
      const moves = bot.moves ?? 0;
      bot.goal = [x, here[1], here[2]];
      assert.ok(await stage.roam(() => bot.room === to && (bot.moves ?? 0) > moves && Math.abs(bot.at()[0] - x) < 0.5, 600), `the ${kind} walked into ${to}\n${story(stage, bot)}`);
      bot.goal = null;
      // the foe at its heels and the body behind are asked for again by their numbers, and stand here as they were
      const again = await stage.until(() => spider.i != null && spider.health != null && rat.i != null && rat.pieces != null, 200);
      const now = again ? stage.serverFoe(to, spider.key) : null;
      const word = bot.lootWords.get(`enc:${rat.i}`);
      crossings.push({ to, spider: spider.i, health: now?.entity.health ?? null, wounded, body: rat.i, lost: rat.lost != null, pieces: rat.pieces, taken: goneOf(word), was: taken, same: bot.lootLists.get(`enc:${rat.i}`)?.h === signature });
      assert.ok(again, `the foe and the body stand in ${to}: ${JSON.stringify(crossings.at(-1))}\n${story(stage, bot)}`);
      assert.ok(now.entity.health <= wounded && now.entity.health > wounded - 400, `the spider kept its wounds over the edge: ${wounded} then ${now.entity.health}`);
      assert.equal(goneOf(word), taken, 'the body kept what was taken of it');
      assert.notEqual(taken, '[[],[]]', 'of which one piece is gone');
      assert.ok(crossings.at(-1).same, 'and its list is the list it had');
      assert.equal(stage.foes(from)?.rest.size ?? 0, 0, `the room it left holds none of its foes: ${from}`);
      // one more piece of the body on each side, where it has one left: the bot walks back to it
      await stage.tick(20);
    }
    t.diagnostic(`${kind}: ${JSON.stringify(crossings)}`);
    // back where it began: the spider falls, and both bodies are taken whole
    theirs.entity.health = 0;
    stage.serverFoe(bot.room, spider.key).entity.health = 1;
    bot.brain = PLAYS.fighter(() => spider.key);
    assert.ok(await untilFell(stage, spider, 600), `the spider fell\n${story(stage, bot)}`);
    bot.brain = null;
    for (const h of [spider, rat]) {
      const claims = await lootsHeld(stage, bot, h);
      assert.ok(claims, `the bot came to the body of ${h.key}`);
      assert.deepEqual(claims.filter((c) => !(c.verdict?.granted > 0)).map(claimLine), [], `every piece left on ${h.key} was granted\n${story(stage, bot)}`);
      assert.ok(bot.letGo(h, stage.clock.now));
    }
    await stage.tick(10);
    honest(t, stage);
  });

  test(`play tour: a ${kind} in a building fights a held foe indoors to its kind and takes every piece of its body`, { skip, timeout: 240_000 }, async (t) => {
    const stage = await staged(t, { heldSwings: 'server' });
    const bot = await stage.enter({ name: NAMES[kind], room: SHOP, character: { kind } });
    assert.deepEqual([bot.served, bot.counted, bot.enforce, bot.pageFlies], [true, true, true, true], `the building is served\n${story(stage, bot)}`);
    await stage.tick(10);
    const spot = stage.spotNear(bot, bot.at(), 3.5) ?? stage.spotNear(bot, bot.at(), 2.5);
    assert.ok(spot, 'the shop has a floor a few metres from its door');
    const orc = await heldFoe(stage, bot, { m: ORC, at: spot });
    const did = {};
    bot.brain = PLAYS[kind](() => orc.key, did, { ward: false });
    assert.ok(await untilFell(stage, orc), `the orc fell indoors to the ${kind}: ${JSON.stringify(did)}\n${story(stage, bot)}`);
    bot.brain = null;
    bot.goal = null;
    const blows = bot.harms.filter((h) => h.held);
    t.diagnostic(`${kind} indoors: did ${JSON.stringify(did)}; the orc swung ${blows.length} times; its body holds ${orc.pieces} pieces`);
    const claims = await lootsHeld(stage, bot, orc);
    assert.ok(claims, 'the bot stood by the body');
    assert.deepEqual(claims.filter((c) => !(c.verdict?.granted > 0)).map(claimLine), [], `every piece was granted\n${story(stage, bot)}`);
    assert.ok(bot.letGo(orc, stage.clock.now));
    await stage.tick(10);
    honest(t, stage);
  });
}
