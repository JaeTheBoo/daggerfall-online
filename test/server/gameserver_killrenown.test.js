// A kill's Renown as the game server tells it (game-server/src/seatEvents.js tellKill, tellAssists, partyOfKill): the
// killer's kill names the partymates who fought the foe with it, every other seat that struck the foe lately is told
// the kill for its Renown alone, as each page pays its own player who fought a foe that fell, and the feed and the
// home's law carry both (game-server/src/homeFeed.js, src/net/realm/ownedFields.js, killRenown.js).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { openSeatEvents, tellKill, tellAssists, partyOfKill, killBeside, markOf, KILL_BESIDE_M } from '../../game-server/src/seatEvents.js';
import { LED_TOLD_M } from '../../game-server/src/restEncounters.js';
import { createHomeFeed } from '../../game-server/src/homeFeed.js';
import { stockSheet } from '../../game-server/src/character.js';
import { noteFighter, PARTY_FIGHT_WINDOW_MS } from '../../src/systems/party/partyScale.js';
import { RENOWN_ASSIST_MS } from '../../src/net/renownTracker.js';
import { RENOWN_PARTY_COUNT_MAX } from '../../src/net/renown.js';
import { ownEventValid, applyOwn, ownOf } from '../../src/net/realm/ownedFields.js';
import { killRenownOk, killRenownOf, killPartiesOk, killShareSaid, killSharesOk } from '../../src/net/realm/killRenown.js';
import { openGsEvs, GS_EV_SIG_HEADER } from '../../src/net/gsEvLaw.js';

const NONCE = '0123456789abcdef';
const ciOf = (/** @type {string} */ c) => `r${c.repeat(20)}`;

/** A seat of a realm character on its record, whose events land in `got`. */
function seated(/** @type {string} */ account, /** @type {string} */ c, /** @type {any[]} */ got) {
  const seat = /** @type {any} */ ({ account, name: account, ci: ciOf(c), sheet: stockSheet(), sheetFrom: 'record', nonce: NONCE });
  openSeatEvents(seat, (ev) => got.push(ev));
  return seat;
}

test('the window a seat\'s blow pays a kill in is the page\'s own', () => {
  assert.equal(PARTY_FIGHT_WINDOW_MS, RENOWN_ASSIST_MS);
});

test('a kill names the partymates who fought the foe, and each other seat that struck it lately is told it for its Renown alone (mutants: no party; a stranger counted as kin; no assist told; the killer told twice; an old blow paid)', () => {
  const got = /** @type {any[]} */ ([]);
  const [ann, bob, cid, dee, eve] = [['acct-ann', 'a'], ['acct-bob', 'b'], ['acct-cid', 'c'], ['acct-dee', 'd'], ['acct-eve', 'e']].map(([a, c]) => seated(a, c, got));
  ann.events.kin = new Set(['acct-bob', 'acct-eve']);
  bob.events.kin = new Set(['acct-ann']);
  const f = { t: 7, entity: { level: 12 } };
  const now = 100_000;
  noteFighter(f, 'acct-bob', now - 10_000);
  noteFighter(f, 'acct-cid', now - 20_000);
  noteFighter(f, 'acct-dee', now - RENOWN_ASSIST_MS - 1);
  noteFighter(f, 'acct-ann', now);
  // Eve shares Ann's party but struck no blow: she pads nothing and is told nothing
  assert.equal(partyOfKill(ann, f, now), 2);
  assert.equal(partyOfKill(cid, f, now), 1, 'no party');
  tellKill(ann, f, false, now);
  tellAssists([ann, bob, cid, dee, eve].map((seat) => ({ seat })), ann, f, now);
  assert.deepEqual(got, [
    { ci: ann.ci, k: 'kill', t: 7, l: 12, p: 2 },
    { ci: bob.ci, k: 'kill', t: 7, l: 12, as: 1, p: 2 },
    { ci: cid.ci, k: 'kill', t: 7, l: 12, as: 1 },
  ]);
  assert.ok(got.every(ownEventValid), 'each one the home applies');
  assert.deepEqual(got.map(killRenownOf), [{ l: 12, p: 2, g: -1, s: 1000 }, { l: 12, p: 2, g: -1, s: 1000 }, { l: 12, p: 1, g: -1, s: 1000 }]);
});

test('a foe of a grown pack tells its share of the Renown in thousandths, to its killer and to each other seat that fought it, and a whole one tells none', () => {
  const got = /** @type {any[]} */ ([]);
  const ann = seated('acct-ann', 'a', got), cid = seated('acct-cid', 'c', got);
  const now = 100_000;
  const fell = (/** @type {number | undefined} */ packPay) => {
    const f = { t: 7, entity: { level: 12, packPay } };
    noteFighter(f, 'acct-ann', now);
    noteFighter(f, 'acct-cid', now);
    got.length = 0;
    tellKill(ann, f, false, now);
    tellAssists([{ seat: ann }, { seat: cid }], ann, f, now);
    return got.map((ev) => [ev.ps, ownEventValid(ev), killRenownOf(ev)?.s]);
  };
  assert.deepEqual(fell(0.75), [[750, true, 750], [750, true, 750]]);
  assert.deepEqual(fell(5 / 6), [[833, true, 833], [833, true, 833]]);
  assert.deepEqual(fell(undefined), [[undefined, true, 1000], [undefined, true, 1000]]);
  assert.deepEqual([killShareSaid(1), killShareSaid(0.00001)], [{}, { ps: 1 }]);
  const kill = { ci: ann.ci, k: 'kill', t: 7, l: 12 };
  for (const ps of [0, 1000, 750.5, -1, '750', null]) assert.equal(ownEventValid({ ...kill, ps }), false, `a share of ${ps}`);
  assert.ok(killSharesOk(undefined, 2) && killSharesOk([1000, 750], 2));
  for (const s of [[750], [750, 0], [750, 1001], [750, 1.5], 750, null]) assert.equal(killSharesOk(s, 2), false, JSON.stringify(s));
});

test('a party past its most pays for its most, and a foe no seat struck tells nobody', () => {
  const got = /** @type {any[]} */ ([]);
  const seats = Array.from({ length: 12 }, (_, i) => seated(`acct-${i}`, String.fromCharCode(97 + i), got));
  const f = { t: 1, entity: { level: 3 } };
  for (const s of seats) {
    s.events.kin = new Set(seats.filter((o) => o !== s).map((o) => o.account));
    noteFighter(f, s.account, 5000);
  }
  assert.equal(partyOfKill(seats[0], f, 5000), RENOWN_PARTY_COUNT_MAX);
  tellAssists([], null, { t: 1, entity: { level: 3 } }, 5000);
  tellAssists(seats.map((seat) => ({ seat })), null, f, 5000);
  assert.equal(got.length, 12, 'a foe no blow felled pays everyone who fought it');
  assert.ok(got.every((ev) => ev.as === 1 && ev.p === RENOWN_PARTY_COUNT_MAX && ownEventValid(ev)));
});

test('the home\'s law: a party is 2 up to its most, an assist carries no world event\'s tag, and an assist is no kill of the character\'s (mutants: any party taken; an assist counted a kill)', () => {
  const ci = ciOf('a');
  for (const [ev, ok] of /** @type {[any, boolean][]} */ ([
    [{ ci, k: 'kill', t: 1, l: 2 }, true],
    [{ ci, k: 'kill', t: 1, l: 2, p: 2 }, true],
    [{ ci, k: 'kill', t: 1, l: 2, p: RENOWN_PARTY_COUNT_MAX }, true],
    [{ ci, k: 'kill', t: 1, l: 2, p: 1 }, false],
    [{ ci, k: 'kill', t: 1, l: 2, p: RENOWN_PARTY_COUNT_MAX + 1 }, false],
    [{ ci, k: 'kill', t: 1, l: 2, p: 2.5 }, false],
    [{ ci, k: 'kill', t: 1, l: 2, as: 1 }, true],
    [{ ci, k: 'kill', t: 1, l: 2, as: 2 }, false],
    [{ ci, k: 'kill', t: 1, l: 2, as: 1, nb: 1 }, false],
  ])) {
    assert.equal(killRenownOk(ev), ok, JSON.stringify(ev));
    assert.equal(ownEventValid(ev), ok, JSON.stringify(ev));
  }
  assert.deepEqual([killPartiesOk(undefined, 2), killPartiesOk([1, 8], 2), killPartiesOk([1], 2), killPartiesOk([0, 1], 2), killPartiesOk([1, 9], 2)], [true, true, false, false, false]);
  const own = ownOf({});
  applyOwn(own, { ci, k: 'kill', t: 1, l: 2, p: 2 });
  applyOwn(own, { ci, k: 'kill', t: 1, l: 2, as: 1 });
  assert.equal(own.seen.kills, 1);
});

test('the feed carries a kill\'s party and an assist to the home (mutants: the party dropped; the assist dropped)', async (t) => {
  const kp = await globalThis.crypto.subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  const batches = /** @type {any[]} */ ([]);
  const fetch = async (/** @type {string} */ _url, /** @type {any} */ init) => {
    const opened = await openGsEvs(init.body, init.headers[GS_EV_SIG_HEADER], kp.publicKey, { subtle: globalThis.crypto.subtle, nowMs: Date.now(), audience: 'beta' });
    assert.ok(opened.ok, opened.error);
    batches.push(opened.batch);
    return new Response(JSON.stringify({ ok: true, homes: 1, applied: opened.batch.evs.length, unheld: 0, bad: 0 }), { status: 200 });
  };
  const feed = createHomeFeed({ url: 'http://relay', key: kp.privateKey, audience: 'beta', fetch, log: () => {}, waitMs: 5, reportMs: 0, retryMs: 5 });
  t.after(() => feed.close(10));
  const ci = ciOf('a');
  feed.push({ ci, k: 'kill', t: 7, l: 3, p: 3 });
  feed.push({ ci, k: 'kill', t: 7, l: 3, as: 1, p: 2 });
  await feed.flush();
  assert.deepEqual(batches[0].evs, [
    { s: 1, ci, k: 'kill', t: 7, l: 3, p: 3 },
    { s: 2, ci, k: 'kill', t: 7, l: 3, as: 1, p: 2 },
  ]);
});

test('a mate of the killer who stood in the fight and struck none of it is told the kill beside it, for its bounty and its own mark alone; a seat in no party, of one side\'s word, far off or struck is not (mutants: the reach not asked; one side\'s kin enough; a striker told beside too; another\'s mark paid)', () => {
  assert.equal(KILL_BESIDE_M, LED_TOLD_M, "the reach a cell tells a seat another's foe");
  const got = /** @type {any[]} */ ([]);
  const [ann, bob, cid, dee, eve, fay, gus] = ['a', 'b', 'c', 'd', 'e', 'f', 'g'].map((c) => seated(`acct-${c}`, c, got));
  // Ann, Bob, Dee and Fay are a party; Eve only on Ann's side's word, Gus only on his own; Cid in none
  for (const s of [ann, bob, dee, fay]) s.events.kin = new Set([ann, bob, dee, fay].filter((o) => o !== s).map((o) => o.account));
  ann.events.kin.add('acct-e');
  eve.events.kin = new Set();
  gus.events.kin = new Set(['acct-a']);
  const f = { t: 7, entity: { level: 12 }, ai: { feet: [100, 5, 100] }, hunt: 1, asker: 'acct-b' };
  const now = 100_000;
  noteFighter(f, 'acct-d', now - 1000);
  noteFighter(f, 'acct-a', now);
  const bodies = [[ann, [100, 5, 100]], [bob, [100 + KILL_BESIDE_M * 0.6, 0, 100 + KILL_BESIDE_M * 0.79]], [cid, [101, 5, 101]], [dee, [99, 5, 99]], [eve, [101, 5, 99]], [fay, [100 + KILL_BESIDE_M * 0.8, 0, 100 + KILL_BESIDE_M * 0.61]], [gus, [99, 5, 101]]];
  tellKill(ann, f, false, now);
  tellAssists(bodies.map(([seat, feet]) => ({ seat, feet })), ann, f, now);
  assert.deepEqual(got, [
    { ci: ann.ci, k: 'kill', t: 7, l: 12, p: 2 },
    { ci: bob.ci, k: 'beside', t: 7, l: 12, hm: 1 },
    { ci: dee.ci, k: 'kill', t: 7, l: 12, as: 1, p: 2 },
  ]);
  assert.ok(got.every(ownEventValid));
  assert.equal(killBeside(bob, [100, 0, 100], null, f), false, 'a foe no blow felled is no mate\'s');
  // the mark's flag goes to its own holder alone, by any blow, and to no seat for a copy not asked by anyone
  assert.deepEqual(markOf(bob, f), { hm: 1 });
  assert.deepEqual(markOf(ann, f), {});
  assert.deepEqual(markOf(bob, { hunt: 1 }), {});
  assert.deepEqual(markOf(bob, { rec: { street: { ownDrop: true } }, asker: 'acct-b' }), { hm: 1 });
  assert.deepEqual(markOf(bob, { asker: 'acct-b' }), {});
});

test('the home\'s law for a kill beside: its kind, its level and its own mark only; it is no kill of the character\'s and pays no Renown, and the feed carries it (mutants: a forged field taken; it counted a kill; the feed drops it)', async (t) => {
  const ci = ciOf('a');
  for (const [ev, ok] of /** @type {[any, boolean][]} */ ([
    [{ ci, k: 'beside', t: 1, l: 2 }, true],
    [{ ci, k: 'beside', t: 1, l: 2, hm: 1 }, true],
    [{ ci, k: 'beside', t: 1, l: 2, hm: 2 }, false],
    [{ ci, k: 'beside', t: 1.5, l: 2 }, false],
    [{ ci, k: 'beside', t: 1, l: -1 }, false],
  ])) assert.equal(ownEventValid(ev), ok, JSON.stringify(ev));
  const own = ownOf({});
  assert.deepEqual(applyOwn(own, { ci, k: 'beside', t: 1, l: 2 }), []);
  assert.equal(own.seen.kills, 0);
  assert.equal(killRenownOf({ ci, k: 'beside', t: 1, l: 2 }), null);
  const kp = await globalThis.crypto.subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  const batches = /** @type {any[]} */ ([]);
  const fetch = async (/** @type {string} */ _url, /** @type {any} */ init) => {
    const opened = await openGsEvs(init.body, init.headers[GS_EV_SIG_HEADER], kp.publicKey, { subtle: globalThis.crypto.subtle, nowMs: Date.now(), audience: 'beta' });
    batches.push(opened.batch);
    return new Response(JSON.stringify({ ok: true, homes: 1, applied: opened.batch.evs.length, unheld: 0, bad: 0 }), { status: 200 });
  };
  const feed = createHomeFeed({ url: 'http://relay', key: kp.privateKey, audience: 'beta', fetch, log: () => {}, waitMs: 5, reportMs: 0, retryMs: 5 });
  t.after(() => feed.close(10));
  feed.push({ ci, k: 'beside', t: 7, l: 3, hm: 1 });
  feed.push({ ci, k: 'beside', t: 7, l: 3 });
  await feed.flush();
  assert.deepEqual(batches[0].evs, [
    { s: 1, ci, k: 'beside', t: 7, l: 3, hm: 1 },
    { s: 2, ci, k: 'beside', t: 7, l: 3 },
  ]);
});
