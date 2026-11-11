// A GESTURE ON THE WIRE: the pose's `em` and `ec` bounded and left out at none; a new count sent at once; the player's
// own gestures counted and named while they play; and a peer's body playing a count it sees, never one it missed.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { validPose, slimPose, poseChanged, POSE_EMOTES, POSE_EMOTE_COUNT_MAX } from '../../src/net/wire.js';
import { peerEmote, peerEmoteFollow } from '../../src/net/peer/peerEmote.js';
import { createEmoteHost, EMOTE_UNBODIED_HOLD } from '../../src/scenes/emoteHost.js';
import { EMOTES, emoteCode } from '../../src/characters/bodyMotion/emotes.js';

const base = { x: 1, y: 2, z: 3, yaw: 0, pitch: 0 };

test('EMOTES the wire: `em` and `ec` kept when whole, left out at none, a code no gesture has dropped with the count kept, a count past its bound refused; a new count or a gesture ended goes out at once, and the slim pose keeps both (mutants: em clamped into a gesture; a count of none written; the change edge dropped)', () => {
  assert.deepEqual(Object.keys(validPose(base)).filter((k) => k === 'em' || k === 'ec'), [], 'a pose that never gestured keeps its bytes');
  const p = validPose({ ...base, em: 1, ec: 3 });
  assert.equal(p.em, 1);
  assert.equal(p.ec, 3);
  assert.deepEqual([validPose({ ...base, em: POSE_EMOTES + 1, ec: 3 }).em, validPose({ ...base, em: POSE_EMOTES + 1, ec: 3 }).ec], [undefined, 3], 'no gesture, the count kept');
  for (const em of [0, -1, 1.5, '2', null]) assert.equal(validPose({ ...base, em, ec: 3 }).em, undefined, JSON.stringify(em));
  for (const ec of [0, -1, POSE_EMOTE_COUNT_MAX + 1, 2.5, '3']) assert.equal('ec' in validPose({ ...base, em: 1, ec }), false, JSON.stringify(ec));
  assert.equal(validPose({ ...base, em: 2, ec: 0 }).em, undefined, 'a code with no count is nothing');
  assert.equal(poseChanged(validPose({ ...base, em: 1, ec: 1 }), validPose({ ...base, em: 1, ec: 2 })), true);
  assert.equal(poseChanged(validPose({ ...base, em: 1, ec: 1 }), validPose({ ...base, ec: 1 })), true, 'and its end');
  assert.equal(poseChanged(validPose({ ...base, em: 1, ec: 1 }), validPose({ ...base, em: 1, ec: 1 })), false);
  const slim = slimPose(validPose({ ...base, em: 4, ec: 9 }));
  assert.equal(slim.em, 4);
  assert.equal(slim.ec, 9);
  assert.deepEqual(validPose(slim), validPose({ ...base, em: 4, ec: 9 }));
});

/** A rig that records what it was asked, and says what it plays. */
function fakeRig() {
  const asked = [];
  let playing = null;
  return {
    asked,
    emote(name, opts) { asked.push([name, opts ?? null]); playing = name; return Object.hasOwn(EMOTES, name); },
    stopEmote() { asked.push(['stop', null]); playing = null; },
    emoting: () => playing,
    end() { playing = null; },
    builtFor: () => ({}),
  };
}

test('EMOTES a peer\'s body: the first sight latches the count and plays nothing, unless it meets a kneel or a sit already held; a new count plays the gesture it names; a hold whose code is gone is let go; a count followed out of sight is never played on waking (mutants: the first sight played; a hold met from the top; the follow ignored)', () => {
  const rig = fakeRig();
  const st = { n: null };
  assert.equal(peerEmote(st, { ec: 4, em: emoteCode('wave') }, rig), null, 'a wave already under way when first seen');
  assert.deepEqual(rig.asked, []);
  assert.equal(peerEmote(st, { ec: 5, em: emoteCode('bow') }, rig), 'bow');
  assert.deepEqual(rig.asked, [['bow', null]]);
  assert.equal(peerEmote(st, { ec: 5, em: emoteCode('bow') }, rig), null, 'the same count is the same gesture');
  peerEmoteFollow(st, { ec: 9, em: emoteCode('cheer') });
  assert.equal(peerEmote(st, { ec: 9, em: emoteCode('cheer') }, rig), null, 'a cheer nobody saw is not cheered again');
  assert.equal(peerEmote(st, { ec: 10, em: 0 }, rig), null, 'a count with no gesture this build knows');
  const kneeler = fakeRig();
  const k = { n: null };
  assert.equal(peerEmote(k, { ec: 2, em: emoteCode('kneel') }, kneeler), 'kneel');
  assert.deepEqual(kneeler.asked, [['kneel', { held: true }]], 'met kneeling, kneeling');
  assert.equal(peerEmote(k, { ec: 2, em: emoteCode('kneel') }, kneeler), null);
  assert.equal(peerEmote(k, { ec: 2 }, kneeler), null);
  assert.deepEqual(kneeler.asked.at(-1), ['stop', null], 'they stood: the kneel let go');
  peerEmoteFollow(null, { ec: 3 });
});

test('EMOTES the player\'s own: a gesture begun counts once and plays on the body; the pose names it while the body plays it, and after only counts; without a body the gesture\'s own length says it (a hold a while longer); a step ends a whole-body one on the wire; the count comes round at its bound (mutants: the count never sent; the code kept after the end; a step ending a wave)', () => {
  let ms = 0;
  const rig = fakeRig();
  const h = createEmoteHost({ rig: () => rig, now: () => ms });
  assert.deepEqual(h.pose(), {}, 'nothing before the first');
  assert.equal(h.play('nope'), false);
  assert.equal(h.gesture('wave', 'said'), 'said', 'the line\'s own answer handed back');
  assert.deepEqual(rig.asked, [['wave', null]]);
  assert.deepEqual(h.pose(), { em: emoteCode('wave'), ec: 1 });
  assert.deepEqual(h.pose(1), { em: emoteCode('wave'), ec: 1 }, 'a wave goes on through a step');
  rig.end();
  assert.deepEqual(h.pose(), { ec: 1 }, 'over on the body, over on the wire');
  h.play('bow');
  assert.deepEqual(h.pose(1), { ec: 2 }, 'a step ends a bow');
  let none = null;
  const bare = createEmoteHost({ rig: () => none, now: () => ms });
  bare.play('wave');
  ms += 1000 * EMOTES.wave.length - 10;
  assert.equal(bare.pose().em, emoteCode('wave'));
  ms += 20;
  assert.deepEqual(bare.pose(), { ec: 1 });
  bare.play('kneel');
  ms += 1000 * (EMOTES.kneel.length + EMOTE_UNBODIED_HOLD) - 10;
  assert.equal(bare.pose().em, emoteCode('kneel'));
  ms += 20;
  assert.equal(bare.pose().em, undefined);
  const lots = createEmoteHost({ rig: () => null, now: () => 0 });
  for (let i = 0; i < 256; i++) lots.play('nod');
  assert.equal(lots.pose().ec, 1, '255 and round to 1, never 0');
  none = rig;
});
