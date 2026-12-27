// How an imprint is gained and kept. A known Legendary in the pack is destroyed for one use of its power, and the uses
// stack, one a Legendary. The count is the character's own: a server field only the gain and the imprint move, saved
// always, read clean. A save from before imprints were counted starts with one of each Legendary its codex found, once.
// The Reforge's Gain Imprint asks before it destroys. How a Rare spends an imprint is loot10_codex.test.js's; the
// home's side is test/server/homeheldcrafts.test.js's.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { setPref, _resetForTests } from '../../src/systems/uiPrefs.js';
import * as LR from '../../src/systems/loot/lootRarity.js';
import * as CX from '../../src/systems/loot/lootCodex.js';
import { imprintChargesFromCodex, CODEX_SAVE_VENDOR } from '../../src/systems/loot/lootImprint.js';
import { setLocked } from '../../src/systems/item/itemLock.js';
import { setRealmLocked } from '../../src/systems/item/itemBound.js';
import { snapshotPlayer, restorePlayer } from '../../src/systems/save/save.js';
import { SERVER_FIELDS, lawfulSet } from '../../src/net/realm/saveOwners.js';
import { actSetOf, BOOT_KIND } from '../../src/net/realm/actKinds.js';
import { applyServerFields } from '../../src/systems/serverFields.js';
import { createWeapon } from '../../src/combat/enemyEquipment.js';
import { welkyndShards } from '../../src/systems/gate/gateSpoils.js';
import { withDom } from '../invdrag.mjs';
import { REFORGE_CSS } from '../../src/ui/enhanced/enhancedPlusStyle.js';
import { mountReforgeWindow, GAIN_PRESS, GAIN_CONFIRM, GAIN_ASK, GAINED, GAIN_REFUSALS, IMPRINTS_NONE } from '../../src/ui/reforgeWindow.js';

const on = () => {
  _resetForTests();
  setPref('lootRarity', true);
  CX._resetCodexForTests();
  setRealmLocked(null);
};
const lcg = (seed) => () => {
  seed = (seed * 1103515245 + 12345) & 0x7fffffff;
  return (seed >>> 8) / 0x800000;
};
/** A known Legendary of record `id`, with the id `uid`. */
const legend = (id, uid = `u-${id}`) => {
  const rec = LR.legendaryById(id);
  return Object.assign(LR.applyRarity(createWeapon(rec.templates?.[0] ?? 113, 1), 'legendary', lcg(1), [rec]), { isIdentified: true, uid });
};
const rareSword = () => Object.assign(LR.applyRarity(createWeapon(120, 1), 'rare', lcg(5)), { isIdentified: true });
/** A codex as a save keeps it, with the Legendaries `ids` found. */
const codexOf = (ids) => ({ [CODEX_SAVE_VENDOR]: { legendary: Object.fromEntries(ids.map((id) => [id, 3])), aetheric: {}, gilded: {} } });
const kids = (n, cls) => (n?.children ?? []).flatMap((c) => [...(c.classList?.contains(cls) ? [c] : []), ...kids(c, cls)]);
const one = (n, cls) => kids(n, cls)[0] ?? null;
const textOf = (n) => `${n.textContent ?? ''}${(n.children ?? []).map(textOf).join('')}`;
const press = (btn) => btn.onclick({ stopPropagation() {} });

test('a Legendary destroyed gives one imprint of its power; the uses stack, one a Legendary; a piece no longer held gives none', () => {
  on();
  const [a, b, c] = [legend('nightwhisper', 'a'), legend('nightwhisper', 'b'), legend('wyrmbane', 'c')];
  const sword = rareSword();
  const me = { items: [a, sword, b, c], imprintCharges: {} };
  assert.deepEqual(CX.imprintGain(a, me), { ok: true, recordId: 'nightwhisper' });
  assert.deepEqual(me.items, [sword, b, c], 'the Legendary is gone, and nothing else');
  assert.deepEqual(me.imprintCharges, { nightwhisper: 1 });
  assert.deepEqual(CX.imprintGain(b, me), { ok: true, recordId: 'nightwhisper' });
  assert.deepEqual(CX.imprintGain(c, me), { ok: true, recordId: 'wyrmbane' });
  assert.deepEqual(me.imprintCharges, { nightwhisper: 2, wyrmbane: 1 }, 'three Legendaries, three uses');
  assert.equal(CX.imprintsHeld(me, 'nightwhisper'), 2);
  assert.deepEqual(CX.imprintGain(a, me), { ok: false, reason: 'gone' }, 'a piece already destroyed');
  assert.deepEqual([me.items, me.imprintCharges], [[sword], { nightwhisper: 2, wyrmbane: 1 }]);
});

test('a Legendary that cannot be destroyed for an imprint says why and nothing is taken; one bound by its nature may be', () => {
  on();
  const cases = [
    ['not', () => rareSword()],
    ['not', () => Object.assign(legend('nightwhisper'), { legendary: 'no-such-record' })],
    ['unknown', () => Object.assign(legend('nightwhisper'), { isIdentified: false })],
    ['quest', () => Object.assign(legend('nightwhisper'), { questItem: true })],
    ['gems', () => Object.assign(legend('nightwhisper'), { sockets: [LR.GEM_IDS[0]] })],
    ['worn', () => Object.assign(legend('nightwhisper'), { equipSlot: 'RightHand' })],
    ['locked', () => { const it = legend('nightwhisper'); setLocked(it, true); return it; }],
  ];
  for (const [why, make] of cases) {
    const it = make();
    const me = { items: [it], imprintCharges: { wyrmbane: 1 } };
    assert.equal(CX.imprintGainRefusal(it), why, why);
    assert.deepEqual(CX.imprintGain(it, me), { ok: false, reason: why });
    assert.deepEqual([me.items.length, me.imprintCharges], [1, { wyrmbane: 1 }], `${why}: nothing taken`);
  }
  const held = legend('nightwhisper', 'realm-held');
  setRealmLocked(['realm-held']);
  assert.equal(CX.imprintGainRefusal(held), 'held', 'a copy the realm locked');
  setRealmLocked(null);
  const bound = Object.assign(legend('nightwhisper'), { bound: true });
  assert.equal(CX.imprintGainRefusal(bound), null, 'its imprint stays with the character, as the piece would');
  setPref('lootRarity', false);
  assert.equal(CX.imprintGainRefusal(legend('nightwhisper')), 'off');
  _resetForTests();
});

test('a Rare spends one imprint; the last one spent leaves no entry, and with none held the imprint is refused', () => {
  on();
  const [s1, s2, s3] = [1, 2, 3].map((n) => Object.assign(rareSword(), { uid: `r${n}` }));
  const me = { items: [s1, s2, s3, welkyndShards(60)], imprintCharges: { nightwhisper: 2, wyrmbane: 1 }, goldPieces: 20_000 };
  assert.deepEqual(CX.imprintPiece(s1, 'nightwhisper', me), { ok: true });
  assert.deepEqual(me.imprintCharges, { nightwhisper: 1, wyrmbane: 1 });
  assert.deepEqual(CX.imprintPiece(s2, 'nightwhisper', me), { ok: true });
  assert.deepEqual(me.imprintCharges, { wyrmbane: 1 }, 'the last use spent leaves no entry');
  assert.deepEqual(CX.imprintChoices(s3, me).map((r) => r.id), ['wyrmbane'], 'a power none is held of is offered no more');
  assert.deepEqual(CX.imprintPiece(s3, 'nightwhisper', me), { ok: false, reason: 'unheld' });
  assert.deepEqual([s3.imprint, me.goldPieces, me.imprintCharges], [undefined, 10_000, { wyrmbane: 1 }], 'nothing taken');
});

test('the count read clean: a fresh record, every id a Legendary record, every count a whole number above 0', () => {
  on();
  const kept = { nightwhisper: 2 };
  const read = CX.imprintChargesRead(kept);
  assert.deepEqual(read, { nightwhisper: 2 });
  assert.notEqual(read, kept, 'a fresh record');
  const [x, y] = LR.allLegendaries().map((r) => r.id).filter((id) => id !== 'nightwhisper' && id !== 'wyrmbane');
  const bad = { nightwhisper: 2, wyrmbane: 0, [x]: -1, [y]: 1.5, 'no-such-record': 3, 'Bad Id': 1, [`a${'b'.repeat(70)}`]: 1 };
  assert.deepEqual(CX.imprintChargesRead(bad), { nightwhisper: 2 });
  for (const v of [null, undefined, 'nightwhisper', 3, ['nightwhisper']]) assert.deepEqual(CX.imprintChargesRead(v), {});
  assert.deepEqual(imprintChargesFromCodex(codexOf(['nightwhisper', 'wyrmbane'])[CODEX_SAVE_VENDOR]), { nightwhisper: 1, wyrmbane: 1 }, 'one of each found');
  assert.deepEqual(imprintChargesFromCodex(codexOf(['nightwhisper', 'no-such-record'])[CODEX_SAVE_VENDOR]), { nightwhisper: 1 });
  assert.deepEqual(imprintChargesFromCodex(null), {});
  assert.deepEqual(imprintChargesFromCodex({ legendary: {} }), {}, 'a codex that found none');
});

test('the save: the count is written always and restored clean; a save without one counts its codex once', () => {
  on();
  const sheet = (charges) => ({
    isPlayer: true, level: 10, gender: 'male', activeEffects: [], health: 60, maxHealth: 60, items: [], wagonItems: [],
    spells: [], stats: {}, skills: {}, career: { primarySkills: [], majorSkills: [], luck: 50 }, imprintCharges: charges,
  });
  const snapOf = (charges) => JSON.parse(JSON.stringify(snapshotPlayer(sheet(charges), { classicMinutes: 100, modData: codexOf(['nightwhisper', 'wyrmbane']) })));
  const restored = (snap) => {
    const loaded = { isPlayer: true };
    assert.ok(restorePlayer(loaded, snap, new Map()));
    return loaded.imprintCharges;
  };
  const snap = snapOf({ wyrmbane: 3 });
  assert.deepEqual(snap.imprintCharges, { wyrmbane: 3 });
  assert.deepEqual(restored(snap), { wyrmbane: 3 }, 'a save that carries a count: its codex is never counted again');
  const none = snapOf({});
  assert.deepEqual(none.imprintCharges, {}, 'none held is written too');
  assert.deepEqual(restored(none), {}, 'and stays none');
  assert.deepEqual(snapOf(undefined).imprintCharges, {}, 'a sheet with no count writes none');
  const old = snapOf({});
  delete old.imprintCharges;
  assert.deepEqual(restored(old), { nightwhisper: 1, wyrmbane: 1 }, 'a save from before: one of each its codex found');
  old.modData = {};
  assert.deepEqual(restored(old), {}, 'and no codex, none');
  const forged = snapOf({});
  forged.imprintCharges = { nightwhisper: -1, 'no-such-record': 4, wyrmbane: 2 };
  assert.deepEqual(restored(forged), { wyrmbane: 2 }, 'a forged count read clean');
});

test('the server holds the count: only the gain, the imprint and the boot set it, and only a lawful one', () => {
  on();
  assert.equal(SERVER_FIELDS.imprintCharges, 'act');
  const set = { imprintCharges: { nightwhisper: 2 } };
  for (const k of ['imprintGain', 'imprint', BOOT_KIND]) assert.deepEqual(actSetOf(k, set), set, k);
  assert.equal(actSetOf('hone', set), null, 'another craft never moves it');
  assert.equal(lawfulSet(set), true);
  assert.equal(lawfulSet({ imprintCharges: {} }), true, 'none held');
  for (const bad of [{ nightwhisper: 0 }, { nightwhisper: 1.5 }, { 'Bad Id': 1 }, ['nightwhisper'], 'nightwhisper'])
    assert.equal(lawfulSet({ imprintCharges: bad }), false, JSON.stringify(bad));
  const many = Object.fromEntries(Array.from({ length: 257 }, (_, i) => [`r${i}`, 1]));
  assert.equal(lawfulSet({ imprintCharges: many }), false, 'a bounded record');
  delete many.r256;
  assert.equal(lawfulSet({ imprintCharges: many }), true);
});

test("the page lays the server's count, read clean; a home with no count yet tells none, and the page keeps its own", () => {
  on();
  const me = { imprintCharges: { nightwhisper: 2 } };
  assert.deepEqual(applyServerFields(me, { imprintCharges: null }), []);
  assert.deepEqual(me.imprintCharges, { nightwhisper: 2 }, 'the count its load made from the codex stays');
  assert.deepEqual(applyServerFields(me, { imprintCharges: { wyrmbane: 1, 'no-such-record': 3 } }), ['imprintCharges']);
  assert.deepEqual(me.imprintCharges, { wyrmbane: 1 });
});

test("the Reforge's Gain Imprint asks first; Keep lets it go; Destroy it destroys, says so and lists the imprint; a refused press says why; a held imprint's row is its words alone", () => {
  on();
  withDom((dom) => {
    const nw = legend('nightwhisper', 'nw');
    const lockedOne = legend('wyrmbane', 'wb');
    setLocked(lockedOne, true);
    const me = { items: [nw, lockedOne, rareSword()], goldPieces: 0, imprintCharges: {} };
    const host = dom.mk('div');
    dom.body.append(host);
    const calls = [];
    const view = mountReforgeWindow(host, {
      page: 'imprint', items: () => me.items, payer: () => me, gold: () => me.goldPieces, picture: () => null, nameOf: (it) => it.name,
      reforge: () => ({ ok: false }), salvage: () => ({ ok: false }), imprint: () => ({ ok: false }),
      imprintGain: (it) => { calls.push(it.uid); return CX.imprintGain(it, me); },
    });
    try {
      const shell = one(host, 'reforge-shell');
      const pressOf = (name) => one(kids(shell, 'imprint-gain').find((row) => textOf(row).includes(name)), 'gain-press');
      assert.ok(textOf(shell).includes(IMPRINTS_NONE()), 'none held yet');
      assert.equal(pressOf(nw.name).textContent, GAIN_PRESS());
      press(pressOf(nw.name));
      assert.deepEqual(calls, [], 'the first press only asks');
      assert.equal(one(shell, 'broker-note').textContent, GAIN_ASK(nw.name, 'Silent Death'));
      assert.equal(pressOf(nw.name).textContent, GAIN_CONFIRM());
      one(shell, 'reforge-keep').onclick({ stopPropagation() {} });
      assert.equal(pressOf(nw.name).textContent, GAIN_PRESS(), 'Keep lets the ask go');
      assert.equal(one(shell, 'reforge-keep'), null);
      press(pressOf(nw.name));
      press(pressOf(nw.name));
      assert.deepEqual(calls, ['nw']);
      assert.ok(!me.items.includes(nw), 'destroyed');
      assert.equal(one(shell, 'broker-note').textContent, GAINED(nw.name, 'Silent Death'));
      const held = kids(shell, 'imprint-held');
      assert.deepEqual(held.map((row) => row.dataset.record), ['nightwhisper'], 'the imprint held listed');
      assert.ok(textOf(held[0]).includes('· 1 held'));
      const refused = pressOf(lockedOne.name);
      assert.equal(refused.attrs['aria-disabled'], 'true');
      press(refused);
      assert.deepEqual(calls, ['nw'], 'nothing destroyed');
      assert.equal(one(shell, 'broker-note').textContent, GAIN_REFUSALS.locked);
      assert.ok(me.items.includes(lockedOne));
    } finally {
      view.unmount();
    }
  });
  // a held imprint's row has no picture: its words take the whole row, never the picture's column
  assert.match(REFORGE_CSS, /\.broker-offer\.imprint-held > \.broker-offer-body \{ grid-column: 1 \/ -1; \}/);
  assert.match(REFORGE_CSS, /\.broker-offer\.imprint-held \{ cursor: default; \}/, 'no press to point at');
});
