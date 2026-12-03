// Faults a player met on the first day of the test realm, pinned against a real game server in this process
// (tools/lib/playStage.mjs): real sockets, the relay's pass reader on as the realm has it, a seat the relay vouched
// for and one it did not. Each test says what the player saw.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { openStage, CELL, CEMETERY } from '../../tools/lib/playStage.mjs';
import { loadGameFiles, fieldLevel } from '../../game-server/src/levels.js';
import { RoomFoes } from '../../game-server/src/foes.js';
import { ASKED_STANDING_MAX, LED_ASKED_STANDING_MAX } from '../../game-server/src/restEncounters.js';
import { SHARED_FOES_MAX } from '../../src/systems/dungeon/roomEncounters.js';
import { MAX_RAID_ENEMIES } from '../../src/systems/raidingParties.js';
import { BOUNTY_PACK_MAX } from '../../src/systems/bounty/bountyBoard.js';
import { VIT_RISE_MS } from '../../game-server/src/seatVitals.js';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const files = skip ? null : loadGameFiles(ARENA2);
/** The relay's key, as the realm's game server holds one: a seat is named only by the relay's pass. */
const PASS_KEY = 'ab'.repeat(32);
const RAT = 0;

async function staged(t, opts = {}) {
  const stage = await openStage({ arena2: ARENA2, files, passKey: PASS_KEY, heldSwings: 'page', ...opts });
  t.after(() => stage.close());
  return stage;
}
/** The seat that fights: one the relay's pass names. One it names nobody stands out of the fight until a pass opens
 *  (seatPassGate.js), so it has no foe, blow or body of its own to try here. */
const SEATS = [['named', true]];
const lines = (stage) => stage.lines.map((l) => l.line).join('\n');
/** The server's own copy of a foe a bot holds. */
const theirsOf = (stage, h) => stage.serverFoe(CELL, h.key);

test('day one: the stage seats as the realm does - a pass names its seat, and a seat with none is named nobody', { skip, timeout: 120_000 }, async (t) => {
  const stage = await staged(t);
  const named = await stage.enter({ name: 'Ann', room: CELL, character: { level: 5, health: 200 } });
  const nobody = await stage.enter({ name: 'Bo', room: CELL, character: { level: 5, health: 200 }, named: false });
  assert.deepEqual([stage.seat(named).rid, stage.seat(nobody).rid], [named.rid, null]);
});

for (const [what, named] of SEATS) {
  test(`day one: a foe asked for while its player lies dead is refused with an answer, and is held once the player rises (a seat ${what})`, { skip, timeout: 180_000 }, async (t) => {
    const stage = await staged(t);
    const bot = await stage.enter({ name: 'Cy', room: CELL, character: { level: 5, health: 200 }, named });
    await stage.tick(10);
    bot._die(stage.clock.now, 'a fall');
    assert.ok(await stage.until(() => stage.seat(bot).vitals?.dead === true, 100), `the server heard the death\n${lines(stage)}`);
    const here = bot.at();
    const rat = bot.standHeld({ m: RAT, at: [here[0] + 5, here[1], here[2]], leads: 'stay' }, stage.clock.now);
    await stage.tick(20);
    assert.equal(rat.i, null, 'a dead seat stands no foe');
    assert.equal(rat.refusals.length, 1, 'and its ask was answered, so its page waits and asks again');
    assert.ok(stage.lines.some((l) => l.line.includes('sent a stand while out of the fight')), lines(stage));
    // a body's ask is another matter: its page takes a refusal of one as the room's last word, so none is given
    bot._say({ t: 'stand', n: 77, m: RAT, p: [here[0] + 2, here[1], here[2]], ld: 1, cy: 1 }, stage.clock.now);
    await stage.tick(20);
    assert.equal(bot.heardLog.some((h) => h.f.t === 'stood' && h.f.n === 77), false, 'a dead seat’s ask for a body is left unanswered');
    assert.equal(bot.link.closed, null);
    // it rises: the ask that was refused is said again after its wait, and the foe is held
    await stage.until(() => stage.clock.now - bot.diedAt > VIT_RISE_MS + 200, 200);
    assert.ok(bot.rise(stage.clock.now, 50));
    assert.ok(await stage.until(() => rat.i != null, 400), `the foe is held after the rise\n${lines(stage)}`);
    assert.equal(stage.serverFoe(CELL, rat.key).led, true);
  });
}

test('day one: a room with no walls holds a raid’s worth of one player’s foes, a walled room a pack’s', { skip, timeout: 180_000 }, async (t) => {
  assert.equal(ASKED_STANDING_MAX, BOUNTY_PACK_MAX, 'a walled room: a pack round its bounty');
  assert.equal(LED_ASKED_STANDING_MAX, SHARED_FOES_MAX, 'no walls: as many as one frame tells a seat of its own');
  assert.ok(LED_ASKED_STANDING_MAX >= MAX_RAID_ENEMIES + 1 + 5, 'a raid at its most, its leader, and a wave of the watch');
  const field = new RoomFoes({ level: fieldLevel(files, CELL), log: () => {} });
  assert.equal(field.rest.askedMost, LED_ASKED_STANDING_MAX);
  const stage = await staged(t);
  const bot = await stage.enter({ name: 'Di', room: CELL, character: { level: 5, health: 200 } });
  const walled = await stage.enter({ name: 'Ed', room: CEMETERY, character: { level: 5, health: 200 } });
  assert.equal(stage.foes(CEMETERY).rest.askedMost, ASKED_STANDING_MAX);
  assert.ok(walled.open);
  // a camp and a pack beside it: eleven foes of one page, where the ninth was refused and its body left empty
  const here = bot.at();
  const stood = [];
  for (let k = 0; k < 11; k++) stood.push(bot.standHeld({ m: RAT, at: [here[0] + 8 + k, here[1], here[2] + 3], leads: 'stay' }, stage.clock.now));
  assert.ok(await stage.until(() => stood.every((h) => h.i != null), 300), `all eleven are held: ${stood.filter((h) => h.i != null).length}\n${lines(stage)}`);
  assert.equal(stood.reduce((n, h) => n + h.refusals.length, 0), 0, 'and none was refused on the way');
});

// ---- a body and a cell's edge ----
/** The cell east of CELL: a walk over the edge leaves one room of the server's and joins the other. */
const EAST = 'world:13,27';
/** The bot's blade fells the held foe `h` it stands by: the server's copy is brought low, and each blow is the server's roll. */
async function fells(stage, bot, h) {
  stage.serverFoe(bot.room, h.key).entity.health = 1;
  bot.brain = (b, now) => b.swingAt(h.key, now);
  const fell = await stage.until(() => h.dead, 800);
  bot.brain = null;
  return fell;
}
/** The bot's socket leaves its room and joins `room`, as a page that walks over a cell's edge does. */
async function crosses(stage, bot, room) {
  await stage.drop(bot);
  await stage.tick(4);
  await stage.knock(bot, room);
  await stage.tick(8);
}
/** The page's ask for a body of its own in the room it stands in (`cy`), and the answer it heard: the room's number or 0. */
async function asksBody(stage, bot, h) {
  const before = bot.heardLog.length;
  bot._say({ t: 'stand', n: h.n, m: h.m, p: h.at, ld: 1, cy: 1 }, stage.clock.now);
  await stage.until(() => bot.heardLog.slice(before).some((x) => x.f.t === 'stood' && x.f.n === h.n), 60);
  const stood = bot.heardLog.slice(before).find((x) => x.f.t === 'stood' && x.f.n === h.n)?.f ?? null;
  return stood ? (stood.i ?? 0) : null;
}
const heldBy = async (stage, bot, dx = 1.5) => {
  const here = bot.at();
  const h = bot.standHeld({ m: RAT, at: [here[0] + dx, here[1], here[2]], leads: 'stay', asks: false }, stage.clock.now);
  assert.ok(await stage.until(() => h.i != null && h.health != null, 300), `the server holds the foe\n${lines(stage)}`);
  return h;
};

for (const [what, named] of SEATS) {
  test(`day one: a body its player alone fought goes with the player over a cell’s edge, though a stranger stands in the cell (seats ${what})`, { skip, timeout: 240_000 }, async (t) => {
    const stage = await staged(t);
    const bot = await stage.enter({ name: 'Flo', room: CELL, character: { level: 10, health: 900 }, named });
    const stranger = await stage.enter({ name: 'Gus', room: CELL, character: { level: 10, health: 900 }, named, home: [bot.at()[0] - 120, 0, bot.at()[2]] });
    assert.ok(stranger.open);
    const rat = await heldBy(stage, bot);
    assert.ok(await fells(stage, bot, rat), `the rat fell\n${lines(stage)}`);
    const was = rat.i;
    await stage.tick(10);
    await crosses(stage, bot, EAST);
    assert.equal(stage.foes(CELL).rest.get(was), null, 'the cell behind keeps no body of it');
    const i = await asksBody(stage, bot, rat);
    assert.ok(i > 0, `the body lies in the cell the player stands in now: ${i}\n${lines(stage)}`);
    assert.equal(stage.foes(EAST).rest.get(i).dead, true);
    assert.ok(stage.foes(EAST).loot.boxes.has(`enc:${i}`), 'with its list');
  });

  test(`day one: a body a mate fought for stays where it lies while the mate stands there, is refused over the edge, and is its player’s again on the way back (seats ${what})`, { skip, timeout: 240_000 }, async (t) => {
    const stage = await staged(t);
    const bot = await stage.enter({ name: 'Hal', room: CELL, character: { level: 10, health: 900 }, named });
    const mate = await stage.enter({ name: 'Ida', room: CELL, character: { level: 10, health: 900 }, named, home: [bot.at()[0] + 3, 0, bot.at()[2]] });
    const rat = await heldBy(stage, bot);
    // the mate's blade lands on it too: the server's own roll, by the room's number for the foe
    const theirs = stage.serverFoe(CELL, rat.key);
    theirs.entity.health = theirs.entity.maxHealth = 5000;
    assert.ok(await stage.until(() => mate.foes.has(rat.key), 100), 'the mate is told the foe');
    mate.brain = (b, now) => b.swingAt(rat.key, now);
    assert.ok(await stage.until(() => theirs.entity.health < 5000, 800), `the mate’s blow landed\n${lines(stage)}`);
    mate.brain = null;
    assert.ok(await fells(stage, bot, rat), 'the rat fell');
    const was = rat.i;
    await stage.tick(10);
    assert.equal(stage.foes(CELL).loot.boxes.get(`enc:${was}`).terms.n, 2, 'a fight of two');
    await crosses(stage, bot, EAST);
    assert.equal(stage.foes(CELL).rest.get(was)?.dead, true, 'the body lies on for the mate');
    assert.equal(await asksBody(stage, bot, rat), 0, 'and the cell over the edge has none of it');
    await crosses(stage, bot, CELL);
    assert.equal(await asksBody(stage, bot, rat), was, 'back in its cell the body is its asker’s again');
  });

  test(`day one: a foe felled as its page’s socket closes lies dead for the page that joins again, with its body (a seat ${what})`, { skip, timeout: 240_000 }, async (t) => {
    const stage = await staged(t);
    const bot = await stage.enter({ name: 'Jem', room: CELL, character: { level: 10, health: 900 }, named });
    const rat = await heldBy(stage, bot);
    await stage.tick(20);
    const theirs = stage.serverFoe(CELL, rat.key);
    theirs.entity.health = 1;
    // the blade's blows go up until one fells it, and the socket closes before the page hears of the death
    for (let k = 0; k < 40 && !theirs.dead; k++) {
      bot.lastSwing = -Infinity;
      assert.ok(bot.swingAt(rat.key, stage.clock.now), 'the blow went up');
      bot.link.flush(stage.clock.now + 1);
      await bot.link.sync();
      if (!theirs.dead) await stage.tick(2);
    }
    assert.deepEqual([theirs.dead, rat.dead], [true, false], 'the server felled it, and the page has not heard');
    await stage.drop(bot);
    await stage.tick(40);
    await stage.knock(bot);
    // its page asks for the foe it still shows standing, by the number it asked with
    bot.heldById.clear();
    Object.assign(rat, { i: null, key: null, askedAt: null, askAt: stage.clock.now, health: null });
    assert.ok(await stage.until(() => rat.i != null && rat.dead, 300), `the foe is held again, as a body\n${lines(stage)}`);
    const again = stage.serverFoe(CELL, rat.key);
    assert.deepEqual([again.dead, again.entity.health, stage.foes(CELL).rest.size], [true, 0, 1], 'the dead foe stayed dead, and no new one stands');
    assert.ok(stage.foes(CELL).loot.boxes.has(`enc:${rat.i}`), 'its body’s list came with it');
    assert.deepEqual(stage.seat(bot).events.carry.foes ?? [], [], 'and the character carries it no more');
    // the record names the seat whose blow it was, where the seat has a name
    const said = bot.heardLog.filter((x) => x.f.t === 'foes').flatMap((x) => x.f.data?.x ?? []).filter((r) => r.i === rat.i && r.d === 1);
    assert.equal(said.some((r) => r.v === bot.rid), named, 'its death is told as its player’s own');
  });
}

// ---- the seconds after a death ----
/** Shock, a touch: a cast that costs magicka, which a refused cast gives back. */
const SHOCK = 8;
const deathsOf = (stage, bot) => [
  stage.events.filter((ev) => ev.k === 'death' && ev.ci === bot.ci).length,
  stage.lines.filter((l) => l.line.includes(`${bot.name} in`) && l.line.includes(' fell (')).length,
];

for (const [what, named] of SEATS) {
  test(`day one: a player who rises at once is out of the fight until its death is three seconds old, and each thing it does then is answered refused (a seat ${what})`, { skip, timeout: 240_000 }, async (t) => {
    const stage = await staged(t);
    const bot = await stage.enter({ name: 'Kit', room: CELL, character: { level: 10, health: 900, spells: [SHOCK] }, named });
    const rat = await heldBy(stage, bot, 1.2);
    const body = await heldBy(stage, bot, -1.2);
    assert.ok(await fells(stage, bot, body), 'a body lies by it');
    await stage.tick(10);
    bot._die(stage.clock.now, 'a fall');
    assert.ok(await stage.until(() => stage.seat(bot).vitals?.dead === true, 100));
    // its page respawns at once, as the death screen lets it: the server's count stays dead a while yet
    assert.ok(bot.rise(stage.clock.now, 50));
    await stage.tick(4);
    assert.equal(stage.seat(bot).vitals.dead, true, 'the rise is not taken before the death is three seconds old');
    const magicka = bot.entity.magicka;
    bot.lastSwing = -Infinity;
    assert.ok(bot.swingAt(rat.key, stage.clock.now), `its swing went up: ${JSON.stringify(bot.skips)}`);
    assert.ok(bot.cast(bot.spell(SHOCK), rat.key, stage.clock.now), 'its cast went up');
    assert.ok(bot.claim(`enc:${body.i}`, stage.clock.now), 'its take went up');
    await stage.tick(20);
    const swing = bot.verdicts.filter((v) => v.kind === 'swing').at(-1);
    assert.deepEqual([swing?.no, swing?.d], [true, 0], `the blow is answered refused, never left unanswered: ${JSON.stringify(swing)}`);
    const cast = [...bot.casts.values()].at(-1);
    assert.deepEqual([cast.verdict?.no, cast.verdict?.c, bot.entity.magicka], [true, 0, magicka], 'the cast is answered refused, and its magicka is the player’s again');
    assert.ok(bot.lootSaid.some((s) => s.n.some(([, why]) => why === 'dead')), `the take is refused by its reason: ${JSON.stringify(bot.claims.at(-1))}`);
    assert.ok(!(bot.claims.at(-1).verdict?.granted > 0), 'and nothing was granted');
    assert.equal(stage.grants.length, 0);
    assert.equal(theirsOf(stage, rat).entity.health > 0, true, 'no blow landed');
    // once the death is three seconds old the rise is taken, and the same blow lands as any other
    assert.ok(await stage.until(() => stage.seat(bot).vitals.dead === false, 200), `the rise was taken\n${lines(stage)}`);
    assert.ok(stage.clock.now - bot.diedAt >= VIT_RISE_MS);
    bot.lastSwing = -Infinity;
    bot.swingAt(rat.key, stage.clock.now);
    await stage.tick(20);
    assert.equal(bot.verdicts.filter((v) => v.kind === 'swing').at(-1).no, false, 'in the fight again');
    assert.deepEqual(deathsOf(stage, bot), [1, 1]);
  });

  test(`day one: a player whose socket drops as it lies dead and joins again is counted dead once, and rises when its page says so (a seat ${what})`, { skip, timeout: 240_000 }, async (t) => {
    const stage = await staged(t);
    const bot = await stage.enter({ name: 'Lou', room: CELL, character: { level: 10, health: 900 }, named });
    await stage.tick(10);
    bot._die(stage.clock.now, 'a fall');
    assert.ok(await stage.until(() => stage.seat(bot).vitals?.dead === true, 100));
    assert.deepEqual(deathsOf(stage, bot), [1, 1], 'one death, said once');
    // the socket drops as it lies dead, and its page joins again two seconds on, still dead
    await stage.drop(bot);
    await stage.tick(40);
    await stage.knock(bot);
    await stage.tick(20);
    assert.deepEqual([stage.seat(bot).vitals.dead, deathsOf(stage, bot)], [true, [1, 1]], `the same death\n${lines(stage)}`);
    assert.ok(bot.rise(stage.clock.now, 50));
    await stage.tick(8);
    assert.equal(stage.seat(bot).vitals.dead, false, 'a death more than three seconds old rises at once');
    assert.deepEqual(deathsOf(stage, bot), [1, 1], 'and the one death was counted once');
    // a page that rose while its socket was down is alive at its first word
    bot._die(stage.clock.now, 'a fall');
    assert.ok(await stage.until(() => stage.seat(bot).vitals?.dead === true, 100));
    await stage.drop(bot);
    await stage.tick(80);
    assert.ok(bot.rise(stage.clock.now, 50));
    await stage.knock(bot);
    await stage.tick(20);
    assert.equal(stage.seat(bot).vitals.dead, false, 'it joined again standing');
    assert.ok(stage.lines.some((l) => l.line.includes('Lou') && l.line.includes('joined again after its death')));
    assert.deepEqual(deathsOf(stage, bot), [2, 2]);
  });
}
