// What the other players see of a player's special gems: the fields of the pose (src/net/gemPose.js), what a client says
// of itself, and what it shows of the others (src/net/peer/peerGems.js, src/systems/specialGems/giantSize.js).
import { afterEach, test } from 'node:test';
import assert from 'node:assert/strict';

import { TECHNIQUES, techniqueSeconds } from '../../src/combat/technique/techniqueRoster.js';
import { POSE_GEM_TECHNIQUES, gemPoseChanged, gemPoseOf } from '../../src/net/gemPose.js';
import { lerpPose } from '../../src/net/online.js';
import { createPeerFxPlayer, poseFx, _resetPeerFxForTests } from '../../src/net/peer/peerFx.js';
import {
  GEM_TECHNIQUES,
  _resetPeerGemsForTests,
  myGemPose,
  noteMyGiant,
  noteMyTechnique,
  peerGiantTimes,
  showPeerTechnique,
} from '../../src/net/peer/peerGems.js';
import { poseChanged, validPose } from '../../src/net/wire.js';
import { setPlayerDoor } from '../../src/systems/playerDoor.js';
import { GIANT_SCALE, GiantSize } from '../../src/systems/specialGems/giantSize.js';
import { setPref } from '../../src/systems/uiPrefs.js';

const POSE = { x: 1, y: 2, z: 3, yaw: 0.5, pitch: 0 };

afterEach(() => {
  _resetPeerGemsForTests();
  _resetPeerFxForTests();
  setPlayerDoor(null);
  setPref('killFxOthers', 'all');
});

/** The techniques shown, as a scene's door gets them. */
function shows() {
  const seen = [];
  setPlayerDoor({ gemFx: (effect, show) => void seen.push({ effect, ...show }), eye: () => [0, 1.7, 0] });
  return seen;
}

test('every technique of a gem has its place in the pose, and only those', () => {
  assert.equal(GEM_TECHNIQUES.length, POSE_GEM_TECHNIQUES);
  for (const id of GEM_TECHNIQUES) assert.equal(TECHNIQUES[id].gemOnly, true, id);
});

test('the wire keeps what is well formed, and drops the rest', () => {
  assert.deepEqual(gemPoseOf(1, 3, 6), { gi: 1, zk: 3, zi: 6 });
  const bad = [
    [0, 0, 0],
    [2, 3, 7],
    ['1', '3', 2],
    [true, 1.5, 1],
    [null, 3, undefined],
    [undefined, 65536, 1],
    [undefined, 3, 0],
  ];
  for (const [gi, zk, zi] of bad) assert.deepEqual(gemPoseOf(gi, zk, zi), {}, JSON.stringify([gi, zk, zi]));
  const { gi, zk, zi } = validPose({ ...POSE, gi: 1, zk: 9, zi: 2 });
  assert.deepEqual([gi, zk, zi], [1, 9, 2]);
  assert.deepEqual(
    Object.keys(validPose({ ...POSE, gi: 7, zk: 9, zi: 99 })).filter((key) => ['gi', 'zk', 'zi'].includes(key)),
    [],
  );
});

test('a giant and a technique go out at once, and come through the easing whole', () => {
  const plain = validPose(POSE);
  assert.equal(poseChanged(plain, { ...plain }), false);
  assert.equal(poseChanged(plain, { ...plain, gi: 1 }), true);
  assert.equal(poseChanged({ ...plain, zk: 1, zi: 2 }, { ...plain, zk: 2, zi: 2 }), true);
  assert.equal(gemPoseChanged({ gi: 1, zk: 4 }, { gi: 1, zk: 4 }), false);
  const eased = lerpPose({ ...plain, zk: 1, zi: 2 }, { ...plain, x: 5, gi: 1, zk: 2, zi: 3 }, 0.5);
  assert.deepEqual([eased.x, eased.gi, eased.zk, eased.zi], [3, 1, 2, 3]);
  assert.equal('gi' in lerpPose({ ...plain, gi: 1 }, plain, 0.5), false);
});

test('a client says that it is a giant, how many techniques it used and which was the last', () => {
  assert.deepEqual(myGemPose(), {});
  noteMyGiant(true);
  noteMyTechnique('tornado');
  noteMyTechnique('stoneGaze');
  const said = { gi: 1, zk: 2, zi: GEM_TECHNIQUES.indexOf('stoneGaze') + 1 };
  assert.deepEqual(myGemPose(), said);
  assert.deepEqual(poseFx(), said, 'with what the pose says of its blows');
  noteMyGiant(false);
  assert.equal('gi' in myGemPose(), false);
});

test('a giant grows to half again its height in half a second, in a few steps, and shrinks again', () => {
  const size = new GiantSize();
  assert.equal(size.times, 1);
  const seen = new Set();
  for (let i = 0; i < 40; i++) seen.add(size.step(true, 0.0125));
  assert.equal(size.times, GIANT_SCALE);
  assert.equal(GIANT_SCALE, 1.5);
  assert.ok(seen.size > 3 && seen.size < 9, `${seen.size} sizes`);
  size.step(false, 0.25);
  assert.ok(size.times > 1 && size.times < GIANT_SCALE);
  assert.equal(size.step(false, 1), 1);
});

test('another player’s body grows by their pose, never in the saddle, and one who never did keeps nothing', () => {
  const body = {};
  assert.equal(peerGiantTimes(body, POSE, 1), 1);
  assert.equal(body.giant, undefined);
  assert.equal(peerGiantTimes(body, { ...POSE, gi: 1 }, 1), GIANT_SCALE);
  assert.equal(peerGiantTimes(body, { ...POSE, gi: 1, rd: 1 }, 1), 1);
  peerGiantTimes(body, { ...POSE, gi: 1 }, 1);
  assert.equal(peerGiantTimes(body, POSE, 1), 1);
});

test('another player’s technique is shown once, where they stand, and its look goes with them', () => {
  const seen = shows();
  const kept = { zk: 4 };
  const zi = GEM_TECHNIQUES.indexOf('tornado') + 1;
  showPeerTechnique(kept, { ...POSE, zk: 4, zi }, [5, 0, 5]);
  assert.equal(seen.length, 0, 'one that they used before they came in sight');
  showPeerTechnique(kept, { ...POSE, zk: 5, zi }, [5, 0, 5]);
  showPeerTechnique(kept, { ...POSE, yaw: 2, zk: 5, zi }, [6, 0, 5]);
  assert.equal(seen.length, 1);
  assert.equal(seen[0].effect, 'tornado');
  assert.equal(seen[0].seconds, techniqueSeconds(TECHNIQUES.tornado));
  assert.deepEqual(seen[0].at, [5, 0, 5]);
  assert.deepEqual(seen[0].by, { feet: [6, 0, 5], yaw: 2 });
});

test('the choice of the others’ effects holds for the techniques too', () => {
  const seen = shows();
  const kept = {};
  setPref('killFxOthers', 'none');
  showPeerTechnique(kept, { ...POSE, zk: 1, zi: 1 }, [5, 0, 5]);
  setPref('killFxOthers', 'near');
  showPeerTechnique(kept, { ...POSE, zk: 2, zi: 1 }, [50, 0, 5]);
  assert.equal(seen.length, 0);
  showPeerTechnique(kept, { ...POSE, zk: 3, zi: 1 }, [5, 0, 5]);
  assert.equal(seen.length, 1);
});

test('the player of the peers’ sounds and looks shows a technique, but no veiled player’s', () => {
  const seen = shows();
  let clock = 0;
  const player = createPeerFxPlayer({ play: () => {}, toScene: (place) => place, now: () => clock });
  const step = (zk, veiled = false) => {
    clock += 0.1;
    player.update('a', { ...POSE, zk, zi: 1 }, [5, 0, 5], 0, null, veiled);
    player.frame(0.1);
  };
  step(7);
  step(7);
  assert.equal(seen.length, 0, 'one that they used before they came in sight');
  step(8, true);
  assert.equal(seen.length, 0);
  step(9);
  assert.equal(seen.length, 1);
});
