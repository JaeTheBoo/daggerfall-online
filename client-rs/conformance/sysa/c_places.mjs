// Part c's doors and windows (crates/dfo-sysa): the Identify pass the trade window asks, an instance door's quests and
// rows, and the inventory window's session rules, each run on the real JS for tests/c_places.rs. Seeded draws only.
import { sysaCases } from './cases.mjs';
import { identifyServed, identifyCast, identifyTold } from '../../../src/systems/identifyAsk.js';
import { setSoulHome } from '../../../src/systems/soulHome.js';
import { setDeedDoor } from '../../../src/systems/deedDoor.js';
import { setServedCasts } from '../../../src/systems/servedCasts.js';
import * as ip from '../../../src/systems/instancePlaces.js';
import * as inv from '../../../src/systems/inventorySession.js';

const { add, write } = sysaCases();
function rng(seed) {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}
const R = rng(1120);
const pick = (l) => l[Math.floor(R() * l.length)];
const int = (lo, hi) => lo + Math.floor(R() * (hi - lo + 1));
const hex = (n) => Array.from({ length: n }, () => '0123456789abcdef'[int(0, 15)]).join('');
const clone = (v) => JSON.parse(JSON.stringify(v ?? null));

// ---- identifyAsk.js: the served doors, then the pass (the page's draws recorded)
const told = [];
for (let i = 0; i < 80; i++) {
  const s = { home: R() < 0.8, deed: R() < 0.8, casts: R() < 0.8 };
  setSoulHome(s.home);
  setDeedDoor(s.deed ? { live: () => true, send: (d) => { told.push(d); return true; } } : null);
  setServedCasts(s.casts ? {} : null);
  const n = R() < 0.1 ? 0 : int(1, 5);
  const staged = Array.from({ length: n }, () => {
    const it = { group: 'Weapons', templateIndex: int(100, 120) };
    if (R() < 0.85) it.uid = R() < 0.1 ? hex(15) : R() < 0.05 ? hex(16).toUpperCase() : hex(16);
    if (R() < 0.3) it.isIdentified = true;
    return it;
  });
  const chance = int(0, 100);
  const draws = [];
  const real = Math.random;
  Math.random = () => { const r = R(); draws.push(r); return r; };
  const before = clone(staged);
  told.length = 0;
  const served = identifyServed(staged);
  const out = identifyCast(staged, chance);
  Math.random = real;
  add('identify', [s, before, chance, draws], {
    served,
    successCount: out.successCount, total: out.total, spendMagicka: out.spendMagicka, said: out.said,
    identified: out.identified.map((it) => staged.indexOf(it)),
    deed: told[0] ? { k: told[0].k, u: told[0].u } : null, // the door's own stamp and count are deedDoor.js's
  });
}
for (const f of [{ w: 'idfy', s: 2, n: 3 }, { w: 'idfy', s: 0, n: 0 }, { w: 'idfy', s: 1.5, n: 2 }, { w: 'idfy', s: '1', n: 2 }, { w: 'x', s: 1, n: 1 }, null])
  add('identifyTold', [f], (() => { let said = null; const r = identifyTold(f); return r; })());

// ---- instancePlaces.js
const site = () => ({ siteType: pick([2, 3, 3, 1]), mapId: pick([0, 77, 77, 4294967373, -5, 'x', 12.7]), buildingKey: pick([0, 9, 9, 12, -3]) });
const place = () => ({
  isPlace: R() < 0.85,
  siteDetails: R() < 0.1 ? null : { siteType: pick([2, 3, 1, '3']), mapId: pick([77, '77', 4294967373, 5, null]), buildingKey: pick([9, '9', 12, undefined]), unseated: R() < 0.1 ? {} : undefined },
});
const quest = (uid) => {
  const q = { uid, resources: Array.from({ length: int(0, 3) }, place) };
  if (R() < 0.1) q.questComplete = true;
  if (R() < 0.05) q.questTombstoned = 1;
  if (R() < 0.1) q.shelvedAt = R() < 0.5 ? 5 : null;
  if (R() < 0.05) q.uid = 'u';
  return q;
};
for (let i = 0; i < 120; i++) {
  const quests = Array.from({ length: int(0, 5) }, () => quest(int(1, 40)));
  const machine = { quests: new Map(quests.map((q, k) => [k, { ...q, resources: new Map(q.resources.map((r, j) => [j, r])) }])) };
  const st = site();
  const at = ip.questsAtSite(machine, st);
  const all = [...machine.quests.values()];
  const op = ip.openerQuestOf(machine, st);
  add('questsAtSite', [JSON.parse(JSON.stringify(quests)), st], [at.map((q) => all.indexOf(q)), op ? all.indexOf(op) : null]);
}
for (const e of [undefined, 'abcd0123', 'ABCD0123', 'abc', 5]) {
  const q = e === undefined ? {} : { instanceEpoch: e };
  add('questInstanceEpoch', [clone(q)], ip.questInstanceEpoch(q, () => (e === 5 ? 'nothex' : 'feedbeef')));
}
add('questInstanceEpoch', [null], ip.questInstanceEpoch(null));
for (let i = 0; i < 30; i++) {
  const mid = pick([77, 78]);
  const rows = Array.from({ length: int(0, 4) }, () => ({ line: 'L', id: 'r1', place: R() < 0.8 ? { mapId: pick([77, 78, '77']), dungeon: R() < 0.8 ? { size: pick(['full', 'small', undefined]) } : undefined } : undefined }));
  const s = { mapId: mid, relaid: pick([true, false, 1]) };
  const got = ip.remainsWholeAt(rows, s);
  add('remainsWholeAt', [rows, s], got.map((r) => rows.indexOf(r)));
}
for (const row of [{ line: 'L1', id: 'r1' }, { line: 'abc', id: 'r2' }, { line: '', id: 'x' }, { line: 'L', id: 0 }, null, { line: 'ä', id: 7 }])
  add('remainsInstanceEpoch', [row], await ip.remainsInstanceEpoch(row));
for (const o of [true, false]) for (const b of ['full', 'small', undefined]) add('questMountsHere', [o, b ?? null], ip.questMountsHere({ online: o, builtSize: b }));
for (let m = 0; m < 8; m++) {
  const [a, b, c] = [!!(m & 1), !!(m & 2), !!(m & 4)];
  add('questDungeonWhole', [a, b, c], ip.questDungeonWhole({ online: a, instanceOk: b, questHere: c }));
  add('startPublicShut', [a, b, c], ip.startPublicShut({ startLair: a, questHere: b, relaid: c }));
}
const base = 'dungeon:m77';
const room = (b, o, e) => `${b}.i${o}.${e}`;
for (let i = 0; i < 80; i++) {
  const owners = Array.from({ length: 4 }, () => hex(16));
  const members = Array.from({ length: int(0, 5) }, (_, k) => {
    const m = { acct: R() < 0.9 ? `a${k}` : 7, name: R() < 0.9 ? `N${k}` : undefined };
    if (R() < 0.85) m.p = { ins: R() < 0.8 ? room(pick([base, base, 'dungeon:m78']), pick(owners), pick(['00000001', '00000002'])) : pick(['x', null]) };
    if (R() < 0.15) m.online = false;
    return m;
  });
  const ownerOf = (acct) => (typeof acct === 'string' ? owners[Number(acct.slice(1)) % 4] : null);
  const stood = R() < 0.4 ? { base: pick([base, 'dungeon:m78']), owner: pick(owners), epoch: '00000003' } : null;
  const b = pick([base, base, '', null]);
  add('partnerInstances', [members, b, owners, stood], ip.partnerInstances(members, b, ownerOf, stood));
}
for (let i = 0; i < 150; i++) {
  const partners = Array.from({ length: int(0, 11) }, (_, k) => ({ acct: `a${k}`, name: `N${k}`, owner: hex(16), epoch: hex(8) }));
  const o = {
    online: R() < 0.9, instanceOk: R() < 0.9, isHold: R() < 0.2, questHere: R() < 0.5, relaid: R() < 0.5,
    partners, castle: R() < 0.3 ? { owner: pick(['g1', '']), epoch: pick(['e1', '']) } : null, startLair: R() < 0.2,
  };
  add('instanceOffer', [o], ip.instanceOffer(o));
}

// ---- inventorySession.js
const items = () => Array.from({ length: int(0, 4) }, () => ({ group: pick(['Transportation', 'UselessItems2', 'Weapons']), templateIndex: pick([93, 94, 600, 5, 95]) }));
const access = (allowed) => (ctx) => ({ allowed: allowed[ctx], denialMessage: `no ${ctx}` });
for (let i = 0; i < 250; i++) {
  const it = items();
  const lootOn = R() < 0.5;
  const loot = lootOn
    ? {
        playerOwned: R() < 0.5, storage: R() < 0.5 ? true : pick([1, false]), items: () => [],
        ...(R() < 0.3 ? { commit: () => {} } : {}),
        ...(R() < 0.6 ? (() => { const cap = pick([{ kg: 40, name: 'Chest' }, { kg: Infinity, name: 'x' }, null]); return { capacity: () => cap }; })() : {}),
        ...(R() < 0.7 ? { textureArchive: pick([204, 205, 216, 0, 999]), textureRecord: pick([1, 11, 3, 0, 45, 7]) } : {}),
        ...(R() < 0.3 ? { stolenFrom: new Set() } : {}),
      }
    : null;
  const allowed = [R() < 0.6, R() < 0.6, R() < 0.6];
  const cart = R() < 0.4 ? { select: R() < 0.5, allowed } : null;
  const dungeon = R() < 0.6 ? { wagonPrompt: R() < 0.3, inside: R() < 0.6, near: R() < 0.5 } : null;
  const chooseOne = R() < 0.2 ? { items: [] } : null;
  const dropRefusal = R() < 0.3 ? { reason: 'here' } : null;
  const storeRefusal = R() < 0.5 ? (R() < 0.5 ? { reason: 'store' } : null) : undefined;
  const deps = {
    loot, chooseOne, items: () => it, entity: { items: it },
    horseCart: cart ? () => ({ consumeWagonSelectionRequest: () => cart.select, canAccessWagonStorage: access(allowed) }) : undefined,
    dungeon: dungeon ? { wagonPrompt: dungeon.wagonPrompt, inside: dungeon.inside, nearExit: () => dungeon.near } : undefined,
    dropRefusal: () => dropRefusal,
    ...(storeRefusal !== undefined ? { storeRefusal: () => storeRefusal } : {}),
  };
  const state = { usingWagon: R() < 0.4, usingBag: R() < 0.3, chooseOne: R() < 0.2 ? { items: [] } : null, allowDungeonWagonAccess: R() < 0.5, dungeonExitAccessGranted: R() < 0.5 };
  const icon = R() < 0.8 ? { archive: pick([204, 205, 207, 209, 211, 216, 300]), texture: pick([-1, 0, 3, 9, 24, 40]) } : null;
  const by = pick([0, 1, -1, 3]);
  const lootW = loot ? { ...loot, commits: typeof loot.commit === 'function', capacity: loot.capacity ? loot.capacity() : undefined, stolenFrom: loot.stolenFrom instanceof Set, items: undefined } : null;
  if (lootW && lootW.capacity && !Number.isFinite(lootW.capacity.kg)) lootW.capacity = { kg: null, name: lootW.capacity.name, inf: true };
  const wear = R() < 0.5, inPack = R() < 0.5;
  const dropped = Array.from({ length: int(0, 2) }, () => ({ d: 1 }));
  const contents = Array.from({ length: int(0, 2) }, () => ({ c: 1 }));
  let dropCall = null;
  const closeDeps = { ...deps, loot: loot ? { ...loot, items: () => contents, closed: () => {} } : null, onDrop: (d, rec) => { dropCall = { n: d.length, rec }; } };
  const cState = { dropped: [...dropped], dropIcon: icon };
  const [nDropped, nContents] = [dropped.length, contents.length];
  const want = {
    open: inv.openState(deps),
    ground: inv.groundRefusalOf(deps, state),
    store: inv.storeRefusalOf(deps, state) ?? null,
    capacity: inv.storeCapacityOf(deps, state),
    type: inv.remoteTargetType(deps, state),
    theft: inv.theftTarget(deps, state) != null,
    openIcon: inv.openDropIcon(deps, chooseOne),
    canChange: inv.canChangeDropIcon(deps, state),
    cycle: icon ? inv.cycleDropIcon(icon, by) : null,
    record: icon ? inv.dropIconRecord(icon.archive, icon.texture) : null,
    wagon: inv.planWagonToggle(deps, state),
    bag: inv.planBagToggle(deps, state),
    chestAct: inv.chestActRefusal(deps, { wear, item: inPack ? it[0] ?? 'x' : 'y' }),
    transport: [inv.transportItem(it, 'mount'), inv.transportItem(it, 'wagon')].map((x) => (x ? it.indexOf(x) : null)),
    hasCart: inv.hasCart(it), hasHorse: inv.hasHorse(it), hasBag: inv.hasMaterialsBag(it),
  };
  if (want.chestAct && !inPack) want.chestAct = { reason: want.chestAct.reason, text: want.chestAct.text };
  inv.closeSession(closeDeps, cState);
  want.close = dropCall;
  add('inventory', [{ items: it, loot: lootW, chooseOne: !!chooseOne, cart, dungeon, dropRefusal, storeRefusal: storeRefusal === undefined ? 'none' : storeRefusal, state: { ...state, chooseOne: !!state.chooseOne }, icon, by, wear, inPack: inPack && it.length > 0, dropped: nDropped, contents: nContents }], JSON.parse(JSON.stringify(want, (_k, v) => (v instanceof Set ? true : v))));
}
for (const g of [{ saving: true }, { saved: true }, {}])
  for (const pending of [true, false]) {
    const gate = { ...g };
    const loot = { finish: () => (pending ? Promise.resolve() : undefined), busy: 'Saving...' };
    add('holdChestSave', [g, pending], [inv.holdChestSave(gate, loot, () => {}), { saving: !!gate.saving, saved: !!gate.saved }]);
  }
add('refusals', [], [inv.WAGON_REFUSAL.noWagon.text, inv.WAGON_REFUSAL.exitTooFar.text, inv.CHEST_ALONE_REFUSAL.text, inv.CHEST_ACT_REFUSAL.text]);

console.log(`sysa c_places: ${write('c_places.json')} cases`);
