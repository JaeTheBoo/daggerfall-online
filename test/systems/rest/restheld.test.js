// The page picks a night on both waits: one is due on the character's clock (restAct.js nightDue), and the home's held
// clock takes one, by the wait the home told with its last answer (src/systems/heldWaits.js), counted down on the
// page's clock. Otherwise the rest is a short one. The Next night tile shows the longer wait.
import { test, afterEach } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { tellHeldWaits, heldWaitMs, forgetHeldWaits } from '../../../src/systems/heldWaits.js';
import { nightOpen, nightDue, nightRealMinutesLeft, REST_ACT_TEXT } from '../../../src/systems/rest/restAct.js';
import { setSharedClock, setOwnMinutes, advanceOwnMinutes, ownMinutes, ownWalkWaiting } from '../../../src/systems/worldTick.js';
import { createOnlineCheckpointClock } from '../../../src/systems/online/onlineCheckpointClock.js';
import { checkpointAllowed } from '../../../src/systems/online/onlineCheckpoint.js';

const rd = (/** @type {string} */ p) => readFileSync(new URL(`../../../${p}`, import.meta.url), 'utf8');
afterEach(() => {
  setSharedClock(null);
  forgetHeldWaits();
});

test('held waits: told with an answer and counted down on the page\'s clock; a wait not told is open', () => {
  tellHeldWaits({ night: 300, train: 90 }, 1_000);
  assert.equal(heldWaitMs('night', 1_000), 300_000);
  assert.equal(heldWaitMs('night', 61_000), 240_000, 'a minute on, a minute less');
  assert.equal(heldWaitMs('train', 61_000), 30_000);
  tellHeldWaits({ night: 300 }, 1_000);
  assert.equal(heldWaitMs('train', 61_000), 0, 'a wait left out is open');
  assert.equal(heldWaitMs('night', 400_000), 0, 'and one run out');
  tellHeldWaits(null, 2_000);
  assert.equal(heldWaitMs('night', 2_000), 0, 'an answer that tells none opens them all');
  tellHeldWaits({ night: -5, raise: 90, train: 1e9 }, 0);
  assert.deepEqual(['night', 'raise', 'train'].map((k) => heldWaitMs(/** @type {any} */ (k), 0)), [0, 0, 3_600_000], 'a raise has no wait to tell');
  assert.equal(heldWaitMs(/** @type {any} */ ('toString'), 0), 0);
});

test("a night only when the character's clock owes one and the home's held wait is over; the tile shows the longer wait", () => {
  const e = { restNightAt: 1_000 };
  assert.equal(nightOpen(e, 1_120), true, "offline the home tells nothing: the character's clock alone");
  assert.equal(nightOpen(e, 1_119), false);
  tellHeldWaits({ night: 120 });
  assert.equal(nightDue(e, 1_120), true);
  assert.equal(nightOpen(e, 1_120), false, 'due on the clock, but the home would not take it: a short rest');
  assert.equal(nightRealMinutesLeft(e, 1_120), 2, "the home's wait");
  assert.equal(nightRealMinutesLeft(e, 1_060), 5, "the character's, where it is longer");
  forgetHeldWaits();
  assert.equal(nightOpen(e, 1_120), true);
  assert.equal(nightRealMinutesLeft(e, 1_120), 0);
});

test('the rest bag picks the night on both waits, carried nights too, and a night asks for a checkpoint at once', async () => {
  const { createRestDeps } = await import('../../../src/scenes/shared.js');
  setSharedClock(() => 5_000_000);
  setOwnMinutes(400_000);
  const e = { health: 5, maxHealth: 60, fatigue: 0, magicka: 0, maxMagicka: 30, stats: { endurance: 50, strength: 50, willpower: 50, agility: 50 }, skills: [], career: {}, activeEffects: [], lastGameMinutes: 400_000 };
  const point = { kind: 'camp', where: 'fire' };
  const deps = createRestDeps(e, { restPoint: () => point, restKind: () => 'camp', advanceMinutes: (n) => advanceOwnMinutes(n), endLines: () => null });
  tellHeldWaits({ night: 200 });
  assert.equal(deps.restAct().night, false, 'the home would refuse the night: a short rest');
  const before = ownMinutes();
  const carried = deps.restCampNight({ kind: 'camp' });
  deps.setResting(false);
  assert.equal(ownMinutes(), before, 'a carried rest inside the wait is a short one too');
  assert.equal(carried.extra, REST_ACT_TEXT.nextNight(4), 'and says the longer wait');
  forgetHeldWaits();
  assert.equal(deps.restAct().night, true);
  // the host's checkpoint (world.js onlineCheckpoint): its gate shuts while a raise of the clock waits for its walk,
  // and only a checkpoint past the gate is stamped
  let sent = 0;
  let at = 1_000;
  let lastAt = at;
  const checkpoint = () => {
    if (!checkpointAllowed({ online: true, spawned: true, walkWaiting: ownWalkWaiting(e), realm: true })) return false;
    lastAt = at;
    sent++;
    return true;
  };
  const clock = createOnlineCheckpointClock({ session: /** @type {any} */ ({ lost: null }), checkpoint, lastAt: () => lastAt, say: () => {} });
  at += 16;
  clock.frame(at);
  assert.equal(sent, 0, 'nothing asked before the night');
  deps.setResting(true);
  deps.restNight();
  deps.setResting(false);
  // a dungeon's night raises the clock bare, and its frame walks it after the checkpoint clock has run
  at += 16;
  clock.frame(at);
  assert.equal(sent, 0, 'the gate is shut until the walk');
  e.lastGameMinutes = Math.floor(ownMinutes());
  for (let i = 0; i < 2; i++) {
    at += 16;
    clock.frame(at);
  }
  assert.equal(sent, 1, 'the home takes the night at the checkpoint that carries it, once the gate lets it through');
});

test('every place the page picks a night reads both waits', () => {
  const shared = rd('src/scenes/shared.js');
  assert.match(shared, /draughtTaken\(entity\) && \(!sharedClockOn\(\) \|\| nightOpen\(entity, ownMinutes\(\)\)\)\)/);
  assert.match(shared, /return \{ point, night: nightOpen\(entity, ownMinutes\(\)\), channelSeconds:/);
  assert.match(shared, /out\.restCampNight = \(theirs, night = nightOpen\(entity, ownMinutes\(\)\)\) => \{/);
  assert.doesNotMatch(shared, /nightDue\(/, 'no night picked on the character\'s clock alone');
  const world = rd('src/scenes/world.js');
  assert.match(world, /const night = nightOpen\(playerEntity, ownMinutes\(\)\);\s+let r = null;/);
  assert.match(world, /isNightStamp, \(\) => nightOpen\(playerEntity, ownMinutes\(\)\)\)\) continue;/, "the party's watch too");
  assert.doesNotMatch(world, /nightDue\(/);
});
