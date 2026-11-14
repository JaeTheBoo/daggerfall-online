// What the page sends for damage it resolved on a held foe (scenes/gsToldHost.js): nothing where the server rolls
// the blow from frames of its own, a companion's swing as an `ally` ask, and any other number told with why and the
// proof the server checks it by.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createGsTold, toldFall, toldQuestKill, toldCause } from '../../src/scenes/gsToldHost.js';
import { GS_TOLD_WHY, readGsHit } from '../../src/net/gsWire.js';

const AT = [100, 0, 200];
const rig = () => {
  const sent = [];
  const told = createGsTold({ send: (f) => sent.push(f) > 0, inRoom: (p) => [p[0] - AT[0], p[1] - AT[1], p[2] - AT[2]] });
  return { sent, told };
};
const foe = () => ({ _gs: 4, ai: { feet: [110, -2, 210], yaw: 1 } });
const wy = (name) => GS_TOLD_WHY.indexOf(name);

test('told: the player’s own shaft and spell and a mate’s blow send nothing; another foe’s, the world’s and a round go up with why', () => {
  const { sent, told } = rig();
  const f = foe();
  assert.equal(told.tell(f, 'arrow', 6, null, { fromPlayer: true }), null);
  assert.equal(told.tell(f, 'spell', 6, null, { fromPlayer: true }), null);
  assert.equal(told.tell(f, 'melee', 6, null, { fromPlayer: true, peer: true }), null, 'the mate’s own seat sends it');
  assert.equal(sent.length, 0);
  const striker = { entity: {}, ai: { feet: [0, 0, 0] } };
  assert.equal(told.tell(f, 'melee', 5, striker, { fromPlayer: false }), 'hit');
  assert.equal(told.tell(f, 'melee', 3, null, { fromPlayer: false }), 'hit');
  assert.equal(told.tell(f, 'spell', 2, null, { fromPlayer: true, round: true }), 'hit');
  assert.equal(told.tell(f, 'melee', 7, null, { fromPlayer: true }), 'hit');
  assert.deepEqual(sent, [
    { t: 'hit', i: 4, xs: 1, kind: 'spell', dmg: 5, wy: wy('foe') },
    { t: 'hit', i: 4, xs: 1, kind: 'spell', dmg: 3, wy: wy('world') },
    { t: 'hit', i: 4, xs: 1, kind: 'spell', dmg: 2, wy: wy('round') },
    { t: 'hit', i: 4, xs: 1, kind: 'spell', dmg: 7, wy: wy('other') },
  ]);
  for (const f of sent) assert.ok(readGsHit(f), 'each reads on the server');
});

test('told: a companion of mine that swings sends an ally ask, never a number; one that cannot be named sends nothing, and its round is told', () => {
  const { sent, told } = rig();
  const f = foe();
  const hand = { companion: {}, seq: 3, mobileType: 12, ai: { feet: [111, 0, 211] }, entity: {} };
  assert.equal(told.tell(f, 'melee', 9, hand, { fromPlayer: true }), 'ally');
  assert.deepEqual(sent.at(-1), { t: 'ally', i: 4, xs: 1, n: 3, m: 12, f: [11, 0, 11] });
  assert.equal(told.tell(f, 'melee', 9, { ...hand, seq: 0, _ownSeq: 2 }, { fromPlayer: true }), 'ally');
  assert.equal(sent.at(-1).n, 2, 'a sworn revenant by its own number');
  for (const odd of [{ seq: 0 }, { mobileType: null }, { ai: {} }]) assert.equal(told.tell(f, 'melee', 9, { ...hand, ...odd }, { fromPlayer: true }), null, JSON.stringify(odd));
  assert.equal(sent.length, 2);
  // another page's companion, a puppet of one, a fallen one: a swing of no companion of mine
  for (const odd of [{ _ownFrom: 'bob' }, { puppet: 'bob' }, { dead: true }]) assert.equal(told.tell(f, 'melee', 9, { ...hand, ...odd }, { fromPlayer: true }), 'hit', JSON.stringify(odd));
  assert.equal(told.tell(f, 'melee', 4, hand, { fromPlayer: true, round: true }), 'hit');
  assert.deepEqual(sent.at(-1), { t: 'hit', i: 4, xs: 1, kind: 'spell', dmg: 4, wy: wy('round') });
});

test('told: a fall names its proof and says first where the foe came down; a quest’s kill names its own; a cause is taken once', () => {
  const { sent, told } = rig();
  const f = foe();
  toldFall(f);
  assert.equal(toldCause(f), 'fall');
  assert.equal(toldCause(f), null, 'taken once');
  assert.equal(told.tell(f, 'melee', 15, null, { fromPlayer: false }, 'fall'), 'hit');
  assert.deepEqual(sent, [{ t: 'led', f: [[4, 10, -2, 10, 1]] }, { t: 'hit', i: 4, xs: 1, kind: 'spell', dmg: 15, wy: wy('world'), fl: 1 }]);
  toldQuestKill(f);
  assert.equal(told.tell(f, 'melee', 30, null, { fromPlayer: false }, toldCause(f)), 'hit');
  assert.deepEqual(sent.at(-1), { t: 'hit', i: 4, xs: 1, kind: 'spell', dmg: 30, wy: wy('world'), qk: 1 });
  assert.deepEqual([readGsHit(sent[1]).fl, readGsHit(sent[2]).qk], [1, 1]);
  toldFall(null);
  assert.equal(toldCause(null), null);
});
