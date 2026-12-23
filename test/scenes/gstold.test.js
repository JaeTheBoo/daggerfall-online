// What the page sends for damage it resolved on a held foe (scenes/gsToldHost.js): nothing where the server rolls
// the blow from frames of its own or runs it itself (a round), a companion's swing or shaft as an `ally` ask, a
// rider's charge as a `charge`, and any other number told with why and the proof the server checks it by.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createGsTold, toldFall, toldQuestKill, toldCharge, toldPower, toldCause } from '../../src/scenes/gsToldHost.js';
import { GS_TOLD_WHY, readGsHit, readGsCharge, readGsAllyBlow } from '../../src/net/gsWire.js';

const AT = [100, 0, 200];
const rig = (asked = () => false) => {
  const sent = [];
  const told = createGsTold({ send: (f) => sent.push(f) > 0, inRoom: (p) => [p[0] - AT[0], p[1] - AT[1], p[2] - AT[2]], asked });
  return { sent, told };
};
const foe = () => ({ _gs: 4, ai: { feet: [110, -2, 210], yaw: 1 } });
const wy = (name) => GS_TOLD_WHY.indexOf(name);

test('told: the player’s own shaft and spell and a mate’s blow send nothing; another foe’s, the world’s and a round of an effect on the copy go up with why', () => {
  const { sent, told } = rig();
  const f = foe();
  assert.equal(told.tell(f, 'arrow', 6, null, { fromPlayer: true }), null);
  assert.equal(told.tell(f, 'spell', 6, null, { fromPlayer: true }), null);
  assert.equal(told.tell(f, 'melee', 6, null, { fromPlayer: true, peer: true }), null, 'the mate’s own seat sends it');
  assert.equal(sent.length, 0);
  const striker = { entity: {}, ai: { feet: [0, 0, 0] } };
  assert.equal(told.tell(f, 'melee', 5, striker, { fromPlayer: false }), 'hit');
  assert.equal(told.tell(f, 'melee', 3, null, { fromPlayer: false }), 'hit');
  // an effect the server landed lies on no copy here: a round that comes is of one it did not, an unheld foe's
  assert.equal(told.tell(f, 'spell', 2, null, { fromPlayer: false, round: true }), 'hit');
  assert.equal(told.tell(f, 'melee', 7, null, { fromPlayer: true }), 'hit');
  assert.deepEqual(sent, [
    { t: 'hit', i: 4, xs: 1, kind: 'spell', dmg: 5, wy: wy('foe') },
    { t: 'hit', i: 4, xs: 1, kind: 'spell', dmg: 3, wy: wy('world') },
    { t: 'hit', i: 4, xs: 1, kind: 'spell', dmg: 2, wy: wy('round') },
    { t: 'hit', i: 4, xs: 1, kind: 'spell', dmg: 7, wy: wy('other') },
  ]);
  for (const f of sent) assert.ok(readGsHit(f), 'each reads on the server');
});

test('told: a companion of mine that swings or shoots sends an ally ask, never a number; one asked at its swing or that cannot be named sends nothing', () => {
  let swungAt = null;
  const { sent, told } = rig((c, f) => swungAt === f);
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
  const before = sent.length;
  assert.equal(told.tell(f, 'arrow', 4, hand, { fromPlayer: false }), 'ally');
  assert.deepEqual(sent.at(-1), { t: 'ally', i: 4, xs: 1, n: 3, m: 12, f: [11, 0, 11], sh: 1 }, 'a shaft is the server’s to roll on its bow');
  assert.ok(readGsAllyBlow(sent.at(-1)).sh);
  told.tell(f, 'arrow', 4, { ...hand, revenantCompanion: 'riser' }, { fromPlayer: false });
  assert.deepEqual([readGsAllyBlow(sent.at(-1)).rv, sent.at(-1).sh], ['riser', 1], 'a sworn revenant by its record');
  swungAt = f;
  assert.equal(told.tell(f, 'melee', 9, hand, { fromPlayer: true }), null, 'asked at its swing: the page’s roll goes nowhere');
  assert.equal(sent.length, before + 2);
  assert.equal(told.tell(f, 'melee', 4, hand, { fromPlayer: true, round: true }), 'hit', 'a round of an effect on the copy is no swing of its');
  assert.equal(sent.at(-1).wy, wy('round'));
});

test('told: a rider’s charge into a held foe sends the charge, never its number', () => {
  const { sent, told } = rig();
  const f = foe();
  toldCharge(f);
  assert.equal(told.tell(f, 'melee', 12, null, { fromPlayer: true }, toldCause(f)), 'charge');
  assert.deepEqual(sent, [{ t: 'charge', i: 4 }]);
  assert.deepEqual(readGsCharge(sent[0]), { i: 4 });
  assert.equal(readGsCharge({ t: 'charge', i: 0 }), null);
});

test('told: a power’s own blow (a follow-up, an arc, thorns) is the player’s, told as no shaft or spell of theirs', () => {
  const { sent, told } = rig();
  const f = foe();
  toldPower(f);
  assert.equal(told.tell(f, 'spell', 8, null, { fromPlayer: true }, toldCause(f)), 'hit');
  assert.deepEqual(sent, [{ t: 'hit', i: 4, xs: 1, kind: 'spell', dmg: 8, wy: wy('other') }]);
  assert.equal(readGsHit(sent[0]).wy, 'other');
  assert.equal(told.tell(f, 'spell', 8, null, { fromPlayer: true }, toldCause(f)), null, 'the cause was taken: a spell of the player’s own is the server’s');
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
