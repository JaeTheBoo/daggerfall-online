// The ground law the judge and the account service share (src/net/realm/groundLaw.js): the request names a pixel of
// the world, the answer is read only when well formed, and a claim agrees only when climate, region and jungle match.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { PIXEL_GROUND_KIND, groundRequest, groundPixelOf, groundAnswerOf, groundAgrees } from '../../src/net/realm/groundLaw.js';
import { WORLD_PIXEL_BOUND } from '../../src/net/wire.js';

test('a ground request names one pixel of the world, and nothing else reads as one', () => {
  assert.deepEqual(groundRequest(300, 200), { k: PIXEL_GROUND_KIND, px: 300, py: 200 });
  assert.deepEqual(groundPixelOf(groundRequest(300, 200)), { x: 300, y: 200 });
  assert.deepEqual(groundPixelOf(groundRequest(-1200, 4000)), { x: -1200, y: 4000 }, 'a pixel past the Bay');
  for (const request of [null, 'ground', { k: 'place', px: 1, py: 1 }, { k: PIXEL_GROUND_KIND, px: 1.5, py: 1 }, { k: PIXEL_GROUND_KIND, px: 1 }, groundRequest(WORLD_PIXEL_BOUND, 0)]) {
    assert.equal(groundPixelOf(request), null, JSON.stringify(request));
  }
});

test("the judge's answer is read only when well formed: a climate, a region or null at sea, and a jungle's word", () => {
  assert.deepEqual(groundAnswerOf({ ok: true, climate: 226, region: 16, jungle: false }), { climate: 226, region: 16, jungle: false });
  assert.deepEqual(groundAnswerOf({ ok: true, climate: 223, region: null, jungle: false }), { climate: 223, region: null, jungle: false });
  const malformed = [
    null,
    { ok: false, why: 'files' },
    { ok: true, climate: '226', region: 16, jungle: false },
    { ok: true, climate: 226, region: 9999, jungle: false },
    { ok: true, climate: 226, region: 16 },
    { ok: true, climate: 226, region: 16, jungle: 1 },
  ];
  for (const answer of malformed) assert.equal(groundAnswerOf(answer), null, JSON.stringify(answer));
});

test("a claim agrees with the judge only when its climate, region and jungle's word are all the judge's", () => {
  const judged = { climate: 226, region: 16, jungle: false };
  assert.equal(groundAgrees({ climate: 226, region: 16, jungle: false }, judged), true);
  assert.equal(groundAgrees({ climate: 231, region: 16, jungle: false }, judged), false, 'another climate');
  assert.equal(groundAgrees({ climate: 226, region: 59, jungle: false }, judged), false, 'another region');
  assert.equal(groundAgrees({ climate: 226, region: 16, jungle: true }, judged), false, 'a jungle the judge does not read');
  assert.equal(groundAgrees({ climate: '226', region: 16, jungle: false }, judged), false, 'a climate as text');
});
