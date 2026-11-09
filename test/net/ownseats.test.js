// The seats a realm character's home keeps beside its owned copy (src/net/realm/ownSeats.js): which seat's uses fold,
// what a use's marks may say, and what a join, a leave and a pupil state keep.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import {
  seatNonceOk,
  mintSeatNonce,
  useMarksValid,
  seatRead,
  seatEventTakes,
  seatQuiet,
  pupilHeld,
  SEATS_IN_MAX,
  SEAT_QUIET_MS,
  SKILL_WEIGHED_MAX,
} from '../../src/net/realm/ownSeats.js';
import { ownEventValid, applyOwn, ownOf } from '../../src/net/realm/ownedFields.js';
import { SKILL_HARD_CAP } from '../../src/systems/skillSoftcap.js';
import { SKILLS, SKILL_COUNT } from '../../src/systems/skills.js';

const A = '00000000000000aa';
const B = '00000000000000bb';
const C = '00000000000000cc';
const CI = 'r0123456789abcdef0001';
const use = (n, m, o = {}) => ({ ci: CI, k: 'use', u: { [SKILLS.Running]: 1 }, ...(n ? { n } : {}), ...(m != null ? { m } : {}), ...o });

test('own seats: a nonce is 16 hex digits, each minted fresh', () => {
  const a = mintSeatNonce();
  assert.ok(seatNonceOk(a));
  assert.notEqual(mintSeatNonce(), a);
  for (const bad of ['', 'ABCDEF0123456789', '0123', `${A}0`, 7, null]) assert.equal(seatNonceOk(bad), false, String(bad));
});

test("own seats: a use's marks hold its seat and time, or the relay's mark, and the value and mastery each skill was weighed at", () => {
  const w = { [SKILLS.Running]: [42, 0] };
  assert.ok(ownEventValid(use(A, 5, { w })));
  assert.ok(ownEventValid(use(null, null)), 'a use with no marks, as before seats');
  assert.ok(ownEventValid(use(null, null, { r: 1 })), "the relay's");
  assert.ok(ownEventValid(use(A, 5, { w: { [SKILLS.Running]: [SKILL_WEIGHED_MAX, 1] } })));
  const bad = {
    'a time with no seat': use(null, 5),
    'a seat that is no nonce': use('nonce', 5),
    'a time that is no whole': use(A, 1.5),
    "the relay's mark on a seat's use": use(A, 5, { r: 1 }),
    'a mark that is not 1': use(null, null, { r: 2 }),
    'a skill weighed it does not count': use(A, 5, { w: { [SKILLS.Stealth]: [42, 0] } }),
    'a value past the hard cap': use(A, 5, { w: { [SKILLS.Running]: [SKILL_WEIGHED_MAX + 1, 0] } }),
    'a mastery that is no flag': use(A, 5, { w: { [SKILLS.Running]: [42, 2] } }),
    'a weighing that is no pair': use(A, 5, { w: { [SKILLS.Running]: [42] } }),
  };
  for (const [why, ev] of Object.entries(bad)) assert.equal(useMarksValid(ev) && ownEventValid(ev), false, why);
  assert.equal(SKILL_WEIGHED_MAX, SKILL_HARD_CAP, 'no skill is weighed past the cap');
});

test('own seats: a join and a leave name a seat, and a pupil state its levels', () => {
  assert.ok(ownEventValid({ ci: CI, k: 'join', n: A }));
  assert.ok(ownEventValid({ ci: CI, k: 'leave', n: A }));
  assert.ok(ownEventValid({ ci: CI, k: 'pupil', pl: 3, ml: 0 }));
  assert.ok(ownEventValid({ ci: CI, k: 'pupil', pl: 3, ml: 9 }));
  for (const ev of [{ k: 'join' }, { k: 'leave', n: 'x' }, { k: 'pupil', pl: 0, ml: 0 }, { k: 'pupil', pl: 3 }, { k: 'pupil', pl: 3, ml: -1 }, { k: 'pupil', pl: 1001, ml: 0 }])
    assert.equal(ownEventValid({ ci: CI, ...ev }), false, JSON.stringify(ev));
});

test('own seats: two seats in two rooms - only the one that read last folds, and the one before keeps what it sent before that read', () => {
  const o = {};
  seatRead(o, A, 100);
  assert.equal(seatEventTakes(o, use(A, 150)), true, 'the seat that read');
  assert.equal(seatEventTakes(o, use(B, 150)), false, 'a seat that did not');
  seatRead(o, B, 200);
  assert.equal(seatEventTakes(o, use(B, 250)), true, 'the newer reader');
  assert.equal(seatEventTakes(o, use(A, 199)), true, 'the seat before, for what it sent before the read');
  assert.equal(seatEventTakes(o, use(A, 200)), false, 'and nothing it sent since');
  assert.equal(seatEventTakes(o, use(A)), false, 'nor what bears no time');
  seatRead(o, B, 300);
  assert.equal(seatEventTakes(o, use(A, 150)), true, 'a read the same seat makes again moves nothing');
  seatRead(o, C, 400);
  assert.equal(seatEventTakes(o, use(A, 150)), false, 'two reads on, the first seat folds nothing');
  assert.equal(seatEventTakes(o, use(B, 350)), true);
  assert.equal(seatEventTakes(o, use(C, 450)), true);
  assert.equal(seatEventTakes(o, use(null, null, { r: 1 })), true, "the relay's uses have no seat and fold as they come");
});

test('own seats: a copy no seat read takes the first seat it hears, a use with no seat folds only then, and a leave frees the seat', () => {
  const o = {};
  assert.equal(seatEventTakes(o, use(null, null)), true, 'no seat named: a use as before seats');
  assert.equal(seatEventTakes(o, use(A, 10)), true, 'the first seat heard is taken');
  assert.deepEqual(o.seat, { n: A, at: 0 });
  assert.equal(seatEventTakes(o, use(B, 20)), false, 'a second seat is not');
  assert.equal(seatEventTakes(o, use(null, null)), false, 'nor a use with no seat, once one is named');
  assert.equal(seatEventTakes(o, { ci: CI, k: 'leave', n: B }), false);
  assert.deepEqual(o.seat, { n: A, at: 0 }, "another seat's leave frees none");
  assert.equal(seatEventTakes(o, { ci: CI, k: 'leave', n: A }), false);
  assert.equal(o.seat, null, 'its own leave frees it');
  assert.equal(seatEventTakes(o, use(B, 30)), true, 'and the next seat heard is taken');
});

test('own seats: a join and a leave keep the seats in, the newest SEATS_IN_MAX, and a pupil state is kept with its time; none moves a value', () => {
  const o = {};
  const own = ownOf({ skillUses: new Array(SKILL_COUNT).fill(0) });
  const before = structuredClone(own);
  const nonces = Array.from({ length: SEATS_IN_MAX + 1 }, (_, i) => `000000000000000${i}`);
  for (const n of nonces) {
    const ev = { ci: CI, k: 'join', n };
    if (seatEventTakes(o, ev)) applyOwn(own, ev);
  }
  assert.deepEqual(o.seats, nonces.slice(1), 'the one in longest is let go');
  assert.deepEqual(o.seat, { n: nonces[0], at: 0 }, 'a copy no seat read takes the first that joined');
  seatEventTakes(o, { ci: CI, k: 'join', n: nonces[2] });
  assert.deepEqual(o.seats.at(-1), nonces[2], 'a seat that joins again is the newest');
  seatEventTakes(o, { ci: CI, k: 'leave', n: nonces[3] });
  assert.equal(o.seats.includes(nonces[3]), false);
  const pupil = { ci: CI, k: 'pupil', pl: 4, ml: 12 };
  assert.equal(pupilHeld(o, pupil), false, 'none held');
  assert.equal(seatEventTakes(o, pupil, 5000), false);
  assert.deepEqual(o.pupil, { pl: 4, ml: 12, at: 5000 });
  assert.equal(pupilHeld(o, { ...pupil }), true, 'held');
  assert.equal(pupilHeld(o, { ...pupil, ml: 0 }), false);
  assert.equal(pupilHeld(o, { ...pupil, pl: 5 }), false);
  seatEventTakes(o, { ci: CI, k: 'leave', n: nonces[2] });
  assert.deepEqual(o.pupil, { pl: 4, ml: 12, at: 5000 }, 'a seat that does not play the copy leaves it');
  seatEventTakes(o, { ci: CI, k: 'leave', n: o.seat.n });
  assert.equal(o.pupil, null, 'the seat that plays it takes it away');
  assert.deepEqual(own, before, 'no value moved');
});

test("own seats: the pupil state is the playing seat's - a new seat's read takes it away, and so does that seat unheard past SEAT_QUIET_MS, whose late uses still fold", () => {
  const T = 1_000_000;
  const Q = SEAT_QUIET_MS;
  const pupil = { ci: CI, k: 'pupil', pl: 4, ml: 12 };
  const o = {};
  seatRead(o, A, 100, T);
  seatEventTakes(o, pupil, T);
  assert.equal(seatRead(o, A, 150, T + 10), false);
  assert.deepEqual(o.pupil, { pl: 4, ml: 12, at: T }, 'a read the same seat makes again keeps it');
  assert.equal(seatRead(o, B, 200, T + 20), true);
  assert.equal(o.pupil, null, "a new seat's read: the state was the seat before's");
  /** A copy whose seat B read the record after A, its pupil state told at T. */
  const played = () => {
    const p = {};
    seatRead(p, A, 100, T - 10);
    seatRead(p, B, 200, T - 5);
    seatEventTakes(p, pupil, T);
    return p;
  };
  const heard = {
    'its use': (p, t) => seatEventTakes(p, use(B, 250), t),
    'its join': (p, t) => seatEventTakes(p, { ci: CI, k: 'join', n: B }, t),
    'its read again': (p, t) => seatRead(p, B, 300, t),
    'a pupil state the relay told on its ask': (p, t) => seatEventTakes(p, pupil, t),
  };
  for (const [why, hear] of Object.entries(heard)) {
    const p = played();
    hear(p, T + Q);
    assert.equal(seatQuiet(p, T + 2 * Q), false, `${why} is heard`);
    assert.ok(p.pupil, why);
  }
  const unheard = {
    "the seat before's use": (p, t) => seatEventTakes(p, use(A, 150), t),
    "another seat's join": (p, t) => seatEventTakes(p, { ci: CI, k: 'join', n: C }, t),
    "the relay's own uses": (p, t) => seatEventTakes(p, use(null, null, { r: 1 }), t),
  };
  for (const [why, hear] of Object.entries(unheard)) {
    const p = played();
    hear(p, T + Q);
    assert.equal(seatQuiet(p, T + Q), false, `${why}: within the bound`);
    assert.equal(seatQuiet(p, T + Q + 1), true, `${why} is not its seat heard`);
  }
  const p = played();
  assert.equal(seatQuiet(p, T + Q + 1), true);
  assert.equal(p.pupil, null, 'unheard past the bound: the state goes, as its leave would take it');
  assert.equal(seatQuiet(p, T + 3 * Q), false, 'gone once');
  assert.equal(seatEventTakes(p, use(B, 400), T + 3 * Q), true, 'its late uses still fold');
  assert.equal(seatEventTakes(p, use(A, 150), T + 3 * Q), true, 'and the seat before still keeps what it sent before the read');
  assert.equal(seatQuiet({ pupil: { pl: 4, ml: 12, at: T } }, T + 3 * Q), false, 'no seat plays: none to go quiet');
  assert.equal(seatQuiet({ seat: { n: A, at: 0 }, pupil: { pl: 4, ml: 12, at: T } }, T), true, 'a copy that never heard its seat');
});
