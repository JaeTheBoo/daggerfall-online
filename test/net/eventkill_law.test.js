// A world event's kills as the game server tells them (src/net/eventKillLaw.js), and the folds the staff event's
// and the raid's ledgers credit them by (staffEventLaw.js foldStaffKill, raidLaw.js foldRaidKill).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import {
  EVENT_KILL_MODES, eventKillsModeOf, eventTagOk, eventKindOfTag, eventKillFieldsOk, eventKillOf, eventKillFresh, eventTally, eventDisagreement,
  EVENT_ROLE_PACK, EVENT_ROLE_CHIEF, EVENT_ROLE_NAMED, EVENT_STANDING_MAX, EVENT_ASKS_PER_WINDOW, EVENT_KILL_GRACE_MS, EVENT_KILLERS_MAX, EVENT_STRIKERS_MAX,
} from '../../src/net/eventKillLaw.js';
import { ownEventValid, applyOwn } from '../../src/net/realm/ownedFields.js';
import { gsEvValid } from '../../src/net/gsEvLaw.js';
import { readGsStand } from '../../src/net/gsWire.js';
import { newStaffLedger, foldStaffWord, foldStaffKill, staffKillPart, staffWordUnderServer, staffEventKey, staffEventEarned, STAFF_EVENT_EARN_KILLS } from '../../src/net/staffEvent/staffEventLaw.js';
import { newRaidLedger, foldRaidWord, foldRaidKill, raidWordUnderServer, raidCleansed, raidEarned, raidPartyKind, raidKindOfTuple, RAID_KEY_RE, RAID_PARTY_KINDS, RAID_TYPES, RAID_DEFEND_KILLS_X } from '../../src/net/raid/raidLaw.js';
import { STAFF_PACK_CAP_MAX, MAX_RAID_ENEMIES, chooseRaider } from '../../src/systems/raidingParties.js';
import { raidLeaderOf, raidKindOf, RAID_BANNER_KILLS_X } from '../../src/systems/raidKinds.js';
import { RELAY_CFG_VARS, RELAY_CFG_KEY_MIN, relayCfgValue } from '../../src/net/relayCfg.js';

const CI = `r${'0a'.repeat(10)}`;
const kill = (more = {}) => ({ s: 5, ci: CI, k: 'kill', t: 7, l: 3, e: 's.ab12cd34ef', r: 0, q: 'world:12,27', a: 'acctA', h: 40, w: [], ...more });
const EV = Object.freeze({ id: 'ab12cd34ef', rg: 17, loc: 0, px: 207, py: 213, nm: 'Daggerfall', ct: 1, mt: [7, 12], n: 6, m: 3, b: 24, bs: 200, bh: 10, hp: 0, at: 1, ue: 0, eb: 1, fb: 0, by: 'x' });

test('event kills: the setting has three modes, and anything else is the page’s word', () => {
  assert.deepEqual(EVENT_KILL_MODES, ['page', 'log', 'server']);
  for (const [raw, mode] of [['log', 'log'], ['server', 'server'], ['page', 'page'], [undefined, 'page'], ['', 'page'], ['on', 'page'], ['SERVER', 'page'], [1, 'page']]) assert.equal(eventKillsModeOf(raw), mode, String(raw));
  assert.equal(RELAY_CFG_VARS.eventKills, 'EVENT_KILLS');
  assert.equal(RELAY_CFG_KEY_MIN.eventKills, 335);
  assert.equal(relayCfgValue({ eventKills: 'log' }, { EVENT_KILLS: 'server' }, 'eventKills'), 'log', 'the hub’s word stands over the var');
  assert.equal(relayCfgValue({}, { EVENT_KILLS: 'server' }, 'eventKills'), 'server');
});

test('event kills: a tag is an event’s key, and names the ledger that reads it', () => {
  assert.equal(eventKindOfTag(staffEventKey('ab12cd34ef')), 'staff');
  assert.equal(eventKindOfTag('3:7:600'), 'raid');
  assert.equal(eventKindOfTag('65:-12345678:600'), 'raid', 'a town past the Bay');
  assert.ok(RAID_KEY_RE.test('65:-12345678:600') && eventTagOk('65:-12345678:600'));
  for (const none of ['star.9', 'x', '', null, 7]) assert.equal(eventKindOfTag(none), null, String(none));
  for (const bad of ['', '.x', 'a b', 'a/b', 'x'.repeat(41), null, 5, 'é']) assert.equal(eventTagOk(bad), false, String(bad));
  assert.ok(eventTagOk('x'.repeat(40)));
});

test('event kills: an ask names its foe’s event, and a chief only with one', () => {
  const base = { t: 'stand', n: 1, m: 0, p: [1, 2, 3], ld: 1 };
  assert.deepEqual(readGsStand({ ...base, ek: '3:7:600' }).event, { k: '3:7:600', r: EVENT_ROLE_PACK });
  assert.deepEqual(readGsStand({ ...base, ek: 's.ab12cd34ef', er: 1 }).event, { k: 's.ab12cd34ef', r: EVENT_ROLE_NAMED }, 'a chief by its page’s word alone');
  assert.equal(readGsStand(base).event, undefined);
  for (const bad of [{ ek: '' }, { ek: 'a b' }, { ek: 7 }, { ek: 'x'.repeat(41) }, { er: 1 }, { ek: 'x', er: 0 }, { ek: 'x', er: 2 }]) assert.equal(readGsStand({ ...base, ...bad }), null, JSON.stringify(bad));
});

test('event kills: a kill carries its tag whole or not at all, and the home counts a death that was no blow as no kill', () => {
  assert.ok(ownEventValid(kill()) && gsEvValid(kill()));
  assert.ok(ownEventValid({ k: 'kill', t: 7, l: 3 }), 'a plain kill is what it was');
  for (const bad of [{ r: 3 }, { r: undefined }, { q: '' }, { q: 'q'.repeat(97) }, { a: '' }, { a: 5 }, { h: 0 }, { h: 1.5 }, { w: null }, { w: [''] }, { w: Array(EVENT_STRIKERS_MAX + 1).fill('z') }, { nb: 0 }, { e: 'a b' }])
    assert.equal(ownEventValid(kill(bad)), false, JSON.stringify(bad));
  for (const stray of ['r', 'q', 'a', 'h', 'w', 'nb']) assert.equal(ownEventValid({ k: 'kill', t: 7, l: 3, [stray]: kill({ nb: 1 })[stray] }), false, `${stray} without a tag`);
  assert.deepEqual(eventKillOf(kill({ w: ['acctB'], nb: 1 })), { s: 5, ci: CI, a: 'acctA', e: 's.ab12cd34ef', r: 0, t: 7, h: 40, w: ['acctB'], nb: 1 });
  assert.equal(eventKillOf({ s: 5, ci: CI, k: 'kill', t: 7, l: 3 }), null);
  assert.equal(eventKillOf({ ...kill(), k: 'death' }), null);
  const own = { seen: { kills: 0, deaths: 0 } };
  applyOwn(own, kill());
  applyOwn(own, kill({ nb: 1 }));
  assert.equal(own.seen.kills, 1);
});

test('event kills: a ledger counts each kill once, by its character’s producer and sequence', () => {
  const led = {};
  assert.equal(eventKillFresh(led, 'p1', { s: 5, ci: CI }), true);
  assert.equal(eventKillFresh(led, 'p1', { s: 5, ci: CI }), false, 'the batch sent again');
  assert.equal(eventKillFresh(led, 'p1', { s: 4, ci: CI }), false);
  assert.equal(eventKillFresh(led, 'p1', { s: 6, ci: CI }), true);
  assert.equal(eventKillFresh(led, 'p2', { s: 1, ci: CI }), true, 'a new game server numbers from its own start');
  assert.equal(eventKillFresh(led, 'p2', { s: 1, ci: `r${'0b'.repeat(10)}` }), true, 'each character has its own');
  for (let k = 0; k < EVENT_KILLERS_MAX + 5; k++) eventKillFresh(led, 'p1', { s: 1, ci: `k${k}` });
  assert.equal(Object.keys(eventTally(led).at).length, EVENT_KILLERS_MAX, 'bounded: the one heard longest ago goes');
});

test('event kills: a place that disagrees is logged once, after the feed’s lag, or at once when the event is over', () => {
  const led = {};
  assert.equal(eventDisagreement(led, 'meter', 3, 3, 1000), null);
  assert.equal(eventDisagreement(led, 'meter', 4, 3, 2000), null, 'the kill may still be on its way');
  assert.equal(eventDisagreement(led, 'meter', 4, 3, 2000 + EVENT_KILL_GRACE_MS - 1), null);
  assert.equal(eventDisagreement(led, 'meter', 5, 3, 2000 + EVENT_KILL_GRACE_MS), 'meter: the page\'s word credited 5, the game server\'s kills 3');
  assert.equal(eventDisagreement(led, 'meter', 9, 3, 99_000), null, 'once an event and place');
  assert.equal(eventDisagreement(led, 'boss', 1, 0, 99_000), null);
  assert.equal(eventDisagreement(led, 'boss', 1, 0, 99_001, true), 'boss: the page\'s word credited 1, the game server\'s kills 0', 'the event is over');
  const again = {};
  eventDisagreement(again, 'meter', 4, 3, 0);
  eventDisagreement(again, 'meter', 4, 4, 5000);
  assert.equal(eventDisagreement(again, 'meter', 5, 4, EVENT_KILL_GRACE_MS + 1), null, 'a place that agreed again starts its wait again');
});

test('event kills: an event’s pack is never refused for its size: the bound is the most any event stands on one page', () => {
  assert.equal(EVENT_STANDING_MAX, STAFF_PACK_CAP_MAX + 1, 'a crowd cap and its chief');
  assert.ok(EVENT_STANDING_MAX >= MAX_RAID_ENEMIES);
  assert.ok(EVENT_ASKS_PER_WINDOW >= 3 * EVENT_STANDING_MAX);
});

test('staff event under the server: a monster’s death is on the meter and its killer’s count, the mini boss falls by the server’s own mark, and a word credits nothing', () => {
  const led = newStaffLedger(EV, 1000);
  const pack = (a = 'acctA', more = {}) => ({ r: EVENT_ROLE_PACK, t: 7, h: 40, a, w: [], ...more });
  assert.equal(staffKillPart(EV, pack()), 'pack');
  assert.equal(staffKillPart(EV, pack('acctA', { t: 9 })), null, 'no kind of the event’s');
  assert.equal(staffKillPart(EV, { r: EVENT_ROLE_CHIEF, t: 24, h: 9 }), 'boss');
  assert.equal(staffKillPart(EV, { r: EVENT_ROLE_NAMED, t: 24, h: 9 }), null, 'a chief by its page’s word alone is no mini boss');
  assert.equal(staffKillPart(EV, { r: EVENT_ROLE_PACK, t: 24, h: 9 }), null, 'the boss’s kind as a pack foe is none of the event’s monsters');
  assert.equal(staffKillPart({ ...EV, hp: 5000 }, { r: EVENT_ROLE_CHIEF, t: 24, h: 4000 }), null, 'a boss on less health than staff typed');
  assert.equal(staffKillPart({ ...EV, hp: 5000 }, { r: EVENT_ROLE_CHIEF, t: 24, h: 4999 }), 'boss');
  // a word under the server names who is here and credits nothing
  const w = staffWordUnderServer({ n: 99, s: 1, bu: 0, bk: 1, fb: 0, h: 99 });
  assert.deepEqual([w.n, w.h, w.bk, w.s], [0, 0, 0, 1]);
  assert.deepEqual(foldStaffWord(led, EV, 'acctA', 'Ann', w, 2000), { credited: 0, known: true, boss: false });
  assert.equal(led.n, 0);
  // the boss before its call is no fall
  assert.deepEqual(foldStaffKill(led, EV, { r: EVENT_ROLE_CHIEF, t: 24, h: 9, a: 'acctA', w: [] }, 2100), { credited: 0, boss: false });
  // kills at once, past any pace a word is held to: the server saw each
  assert.deepEqual(foldStaffKill(led, EV, pack(), 2200), { credited: 1, boss: false });
  assert.deepEqual(foldStaffKill(led, EV, pack('acctB'), 2200), { credited: 1, boss: false });
  assert.deepEqual(foldStaffKill(led, EV, pack('acctA', { nb: 1 }), 2200), { credited: 1, boss: true }, 'a death no blow gave is on the meter, which calls the boss');
  assert.deepEqual([led.n, led.bd, led.a.acctA.h, led.a.acctA.n, led.a.acctB.h], [3, 1, 1, 1, 1]);
  assert.equal(foldStaffKill(led, EV, pack('acctA', { t: 9 }), 2300).credited, 0);
  assert.deepEqual(foldStaffKill(led, EV, { r: EVENT_ROLE_CHIEF, t: 24, h: 9, a: 'acctB', w: [] }, 2400), { credited: 0, boss: true });
  assert.deepEqual([led.bu, led.bk, led.bossN, led.kb, led.fellAt], [1, 1, 1, 'acctB', 2400]);
  assert.deepEqual(foldStaffKill(led, EV, { r: EVENT_ROLE_CHIEF, t: 24, h: 9, a: 'acctB', w: [] }, 2500), { credited: 0, boss: false }, 'fallen once');
  for (let k = 0; k < 10; k++) foldStaffKill(led, EV, pack(), 2600);
  assert.equal(led.n, EV.n, 'never past the event’s total');
  assert.ok(led.a.acctA.h >= STAFF_EVENT_EARN_KILLS && staffEventEarned(led).some((x) => x.acct === 'acctA'), 'the reward is earned by the server’s kills');
  led.ended = 1;
  assert.equal(foldStaffKill(led, { ...EV, n: 99 }, pack(), 2700).credited, 0);
});

test('raid under the server: a party’s kinds are the ones its page stands, its leader with them', () => {
  for (let ty = 0; ty < RAID_TYPES; ty++) {
    const stood = new Set([0, 0.55, 0.85, 0.99].map((x) => chooseRaider(ty, () => x)));
    stood.add(raidLeaderOf(ty));
    assert.deepEqual([...stood].sort((a, b) => a - b), [...RAID_PARTY_KINDS[ty]].sort((a, b) => a - b), `party ${ty}`);
    for (const t of stood) assert.ok(raidPartyKind(ty, t));
  }
  assert.equal(raidPartyKind(3, 7), false, 'no such party');
});

test('raid under the server: a Standard’s raid counts every third death, as its pages do, and its kind is the one the pages read', () => {
  const T = 1_760_000_000_000;
  const tuple = (st) => ({ key: '3:7:600', st, tg: 2, ty: 2, px: 100, py: 200 });
  let st = 864000;
  while (raidKindOfTuple('3:7:600', st, 2, 2) !== 'defend') st++;
  assert.equal(raidKindOf({ key: '3:7:600', startMinute: st, attackAmount: 2, type: 2 }), 'defend', 'the page reads the same kind');
  assert.equal(RAID_BANNER_KILLS_X, RAID_DEFEND_KILLS_X);
  const led = newRaidLedger(tuple(st), T, 'acctA');
  const got = [];
  for (let k = 0; k < 7; k++) got.push(foldRaidKill(led, { a: 'acctA', w: [], t: 7 }).credited);
  assert.deepEqual(got, [0, 0, 1, 0, 0, 1, 0], 'every third, to the target');
  assert.deepEqual([led.n, led.a.acctA.n, led.a.acctA.s], [2, 2, 1], 'and every death a strike');
  while (raidKindOfTuple('3:7:600', st, 2, 2) === 'defend') st++;
  const plain = newRaidLedger(tuple(st), T, 'acctA');
  assert.deepEqual([0, 1].map(() => foldRaidKill(plain, { a: 'acctA', w: [], t: 7 }).credited), [1, 1], 'any other kind counts each');
});

test('raid under the server: a raider’s death is on the count, its strikers struck, the cleanse is at the target, and a word credits nothing', () => {
  const T = 1_760_000_000_000;
  const led = newRaidLedger({ key: '3:7:600', st: 864587, tg: 3, ty: 2, px: 100, py: 200 }, T, 'acctA');
  const w = raidWordUnderServer({ n: 99, s: 1 });
  assert.deepEqual([w.n, w.s], [0, 0]);
  assert.deepEqual(foldRaidWord(led, 'acctA', 'Ann', w, T + 1000), { credited: 0, known: true });
  assert.equal(led.a.acctA.s, 0, 'a strike is the server’s to see');
  const ORC = 7;
  assert.deepEqual(foldRaidKill(led, { a: 'acctA', w: ['acctB'], t: ORC }), { credited: 1 });
  assert.deepEqual([led.n, led.a.acctA.n, led.a.acctA.s, led.a.acctB.s, led.a.acctB.n, led.a.acctB.last], [1, 1, 1, 1, 0, 0]);
  assert.deepEqual(foldRaidKill(led, { a: 'acctA', w: [], t: 145 }), { credited: 0 }, 'a knight is no orc of this party');
  assert.deepEqual(foldRaidKill(led, { a: 'acctC', w: [], t: 24, nb: 1 }), { credited: 1 }, 'its warlord is');
  assert.equal(led.a.acctC, undefined, 'a death no blow gave names nobody');
  assert.deepEqual(raidEarned(led, T + 2500).map(([a]) => a), ['acctA'], 'one who struck and never said it stands in the town has not earned');
  assert.deepEqual(foldRaidKill(led, { a: 'acctA', w: [], t: ORC }), { credited: 1 });
  assert.ok(raidCleansed(led));
  assert.deepEqual(foldRaidKill(led, { a: 'acctA', w: [], t: ORC }), { credited: 0 }, 'never past the target');
  led.cl = { at: T + 3000, top: [], n: 1 };
  assert.deepEqual(foldRaidKill(led, { a: 'acctD', w: [], t: ORC }), { credited: 0 });
  assert.equal(led.a.acctD, undefined, 'nothing after the cleanse');
});
