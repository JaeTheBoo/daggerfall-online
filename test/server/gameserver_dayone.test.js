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
/** Each kind of seat the realm has: one the relay's pass names, and one it names nobody. */
const SEATS = [['named', true], ['named nobody', false]];
const lines = (stage) => stage.lines.map((l) => l.line).join('\n');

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
