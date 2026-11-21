// A searched object's words by searcher: whose they are, the strangers' kept and adopted, the records published and
// the server's word between outcome and find (search_room.rs), through createSearchRoom with a fixed party lens.
import { createSearchRoom } from '../../../src/scenes/searchRoom.js';
import { setSearchParty, searchToldBy } from '../../../src/systems/searchables.js';
import { isRoomWord, validRoomWord } from '../../../src/systems/roomLoot.js';
import { peerHanded } from '../../../src/systems/peerWord.js';
import { validLootList } from '../../../src/systems/loot/loot.js';
import { NAME_MAX, sanitizeName } from '../../../src/net/wire.js';
import { sceneCases } from './cases.mjs';

const c = sceneCases();
const peers = { p1: 'pal', p2: 'str', p3: 'me1', p4: '' };
setSearchParty({ self: () => 'me1', selfName: () => 'Mine', inParty: (a) => a === 'pal' || a === 'pal2', nameOf: (a) => (a === 'pal' ? 'Palo' : null), acctOfPeer: (id) => peers[id] });

const gold = (n) => ({ group: 'Currency', templateIndex: 276, stackCount: n });
const dagger = { group: 'Weapons', templateIndex: 4, name: 'Dagger' };
const legacy = (o) => ({ r: [gold(5)], ...o });
const room = (o) => ({ g: 3, lv: 10, tm: 77, h: 'abc1', b: [gold(5), dagger], ...o });
const recs = [
  legacy({ by: 'me1', t: 10 }),
  legacy({ by: 'pal', bn: 'Palo', t: 10 }),
  legacy({ by: 'pal', bn: 'Bad<Name>', t: 10 }),
  legacy({ by: 'str', bn: 'Stran', t: 500 }),
  legacy({ by: 'str', t: 5000 }),
  legacy({ t: 20 }),
  legacy({ by: '', t: 20 }),
  legacy({ by: 'x'.repeat(129), t: 20 }),
  legacy({ by: 'str2', r: [gold(1), gold(2), gold(3), gold(4), gold(5)] }),
  legacy({ by: 'str3', r: 'junk' }),
  room({ by: 'str' }),
  room({ by: 'str', g: 3, h: 'abc1', t: 900 }),
  room({ by: 'str', g: 4, h: 'abc2', n: 2, t: 900 }),
  room({ by: 'str4', b: [gold(5)], h: 'abc3' }),
  room({ by: 'str5', h: 'zz9', n: 1 }),
  room({ by: 'str6', b: [gold(1), gold(2), gold(3), gold(4), gold(5)] }),
  room({ by: 'pal2', t: 50 }),
  legacy({ by: 'str7', bn: 'Q'.repeat(30), t: 60 }),
];
const finds = recs.map((rec) => {
  const r = isRoomWord(rec) ? validRoomWord(rec) : null;
  const items = r ? (r.b ? peerHanded(r.b) : null) : peerHanded(validLootList(rec?.r));
  return [JSON.stringify(rec), { room: r, items: items ?? null }];
});
const accts = [null, 'me1', 'pal', 'pal2', 'str', 'str2', 'str3', 'str4', 'str5', 'str6', 'str7'];
const names = [null, 'Palo', 'Stran', 'Bad<Name>', 'Q'.repeat(30), 'Mine'];
const told = [];
for (const a of accts) for (const n of names) told.push([`${a}|${n}`, searchToldBy(a, n)]);
const nameOk = names.filter(Boolean).map((n) => [n, n.length > 0 && n.length <= NAME_MAX && sanitizeName(n) === n]);

const scripts = [
  [['whose', 0, null], ['whose', 1, null], ['whose', 2, null], ['whose', 3, null], ['whose', 5, 'p1'], ['whose', 5, 'p2'], ['whose', 5, 'p3'], ['whose', 5, 'p4'], ['whose', 6, 'p1'], ['whose', 7, 'p3']],
  [['ours', 'srch:1', 3, 'p2', 1000], ['ours', 'srch:1', 4, 'p2', 1000], ['ours', 'srch:1', 5, null, 1000], ['ours', 'srch:1', 5, 'p9', 1000], ['records', null, 1000], ['records', 'srch:1', 1000], ['records', null, 2000]],
  [['ours', 'srch:2', 8, null, 100], ['ours', 'srch:2', 9, null, 100], ['ours', 'srch:2', 10, null, 100], ['ours', 'srch:2', 11, null, 100], ['ours', 'srch:2', 12, null, 100], ['ours', 'srch:2', 13, null, 100], ['ours', 'srch:2', 14, null, null], ['ours', 'srch:2', 15, null, 100], ['ours', 'srch:2', 17, null, 100], ['records', null, 100]],
  [['ours', 'srch:3', 3, null, 600], ['ours', 'srch:3', 10, null, 600], ['ours', 'srch:3', 13, null, 600], ['ours', 'srch:3', 14, null, 600], ['ours', 'srch:3', 17, null, 600], ['records', null, 600]],
  [['ours', 'srch:4', 16, null, 60], ['ours', 'srch:4', 1, null, 60], ['adopt', 4, 60], ['records', null, 60]],
  [['mine'], ['fields', { by: 'me1', bn: 'Mine' }], ['fields', { by: '', bn: 'Mine' }], ['fields', { by: 'pal', bn: 'Bad<Name>' }], ['fields', null], ['fields', { by: 7, bn: 'Mine' }]],
  [['outcome', null, false], ['own'], ['outcome', null, true], ['outcome', { o: 'gold', items: [gold(3)] }, false], ['find'], ['find'], ['own'], ['own'], ['outcome', { o: 'x' }, true], ['own'], ['find']],
];
for (let n = 0; n < 30; n++) scripts.push([['ours', `srch:${n % 3}`, 3 + (n % 2) * 7, n % 4 ? null : 'p2', 100 + n]]);
const many = [];
for (let n = 0; n < 30; n++) many.push(['ours', `srch:${n}`, 3, null, 100]);
many.push(['records', null, 100]);
scripts.push(many);

for (const ops of scripts) {
  let now = 0;
  const host = { respawnDue: (t, at) => Number.isFinite(t) && at - t > 1000, wallNow: () => now };
  const sr = createSearchRoom(host);
  const out = [];
  for (const [op, a, b, d, e] of ops) {
    if (op === 'whose') out.push(sr.whose(recs[a], b));
    else if (op === 'ours') { now = e; out.push(sr.ours(a, recs[b], d)); }
    else if (op === 'adopt') { now = b; const landed = []; sr.adopt(a, (rec, from) => landed.push([rec, from])); out.push(landed); }
    else if (op === 'records') { now = b; out.push(sr.records((k) => k === a)); }
    else if (op === 'mine') out.push(sr.mine());
    else if (op === 'fields') out.push(sr.fields(a));
    else if (op === 'outcome') out.push(sr.outcomeOf({ key: 'k' }, 'L', b) ?? null);
    else if (op === 'find') out.push(sr.findOf());
    else out.push(sr.own());
  }
  c.add('searchRoom', [ops.map((o) => (o[0] === 'outcome' ? o : o)), recs, finds, told, nameOk], out);
}
console.log('scenes_search', c.write('scenes_search.json'));
