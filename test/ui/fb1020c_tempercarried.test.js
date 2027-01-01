// The temper for a book that carries its goods, as every live one does: at a forge and at a loom the craft's window has a
// Temper tab, and it lists the piece in the pack with its press. Away from the station there is no such tab.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import '../../src/systems/professions/profTemplates.js';
import { RECIPES } from '../../src/net/recipeLaw.js';
import { temperableRecipe } from '../../src/net/temperLaw.js';
import { xpForRank, trackOf } from '../../src/net/professionLaw.js';
import { craftStations, setProfessionsPages, resetProfPages } from '../../src/ui/professions/profPages.js';
import { drawStationPages } from '../craftStation.mjs';
import { withDom } from '../invdrag.mjs';

/** A book that carries, as every live one does, its smith and tailor at rank 60. */
const carryingBook = () => {
  const tracks = new Map([['smithing', { profession: 'smithing', xp: xpForRank(60), rank: 60, specs: { 50: null, 100: null } }], ['outfitting', { profession: 'outfitting', xp: xpForRank(60), rank: 60, specs: { 50: null, 100: null } }]]);
  return {
    state: { open: true, day: 1, character: 'c', account: 'a', readAt: Date.now(), stores: new Map(), tracks, today: {}, caps: null, carried: new Map() },
    stale: () => false, refresh: async () => ({ ok: true }), held: () => 0, store: (k) => ({ material: k, own: 0, bought: 0 }), carried: () => null,
    track: (p) => tracks.get(trackOf(p)) ?? { profession: trackOf(p), xp: 0, rank: 0, specs: { 50: null, 100: null } }, materials: () => [],
    pendingWithdrawals: 0, pendingCrafts: 0, pendingDeposits: 0, choose: async () => ({ ok: true }), carrying: () => true,
  };
};
/** Every text the page drew, and its buttons' words. */
const texts = (node, out = []) => { if (node?.textContent && !node.children?.length) out.push(node.textContent); for (const c of node?.children ?? []) texts(c, out); return out; };

for (const [where, profession, heading, station] of [['anvil', 'smithing', 'Temper at the Anvil', 'forge'], ['loom', 'outfitting', 'Temper at the Loom', 'loom']]) {
  test(`TEMPER-CARRIED: a carrying book at a ${station} has ${heading} - its piece and its Temper press - a tab of its craft there alone (mutants: the ${where}'s temper dropped)`, () => {
    const r = RECIPES.find((x) => x.profession === profession && temperableRecipe(x) && x.rank <= 60);
    assert.ok(r, `a temperable ${profession} recipe`);
    withDom((dom) => {
      resetProfPages();
      setProfessionsPages({
        book: carryingBook(), name: (k) => k, withdraw: async () => ({ ok: true, text: '' }),
        forge: () => (station === 'forge' ? { kind: 'shop', fee: 50 } : null), loom: () => (station === 'loom' ? { kind: 'shop', fee: 50 } : null),
        workbench: () => null, smelt: async () => ({ ok: true, text: '' }), craft: async () => ({ ok: true, text: '' }), stock: async () => ({ ok: true, text: '' }),
        heatBand: () => 1, planeBand: () => 1, stitchBand: () => 1, clothing: () => 'MensClothing', purse: () => 10_000,
        inTown: () => true, room: () => 0, carriedHeld: () => 0, heldKeys: () => [], bag: () => ({ has: true, kg: 0, max: 300, count: 0 }), deposit: async () => [],
        temperable: (w) => (w === where ? [{ item: {}, recipe: r.id, name: r.name, quality: 1 }] : []), temper: async () => ({ ok: true, text: '' }),
      });
      const el = (tag, cls, t) => { const n = dom.mk(tag); if (cls) n.className = cls; if (t != null) n.textContent = t; return n; };
      const root = el('div');
      drawStationPages(root, () => {}, { el, divider: (w) => el('h3', null, w), meter: () => el('div') });
      const said = texts(root);
      assert.ok(said.includes(heading), `${heading} drawn`);
      assert.ok(said.includes(r.name), 'its piece listed');
      assert.ok(root.querySelectorAll('button').some((b) => b.textContent === 'Temper'), 'its press');
      const temperTabs = (craft) => craftStations(craft).filter(({ id }) => id.startsWith('temper-')).map(({ id, isHere }) => [id, isHere]);
      assert.deepEqual(temperTabs(profession), [[`temper-${where}`, true]], 'a tab at its station');
      assert.deepEqual(temperTabs(profession === 'smithing' ? 'outfitting' : 'smithing'), [], 'and none for the craft worked elsewhere');
    });
    setProfessionsPages(null);
  });
}
