// A revenant's sheet as one rule (src/systems/revenant/revenantSheet.js). The page stands a revenant from its
// record (revenant.js applyRevenant) and the game server stands its copy from the terms the page's ask names; both
// call the leaf, so the two bodies carry the same numbers. These pins hold the two stands equal over a table of
// records, the ask's terms through the wire and back, and the last stand's shared share.
import '../../modsOff.js';
import { test, beforeEach } from 'node:test';
import assert from 'node:assert/strict';

const _store = new Map();
globalThis.localStorage = {
  getItem: (k) => (_store.has(k) ? _store.get(k) : null), setItem: (k, v) => { _store.set(k, String(v)); },
  removeItem: (k) => { _store.delete(k); }, clear: () => _store.clear(), key: (i) => [..._store.keys()][i] ?? null, get length() { return _store.size; },
};

const N = await import('../../../src/systems/revenant/revenant.js');
const F = await import('../../../src/systems/revenant/revenantFeud.js');
const U = await import('../../../src/systems/revenant/revenantUnquiet.js');
const SH = await import('../../../src/systems/revenant/revenantSheet.js');
const { readGsStand, readGsRevenant, readGsFate, GS_REV_RANK_MAX, GS_REV_WRATH_MAX, GS_REV_KEPT_MAX, GS_REV_WEAK_MAX, GS_REV_WOUNDS_MASK, GS_REV_ID_MAX } = await import('../../../src/net/gsWire.js');
const { setPref, _resetForTests } = await import('../../../src/systems/uiPrefs.js');
const { setWorldMinutes } = await import('../../../src/systems/worldTick.js');
const { blowTakenScale } = await import('../../../src/systems/blowTaken.js');
const { MOBILE_TYPES: M } = await import('../../../src/characters/mobile/mobileTypes.js');

const NOON = 12 * 60;
const TWO_AM = 1440 + 120;
beforeEach(() => {
  _resetForTests(); setPref('lootRarity', true); N._resetRevenantForTests(); _store.clear(); setWorldMinutes(NOON);
});

/** A freshly built foe's sheet, an elite's scale already on it. */
const fresh = () => ({ level: 10, maxHealth: 100, health: 100, healthMult: 2, damageScale: 1.25, stats: { speed: 50 }, items: [] });
/** A record as the page keeps one, with only what a stand reads. */
const record = (more = {}) => ({ id: 'rv-a', mobileType: M.SkeletalWarrior, given: 'Grushnak', rank: 1, wrath: 0, wounds: [], learned: [], weak: 'blunt', dread: false, personality: 'brutal', dueAt: 0, trail: 0, returns: 0, fights: 0, history: [], ...more });
/** What of a body a blow, a bar or the wire reads. A mask keeps no order, and none of these numbers reads one. */
const sheetOf = (e) => ({ max: e.maxHealth, health: e.health, mult: e.healthMult, blows: e.damageScale, speed: e.stats.speed, over: e.revenant.blows, edge: e.revenant.edge, rank: e.revenant.rank, weak: e.revenant.weak, dread: e.revenant.dread, stood: { ...e.revStood, wounds: [...e.revStood.wounds].sort(), learned: [...e.revStood.learned].sort() } });

test('revenant sheet: the server’s stand from an ask’s terms is the page’s stand from its record, for every rank, wrath, wound, lesson and the Dread, by day and by night', () => {
  const table = [];
  for (let rank = 1; rank <= 5; rank++) {
    table.push({ rank });
    table.push({ rank, wrath: 3, wounds: ['bled', 'maimed', 'lamed'] });
    table.push({ rank, wrath: 1, wounds: ['burned', 'cracked'], learned: ['relentless', 'nightStalker', 'mailed'].slice(0, Math.min(rank, 3)), weak: 'fire' });
  }
  table.push({ rank: 5, dread: true, wrath: 2, wounds: ['bled'], learned: ['nightStalker', 'steadfast', 'fireproof'], weak: 'daylight' });
  let n = 0;
  for (const minute of [NOON, TWO_AM]) {
    setWorldMinutes(minute);
    const night = minute === TWO_AM;
    for (const row of table) {
      const r = record({ ...row, id: `rv-${n++}` });
      // the ask is read off the page's body, through the wire's reader, into the server's terms
      const page = fresh();
      const before = { ...r, wounds: [...r.wounds], learned: [...r.learned] };
      assert.equal(N.applyRevenant(page, r, { now: 5000 }), true);
      const ask = readGsStand({ t: 'stand', n: 1, m: M.SkeletalWarrior, p: [0, 0, 0], ld: 1, ...SH.revenantAsk(page) });
      assert.ok(ask?.revenant, JSON.stringify(row));
      const server = fresh();
      SH.standRevenant(server, { ...SH.askTerms(ask.revenant, M.SkeletalWarrior), night });
      assert.deepEqual(sheetOf(server), sheetOf(page), `${JSON.stringify(row)} at ${minute}`);
      assert.deepEqual({ ...page.revStood }, { id: before.id, rank: before.rank, wrath: before.wrath, wounds: before.wounds, learned: before.learned, weak: before.weak, dread: before.dread });
      assert.equal(r.wrath, 0, 'facing it clears its wrath on its record, and the body keeps what it stood with');
    }
  }
  // the numbers themselves, once: rank 3 with two wraths, bled, by night as a Night-stalker
  setWorldMinutes(TWO_AM);
  const e = fresh();
  SH.standRevenant(e, { ...SH.standTerms({ id: 'x', rank: 3, wrath: 2, wounds: ['bled'], learned: ['nightStalker'], weak: 'blunt' }), night: true });
  const health = Math.round(Math.round(Math.round(100 * (1 + SH.REVENANT_HEALTH_PER_RANK * 3)) * (1 + F.FESTER.HEALTH * 2)) * 0.9);
  assert.deepEqual([e.maxHealth, e.health], [health, health]);
  assert.ok(Math.abs(e.damageScale - 1.25 * (1 + SH.REVENANT_DAMAGE_PER_RANK * 3) * (1 + F.FESTER.BLOWS * 2) * F.ADAPT.NIGHT_BLOWS) < 1e-9);
  assert.ok(Math.abs(e.revenant.blows - e.damageScale / 1.25) < 1e-9, 'its stand’s blows over what it stood on');
  const day = fresh();
  SH.standRevenant(day, { ...SH.standTerms({ id: 'x', rank: 3, learned: ['nightStalker'] }), night: false });
  assert.ok(Math.abs(day.damageScale - 1.25 * (1 + SH.REVENANT_DAMAGE_PER_RANK * 3)) < 1e-9, 'no night, no night’s blows');
  // found on its trail, the page's stand is hurt: the server's terms carry no trail
  const warm = fresh();
  SH.wearRevenant(Object.assign(warm, { revenant: SH.sheetStamp(SH.standTerms({ id: 'w', rank: 1 })) }), SH.standTerms({ id: 'w', rank: 1 }), { warm: true });
  assert.deepEqual([warm.maxHealth, warm.health], [140, Math.round(140 * U.HUNT.HEALTH)]);
});

test('revenant sheet: a body stood as a revenant is told from one that only took the name, and each is named in an ask by what it wears', () => {
  const r = record({ rank: 2, learned: ['mailed'] });
  const stood = fresh();
  N.applyRevenant(stood, r);
  assert.equal(SH.stoodRevenant(stood), true);
  // a deed in this stand stamps the body again: it is still the body that was stood
  stood.revenant = { ...stood.revenant, rank: 3, learned: ['mailed', 'braced'] };
  assert.equal(SH.stoodRevenant(stood), true);
  assert.equal(SH.revenantAsk(stood).rv.rk, 2, 'and its ask says what it stood with');
  // a killer that takes the name as it stands was never stood as one; nor was a puppet, nor another record's body
  for (const body of [{ revenant: { id: 'rv-a', rank: 1 } }, { revenant: { id: null, name: 'x' }, revStood: SH.standTerms({ id: '' }) }, { revenant: { id: 'other' }, revStood: SH.standTerms({ id: 'rv-a' }) }, {}, null]) {
    assert.equal(SH.stoodRevenant(body), false, JSON.stringify(body));
  }
  // one that took the name says so, with its stamp's rank, lessons and weakness alone; a body with no name says nothing
  const named = { revenant: { id: 'rv-a', rank: 2, learned: ['mailed'], weak: 'fire', dread: true }, wrath: 3 };
  assert.deepEqual([SH.namedRevenant(named), SH.namedRevenant(stood), SH.revenantAsk(named)], [true, false, { rv: { id: 'rv-a', rk: 2, ad: F.adaptMask(['mailed']), wq: F.weakIndex('fire'), nm: 1 } }]);
  assert.deepEqual(SH.revenantAsk({ revenant: { id: 'other' }, revStood: SH.standTerms({ id: 'rv-a' }) }), { rv: { id: 'other', rk: 1, nm: 1 } });
  for (const body of [{ revenant: { id: null, name: 'x' }, revStood: SH.standTerms({ id: '' }) }, { revenant: { id: '' } }, { revenant: { id: 7 } }, {}, null]) {
    assert.deepEqual([SH.namedRevenant(body), SH.revenantAsk(body)], [false, {}], JSON.stringify(body));
  }
  // the ask says only what the body stood with
  assert.deepEqual(SH.revenantAsk(Object.assign(fresh(), { revenant: { id: 'p' }, revStood: SH.standTerms({ id: 'p', rank: 1, weak: 'nothing' }) })), { rv: { id: 'p', rk: 1 } });
  const all = SH.standTerms({ id: 'q', rank: 5, wrath: 3, wounds: ['bled', 'hexed'], learned: ['mailed', 'nightStalker'], weak: 'daylight', dread: true });
  assert.deepEqual(SH.revenantAsk({ revenant: { id: 'q' }, revStood: all }), { rv: { id: 'q', rk: 5, wr: 3, wd: SH.woundMask(['bled', 'hexed']), ad: F.adaptMask(['mailed', 'nightStalker']), wq: F.weakIndex('daylight'), dr: 1 } });
  assert.deepEqual([SH.woundMask(['bled', 'hexed']), SH.maskWounds(0b100000001), SH.maskWounds(0), SH.woundMask(['nonsense'])], [0b100000001, ['bled', 'hexed'], [], 0]);
});

test('revenant sheet: the terms are held to their bounds wherever they are read: the record’s own, the wire’s, and the server’s', () => {
  // the leaf's own reading of a record or an ask
  assert.deepEqual({ ...SH.standTerms({ id: 7, rank: 9, wrath: 8, wounds: ['bled', 'bled', 'x'], learned: ['mailed', 'x', 'braced', 'patient', 'watchful'], dread: true }) }, { id: '', rank: 5, wrath: 3, wounds: ['bled'], learned: ['braced', 'patient', 'watchful'], weak: null, dread: true });
  assert.deepEqual({ ...SH.standTerms({ id: 'a', rank: 0, wrath: -2, learned: ['mailed', 'braced'], dread: true }) }, { id: 'a', rank: 1, wrath: 0, wounds: [], learned: ['braced'], weak: null, dread: false }, 'a lesson a rank, and the Dread at the highest rank alone');
  assert.equal(SH.REVENANT_RANK_MOST, N.REVENANT_MAX_RANK);
  assert.deepEqual([GS_REV_RANK_MAX, GS_REV_WRATH_MAX, GS_REV_KEPT_MAX, GS_REV_WEAK_MAX, GS_REV_WOUNDS_MASK], [SH.REVENANT_RANK_MOST, F.WRATH_MAX, F.ADAPT_MAX, F.WEAKNESSES.length - 1, (1 << Object.keys(U.WOUNDS).length) - 1]);
  assert.equal(U.WOUND.MAX, GS_REV_KEPT_MAX);
  // the wire
  const frame = { t: 'stand', n: 1, m: 0, p: [0, 0, 0], ld: 1 };
  const read = (rv, more = {}) => readGsStand({ ...frame, ...more, rv });
  assert.equal('revenant' in readGsStand(frame), false, 'an ask that names none');
  assert.equal(readGsRevenant(frame), undefined);
  assert.deepEqual(read({ id: 'a', rk: 1 }).revenant, { id: 'a', rank: 1, wrath: 0, wounds: 0, lessons: 0, weak: -1, dread: false });
  assert.deepEqual(read({ id: 'a', rk: 5, wr: 3, wd: 0b111, ad: 0b1011, wq: 13, dr: 1 }).revenant, { id: 'a', rank: 5, wrath: 3, wounds: 7, lessons: 11, weak: 13, dread: true });
  assert.deepEqual([read({ id: 'a', rk: 2 }, { z: 1, bt: 3 }).elite, read({ id: 'a', rk: 2 }, { cp: 4 }).champion, read({ id: 'a', rk: 2 }, { q: 1 }).quest], [true, 4, true], 'beside an elite’s mark, a champion’s or a quest’s');
  assert.equal(read({ id: 'x'.repeat(GS_REV_ID_MAX), rk: 1 }).revenant.id.length, GS_REV_ID_MAX);
  const bad = [1, 'a', [], { rk: 1 }, { id: '', rk: 1 }, { id: 7, rk: 1 }, { id: 'x'.repeat(GS_REV_ID_MAX + 1), rk: 1 }, { id: 'a\nb', rk: 1 }, { id: 'a' }, { id: 'a', rk: 0 }, { id: 'a', rk: 6 }, { id: 'a', rk: 1.5 },
    { id: 'a', rk: 3, wr: 0 }, { id: 'a', rk: 3, wr: 4 }, { id: 'a', rk: 3, wd: 0 }, { id: 'a', rk: 3, wd: 0b1111 }, { id: 'a', rk: 3, wd: GS_REV_WOUNDS_MASK + 1 }, { id: 'a', rk: 1, ad: 0b11 }, { id: 'a', rk: 5, ad: 0b1111 },
    { id: 'a', rk: 3, ad: 0 }, { id: 'a', rk: 3, ad: 0x10000 }, { id: 'a', rk: 3, wq: 14 }, { id: 'a', rk: 3, wq: -1 }, { id: 'a', rk: 4, dr: 1 }, { id: 'a', rk: 5, dr: 2 }];
  for (const rv of bad) assert.equal(read(rv), null, JSON.stringify(rv));
  assert.equal(read({ id: 'a', rk: 2 }, { z: 1, rl: 1 }), null, 'never a raid’s leader');
  assert.equal(read({ id: 'a', rk: 2 }, { sb: 1, hp: 40 }), null, 'never a mini boss');
  // the fate's word
  assert.deepEqual([readGsFate({ i: 3, k: 1, rk: 4 }), readGsFate({ i: 3, k: 2 }), readGsFate({ i: 3, k: 1 })], [{ i: 3, k: 1, rank: 4 }, { i: 3, k: 2 }, { i: 3, k: 1 }]);
  for (const f of [null, { k: 1 }, { i: 0, k: 1 }, { i: 3 }, { i: 3, k: 3 }, { i: 3, k: 0 }, { i: 3, k: 1, rk: 0 }, { i: 3, k: 1, rk: 6 }, { i: 3, k: 1, rk: 2.5 }]) assert.equal(readGsFate(f), null, JSON.stringify(f));
  // the server's terms: a weakness its kind cannot have is drawn again from its id, as its record draws one
  const pool = F.weaknessPool(M.Orc).map(([w]) => w);
  const fits = pool[0];
  const never = F.WEAKNESSES.find((w) => !pool.includes(w));
  assert.equal(SH.askTerms({ id: 'a', rank: 2, weak: F.weakIndex(fits) }, M.Orc).weak, fits);
  assert.equal(SH.askTerms({ id: 'a', rank: 2, weak: F.weakIndex(never) }, M.Orc).weak, F.drawWeakness('a', M.Orc));
  assert.equal(SH.askTerms({ id: 'a', rank: 2, weak: -1 }, M.Orc).weak, F.drawWeakness('a', M.Orc));
  assert.deepEqual([pool.includes('blunt'), SH.askTerms({ id: 'a', rank: 2, weak: F.weakIndex('blunt') }, M.Orc).weak], [false, 'blunt'], 'the draw’s own answer for a kind left with none');
  assert.deepEqual({ ...SH.askTerms({ id: 'a', rank: 2, wrath: 2, wounds: 0b101, lessons: 0b111, weak: F.weakIndex(fits), dread: true }, M.Orc) }, { id: 'a', rank: 2, wrath: 2, wounds: ['bled', 'maimed'], learned: ['braced', 'hewnHard'], weak: fits, dread: false });
});

test('revenant sheet: a last stand’s share and count are one rule: none under rank 3, one from it, the Dread’s two with its second its own', () => {
  assert.deepEqual([1, 2, 3, 4, 5].map((rank) => SH.standsMost(rank)), [0, 0, 1, 1, 1]);
  assert.deepEqual([SH.standsMost(5, true), SH.standsMost(2, true)], [U.DREAD.STANDS, 0]);
  assert.deepEqual([3, 4, 5].map((rank) => SH.standShare(rank)), [0.3, 0.35, 0.4]);
  assert.deepEqual([SH.standShare(5, 1, true), SH.standShare(5, 2, true), SH.standShare(5, 2, false)], [0.4, U.DREAD.SECOND_STAND, 0.4]);
  assert.deepEqual([SH.standHealth(200, 3), SH.standHealth(200, 5, 2, true), SH.standHealth(1, 3), SH.standHealth(0, 3)], [60, 50, 1, 1]);
  // a class foe stood as a revenant is built its rank's levels higher; a monster at its kind's own
  assert.deepEqual([SH.revenantLevel(10, 3), SH.revenantLevel(0, 0)], [10 + 3 * SH.REVENANT_LEVEL_PER_RANK, 1]);
  assert.deepEqual([SH.builtLevel(M.Mage, 10, { rank: 2 }), SH.builtLevel(M.Orc, 10, { rank: 2 }), SH.builtLevel(M.Mage, 10, null), SH.builtLevel(M.Mage, 10, { rank: 2, named: true })], [16, 10, 10, 10]);
  assert.equal(N.revenantSpawnOptions(record({ mobileType: M.Mage, rank: 2 }), 10).level, SH.builtLevel(M.Mage, 10, { rank: 2 }), 'as the page stands it');
});

test('revenant sheet: what a standing revenant takes from a blow reads the sky it is handed, and tells a weak blow by its class and its metal', () => {
  const body = (learned, weak) => ({ revenant: SH.sheetStamp(SH.standTerms({ id: 'b', rank: 3, learned, weak })) });
  const saber = { templateIndex: 120, material: 0 };
  const player = { isPlayer: true };
  let day = false;
  SH.serveRevenantRules({ isDay: () => day });
  assert.equal(blowTakenScale(player, body([], 'blade'), saber, { kind: 'melee' }), F.WEAK.STRUCK);
  assert.equal(blowTakenScale(player, body([], 'silver'), { ...saber, material: 2 }, { kind: 'melee' }), F.WEAK.STRUCK);
  assert.equal(blowTakenScale(player, body(['mailed'], 'blunt'), saber, { kind: 'melee' }), F.ADAPT.TAKEN.mailed[1]);
  assert.equal(blowTakenScale(player, body(['mailed'], 'blunt'), saber, { kind: 'spell' }), 1, 'a spell is no blade');
  assert.equal(blowTakenScale(player, body([], 'daylight'), saber, { kind: 'melee' }), 1, 'by night');
  day = true;
  assert.equal(blowTakenScale(player, body([], 'daylight'), saber, { kind: 'spell' }), F.WEAK.DAYLIGHT, 'by day, on a spell too');
  assert.equal(blowTakenScale(player, {}, saber, { kind: 'melee' }), 1, 'and nothing of any other body');
  assert.equal(blowTakenScale(player, body([], 'fire'), saber, { kind: 'melee' }), 1, 'an element’s weakness is the saving throw’s');
});

test('revenant sheet: a body that took the name wears the name’s stamp alone, as the page’s deed stamps it: its lessons and weakness, on its kind’s own health and blows', () => {
  const r = record({ rank: 2, learned: ['mailed'], weak: 'fire' });
  const page = fresh();
  page.revenant = { id: r.id, rank: 2, learned: ['mailed'], weak: 'fire', edge: F.adaptEdge(['mailed'], 'fire'), dread: false };
  const server = SH.stampRevenant(fresh(), SH.askTerms({ id: r.id, rank: 2, lessons: F.adaptMask(['mailed']), weak: F.weakIndex('fire') }, r.mobileType));
  assert.deepEqual([server.maxHealth, server.health, server.healthMult, server.damageScale, server.revStood ?? null], [100, 100, 2, 1.25, null]);
  assert.deepEqual([server.revenant.edge, server.revenant.learned, server.revenant.weak, SH.namedRevenant(server)], [page.revenant.edge, ['mailed'], 'fire', true]);
  assert.equal(server._mods?.resist?.fire, F.WEAK.RESIST, 'its weakness folded into its resists at once');
  const peer = { isPlayer: true, peer: true };
  assert.equal(blowTakenScale(peer, server, { templateIndex: 120, material: 0 }, { kind: 'melee' }), blowTakenScale(peer, page, { templateIndex: 120, material: 0 }, { kind: 'melee' }));
});
