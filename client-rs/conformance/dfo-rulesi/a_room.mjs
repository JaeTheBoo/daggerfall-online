// The room's claim law (src/systems/roomLoot.js) and a building's shelf law (src/world/interior/interiorShared.js)
// against the Rust (crates/dfo-rulesi room_claims, interior_shelf). A claim script runs its ops on one state and
// records the state after each; the item law is an input (each record's projected list rides the case).
import {
  mergeRoomWord, judgeRoomClaim, composeRoomView, roomClaimOrder, roomWord, claimWord, recentAnswers, carriedBase,
} from '../../../src/systems/roomLoot.js';
import {
  interiorLootRecords, applyInteriorLoot, composeInteriorShared, applyInteriorShared, interiorActionRecords,
} from '../../../src/world/interior/interiorShared.js';
import { validActionRecord } from '../../../src/world/actionSystem.js';
import { validLootList } from '../../../src/systems/loot/loot.js';
import { peerHanded, neverPeerHanded } from '../../../src/systems/peerWord.js';
import { rulesiCases, mulberry32 } from './cases.mjs';

const { add, write } = rulesiCases();
const rng = mulberry32(81);
const pick = (a) => a[Math.floor(rng() * a.length)];
const int = (n) => Math.floor(rng() * n);

/** A deep copy that keeps NaN (as the fixture's tag), where JSON would write null. */
const snap = (v) => JSON.parse(JSON.stringify(v, (_k, x) => (typeof x === 'number' && Number.isNaN(x) ? '#num:NaN' : x)));
// each op's answer is copied as it is made: the live base pieces move under later composes
const ser = (st) =>
  st && {
    terms: st.terms,
    taken: [...st.taken],
    counts: [...st.counts],
    stored: st.stored,
    ids: st.ids,
    answers: [...st.answers],
    claims: [...st.claims],
    base: st.base,
  };
let uid = 0;
const piece = (i) => {
  const it = { group: pick([2, 3, 4]), templateIndex: int(30), material: pick([0, 1, 2]), name: `u${++uid}` };
  if (rng() < 0.5) it.stackCount = 1 + int(5);
  if (rng() < 0.2) it.bound = true;
  if (rng() < 0.2) it.stolen = true;
  if (rng() < 0.2) it.enchantments = [1, 2];
  it.tag = i;
  return it;
};
const admit = (it) => !it.bound;
/** A piece validLootList reads (a known template, no fields it refuses). */
const plain = (i) => {
  const it = { templateIndex: pick([3, 3, 100, 120]), tag: i, name: `u${++uid}` };
  if (rng() < 0.5) it.stackCount = 1 + int(5);
  if (rng() < 0.2) it.bound = true;
  if (rng() < 0.2) it.stolen = true;
  return it;
};

// ── claim scripts ──
for (let s = 0; s < 36; s++) {
  let st = null;
  const ops = [];
  const out = [];
  const carried = rng() < 0.5;
  const computed = [piece(0), piece(1), piece(2), piece(3)];
  const computedFull = computed.map((it) => (Number.isInteger(it.stackCount) ? it.stackCount : null));
  let claimN = 0;
  for (let k = 0; k < 16; k++) {
    const r = rng();
    if (r < 0.35 || !st) {
      const w = { g: pick([1, 2, 2, 3]), lv: pick([3, 5]), n: pick([1, 1, 2]), tm: pick([0, 50, 100, 100]) };
      if (carried) w.h = pick(['abc', 'abd']);
      if (carried && rng() < 0.6) w.b = [piece(10), piece(11), piece(12)];
      w.x = rng() < 0.4 ? [int(4), int(4)].filter((v, i, a) => a.indexOf(v) === i) : [];
      w.c = rng() < 0.4 ? [[int(4), 1 + int(3)]] : [];
      if (rng() < 0.4) {
        w.s = [piece(20), piece(21)];
        if (rng() < 0.7) w.si = [`p1:x:${int(9)}`, `p2:y:${int(9)}`];
      }
      w.q = rng() < 0.4 ? [{ id: `p3:z:${++claimN}`, p: int(4), n: 1 + int(3), tm: int(200) }] : [];
      w.a = rng() < 0.3 ? [{ id: `p4:w:${++claimN}`, it: piece(30), tm: int(200) }] : [];
      w.y = rng() < 0.3 ? [[`p3:z:${int(claimN + 1)}`, int(3)]] : [];
      const m = mergeRoomWord(st, w);
      st = m.state;
      ops.push(['merge', w]);
      out.push(snap({ changed: m.changed, answered: m.answered, st: ser(st) }));
    } else if (r < 0.75) {
      const kind = rng();
      let cl;
      if (kind < 0.45) cl = { id: `p5:c:${++claimN}`, p: int(5), n: 1 + int(4), tm: int(200) };
      else if (kind < 0.7) cl = { id: `p5:c:${++claimN}`, sp: pick([...st.ids, 'none']), n: 1 + int(4), tm: int(200) };
      else if (kind < 0.9) cl = { id: `p6:a:${++claimN}`, it: rng() < 0.1 ? null : piece(40), tm: int(200) };
      else cl = { id: `p5:c:${int(claimN + 1)}`, p: 0, n: 1, stale: rng() < 0.5 };
      const base = st.base ? st.base.items.length : computed.length;
      const full = st.base ? st.base.full : computedFull;
      const g = judgeRoomClaim(st, base, full, cl, admit);
      ops.push(['judge', base, full, cl]);
      out.push(snap({ g, st: ser(st) }));
    } else if (r < 0.9) {
      const base = st.base ? st.base.items : JSON.parse(JSON.stringify(computed));
      const full = st.base ? st.base.full : computedFull;
      const pending = {
        places: new Map(rng() < 0.5 ? [[int(4), 1 + int(2)]] : []),
        stored: new Map(rng() < 0.5 && st.ids.length ? [[st.ids[0], 1]] : []),
        puts: rng() < 0.5 ? [{ it: piece(50), id: 'p9:put:1' }] : [],
      };
      const personal = rng() < 0.5 ? [piece(60)] : [];
      const usesState = !!st.base;
      const args = [usesState ? null : base, full, personal, { places: [...pending.places], stored: [...pending.stored], puts: pending.puts }];
      const { list, seen } = composeRoomView(base, full, st, personal, pending);
      ops.push(['compose', ...JSON.parse(JSON.stringify(args))]);
      out.push(snap({ list, seen: list.map((it) => seen.get(it) ?? null), st: ser(st) }));
    } else {
      const h = st.base?.h ?? 'h1';
      const stored = { s: st.stored, si: st.ids };
      const t = pick([null, 12, NaN]);
      ops.push(['words', h, t]);
      out.push(snap({
        room: roomWord('loot:1', st, h, stored, t, recentAnswers(st), st.base ? st.base.records : null),
        claim: claimWord('loot:1', st, h, [...st.claims.values()].filter((c) => !('it' in c)), [...st.claims.values()].filter((c) => 'it' in c), t),
        recent: recentAnswers(st),
      }));
    }
  }
  add('claims', [ops], out);
}
{
  const claims = Array.from({ length: 30 }, (_, i) => ({ id: `p${int(9)}:s:${int(20)}`, tm: pick([0, 5, 5, 9, undefined]), i }));
  add('order', [claims], [...claims].sort(roomClaimOrder).map((c) => c.i));
}
for (let i = 0; i < 6; i++) {
  const recs = [piece(1), piece(2), { group: 1 }];
  add('carriedBase', [recs], carriedBase(recs));
}

// ── interiorShared: the shelf law ──
const target = (i) => (rng() < 0.15 ? null : { items: rng() < 0.2 ? null : [piece(i), piece(i + 1)], stockedDate: pick([undefined, 3, 7, NaN]) });
const building = () => ({ shelves: [target(0), target(2), target(4)], containers: [target(6), target(8)] });
const serB = (ctx) => ({ shelves: ctx.shelves, containers: ctx.containers });
const keys = ['shelf:0', 'shelf:1', 'shelf:2', 'shelf:3', 'container:0', 'container:1', 'shelf:01', 'bad', 'container:1'];
for (let s = 0; s < 40; s++) {
  const ctx = building();
  if (rng() < 0.3) ctx.shelves[0] = { items: Array.from({ length: 70 }, (_, i) => piece(i)), stockedDate: 2 };
  const tooBig = new Set(rng() < 0.5 ? ['shelf:0', 'shelf:1'] : []);
  const before = snap(serB(ctx));
  const tb0 = [...tooBig];
  const ks = keys.filter(() => rng() < 0.7);
  const never = [...ctx.shelves, ...ctx.containers].flatMap((t) => t?.items ?? []).filter(neverPeerHanded).map((it) => it.name);
  const recs = interiorLootRecords(ctx, ks, tooBig, null);
  add('lootRecords', [before, ks, tb0, never], { recs, tooBig: [...tooBig] });
}
// The item law as an input: `proj` is peerHanded(validLootList(r)) for each record as the JS answered it.
const projOf = (r) => peerHanded(validLootList(JSON.parse(JSON.stringify(r))));
for (let s = 0; s < 60; s++) {
  const ctx = building();
  const before = snap(serB(ctx));
  const list = Array.from({ length: 1 + int(5) }, () => ({
    k: pick(['shelf:0', 'shelf:1', 'shelf:2', 'container:0', 'container:1', 'container:9', 'shelf:00', 7]),
    r: rng() < 0.15 ? { not: 'a list' } : [plain(70), plain(71), plain(72)],
    d: pick([0, 2, 5, 5.5, 9, -1, 12, '3', null]),
  }));
  const proj = list.map((rec) => projOf(rec.r));
  const seen = new Set(rng() < 0.5 ? ['shelf:2'] : []);
  const unreadable = rng() < 0.5 ? new Set(['shelf:1']) : null;
  const openKey = pick([null, 'shelf:0', 'container:1']);
  const today = pick([null, 8, 3]);
  const ck = ['k70', 'k71'];
  const carried = rng() < 0.5 ? { keys: [pick(ck)], stowed: [pick(ck)], keyOf: (it) => (it.tag === 70 ? 'k70' : it.tag === 71 ? 'k71' : it.tag === 72 && it.group === 2 ? 'k70' : null) } : null;
  const args = [before, list, proj, [...seen], unreadable && [...unreadable], openKey, today, !!carried, carried && carried.keys, carried && carried.stowed];
  const n = applyInteriorLoot(ctx, JSON.parse(JSON.stringify(list)), { seen, openKey, today, unreadable, carried });
  add('applyLoot', args, { n, ctx: serB(ctx), seen: [...seen], unreadable: unreadable && [...unreadable] });
}
{
  const actions = [
    { key: 'door:1', state: 'end', t: 1, failedSkillLevel: 30 },
    { key: 'door:2', state: 'start', t: 0, lock: 12 },
  ];
  for (let s = 0; s < 12; s++) {
    const ctx = building();
    ctx.actions = { collectSaveData: () => JSON.parse(JSON.stringify(actions)) };
    const before = snap(serB(ctx));
    const never = [...ctx.shelves, ...ctx.containers].flatMap((t) => t?.items ?? []).filter(neverPeerHanded).map((it) => it.name);
    const seen = ['shelf:0', 'container:1', 'shelf:2'].filter(() => rng() < 0.7);
    const home = rng() < 0.2;
    const lk = pick(['interior:m5.9', null]);
    add('composeShared', [before, actions, lk, 'st1', seen, home, never],
      composeInteriorShared(ctx, { locationKey: lk, stamp: 'st1', seen: new Set(seen), tooBig: new Set(), home }));
    const ks = pick([['door:1', 'shelf:0'], ['door:9'], [], ['container:0', 'door:2']]);
    add('actionRecords', [before, actions, ks, lk, home, never],
      interiorActionRecords(ctx, ks, { locationKey: lk, tooBig: new Set(), home }));
  }
}
for (const r of [
  null, [], { key: 'd', state: 'end', t: 0.5 }, { key: '', state: 'end', t: 0 }, { key: 'd', state: 'up', t: 0 },
  { key: 'd', state: 'end', t: 2 }, { key: 'd', state: 'end', t: 1, lock: 3 }, { key: 'd', state: 'end', t: 1, lock: 300 },
  { key: 'd', state: 'end', t: 1, lock: 2.5 }, { key: 'd', state: 'end', t: 1, moveState: 'forward' },
  { key: 'd', state: 'end', t: 1, moveState: 'forward', moveT: 0.3 }, { key: 'd', state: 'end', t: 1, moveState: 'x' },
  { key: 'd', state: 'end', t: 1, moveState: 'end', moveT: 3 }, { key: 'x'.repeat(129), state: 'end', t: 1 },
  { key: 'd', state: 'end', t: 1, lock: null, extra: 1 },
])
  add('validAction', [r], validActionRecord(r));
{
  // applyInteriorShared: the memory refused (another building, its own stamp) or landed (actions projected)
  for (const [lk, stamp, home] of [['interior:m5.9', 'st2', false], ['interior:m5.8', 'st2', false], ['interior:m5.9', 'st1', false], ['interior:m5.9', 'st2', true]]) {
    const ctx = building();
    const restored = [];
    ctx.actions = { restoreSaveData: (a) => restored.push(...a) };
    const before = snap(serB(ctx));
    const shared = { locationKey: 'interior:m5.9', stamp: 'st1', world: { actions: [{ key: 'd', state: 'end', t: 1, failedSkillLevel: 2 }, { key: 'd' }], loot: [{ k: 'shelf:1', r: [plain(80)], d: 4 }] } };
    const proj = shared.world.loot.map((rec) => projOf(rec.r));
    const ok = applyInteriorShared(ctx, JSON.parse(JSON.stringify(shared)), { locationKey: lk, stamp, home, seen: new Set() });
    add('applyShared', [before, shared, lk, stamp, home, proj], { ok, acts: ok ? restored : null, ctx: serB(ctx) });
  }
}
console.log(`a_room: ${write('a_room.json')} cases`);
