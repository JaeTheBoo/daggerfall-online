// What the crosshair is on (crates/dfo-sysb/src/swb/world_hover.rs): worldHover.js's frame, selection, window and
// signature, on seeded picks. A pile row's name, tier and owner are the item rules' (itemInfo.js, lootRarity.js,
// roomLoot.js, ported elsewhere): each item carries the JS's answer as `_n`, `_r`, `_m` so the Rust host reads it back.
import { register } from 'node:module';
register('data:text/javascript,' + encodeURIComponent(`export async function resolve(s, ctx, next) {
  if (s.endsWith('firstVisitPins.js')) return { url: 'data:text/javascript,export const FIRST_VISIT_PINS = {};', shortCircuit: true };
  return next(s, ctx);
}`));
const h = await import('../../../src/systems/worldHover.js');
const { markPersonal } = await import('../../../src/systems/roomLoot.js');
const { setPref } = await import('../../../src/systems/uiPrefs.js');
const { LOOT_RARITY_KEY } = await import('../../../src/systems/loot/lootRarity.js');
const { mulberry32 } = await import('../../../src/combat/blood/bloodArt.js');
const { sysbCases } = await import('./cases.mjs');

setPref(LOOT_RARITY_KEY, true);
const c = sysbCases();
const pick = (r, a) => a[Math.floor(r() * a.length)];
const KEYS = ['loot:1', 'corpse:a', 'droppedLoot:9', 'foeCorpse:2', 'guardCorpse:x', 'dwFish:1', 'spoil:3', 'delve:7',
  'container:5', 'decor:8', 'door:1', 'npc:4', 'spoilGold:1', 'player:abc', 'Loot:1', '', 7, null];
const NAMES = ['Dagger', 'Gold Pieces', 'Long Sword', 'Potion', 'Ruby', 'Rope'];
function item(r) {
  const it = { shortName: pick(r, NAMES), stackCount: pick(r, [1, 1, 3, 0, undefined, 12]), rarity: pick(r, [undefined, 'common', 'rare', 'legendary']) };
  if (it.stackCount === undefined) delete it.stackCount;
  if (it.rarity === undefined) delete it.rarity;
  if (r() < 0.2) markPersonal(it);
  const row = h.hoverLines([it]).shown[0];
  it._n = row.name; it._r = row.rarity; it._m = row.mine;
  return it;
}
function contents(r) {
  const k = Math.floor(r() * 6);
  if (k === 0) return null;
  if (k === 1) return [];
  if (k === 2) return null;
  const n = Math.floor(r() * 12);
  const out = [];
  for (let i = 0; i < n; i++) out.push(r() < 0.1 ? pick(r, [null, 0, '']) : r() < 0.1 ? pick(r, ['a string', 'Torch']) : item(r));
  return out;
}
function named(r) {
  const k = Math.floor(r() * 10);
  if (k === 0) return null;
  if (k === 1) return { title: '' };
  const n = { title: pick(r, ['Chest', 'Loot Pile', 'Body (dead)', 'Door', 'Cupboard']) };
  if (r() < 0.5) n.subs = pick(r, [[], ['Locked'], ['Private property', 'Searched']]);
  if (r() < 0.3) n.tone = pick(r, ['private', '', 7]);
  if (r() < 0.2) n.unlisted = true;
  if (r() < 0.2) n.renown = pick(r, [0, 3, 2.5, -1, 9007199254740993]);
  if (r() < 0.6) {
    n.actions = [];
    const m = Math.floor(r() * 5);
    for (let i = 0; i < m; i++) {
      const a = { id: pick(r, [i, `v${i}`, null, undefined]), label: pick(r, ['Trade', 'Duel', '', 'Invite']) };
      if (a.id === undefined) delete a.id;
      if (r() < 0.3) { a.disabled = true; a.why = pick(r, [undefined, '', 'busy']); if (a.why === undefined) delete a.why; }
      n.actions.push(a);
    }
    if (r() < 0.3) n.actionsUnlit = true;
    if (r() < 0.3) n.actionsStart = pick(r, [1, 2, 0, 1.5, 9]);
  }
  return n;
}
for (const k of KEYS) c.add('keys', [k], [h.keyItemises(k), h.keyPreviews(k)]);
for (const seed of [1, 2, 3, 4, 5, 6, 7, 8]) {
  const r = mulberry32(seed);
  for (let s = 0; s < 60; s++) {
    const hit = r() < 0.05 ? null : { key: pick(r, KEYS), distance: pick(r, [1, 2.5, 3, NaN, 0, 1]), reach: pick(r, [2.5, 3, 3, NaN]) };
    const nm = named(r);
    const ct = contents(r);
    const nameFn = r() < 0.1 ? null : () => nm;
    const ctFn = r() < 0.1 ? null : () => ct;
    const f = h.resolveHover(hit, { name: nameFn, contents: ctFn });
    const sel = [];
    let prev = null;
    if (f) {
      const prevs = [null, { key: f.key, row: 2 }, { key: f.key, row: 1, id: 'v1' }, { key: 'other', row: 0 }, { key: f.key, row: 0, id: 'gone' }];
      for (const p of prevs) for (const d of [0, 1, -1, 5, NaN, 2.7]) sel.push(h.nextSelection(p, f, d));
      prev = h.nextSelection(null, f, 0);
    }
    const lit = f ? h.selectedRow(prev, f) : -1;
    const wins = [];
    if (f) for (const [l, from] of [[lit, 0], [0, 3], [9, 0], [-1, 100], [4, 2.5]]) {
      const w = h.plaqueWindow(f, l, from);
      wins.push([w.from, w.frame === f ? 'same' : { ...w.frame }, h.frameSignature(w.frame)]);
    }
    c.add('resolveHover', [hit, nm, ct, nameFn !== null, ctFn !== null], [f, sel, lit, wins, h.frameSignature(f)]);
  }
}
// the row walk and the composers
const r = mulberry32(99);
for (let s = 0; s < 20; s++) {
  const items = contents(r);
  const list = Array.isArray(items) ? items : null;
  for (const row of [0, 1, 5, 6, -1, 2.5, NaN]) for (const max of [6, Infinity, 2]) c.add('hoverItemAt', [list, row, max], h.hoverItemAt(list, row, max));
  c.add('hoverLines', [list, 6], h.hoverLines(list, 6));
}
c.add('composeActivationTargets', [[1, 2], [[3], [], null, [4, 5]]], h.composeActivationTargets([1, 2], [() => [3], () => [], () => null, null, () => [4, 5]]));
c.add('composeActivationTargets', [null, null], h.composeActivationTargets(null, null));
console.log(`sysb swb_hover: ${c.write('swb_hover.json')} cases`);
