// The strict settings on a real game server in this process (tools/lib/playStage.mjs): a staff pull under the
// placement law (GS_PLACES=on). An Admin's page tells its own game server socket whom it brings (src/scenes/
// gsStaffPull.js), and the server, which reads the seat's glyphs off its signed token, lets that player's body land on
// the Admin's (game-server/src/staffPull.js), in the room or as it comes in. Each bot's test hand is taken away, so
// only the server's own causes explain a placement. A pull by a seat that may not pull moves nobody. And a Recall back
// to an anchor its page said it laid (src/scenes/gsMarkTell.js) lands on the place the server kept for it.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { CEMETERY, CELL, SHOP } from '../../tools/lib/playStage.mjs';
import { staged, skip, honest, heldFoe, story } from '../../tools/lib/playTour.mjs';
import { GRANT_TTL_MS } from '../../src/net/grantLaw.js';
import { gsPullFrame } from '../../src/scenes/gsStaffPull.js';
import { createMarkTell } from '../../src/scenes/gsMarkTell.js';
import { STAFF_PULL_TIMEOUT_MS } from '../../src/net/staffTeleport.js';
import { ACTION_FLAGS } from '../../src/world/rdbLayout.js';

const STRONG = { level: 10, health: 4000 };
const ORC = 7;
const apart = (a, b) => Math.hypot(a[0] - b[0], a[2] - b[2]);

/** The bot's body is judged by the placement law, with no test hand to give a long placement its cause. */
function lawful(stage, bot) {
  bot.onPlaced = null;
  stage.seat(bot).shadow.placeLaw = 'on';
}

/** The staff member stands beside the room's first foe its walls let it, far from the way in. Answers where. */
async function standsAway(stage, staff) {
  await stage.tick(10);
  const here = staff.at();
  const foe = staff.hostile().find((key) => {
    const spot = stage.spotBy(staff, key, 4);
    return spot && apart(spot, here) > 20;
  });
  assert.ok(foe, 'a foe stands far from the way in (guard)');
  staff.placeAt(stage.spotBy(staff, foe, 4), stage.clock.now);
  await stage.tick(30);
  assert.deepEqual(staff.fixes, [], 'a staff member’s own placement has its cause');
  return staff.at();
}

test('play settings, places: an Admin pulls a player in its dungeon and one in a cell; each lands at its feet and is never put back, and a pull by a player is refused', { skip, timeout: 240_000 }, async (t) => {
  const stage = await staged(t);
  const admin = await stage.enter({ name: 'Aedra', room: CEMETERY, character: STRONG, glyphs: ['dev'] });
  const pat = await stage.enter({ name: 'Pat', room: CEMETERY, character: STRONG });
  const bo = await stage.enter({ name: 'Bo', room: CEMETERY, character: STRONG });
  const cy = await stage.enter({ name: 'Cy', room: CELL, character: STRONG });
  const dee = await stage.enter({ name: 'Dee', room: CELL, character: STRONG });
  for (const b of [admin, pat, bo]) lawful(stage, b);
  assert.equal(stage.seat(admin).staff, true, 'its token signs it staff (guard)');
  const at = await standsAway(stage, admin);
  const said = () => stage.lines.map((l) => l.line).filter((l) => l.startsWith('staff:'));

  // in the room: the Admin names Pat and Cy as its page does, before it asks the relay; each lands on it
  assert.ok(admin.send(gsPullFrame({ name: 'pat' })));
  assert.ok(admin.send(gsPullFrame({ name: 'Cy' })));
  await stage.tick(4);
  assert.deepEqual(said(), [`staff: Aedra in ${CEMETERY} pulls "pat" to where it stands`, `staff: Aedra in ${CEMETERY} pulls "Cy" to where it stands`]);
  const from = pat.at();
  assert.ok(apart(from, at) > 20, 'far from the Admin (guard)');
  pat.placeAt(at, stage.clock.now);
  await stage.tick(40);
  assert.deepEqual(pat.fixes, [], 'never put back');
  assert.ok(apart(stage.seat(pat).shadow.motor.pos, at) < 2, `the server believes it at the Admin's feet: ${stage.seat(pat).shadow.motor.pos}`);

  // a player's own pull moves nobody: Bo names itself, and its landing on Pat is a warp
  assert.ok(bo.send(gsPullFrame({ id: bo.rid })));
  await stage.tick(4);
  assert.match(said().at(-1), /^staff: Bo in dungeon:m131233 asked to pull id play\d+: refused, it may not pull$/);
  bo.placeAt(at, stage.clock.now);
  await stage.tick(40);
  assert.deepEqual(bo.fixes.map((f) => f.why), ['jump'], 'put back');

  // from a cell: Cy comes into the dungeon at the Admin's feet within the pull's wait, and Dee, whom nobody pulled, is put back at the way in
  await stage.tick(Math.round(STAFF_PULL_TIMEOUT_MS / 50 / 4));
  for (const b of [cy, dee]) {
    await stage.move(b, CEMETERY);
    lawful(stage, b);
    b.placeAt(at, stage.clock.now);
  }
  await stage.tick(40);
  assert.deepEqual([cy.fixes, dee.fixes.map((f) => f.why)], [[], ['placed']]);
  assert.ok(apart(stage.seat(cy).shadow.motor.pos, at) < 2, 'Cy stands at the Admin’s feet');
  honest(t, stage, { but: ['fix', 'flag'], allow: [/^1 flags/, /^1 fixes/, /asked to pull id play\d+: refused, it may not pull$/] });
});

test('play settings, places: a Recall back into a dungeon after a long trip lands on the anchor its page laid there, and one with no anchor told is put back', { skip, timeout: 240_000 }, async (t) => {
  const stage = await staged(t);
  const rae = await stage.enter({ name: 'Rae', room: CEMETERY, character: STRONG });
  const sol = await stage.enter({ name: 'Sol', room: CEMETERY, character: STRONG });
  const at = await standsAway(stage, rae);
  sol.placeAt(at, stage.clock.now);
  await stage.tick(30);
  // Rae's page lays its anchor where it stands, as a Mark does, and its shadow host tells it
  const entity = { anchorPosition: null };
  const tell = createMarkTell({ entity, motor: rae.motor });
  entity.anchorPosition = { insideDungeon: true, local: [...rae.motor.pos] };
  tell.pump(rae.send);
  await stage.tick(4);
  // both go out; a long trip through more rooms than the places a body stood are kept for lets this dungeon's go
  for (const b of [rae, sol]) {
    await stage.move(b, CELL);
    await stage.tick(10);
    delete stage.seat(b).events.carry.stood[CEMETERY];
  }
  // each Recalls back to the place: the first placement in the dungeon, judged by the law
  for (const b of [rae, sol]) {
    await stage.move(b, CEMETERY);
    lawful(stage, b);
    b.placeAt(at, stage.clock.now);
  }
  await stage.tick(40);
  assert.deepEqual([rae.fixes, sol.fixes.map((f) => f.why)], [[], ['placed']]);
  assert.ok(apart(stage.seat(rae).shadow.motor.pos, at) < 2, 'Rae stands on its anchor');
  honest(t, stage, { but: ['fix', 'flag'], allow: [/^1 flags/, /^1 fixes/] });
});

test('play settings, grants: an elite at a player’s heels waits with its character through a stay in a building longer than its grant lives, and stands again with its wounds', { skip, timeout: 240_000 }, async (t) => {
  const stage = await staged(t, { grantMode: 'on' });
  const bot = await stage.enter({ name: 'Brakka', room: CELL, character: STRONG });
  const here = bot.at();
  const orc = await heldFoe(stage, bot, { m: ORC, at: [here[0] - 10, here[1], here[2]], marks: { z: 1 } });
  const foe = stage.serverFoe(CELL, orc.key);
  assert.equal(foe.entity.eliteFoe, true, 'an elite on its grant (guard)');
  foe.entity.health = Math.round(foe.entity.maxHealth / 2);
  const wounded = foe.entity.health;
  // a page asks for its street's foes in the street alone
  orc.gone = true;
  await stage.move(bot, SHOP);
  await stage.tick(20);
  // the player stays in the shop past a grant's life and its renewals, which only its cell signs
  stage.clock.now += GRANT_TTL_MS + 60_000;
  await stage.tick(20);
  await stage.move(bot, CELL);
  Object.assign(orc, { gone: false, i: null, key: null, askedAt: null, askAt: stage.clock.now, tries: 0, lost: null });
  const again = await stage.until(() => orc.i != null && orc.health != null, 300);
  assert.ok(again, `the elite stands again\n${story(stage, bot)}`);
  const back = stage.serverFoe(CELL, orc.key);
  assert.deepEqual([back.entity.eliteFoe, back.entity.health], [true, wounded], 'the same elite, with its wounds');
  honest(t, stage);
});

/** Each teleporter's far end in the bot's dungeon, as the page's ActionSystem resolves one (actionSystem.js _runRelay). */
function farEnds(level) {
  const out = [];
  for (const b of level.dungeon.blocks)
    for (const link of b.layout.actionLinks.values()) {
      if (link.action?.actionFlag !== ACTION_FLAGS.Teleport) continue;
      const e = b.layout.objectPositions.get(link.action.nextObject);
      if (e) out.push([e.x + b.originX, e.y, e.z + b.originZ]);
    }
  return out;
}

for (const [name, room] of [['Shedungent', 'dungeon:m728811286'], ['Castle Daggerfall', 'dungeon:m1291010263']]) {
  test(`play settings, places: a fighter rides every teleporter of ${name} under the placement law and is never put back`, { skip, timeout: 240_000 }, async (t) => {
    const stage = await staged(t);
    const bot = await stage.enter({ name: 'Brakka', room, character: STRONG });
    await stage.tick(30);
    lawful(stage, bot);
    const ends = farEnds(bot.level);
    assert.ok(ends.length > 0, `${name} has teleporters (guard)`);
    for (const e of ends) {
      assert.ok(bot.placeAt(e, stage.clock.now));
      await stage.tick(30);
    }
    const seat = stage.seat(bot);
    t.diagnostic(`${name}: ${ends.length} rides, ${seat.shadow.summary()}, ${seat.shadow.caused} placed by a cause`);
    assert.deepEqual(bot.fixes, [], 'never put back');
    assert.ok(seat.shadow.caused >= ends.length, 'each ride had its cause');
    honest(t, stage);
  });
}
