// The generator group's wire leaves: a grant's id (grantUid.js), a server-held body's quest pieces (serverBodies.js),
// what reached a body alive (lifeAdds.js) and a peer's foe's body on the wire (net/bodyLoot.js).
import { lootCases } from './cases.mjs';

const src = '../../../src/';
await import('../items/boot.mjs');
const { grantUid, grantUidKey } = await import(`${src}systems/loot/grantUid.js`);
const { isQuestPiece } = await import(`${src}systems/loot/serverBodies.js`);
const { lootBuiltOf, lifeAddsOf } = await import(`${src}systems/loot/lifeAdds.js`);
const bl = await import(`${src}net/bodyLoot.js`);
const { seededRolls } = await import(`${src}systems/seededRolls.js`);

const c = lootCases();
const word = (d) => (d ? { g: d.g, l: d.l, x: d.x.toString(16), c: [...d.c] } : null);

// ---- grantUid ----
for (let s = 0; s < 300; s++) {
  const r = seededRolls(`gu${s}`);
  const g = {
    room: ['r1', 'dungeon|12,7', 'Tamriel past the Bay 3,2', ''][s % 4],
    canon: `c${Math.floor(r() * 100)}`,
    g: Math.floor(r() * 2 ** 30),
    bonus: r() < 0.5,
    p: s % 3 === 0 ? `peer:st:${s}` : Math.floor(r() * 255),
    ci: s % 5 === 0 ? null : `r${'0123456789abcdef0123'}`,
    before: s % 4 === 0 ? Math.floor(r() * 50) : null,
  };
  c.add('grantUid', [g], { key: grantUidKey(g.room, g.canon, g.g, g.bonus, g.p, g.ci, g.before), uid: grantUid(g) });
}

// ---- serverBodies ----
for (const it of [{}, { questItem: true }, { questItem: 1 }, { questClone: true }, { questKey: 'q' }, { questKey: 5 }, { questKey: '' }])
  c.add('isQuestPiece', [it], isQuestPiece(it));

// ---- lifeAdds ----
for (let s = 0; s < 60; s++) {
  const r = seededRolls(`la${s}`);
  const items = Array.from({ length: 1 + Math.floor(r() * 5) }, (_, i) =>
    r() < 0.5 ? { group: 'Weapons', templateIndex: 131, stackCount: 1 + Math.floor(r() * 9), id: i } : { group: 'Gems', templateIndex: 128, id: i },
  );
  const entity = { items };
  const built = lootBuiltOf(entity);
  const ops = [];
  for (let k = 0; k < 4; k++) {
    const op = Math.floor(r() * 4);
    if (op === 0) entity.items.push({ group: 'Weapons', templateIndex: 131, stackCount: 3, id: 100 + k });
    else if (op === 1 && entity.items.length) {
      const at = Math.floor(r() * entity.items.length);
      if (entity.items[at].stackCount) entity.items[at].stackCount += 2;
    } else if (op === 2 && entity.items.length) entity.items.splice(Math.floor(r() * entity.items.length), 1);
    else if (op === 3) entity.items.push({ group: 'MiscItems', templateIndex: 275, value: 5, id: 200 + k }); // a letter never rides
    ops.push(op);
  }
  const replaced = s % 10 === 9;
  const foe = { _lootBuilt: built, entity: replaced ? { items: [...entity.items] } : entity };
  c.add('lifeAddsOf', [built ? [...built.counts].map(([it, n]) => [it.id, n]) : null, entity.items, replaced], lifeAddsOf(foe));
}

// ---- the digest ----
const words = [
  { g: 1, l: 3, x: '0' }, { g: 1, l: 3, x: '5' }, { g: 0, l: 0, x: '' }, { g: 0, l: 0, x: '0' }, { g: 0, l: 0, x: '00' },
  { g: 2, l: 255, x: 'f'.repeat(64) }, { g: 2, l: 255, x: 'f'.repeat(65) }, { g: 2, l: 8, x: 'FF' }, { g: 2, l: 8, x: 'ff' },
  { g: -1, l: 3, x: '1' }, { g: 1.5, l: 3, x: '1' }, { g: 2 ** 53, l: 3, x: '1' }, { g: 1, l: 256, x: '1' }, { g: 1, l: 3, x: 1 },
  { g: 1, l: 4, x: '1', c: [[0, 3], [1, 65535]] }, { g: 1, l: 4, x: '1', c: [[4, 3]] }, { g: 1, l: 4, x: '1', c: [[0, 0]] },
  { g: 1, l: 4, x: '1', c: [[0, 3], [0, 2]] }, { g: 1, l: 4, x: '1', c: null }, { g: 1, l: 4, x: '1', c: [[0]] },
  { g: 1, l: 4, x: '1', c: 'x' }, [1, 2], null, 'w', { g: 3, l: 100, x: '8000000000000000000000001' },
];
for (const w of words) c.add('validDigest', [w], word(bl.validDigest(w)));
for (const e of [[1, 2, 3, '1'], [1, 2, 3, '1', [[0, 2]]], [1e9 + 1, 2, 3, '1'], [-1, 2, 3, '1'], [1, 2, 3], 'x', [5, 0, 255, 'abc', []]])
  c.add('validDigestEntry', [e], ((v) => (v ? { i: v.i, digest: word(v.digest) } : null))(bl.validDigestEntry(e)));
for (let s = 0; s < 200; s++) {
  const r = seededRolls(`dg${s}`);
  const mk = () => {
    const l = Math.floor(r() * 40);
    const taken = new Set(Array.from({ length: Math.floor(r() * 6) }, () => Math.floor(r() * (l + 2))));
    const counts = new Map(Array.from({ length: Math.floor(r() * 4) }, () => [Math.floor(r() * (l + 1)), 1 + Math.floor(r() * 20)]));
    return { l, taken: [...taken], counts: [...counts] };
  };
  const a = mk(), b = mk();
  const wa = bl.digestWord(7, a.l, new Set(a.taken), new Map(a.counts));
  const wb = bl.digestWord(7, b.l, new Set(b.taken), new Map(b.counts));
  const da = bl.validDigest(wa), db = bl.validDigest(wb);
  const merged = da && db ? (() => { const ch = bl.mergeDigest(da, db); return { changed: ch, d: word(da) }; })() : null;
  c.add('digest', [a, b, s], { wa, wb, ea: bl.digestEntry(s, wa), ka: bl.digestKey(wa), kb: bl.digestKey(wb), merged });
}
c.add('hexOfPlaces', [[0, 1, 4, 254, 255, -1, 2.5, 300]], bl.hexOfPlaces([0, 1, 4, 254, 255, -1, 2.5, 300]));

// ---- the frames ----
for (const bp of [[1, 2, 2, -1, 255, 254, 1.5, 'x'], Array.from({ length: 80 }, (_, i) => i), 'no', null])
  c.add('validPeek', [bp], bl.validPeek(bp));
const claimsIn = [
  { id: 'me:st:1', p: 0, n: 1 }, { id: 'me:st:1', p: 1, n: 1 }, { id: 'you:st:2', p: 0, n: 1 }, { id: 'me:st:3', p: 255, n: 1 },
  { id: 'me:st:4', p: 3, n: 0 }, { id: 'me:st:5', p: 3, n: 65536 }, { id: 'me', p: 3, n: 2 }, { id: 'me:st:6', p: 3, n: 2.5 },
  null, 'x', { id: 'me:st:7', p: 4, n: 65535, extra: 1 }, { id: 'me:st:8!', p: 1, n: 1 },
];
c.add('validClaims', [claimsIn, 'me'], bl.validClaims(claimsIn, 'me'));
c.add('validClaims', [Array.from({ length: 40 }, (_, i) => ({ id: `me:a:${i}`, p: i, n: 1 })), 'me'], bl.validClaims(Array.from({ length: 40 }, (_, i) => ({ id: `me:a:${i}`, p: i, n: 1 })), 'me'));
c.add('validClaims', ['no', 'me'], bl.validClaims('no', 'me'));
const verdictsIn = [['me:s:1', 1], ['me:s:2', 0, 1], ['me:s:3', 0, 2], ['x', 1], ['me:s:4', -1], ['me:s:5', 1.5], ['me:s:6'], 'z', ['me:s:7', 65535, 1, 4]];
c.add('validVerdicts', [verdictsIn], bl.validVerdicts(verdictsIn));
const recsIn = [[0, { a: 1 }], [1, [1]], [2, 'x'], [256, { a: 1 }], [3, null], [4], [5, { b: 2 }, 3]];
c.add('validRecords', [recsIn], bl.validRecords(recsIn));
for (let s = 0; s < 40; s++) {
  const r = seededRolls(`pg${s}`);
  const records = Array.from({ length: 30 }, (_, i) => (r() < 0.8 ? { name: 'x'.repeat(Math.floor(r() * 3000)), i } : undefined));
  const places = Array.from({ length: 20 }, () => Math.floor(r() * 32));
  c.add('pageOfRecords', [places, records.map((x) => x ?? null), 4000], bl.pageOfRecords(places, records, 4000));
}
c.add('peekFrame', [], bl.peekFrame('p1', null, 3, [1, 2]));
c.add('claimsFrame', [], bl.claimsFrame('p1', 'k', 3, 9, [{ id: 'me:s:1', p: 2, n: 5, x: 1 }]));
c.add('answerFrame', [], bl.answerFrame('p1', 'k', 3, { g: 1, l: 2, x: '1' }, [[1, { a: 1 }]]));
c.add('verdictFrame', [], bl.verdictFrame('p1', 'k', 3, null, [['me:s:1', 2]]));
c.add('verdictFrame2', [], bl.verdictFrame('p1', null, 3, { g: 1, l: 2, x: '1', c: [[1, 2]] }, [['me:s:1', 2]]));

// ---- a record ----
const recs = [
  { group: 'Weapons', templateIndex: 113, material: 2, value: 5 }, { group: 'Weapons', templateIndex: 113, bound: true },
  { group: 'MiscItems', templateIndex: 275, value: 1e12 }, { group: 'Nope', templateIndex: 99999 }, { group: 'Gems', templateIndex: 128, name: 'g'.repeat(20000) },
  { group: 'Gems', templateIndex: 128, stackCount: 0 }, { group: 'Gems', templateIndex: 128, stackCount: 3, equipSlot: 4 }, 'x', null,
];
for (const rec of recs) {
  const read = bl.readRecord(rec);
  c.add('readRecord', [rec], read === bl.BAD ? 'BAD' : read === bl.HIDDEN ? 'HIDDEN' : read);
  if (rec && typeof rec === 'object') c.add('shareableRecord', [rec], bl.shareableRecord(rec));
}
for (const [w, items] of [
  [null, []], [{ g: 1, l: 3, x: '2' }, ['P', undefined, 'P']], [{ g: 1, l: 3, x: '2' }, ['P', 'B', 'P']], [{ g: 1, l: 3, x: '0' }, ['P', 'H', 'P']],
  [{ g: 1, l: 3, x: '0' }, ['P', undefined, undefined]], [{ g: 1, l: 4, x: '0' }, ['P']],
]) {
  const d = w ? bl.validDigest(w) : null;
  const its = items.map((x) => (x === 'B' ? bl.BAD : x === 'H' ? bl.HIDDEN : x === 'P' ? {} : undefined));
  c.add('bodyStateOf', [w, items.map((x) => x ?? null)], bl.bodyStateOf(d, its));
  if (d) c.add('placesLacking', [w, items.map((x) => x ?? null)], bl.placesLacking(d, its, 2));
}

// ---- the verdict ledger ----
for (let s = 0; s < 30; s++) {
  const r = seededRolls(`vl${s}`);
  const led = bl.makeVerdictLedger({ keepMs: 1000, max: 5 });
  const steps = [];
  let now = 0;
  for (let k = 0; k < 30; k++) {
    now += Math.floor(r() * 300);
    const id = `p:s:${Math.floor(r() * 8)}`;
    if (r() < 0.5) {
      led.set(id, { to: 'x', i: k, bg: 1, p: k % 3, g: k % 2 }, now);
      steps.push(['set', id, k, now, led.size]);
    } else {
      const e = led.get(id, now);
      steps.push(['get', id, now, e ? { i: e.i, at: e.at } : null, led.size]);
    }
  }
  c.add('verdictLedger', [`vl${s}`], steps);
}

console.log(`loot gen-wire: ${c.write('gen-wire.json')} cases`);
