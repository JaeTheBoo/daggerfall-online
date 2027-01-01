// The `gem` frame's bounds and a place's way to the room's frame and back (src/net/gemWire.js, roomPlace.js).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { GEM_SHOWS_MAX, GEM_SHOW_FOES_MAX, gemFoeNumber, readGemShows, readGemWord } from '../../src/net/gemWire.js';
import { readGsBlow } from '../../src/net/gsWire.js';
import { placeInRoom, placeOnPage } from '../../src/net/roomPlace.js';

const readOne = (show) => readGemShows({ l: [show] });

test('a show is read whole within its bounds, and dropped alone when any part of it is malformed', () => {
  const whole = { e: 'stormArc', i: 0, o: [4, -7], p: [1, 2, 3], n: 3, s: 4.5, el: 'frost', r: -20 };
  assert.deepEqual(readOne(whole), [whole]);
  const bad = [
    null,
    { e: 'whirlwind' },
    { e: 'toString' },
    { ...whole, i: 1.5 },
    { ...whole, o: 'all' },
    { ...whole, o: [1, 'x'] },
    { ...whole, o: new Array(GEM_SHOW_FOES_MAX + 1).fill(1) },
    { ...whole, p: [1, 2] },
    { ...whole, p: [1, 2, Infinity] },
    { ...whole, p: { 0: 1, 1: 2, 2: 3 } },
    { ...whole, n: -1 },
    { ...whole, s: 61 },
    { ...whole, r: NaN },
    { ...whole, el: 'water' },
  ];
  for (const show of bad) assert.deepEqual(readOne(show), [], JSON.stringify(show));
  assert.equal(readGemShows({ l: [...bad, whole] }).length, 1);
  assert.equal(readGemShows({ l: new Array(GEM_SHOWS_MAX + 5).fill({ e: 'reflect' }) }).length, GEM_SHOWS_MAX);
  for (const frame of [null, {}, { l: 'x' }]) assert.deepEqual(readGemShows(frame), []);
});

test('a page’s word is one it may say, with what that word needs and no more', () => {
  for (const e of ['shield', 'cure', 'landed']) assert.deepEqual(readGemWord({ t: 'gem', e, i: 4 }), { e });
  assert.deepEqual(readGemWord({ e: 'dodge', i: -3 }), { e: 'dodge', i: -3 });
  assert.deepEqual(readGemWord({ e: 'sworn' }), { e: 'sworn' }, 'none stands');
  assert.deepEqual(readGemWord({ e: 'sworn', p: [1, 2, 3], h: 90 }), { e: 'sworn', p: [1, 2, 3], h: 90 });
  const bad = [
    null,
    {},
    { e: 'heal' },
    { e: 'dodge' },
    { e: 'dodge', i: 3 },
    { e: 'sworn', p: [1, 2, 3] },
    { e: 'sworn', p: [1, 2, 3], h: 0 },
    { e: 'sworn', p: [1, 2], h: 90 },
  ];
  for (const word of bad) assert.equal(readGemWord(word), null, JSON.stringify(word));
});

test('an encounter’s enemy goes by its number under 0', () => {
  assert.deepEqual([gemFoeNumber({ i: 0 }), gemFoeNumber({ i: 5, enc: true })], [0, -5]);
});

test('a place goes to the room’s frame and back, as a plain list also from a typed array', () => {
  const body = Float32Array.of(5, 1, 9);
  const house = { at: [2, 0, 4] };
  // a cell's frame turns a place about, so it is not laid off by hand
  const cell = { to: ([east, up, north]) => [1000 - east, up, 1000 - north] };
  assert.equal(JSON.stringify(placeInRoom(house, body)), '[3,1,5]');
  assert.equal(JSON.stringify(placeInRoom(cell, body)), '[995,1,991]');
  assert.deepEqual(
    [placeInRoom(null, body), placeInRoom({}, body), placeOnPage(null, [1, 1, 1], body)],
    [null, null, null],
  );
  assert.deepEqual(placeOnPage(house, [3, 1, 5], [0, 0, 0]), [5, 1, 9]);
});

test('a page’s word of a technique names it and the hand it went from, and a malformed one is no word', () => {
  const word = { e: 'technique', tc: 'tornado', w: [120, 1], u: '0123456789abcdef' };
  assert.deepEqual(readGemWord(word), { e: 'technique', tc: 'tornado', hand: { w: [120, 1], u: word.u } });
  assert.deepEqual(readGemWord({ ...word, oh: 1 }).offHand, true);
  assert.deepEqual(readGemWord({ e: 'technique', tc: 'tornado', bh: 1 }).hand, { bare: true });
  assert.deepEqual(readGemWord({ e: 'technique', tc: 'tornado' }), { e: 'technique', tc: 'tornado' });
  const bad = [
    { ...word, tc: '' },
    { ...word, tc: 7 },
    { ...word, tc: 'x'.repeat(33) },
    { ...word, w: [120] },
    { ...word, oh: 2 },
  ];
  for (const one of bad) assert.equal(readGemWord(one), null, JSON.stringify(one));
});

test('a verdict on a technique’s hit says whether it was the first on that enemy', () => {
  const verdict = { t: 'blow', i: 3, d: 7 };
  assert.deepEqual(
    [1, 2].map((zh) => readGsBlow({ ...verdict, zh }).zh),
    [1, 2],
  );
  assert.equal('zh' in readGsBlow(verdict), false);
  for (const zh of [0, 3, '1', true]) assert.equal(readGsBlow({ ...verdict, zh }), null);
});
