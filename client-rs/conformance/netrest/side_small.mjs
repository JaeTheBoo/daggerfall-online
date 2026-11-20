// The small net laws: canon, the led foe's stand, gifts, the quiet foes frame, Aurum caches and their proofs, crew
// signs, boat identity, the delve layer and the Code of Conduct, held to the JS:
// client-rs/crates/dfo-netrest/tests/side_small.rs reads fixtures/netrest/side_small.json.
// Run: node client-rs/conformance/netrest/side_small.mjs
import { netCases } from './cases.mjs';
import { canon } from '../../../src/net/canon.js';
import * as LS from '../../../src/net/ledStandLaw.js';
import * as GI from '../../../src/net/giftLaw.js';
import * as FQ from '../../../src/net/foesQuiet.js';
import * as AC from '../../../src/net/aurumCacheLaw.js';
import * as CS from '../../../src/net/crewSignLaw.js';
import * as BI from '../../../src/net/boatIdentity.js';
import * as CP from '../../../src/net/cacheProof.js';
import * as CO from '../../../src/net/safety/conduct.js';
import { _b64url } from '../../../src/net/identityToken.js';
import { wireDelve, delveLayer } from '../../../src/net/delve/delveLink.js';

const { add, write } = netCases();
let s0 = 0x7a11;
const rnd = () => (s0 = (Math.imul(s0, 1103515245) + 12345) >>> 0) / 4294967296;
const rr = (lo, hi) => lo + (hi - lo) * rnd();
const ri = (lo, hi) => Math.floor(rr(lo, hi + 1));

// ── canon ── (numbers across String(n)'s forms)
const nums = [0, -0, 1, -1, 0.1, 1 / 3, 1e21, 1e20, 123456789012345680000, 1e-6, 1e-7, 1.5e-7, -2.5e-10, 5e-324, 1.7976931348623157e308, 123.456, 1e100, NaN, Infinity, 100, 0.000001234];
for (const n of nums) add('canon', [n], canon(n));
const vals = [null, true, 'a"b\\c\n\u0001\u001f\u007f é 😀', [], {}, [1, [2, { b: 1, a: 2 }]], { z: 1, a: { y: [3, 'x'], b: null }, A: 2, '10': 1, '2': 0, é: 1, '😀': 2, '￿': 3 },
  { k: -0, m: 1e-7 }];
for (const v of vals) add('canon', [v], canon(v));
for (let i = 0; i < 20; i++) {
  const o = {};
  for (let j = 0; j < 6; j++) o[String.fromCharCode(97 + ri(0, 25)) + ri(0, 99)] = rnd() < 0.5 ? rr(-1e6, 1e6) : [ri(0, 9), String(rnd())];
  add('canon', [o], canon(o));
}

// ── ledStandLaw ──
add('led.consts', [], [LS.LED_STAND_M]);
for (let i = 0; i < 30; i++) {
  const body = [rr(-500, 500), rr(-50, 50), rr(-500, 500)];
  const p = [body[0] + rr(-260, 260), body[1] + rr(-100, 100), body[2] + rr(-260, 260)];
  add('led.off', [body, p], LS.ledStandOff(body, { p }));
}
add('led.off', [[0, 0, 0], [250, 0, 0]], LS.ledStandOff([0, 0, 0], { p: [250, 0, 0] }));
add('led.off', [[0, 0, 0], [250, 1e-9, 0]], LS.ledStandOff([0, 0, 0], { p: [250, 1e-9, 0] }));
add('led.off', [[0, 0, 0], [NaN, 0, 0]], LS.ledStandOff([0, 0, 0], { p: [NaN, 0, 0] }));

// ── giftLaw ──
add('gift.table', [], GI.GIFTS);
for (const row of [null, {}, { gifts: 'thanks' }, { gifts: 'thanks thanks maintenance  ddos' }, { gifts: 'Thanks outage zz x unknownkey' }, { gifts: 5 },
  { gifts: 'maintenanceplus thanks' }, { gifts: ' thanks ' }, { gifts: 'toString hasOwnProperty' }])
  add('gift.of', [row], [GI.giftsOf(row), GI.giftPiecesOf(row)]);
for (const k of ['thanks', 'ddos', 'nope', null, 3, 'toString']) add('gift.key', [k], GI.giftOf(k));

// ── foesQuiet ──
add('quiet.consts', [], FQ.FOES_FRAME_OWN);
const frames = [null, [], 'x', {}, { n: 1, k: 'r', full: 1 }, { n: 1, foes: [] }, { n: 1, foes: [1] }, { camps: null, x: undefined }, { odd: 0 }, { odd: false }, { odd: '' }, { odd: {} }];
for (const fr of frames) add('quiet.frame', [fr ?? null], FQ.quietFoesFrame(fr));
for (let run = 0; run < 10; run++) {
  const g = FQ.quietFoesGate();
  const steps = [];
  for (let k = 0; k < 14; k++) {
    const frame = frames[ri(3, frames.length - 1)];
    const o = { full: rnd() < 0.7, cell: rnd() < 0.7, room: rnd() < 0.15 ? null : ['a', 'b'][ri(0, 1)] };
    const skip = g.skip(frame, o);
    const ok = rnd() < 0.85;
    if (!skip) g.sent(frame, o, ok);
    steps.push([[frame, o.full, o.cell, o.room, ok], skip]);
  }
  add('quiet.gate', [steps.map((s) => s[0])], steps.map((s) => s[1]));
}

// ── aurumCacheLaw ── (ids past the Bay's too: a Tamriel dungeon keys whole)
add('cache.consts', [], [AC.AURUM_CACHE_AURUM_MIN, AC.AURUM_CACHE_AURUM_MAX, AC.AURUM_CACHE_DUNGEON_MAX]);
for (const id of [0, -0, 1, 42, 4294967295, 4294967296, -1, 1.5, NaN, '7', null, 2 ** 53, 1048576 + 7, 3000000])
  add('cache.key', [id], AC.aurumCacheDungeonKey(id));
for (const id of ['d0', 'd1', 'd01', 'd-1', 'd', 'x5', 'd4294967295', 'd4294967296', 'd1.0', 'd 1', 'd0x10', 'd1e3', 5, null, 'd3000000'])
  add('cache.idOk', [id], AC.aurumCacheIdOk(id));
for (let i = 0; i < 40; i++) {
  const id = i % 5 === 0 ? `d${ri(1048576, 4294967295)}` : `d${ri(0, 999999)}`;
  add('cache.of', [id], [AC.aurumCacheUnit(id), AC.aurumCacheAurumOf(id), AC.aurumCacheSpotOf(id)]);
}
add('cache.of', ['é😀'], [AC.aurumCacheUnit('é😀'), AC.aurumCacheAurumOf('é😀'), AC.aurumCacheSpotOf('é😀')]);

// ── cacheProof (the page's half) ──
add('proof.consts', [], [CP.CACHE_PROOF_V, CP.CACHE_PROOF_TTL_S, CP.CACHE_PROOF_MAX, CP.CACHE_BAY_IDS]);
for (const k of ['dungeon:m5', 'dungeon:m5.big', 'dungeon:m5:3', 'dungeon:m05', 'dungeon:m0', 'dungeon:m4294967295', 'dungeon:m4294967296', 'dungeon:m12345678901',
  'dungeon:m5x', 'dungeonm5', 'dungeon:m', 'dungeon:m3000000', '', 'dungeon:m1048583'])
  add('proof.room', [k], CP.cacheProofRoomMap(k));
for (const m of [1, 5, 499999, 500000, 1048575, 1048576 + 5, 1048576 + 600000, 3000000, 4294967295, 0, -3, 1.5, NaN, null])
  add('proof.place', [m], CP.cacheProofPlace(m));
const enc = (o) => _b64url.encode(new TextEncoder().encode(typeof o === 'string' ? o : JSON.stringify(o)));
const claims = [{ s: 'acct_1', m: 5, i: 1000, e: 2000 }, { s: 'acct_1', m: 3000000, i: 1000, e: 1000 + 21600 }, { s: 'acct_1', m: 5, i: 1000, e: 1000 + 21601 },
  { s: 'ab', m: 5, i: 1, e: 2 }, { s: 'acct_1', m: 5, i: 1, e: 2, x: 1 }, { s: 'acct_1', m: 0, i: 1, e: 2 }, { s: 'acct_1', m: 5, i: 2, e: 2 },
  { s: 'acct_1', m: 5.5, i: 1, e: 2 }, [1], { s: 'acct-OK_9', m: 4294967295, i: -5, e: 5 }, 'not json{', '﻿{"s":"acct_1","m":5,"i":1,"e":2}'];
for (const c of claims) {
  add('proof.valid', [c], CP.cacheProofValid(c));
  for (const tail of ['sig', '']) for (const head of ['q1', 'q2']) {
    const r = `${head}.${enc(c)}.${tail}`;
    add('proof.read', [r], CP.readCacheProof(r));
  }
}
for (const r of ['q1.@@.sig', 'q1..sig', 'q1.a.sig', 'q1.ab.sig', 'q1.' + 'A'.repeat(400) + '.s', 5, null, 'q1.e30.s.x', `q1.${enc({ s: 'acct_1', m: 5, i: 1, e: 2 })}x.s`])
  add('proof.read', [r], CP.readCacheProof(r));
{
  const ops = [];
  CP._resetCacheProof();
  const good = (m) => `q1.${enc({ s: 'acct_1', m, i: 1, e: 2 })}.sig`;
  const seq = [['dungeon:m5', good(5)], ['dungeon:m6', good(5)], ['dungeon:m3000000.x', good(3000000)], ['town:m5', good(5)], [null, good(5)],
    ['dungeon:m1048581', good(5)], ['dungeon:m5', 'junk'], ['dungeon:m7', good(7)]];
  for (const [room, proof] of seq) {
    CP.keepCacheProof(room, proof);
    ops.push([room, proof, ['d5', 'd7', 'd3000000', 'd6'].map((id) => CP.cacheProofFor(id))]);
  }
  add('proof.keep', [ops.map((o) => o.slice(0, 2))], ops.map((o) => o[2]));
}

// ── crewSignLaw ──
add('crew.consts', [], [CS.CREW_SIGN_SLOTS, CS.CREW_SIGN_DAY_SPAN, CS.CREW_SIGN_DAY_MAX, CS.CREW_SIGN_KEEP_DAYS]);
for (const id of ['1:2:3', '4294967295:999999999:5', '4294967296:1:1', '12345678901:1:1', '1:1234567890:1', '1:2:6', '1:2:12', '01:002:0', ':1:1', '1:1:',
  '1:2:3\n', ' 1:2:3', 5, null, '1:2:3:4', '١:2:3'])
  add('crew.of', [id], CS.crewSignOf(id));
for (const t of [0, 1789344000000, 1789344000000 + 5 * 3600000, 1800000000000, 1700000000000, NaN, 1789344000000 + 2 * 3600000 - 1, 1789344000000 + 2 * 3600000]) {
  const day = CS.crewDayAt(t);
  add('crew.day', [t], day);
  for (const d of [day, day - 1, day + 1, day + 2, day - 1.5, NaN]) add('crew.ok', [d, t], CS.crewDayOk(d, t));
}

// ── boatIdentity ──
const cab = { v: 1, uid: 7, hull: 3, origin: [1, 2, 3], deck: [0, -0, 1e9], yaw: 1.5 };
const cabins = [cab, { ...cab, v: 2 }, { ...cab, uid: 0 }, { ...cab, uid: 2 ** 53 }, { ...cab, uid: '7' }, { ...cab, hull: 1 }, { ...cab, hull: 4 }, { ...cab, origin: [1, 2] },
  { ...cab, origin: [1, 2, 1e9 + 1] }, { ...cab, deck: [1, 'x', 2] }, { ...cab, yaw: 1e10 }, { ...cab, yaw: null }, { ...cab, extra: 1 }, null, 'cab'];
for (const c of cabins) add('boat.cabin', [c], BI.readSailingCabin(c));
for (const u of [1, 0, -1, 1.5, 2 ** 53 - 1, 2 ** 53, '3', null]) add('boat.uid', [u], BI.boatUid(u));
const links = [{ v: 1, uid: 4, hull: 2, type: 0 }, { v: 1, uid: 4, hull: 3, type: 1 }, { v: 1, uid: 4, hull: 4, type: 1 }, { v: 1, uid: 4, hull: 2, type: 1 },
  { v: 1, uid: 4, hull: 3, type: 0 }, { v: 1, uid: 4, hull: 5, type: 1 }, { v: 1, uid: 4, hull: 2, type: -0 }, { v: 1, uid: 0, hull: 2, type: 0 }, { uid: 4, hull: 2, type: 0 }, null];
for (const l of links) add('boat.link', [l], BI.readBankCabinLink(l));

// ── delveLink: the layer ──
for (const layer of [undefined, 0, 1, 3, -2, 1.5, '2', null, 2 ** 40]) {
  wireDelve({ layer });
  add('delve.layer', [{ layer: layer ?? null }], delveLayer());
}

// ── conduct ──
add('conduct.text', [], [CO.CONDUCT_VERSION, CO.conductTitle(), CO.conductRules(), CO.conductConsequence(), CO.conductAgreeLabel(), CO.conductLaterLabel()]);
for (const v of ['2026-10-17', '2026-1-17', '20261017', '2026-10-17x', 'abcd-ef-gh', '2026/10/17', ''])
  add('conduct.ver', [v], CO.CONDUCT_VERSION_RE.test(v));

console.log('side_small:', write('side_small.json'));
