// The realm's small laws (net/realm: rewardBook, guildReps, standingReps, siteTerms, killRenown, stockBook's asks,
// theftLaw) against crates/dfo-rulesc/src/net/realm: fixtures/rulesc/net_realm_a.json.
import * as RB from '../../../src/net/realm/rewardBook.js';
import * as GR from '../../../src/net/realm/guildReps.js';
import * as SR from '../../../src/net/realm/standingReps.js';
import * as ST from '../../../src/net/realm/siteTerms.js';
import * as KR from '../../../src/net/realm/killRenown.js';
import * as SB from '../../../src/net/realm/stockBook.js';
import * as TL from '../../../src/net/realm/theftLaw.js';
import { rulescCases } from './cases.mjs';
import { mutants, netCases } from './net_kit.mjs';

const { add, write } = netCases(rulescCases);

const book = { n: { 'svc.a': 3, b: 0 }, k: { 'k:1': 1440 }, a: { a: 5, 'b.c': [1, 2, 3] } };
for (const b of [...mutants(book), null, undefined, 5, [], {}, { a: {} }, { n: {} }, { n: { A: 1 } }, { a: { a: [1, 2, 3, 4, 5, 6, 7, 8, 9] } }, { a: { a: 1e9 } }, { a: { a: 1e9 + 1 } }, { k: { ['a'.repeat(48)]: 1 } }, { k: { ['a'.repeat(49)]: 1 } }]) {
  add('rewardBookOk', [b], RB.rewardBookOk(b));
  add('rewardBookEmpty', [b], RB.rewardBookEmpty(b));
  add('rewardBookOf', [b], RB.rewardBookOf(b));
  add('storedRewardBook', [b], RB.storedRewardBook(b));
}

const store = { ids: [41, 40, 26, 411, 5, 6, 108], rep: [10, -5, 0, 3, 7, -20, 99], flags: [0, 1, 0, 0, 0, 0, 0] };
const from = { ids: [41, 5, 26, 411, 300, 108], rep: [12, 9, 0, 4.5, 2, -100] };
for (const [b, f] of [...mutants(store, undefined, 2).map((b) => [b, from]), ...mutants(from, undefined, 2).map((f) => [store, f]), [null, from], [store, null], [7, from]]) {
  add('guildRepsOver', [b, f], GR.guildRepsOver(b, f));
  add('allRepsOver', [b, f], SR.allRepsOver(b, f));
}
for (const held of [false, true]) {
  SR.holdStanding(held);
  add('heldRepsOver', [held, store, from], SR.heldRepsOver(store, from));
}
const drifting = { ids: [1, 2, 3, 4, 5], rep: [-100, -3, 0, 4, 100], flags: [1] };
for (const [a, b] of [[0, 1], [0, 10080], [1, 10081], [10079, 10081], [0, 161280], [0, 161281], [5, 400000], [100, 50], [100, 100], [-5000, 20160], [0.5, 30000.7]])
  for (const s of [drifting, { ids: [1], rep: [-1.5] }, { ids: [1, 2], rep: [-3] }, null])
    add('standingDrift', [s, a, b], SR.standingDrift(s, a, b));
for (const held of [false, true])
  for (const h of [{ sd: 0 }, { sd: 1.5 }, {}, null, { other: 1, sd: 10080 }])
    for (const save of [{ factionRep: drifting }, { factionRep: null }, null, [1]])
      for (const now of [10080, 161281, 0]) {
        SR.holdStanding(held);
        const f = { save: save && JSON.parse(JSON.stringify(save)), held: h && { ...h } };
        const moved = SR.standingDrifted(f, now);
        add('standingDrifted', [held, save, h, now], [moved, f.save, f.held]);
      }

const hide = { rb: [[6, 0], [20, 1]] };
const remains = { c: 128, x: 1, n: 'Ana', w: 7, h: 9, i: 'r:1' };
for (const pool of ['hideout', 'remains', 'other', 3]) {
  for (const t of [...mutants(hide), ...mutants(remains), null, [], { rb: Array(9).fill([6, 0]) }, { ...remains, n: 'x'.repeat(64) }, { ...remains, n: 'x'.repeat(65) }, { ...remains, n: 'a\nb' }, { ...remains, h: null }])
    add('siteTermsOk', [pool, t], ST.siteTermsOk(pool, t));
}

const kill = { k: 'kill', l: 12, p: 3, rg: 17 };
for (const ev of [...mutants(kill), { k: 'kill', l: 3, as: 1 }, { k: 'kill', l: 3, as: 1, e: 2 }, { k: 'kill', as: 1, nb: 1 }, { k: 'kill', l: 2, nb: 1 }, { k: 'death', l: 1 }, { k: 'kill', l: 4, p: null, rg: null }, {}]) {
  add('killRenownOk', [ev], KR.killRenownOk(ev));
  add('killRenownOf', [ev], KR.killRenownOf(ev));
}
for (const n of [0, 1, 2, 3])
  for (const g of [undefined, [], [1], [-1, 70], [71, 0], [1, 2, 3], [0.5], null, 'x']) {
    add('killRegionsOk', [g, n], KR.killRegionsOk(g, n));
    add('killPartiesOk', [g, n], KR.killPartiesOk(g, n));
  }

const asks = [{ p: 'print', at: 'shelf:1' }, { s: 'kind', n: 3, at: 'house:95' }, { s: 'k', n: 1, at: 'yard:1', tn: 77 }, { p: 'x', pay: 5 }];
const ats = ['shelf:0', 'shelf:23', 'shelf:24', 'shelf:01', 'house:95', 'house:96', 'guild:3', 'yard:2', 'search:999', 'search:1000', 'camp:4095', 'camp:9999', 'rite:0', 'rite:1', 'treasure:31', 'nope:1', 'shelf:', 'shelf:12345', 'shelf:-1', 'shelf:1:2', 5];
for (const at of ats) add('stockAtOk', [at], SB.stockAtOk(at));
for (const a of asks) for (const m of mutants(a)) add('stockAskOk', [m], SB.stockAskOk(m));
for (const k of ['shop', 'house', 'other', 1, null]) {
  add('theftKindOk', [k], TL.theftKindOk(k));
  for (const ps of [[{ p: 'a', at: 'shelf:1' }], [{ p: 'a', at: 'guild:1' }], [{ p: 'a', at: 'house:1' }], [{ s: 'k', n: 2 }], [{ p: 'a', pay: 2 }], [], Array(25).fill({ p: 'a' }), Array(24).fill({ p: 'a' }), 'x'])
    add('theftFrameOk', [{ k, ps }], TL.theftFrameOk({ k, ps }));
}
add('theftFrameOk', [null], TL.theftFrameOk(null));
for (const k of ['shop', 'house']) for (const n of ['shelf|1|2', 'guild|x', 'house|3', 'seat|shelf', 'shelf:1', 'house']) add('theftListOk', [k, n], TL.theftListOk(k, n));
const ans = { t: 'stole', q: 3, ok: true, caught: false };
for (const f of [...mutants(ans), { t: 'stole', q: 1, ok: false, why: 'gone' }, null]) add('readTheftAnswer', [f], TL.readTheftAnswer(f));

console.log(`net_realm_a: ${write('net_realm_a.json')} cases`);
