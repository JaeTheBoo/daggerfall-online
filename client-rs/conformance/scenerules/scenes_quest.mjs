// The quest scene rules (crates/dfo-scenerules/src/scenes/quest.rs).
import { questFoeGender, entityOccupancy, partnerStandsQuestFoes, adoptsOrphanQuestFoe, questBoxHoldsFoes, KeptKillLedger } from '../../../src/scenes/quest/questFoeHost.js';
import { provinceRow } from '../../../src/scenes/quest/questProvinceSites.js';
import { takeWords } from '../../../src/scenes/quest/questlineOffers.js';
import { sceneCases } from './cases.mjs';

const c = sceneCases();
for (const g of [0, 1, 2, undefined]) c.add('questFoeGender', [g ?? null], questFoeGender({ gender: g }));
const foes = [{ ai: { feet: [0, 0, 0] } }, { ai: { feet: [5, 1, 5], height: 3 } }, { dead: true, ai: { feet: [10, 0, 10] } }, { ai: {} }];
const feetOf = (f) => f.ai?.feet ?? null;
for (const player of [null, [-4, 0, -4]]) {
  const occ = entityOccupancy(feetOf, () => foes, player);
  for (const p of [[0, 0.9, 0], [0, 2.4, 0], [5, 2.5, 5], [5, 4.6, 5], [10, 0.9, 10], [-4, 0.9, -4], [-4, 0.9, -3], [1, 1, 1]])
    for (const r of [0.2, 0.65, 1.5]) c.add('entityOccupancy', [foes.map((f) => [feetOf(f), f.ai?.height ?? null, !!f.dead]), player, p, r], occ({ x: p[0], y: p[1], z: p[2] }, r));
}
const sharers = { Q1: 'acc1', Q2: 'acc2', Q3: '' };
const party = new Set(['acc1']);
const acct = { p1: 'acc1', p2: 'acc2', pz: 'acc1' };
const pfoes = [{ dead: false, _pupQuest: { q: 'Q1', s: 'rat' }, puppet: 'p1' }, { dead: true, _pupQuest: { q: 'Q1', s: 'bat' }, puppet: 'p1' },
  { _pupQuest: { q: 'Q1', s: 'cat' }, _ownFrom: 'pz' }, { _pupQuest: { q: 'Q2', s: 'rat' }, puppet: 'p2' }, {}];
const peerSets = [[], [{ id: 'p1', feet: [50, 0, 50] }], [{ id: 'p1', feet: [500, 0, 0] }, { id: 'p2', feet: [0, 0, 0] }], [{ id: 'p1' }, { id: 'pz', feet: [0, 0, 99] }]];
for (const questName of [null, 'Q1', 'Q2', 'Q3', 'Q9']) for (const symbol of ['rat', 'bat', 'cat']) for (const peers of peerSets) for (const myFeet of [null, [0, 0, 0]]) {
  const args = { questName, symbol, sharerOf: (q) => sharers[q] ?? null, inMyParty: (a) => party.has(a), peers, accountOfPeer: (id) => acct[id] ?? null, myFeet, foes: pfoes };
  c.add('partnerStandsQuestFoes', [questName, symbol, peers, myFeet], partnerStandsQuestFoes(args));
}
const pp = [{ id: 'b', feet: [1, 0, 1] }, { id: 'a', feet: [200, 0, 0] }, { id: 7, feet: [0, 0, 0] }, { id: null, feet: [0, 0, 0] }, { id: 'aa' }];
for (const myId of [null, 'c', 'b', '1', '8']) for (const myFeet of [null, [0, 0, 0], [150, 0, 0]]) for (const foeFeet of [null, [2, 0, 2]]) for (const n of [0, 2, 3, 5]) {
  const partyPeers = pp.slice(0, n);
  c.add('adoptsOrphanQuestFoe', [myId, myFeet, foeFeet, partyPeers.map((p) => ({ id: p.id == null ? null : String(p.id), feet: p.feet ?? null }))], adoptsOrphanQuestFoe({ myId, myFeet, foeFeet, partyPeers }));
}
for (const win of [null, { done: false }, { done: true }]) for (const online of [false, true]) for (const top of [false, true])
  c.add('questBoxHoldsFoes', [!!win, !!win?.done, online, top], questBoxHoldsFoes(win, { online, onTop: () => top }));
// the ledger: a script of calls, each answer recorded
const L = new KeptKillLedger({ max: 3, holdMs: 1000, memoryMs: 2000 });
const ops = [['said', 'Q', 'rat', 1, 0], ['said', 'Q', 'rat', 2, 100], ['said', 5, 'rat', 3, 100], ['said', 'Q', 'bat', 1.5, 100], ['rows', 500],
  ['said', 'Q', 'cat', 3, 600], ['said', 'Q', 'dog', 4, 700], ['rows', 800], ['rows', 1100], ['rows', 1650], ['rows', 1800],
  ['credit', 'o', 'Q', 'rat', 1, 0], ['credit', 'o', 'Q', 'rat', 1, 10], ['credit', 'o2', 'Q', 'rat', 1, 20], ['credit', 'o', 'Q', 'rat', 1, 1999],
  ['credit', 'o', 'Q', 'rat', 1, 2000], ['credit', 'o2', 'Q', 'rat', 1, 2010], ['credit', 'o2', 'Q', 'rat', 1, 2030]];
for (const op of ops) {
  const [k, ...a] = op;
  const r = k === 'said' ? L.said({ q: a[0], s: a[1] }, a[2], a[3]) : k === 'rows' ? L.rows(a[0]) : L.credit(...a);
  c.add('ledger', op, r);
}
const places = [{ mapId: 5, name: 'Vivec', px: 1500, py: 300, type: 0 }, { mapId: -1, name: 'X', px: 2, py: 900, type: 3, dungeonType: 7 },
  { mapId: 4294967297, name: 'Y', px: 4000, py: 3000, type: 1, dungeonType: 7, hasDungeon: false, tableKey: 77 }, { mapId: 9, name: 'Z', px: 10.5, py: 499, type: 2, hasDungeon: true, tableKey: -2 }];
for (const p of places) c.add('provinceRow', [p], provinceRow(p));
for (const r of [null, { ok: true }, { ok: false, reason: 'noplace' }, { reason: 'other' }]) c.add('takeWords', [!!r?.ok, r?.reason ?? null, 'The Ring'], takeWords(r, 'The Ring'));
console.log(`scenerules scenes_quest: ${c.write('scenes_quest.json')} cases`);
