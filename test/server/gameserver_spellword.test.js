// A cast's word (game-server/src/spells.js cast, seatVitals.js affords, castRead): the server answers every cast to
// its seat with what the cast cost on the server's count, or that it refused it, and tells each landing as a blow's
// verdict with what it took off the foe. The magicka a cast costs is the server's: the page sets its own spend right
// by it (scenes/gsMagicHost.js verdict), shows the server's number (gsBlowHost.js), and its reports name the last cast
// whose word it applied, so a report from before it settles no magicka.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readGsBlow, readGsSpell, readGsVit, readGsCast, GS_CAST_N_MAX } from '../../src/net/gsWire.js';
import { calculateCastCost } from '../../src/systems/spellcost.js';
import { landServedBlow, _resetServedSwings } from '../../src/scenes/gsBlowHost.js';
import { createGsVitalsHost } from '../../src/scenes/gsVitalsHost.js';
import { SPELL_REFUSED_TEXT } from '../../src/scenes/gsMagicHost.js';
import { setPlayerAttackHook } from '../../src/combat/formulas.js';
import { setServedCasts } from '../../src/systems/servedCasts.js';
import { midScreenText } from '../../src/ui/midScreenText.js';
import { skip, room, caster, castOf, clientRig, unit } from './spellRoom.mjs';
import { CAST_PREPAID_MS } from '../../game-server/src/castPayment.js';

/** A report of the seat's vitals, as readGsVit hands it on. */
const vit = (n, m, mm, cv = undefined) => readGsVit({ t: 'vit', n, w: 0, h: 50, hm: 50, m, mm, f: 100, fm: 100, ...(cv === undefined ? {} : { cv }) });
const words = (seat) => seat.sent.filter((f) => f.t === 'spell').map((f) => readGsSpell(f));
const blows = (seat) => seat.sent.filter((f) => f.t === 'blow').map((f) => readGsBlow(f));

test('spell wire: a cast\'s word names the cast, its cost and the count after; a spell\'s verdict names its cast; a report names the last word applied', () => {
  assert.deepEqual(readGsSpell({ t: 'spell', n: 7, c: 12, m: 88 }), { n: 7, c: 12, m: 88, no: false });
  assert.deepEqual(readGsSpell({ t: 'spell', n: 0, c: 0, no: 1 }), { n: 0, c: 0, m: null, no: true });
  for (const bad of [null, {}, { n: 1 }, { n: -1, c: 0 }, { n: GS_CAST_N_MAX + 1, c: 0 }, { n: 1, c: -1 }, { n: 1, c: 1e9 }, { n: 1, c: 0, m: -3 }, { n: 1.5, c: 0 }])
    assert.equal(readGsSpell(bad), null, JSON.stringify(bad));
  assert.deepEqual(readGsBlow({ t: 'blow', i: 3, d: 9, sp: 4 }), { i: 3, d: 9, no: false, pz: false, q: null, sh: null, sp: 4 });
  assert.equal(readGsBlow({ t: 'blow', i: 3, d: 9, sp: GS_CAST_N_MAX + 1 }), null);
  assert.equal(readGsBlow({ t: 'blow', i: 3, d: 9 }).sp, null, 'a swing\'s verdict names no cast');
  assert.equal(vit(1, 10, 20).cv, null, 'an older page says none');
  assert.equal(vit(1, 10, 20, 0).cv, 0);
  assert.equal(readGsVit({ t: 'vit', n: 1, w: 0, h: 5, hm: 5, cv: -1 }), null);
});

test('spells: a cast is answered to its seat with what it cost on the server\'s count, and its landing with what it took', { skip }, async () => {
  const { foes, used: [f], book } = await room([[1.5, 0, 0]]);
  const shock = book.get(8);
  const seat = caster([0, 0, 0], [shock]);
  const cost = calculateCastCost(shock, seat.sheet, { online: true }).sp;
  assert.ok(cost > 0, 'the spell costs magicka (guard)');
  // the count hears the seat's magicka, then the cast comes
  foes.vitals.report(seat, vit(1, 300, 300), 0);
  const full = f.entity.health;
  foes.rolls = () => 0.99;
  assert.deepEqual(foes.spells.cast(seat, castOf(seat, shock, f, 1), 1000), { landed: 1 });
  assert.deepEqual(words(seat), [{ n: 1, c: cost, m: 300 - cost, no: false }], 'the cast\'s word: its cost, and the count after');
  const took = full - f.entity.health;
  assert.ok(took > 0, 'it landed (guard)');
  assert.deepEqual(blows(seat), [{ i: f.i, d: Math.round(took * 100) / 100, no: false, pz: false, q: null, sh: null, sp: 1 }], 'the landing\'s word: what it took, by the cast');
  // a save made: the landing took nothing, and says so
  seat.sent.length = 0;
  f.entity.health = full;
  foes.rolls = () => 0;
  foes.spells.cast(seat, castOf(seat, shock, f, 2), 5000);
  assert.deepEqual([words(seat)[0].c, blows(seat).map((b) => [b.d, b.sp])], [cost, [[0, 2]]]);
  // refused for coming too soon: its word says so, and it cost nothing
  let n = 2;
  let out;
  do out = foes.spells.cast(seat, castOf(seat, shock, f, ++n), 5000 + n);
  while (!out.refused && n < 12);
  assert.equal(out.refused, 'too soon', 'the casts banked run out (guard)');
  seat.sent.length = 0;
  const held = Math.floor(foes.vitals.ledger(seat, 5100).m.v);
  assert.equal(foes.spells.cast(seat, castOf(seat, shock, f, 20), 5100).refused, 'too soon');
  assert.deepEqual(words(seat), [{ n: 20, c: 0, m: held, no: true }], 'refused: at no cost, the count as it stood');
  assert.deepEqual(blows(seat), [], 'and nothing landed');
});

test('spells: where the server holds the count, a cast it cannot pay for is refused and lands nothing; where it only measures, it is counted', { skip }, async () => {
  for (const enforce of [true, false]) {
    const { foes, used: [f], book } = await room([[1.5, 0, 0]]);
    foes.vitals.enforce = enforce;
    const shock = book.get(8);
    const seat = caster([0, 0, 0], [shock]);
    const cost = calculateCastCost(shock, seat.sheet, { online: true }).sp;
    // a count with next to nothing: the first report's credit is a quarter of its maximum
    foes.vitals.report(seat, vit(1, 1, 4), 0);
    const full = f.entity.health;
    foes.rolls = () => 0.99;
    const out = foes.spells.cast(seat, castOf(seat, shock, f, 1), 1000);
    if (enforce) {
      assert.equal(out.refused, 'no magicka');
      assert.deepEqual(words(seat), [{ n: 1, c: 0, m: 1, no: true }], 'refused, at no cost, the count as it stood');
      assert.equal(f.entity.health, full, 'and nothing landed');
      assert.deepEqual(blows(seat), []);
    } else {
      assert.deepEqual(out, { landed: 1 });
      assert.deepEqual(words(seat), [{ n: 1, c: cost, m: 0, no: false }], 'spent, and counted');
      assert.match(foes.summary(seat), /1 casts past it/);
    }
    // a count that can pay: credit not yet claimed counts toward it
    const rich = caster([0, 0, 0], [shock], 'seat0002');
    foes.vitals.report(rich, vit(1, cost - 1, 300), 0);
    assert.deepEqual(foes.spells.cast(rich, castOf(rich, shock, f, 1), 2000), { landed: 1 }, 'paid from the count and its credit');
  }
});

test('spells: a page spends as the cast begins and reports that before it tells the release; the cast is judged against what it held before, and its cost is taken once', { skip }, async () => {
  const { foes, used: [f], book } = await room([[1.5, 0, 0]]);
  foes.vitals.enforce = true;
  const shock = book.get(8);
  const cost = calculateCastCost(shock, caster([0, 0, 0], [shock], 'seat0009').sheet, { online: true }).sp;
  // a pool that holds one cast and a little: less than twice the cost, with no credit left to hide behind
  const seat = caster([0, 0, 0], [shock]);
  const held = cost + 3;
  const count = (at) => Math.floor(foes.vitals.ledger(seat, at).m.v);
  foes.vitals.join(seat, { vt: true, signed: 1 }, 0);
  foes.vitals.report(seat, vit(1, held, held, 0), 0);
  foes.vitals.ledger(seat, 0).m.credit = 0;
  // the cast begins: the page takes the cost off at once, and its next report says so, a moment before the release
  foes.vitals.report(seat, vit(2, held - cost, held, 0), 1000);
  assert.equal(count(1000), 3);
  const out = foes.spells.cast(seat, castOf(seat, shock, f, 1), 1200);
  assert.equal(out?.refused, undefined, 'the page could pay it, so the server does not refuse it');
  assert.deepEqual(words(seat), [{ n: 1, c: cost, m: 3, no: false }], 'the cost once: the count is what the page holds');
  // the page's next report names the cast and agrees: nothing rose, nothing is counted past the count
  foes.vitals.report(seat, vit(3, held - cost, held, 1), 1500);
  assert.equal(count(1500), 3);
  assert.doesNotMatch(foes.summary(seat), /magicka/);
  // the other order, the release told first: the same end
  const quick = caster([0, 0, 0], [shock], 'seat0002');
  foes.vitals.join(quick, { vt: true, signed: 1 }, 0);
  foes.vitals.report(quick, vit(1, held, held, 0), 0);
  foes.vitals.ledger(quick, 0).m.credit = 0;
  assert.equal(foes.spells.cast(quick, castOf(quick, shock, f, 1), 1200)?.refused, undefined);
  foes.vitals.report(quick, vit(2, held - cost, held, 0), 1250);
  foes.vitals.report(quick, vit(3, held - cost, held, 1), 1500);
  assert.equal(Math.floor(foes.vitals.ledger(quick, 1500).m.v), 3);
  assert.doesNotMatch(foes.summary(quick), /magicka/);
  // a cast the page cannot pay is still refused: nothing was spent before it
  const poor = caster([0, 0, 0], [shock], 'seat0003');
  foes.vitals.join(poor, { vt: true, signed: 1 }, 0);
  foes.vitals.report(poor, vit(1, 2, held, 0), 0);
  foes.vitals.ledger(poor, 0).m.credit = 0;
  assert.equal(foes.spells.cast(poor, castOf(poor, shock, f, 1), 1200)?.refused, 'no magicka');
});

test('both ends: the page\'s own engine spends as the hands begin and tells the release later; a cast made with less than twice its cost goes off, and the page ends at the server\'s count', { skip }, async () => {
  const { foes } = await room([[0, 0, 1.5]]);
  foes.vitals.enforce = true;
  // the hands' animation holds the release, as it does on a page: the spell leaves them when the test says
  let release = null;
  const rig = clientRig({ live: () => true, startCastAnim: (_sp, done) => ((release = done), true) });
  try {
    const seat = caster([0, 0, 0], [rig.touch]);
    const cost = calculateCastCost(rig.touch, seat.sheet, { online: true }).sp;
    const own = calculateCastCost(rig.touch, rig.player, { online: true }).sp;
    const held = Math.max(cost, own) + 3;
    assert.ok(held < 2 * Math.min(cost, own), 'a pool under twice the cost (guard)');
    Object.assign(rig.player, { magicka: held, maxMagicka: held });
    let clock = 0;
    // the page's real reports, read as the server reads them
    const vitals = createGsVitalsHost(rig.modes, { live: () => true, send: (fr) => (foes.vitals.report(seat, readGsVit(fr), clock), true), entity: rig.player, now: () => clock, timers: { setTimeout: () => 1, clearTimeout() {} }, castSeen: () => rig.host.seen });
    foes.vitals.join(seat, { vt: true, signed: 1 }, clock);
    vitals.welcome(true);
    vitals.pump(clock);
    foes.vitals.ledger(seat, clock).m.credit = 0;
    const count = () => Math.floor(foes.vitals.ledger(seat, clock).m.v);
    assert.equal(count(), held);
    // the cast begins: the page takes its cost at once, and the hands are still moving
    rig.magic.readySpell(rig.touch);
    assert.equal(rig.magic.castInput([0, 1.7, 0], unit([0, -0.8, 1.5])), true);
    const paid = held - rig.player.magicka;
    assert.ok(paid > 0 && typeof release === 'function' && rig.sent.length === 0, 'spent, and nothing told yet');
    // its next report says what is left, a moment before the release
    clock += 300;
    vitals.pump(clock);
    assert.equal(count(), held - paid, 'the server has heard the page\'s spend');
    // the release: the cast goes up, and the server takes it
    clock += 100;
    release();
    const cast = readGsCast(rig.sent.at(-1));
    assert.ok(cast, 'the cast went up at the release');
    const out = foes.spells.cast(seat, cast, clock);
    assert.equal(out?.refused, undefined, `not refused: ${JSON.stringify(out)}`);
    const word = seat.sent.find((fr) => fr.t === 'spell');
    assert.deepEqual([readGsSpell(word).c, readGsSpell(word).no], [cost, false]);
    assert.equal(rig.host.verdict(word), true);
    assert.equal(rig.player.magicka, held - cost, 'the page pays the server\'s cost, once');
    clock += 300;
    vitals.pump(clock);
    assert.equal(count(), held - cost, 'and the two agree');
    assert.doesNotMatch(foes.summary(seat), /magicka/, 'with nothing counted past the count');
    vitals.stop();
  } finally {
    rig.host.stop();
    setServedCasts(null);
  }
});

test('spells: a fall long before a cast is no payment of it, and what a page paid for a cast the server refused goes back on the count', { skip }, async () => {
  const { foes, used: [f], book } = await room([[1.5, 0, 0]]);
  foes.vitals.enforce = true;
  const shock = book.get(8);
  const seat = caster([0, 0, 0], [shock]);
  const cost = calculateCastCost(shock, seat.sheet, { online: true }).sp;
  const count = (at) => Math.floor(foes.vitals.ledger(seat, at).m.v);
  foes.vitals.join(seat, { vt: true, signed: 1 }, 0);
  foes.vitals.report(seat, vit(1, cost + 3, cost + 3, 0), 0);
  foes.vitals.ledger(seat, 0).m.credit = 0;
  // magicka drained by something else, long before: the cast that follows is judged against what is left
  foes.vitals.report(seat, vit(2, 3, cost + 3, 0), 1000);
  assert.equal(foes.spells.cast(seat, castOf(seat, shock, f, 1), 1000 + CAST_PREPAID_MS + 1)?.refused, 'no magicka');
  assert.equal(count(1000 + CAST_PREPAID_MS + 1), 3, 'and an old fall is given back to nobody');
  // a page that paid for a cast the server refuses for its rate takes the cost back, and so does the count
  const fast = caster([0, 0, 0], [shock], 'seat0002');
  foes.vitals.join(fast, { vt: true, signed: 1 }, 0);
  foes.vitals.report(fast, vit(1, 300, 300, 0), 0);
  foes.spells.seats.get(fast) ?? foes.spells.cast(fast, castOf(fast, shock, f, 1), 500);
  const bank = foes.spells.seats.get(fast).bank;
  bank.n = 0;
  bank.at = 5000;
  const before = Math.floor(foes.vitals.ledger(fast, 5000).m.v);
  foes.vitals.report(fast, vit(2, before - cost, 300, 1), 5000);
  assert.equal(foes.spells.cast(fast, castOf(fast, shock, f, 2), 5100)?.refused, 'too soon');
  assert.equal(Math.floor(foes.vitals.ledger(fast, 5100).m.v), before, 'the count stands where it stood before the page paid');
  foes.vitals.report(fast, vit(3, before, 300, 2), 5300);
  assert.doesNotMatch(foes.summary(fast), /magicka/, 'so the page taking its cost back is no rise');
});

test('spells: a report from before the page applied its last cast\'s word settles no magicka, and the one after settles it', { skip }, async () => {
  const { foes, used: [f], book } = await room([[1.5, 0, 0]]);
  const shock = book.get(8);
  const seat = caster([0, 0, 0], [shock]);
  const cost = calculateCastCost(shock, seat.sheet, { online: true }).sp;
  const count = () => Math.floor(foes.vitals.ledger(seat, 3000).m.v);
  foes.vitals.report(seat, vit(1, 300, 300, 0), 0);
  foes.spells.cast(seat, castOf(seat, shock, f, 1), 1000);
  assert.equal(count(), 300 - cost);
  // made before the word came: it still shows the page's own guess of the cost, and names no cast
  foes.vitals.report(seat, vit(2, 300 - 1, 300, 0), 2000);
  assert.equal(count(), 300 - cost, 'the count stands');
  assert.doesNotMatch(foes.summary(seat), /magicka/, 'and nothing is counted past it');
  // made after: the page laid the server's cost on, and the two agree
  foes.vitals.report(seat, vit(3, 300 - cost, 300, 1), 2500);
  assert.equal(count(), 300 - cost);
  assert.doesNotMatch(foes.summary(seat), /magicka/);
  // a page from before this law says no cast: its report is taken as it always was
  const old = caster([0, 0, 0], [shock], 'seat0003');
  foes.vitals.report(old, vit(1, 300, 300), 0);
  foes.spells.cast(old, castOf(old, shock, f, 1), 1000);
  foes.vitals.report(old, vit(2, 300, 300), 2000);
  assert.equal(Math.floor(foes.vitals.ledger(old, 2000).m.v), 300, 'the count takes its word, as before');
});

test('spells: a seat that joins a room again names no cast, and its first report settles its magicka against the count the room remembered', { skip }, async () => {
  const { foes, used: [f], book } = await room([[1.5, 0, 0]]);
  const shock = book.get(8);
  const seat = caster([0, 0, 0], [shock]);
  const cost = calculateCastCost(shock, seat.sheet, { online: true }).sp;
  const count = (at) => Math.floor(foes.vitals.ledger(seat, at).m.v);
  foes.vitals.join(seat, { vt: true, signed: 1 }, 0);
  foes.vitals.report(seat, vit(1, cost + 5, 300, 0), 0);
  // it casts until the count is nearly spent, and its page's reports name that cast
  foes.spells.cast(seat, castOf(seat, shock, f, 7), 1000);
  foes.vitals.report(seat, vit(2, 5, 300, 7), 1500);
  assert.equal(count(1500), 5);
  // it leaves, drinks its magicka back elsewhere, and comes in again: a new page session has applied no word here
  foes.vitals.join(seat, { vt: true, signed: 1 }, 2000);
  foes.vitals.report(seat, vit(1, 300, 300, 0), 2100);
  assert.ok(count(2100) >= cost, 'the report is read, not skipped for a cast of the last visit');
  const out = foes.spells.cast(seat, castOf(seat, shock, f, 1), 4000);
  assert.notEqual(out?.refused, 'no magicka', 'so its first cast is not refused for a count that was never settled');
});

test('client: the server\'s cost is the one the player pays, a refused cast is given back and said, and the reports name the last word applied', async () => {
  const rig = clientRig({ live: () => true });
  try {
    const sentVit = [];
    const vitals = createGsVitalsHost(rig.modes, { live: () => true, send: (f) => sentVit.push(f) > 0, entity: rig.player, now: () => 0, timers: { setTimeout: () => 1, clearTimeout() {} }, castSeen: () => rig.host.seen });
    vitals.welcome(true);
    vitals.pump(0);
    assert.equal(sentVit.at(-1).cv, 0, 'no word applied yet');
    // a release: the page spends its own cost, and the cast goes up numbered
    rig.magic.readySpell(rig.touch);
    assert.equal(rig.magic.castInput([0, 1.7, 0], unit([0, -0.8, 1.5])), true);
    const cast = readGsCast(rig.sent.at(-1));
    const paid = 200 - rig.player.magicka;
    assert.ok(paid > 0 && cast.n === 1, 'spent here, and sent (guard)');
    // the server took three more than the page did: the player pays the server's cost
    assert.equal(rig.host.verdict({ t: 'spell', n: cast.n, c: paid + 3, m: 200 - paid - 3 }), true);
    assert.equal(rig.player.magicka, 200 - paid - 3);
    assert.equal(rig.host.seen, 1);
    vitals.pump(10_000);
    assert.deepEqual([sentVit.at(-1).cv, sentVit.at(-1).m], [1, 200 - paid - 3], 'the next report names the word, with the server\'s count');
    // the same word again changes nothing
    rig.host.verdict({ t: 'spell', n: cast.n, c: paid + 3, m: 0 });
    assert.equal(rig.player.magicka, 200 - paid - 3);
    // a cast the server refused: what the page spent comes back, and the player is told
    const before = rig.player.magicka;
    rig.magic.readySpell(rig.touch);
    rig.magic.castInput([0, 1.7, 0], unit([0, -0.8, 1.5]));
    const second = readGsCast(rig.sent.at(-1));
    assert.ok(rig.player.magicka < before, 'spent here (guard)');
    midScreenText.text = '';
    rig.host.verdict({ t: 'spell', n: second.n, c: 0, m: before, no: 1 });
    assert.deepEqual([rig.player.magicka, midScreenText.text, rig.host.seen], [before, SPELL_REFUSED_TEXT, second.n]);
    // a word that is no word is dropped
    assert.equal(rig.host.verdict({ t: 'spell', n: -1, c: 0 }), false);
    // a new welcome starts afresh
    rig.host.welcome();
    assert.equal(rig.host.seen, 0);
  } finally {
    rig.host.stop();
    setServedCasts(null);
  }
});

test('client: a spell\'s verdict shows the server\'s number on the foe it names, and a landing that took nothing shows none', () => {
  _resetServedSwings();
  const shown = [];
  setPlayerAttackHook((r) => shown.push([r.hit, r.damage, r.target]));
  try {
    const foe = { ai: { feet: [0, 0, 0], height: 1.8 }, entity: { health: 30 }, mobileType: 0, _surI: 4 };
    const foes = [null, null, null, null, foe];
    assert.equal(landServedBlow(readGsBlow({ t: 'blow', i: 4, d: 12.4, sp: 3 }), foes, 0, 5), true);
    assert.deepEqual(shown, [[true, 12, foe.entity]], 'the server\'s damage, as the number this player\'s own spell shows');
    assert.equal(landServedBlow(readGsBlow({ t: 'blow', i: 4, d: 0, sp: 3 }), foes, 0, 5), true);
    assert.equal(shown.length, 1, 'a save made shows no number');
    assert.equal(landServedBlow(readGsBlow({ t: 'blow', i: 9, d: 5, sp: 3 }), foes, 0, 5), false, 'no such foe here');
  } finally {
    setPlayerAttackHook(null);
    _resetServedSwings();
  }
});
