// wearLaw.js against the Rust (crates/dfo-rulesf systems::wear_law): worn sets told, judged and laid.
import * as W from '../../../src/systems/wearLaw.js';
import { equipItemAt, equipTableOf } from '../../../src/systems/equip.js';
import { rulesfCases, mulberry32 } from './cases.mjs';

const { add, write } = rulesfCases();
const rng = mulberry32(6060);
const pick = (a) => a[Math.floor(rng() * a.length)];
const hex = () => Array.from({ length: 16 }, () => '0123456789abcdef'[Math.floor(rng() * 16)]).join('');
const PIECES = [['Weapons', 113], ['Weapons', 114], ['Weapons', 116], ['Weapons', 121], ['Weapons', 124], ['Weapons', 129],
  ['Weapons', 130], ['Weapons', 131], ['Armor', 102], ['Armor', 103], ['Armor', 104], ['Armor', 105], ['Armor', 106],
  ['Armor', 107], ['Armor', 108], ['Armor', 109], ['Armor', 111], ['Jewellery', 133], ['Jewellery', 134], ['Jewellery', 135],
  ['Jewellery', 137], ['MensClothing', 141], ['MensClothing', 152], ['Ingredients', 1]];
const piece = () => {
  const [group, templateIndex] = pick(PIECES);
  const it = { group, templateIndex, material: pick([0, 256, 512, 2]) };
  const u = rng();
  if (u < 0.8) it.uid = hex(); else if (u < 0.9) it.uid = 'short';
  return it;
};
const tableOut = (e) => equipTableOf(e).map((x) => (x ? JSON.parse(JSON.stringify(x)) : null));
for (let n = 0; n < 500; n++) {
  const e = { items: Array.from({ length: 4 + Math.floor(rng() * 8) }, piece),
    career: rng() < 0.3 ? null : { weaponArmorShieldsBitfield: Math.floor(rng() * 8192), forbiddenMaterialsFlags: Math.floor(rng() * 256) } };
  if (rng() < 0.2) { const twin = { ...e.items[0] }; e.items.push(twin); }
  for (const it of e.items) if (rng() < 0.4) { const s = W.wearSlots(it); if (s.length) equipItemAt(e, it, pick(s)); }
  const view = JSON.parse(JSON.stringify(e));
  const table = tableOut(e);
  const worn = W.wornOf(e), keep = W.unnamedSlots(e);
  // a told set: what is worn, moved about, with a stranger's id now and then
  const told = [];
  for (const it of e.items) if (rng() < 0.4 && typeof it.uid === 'string') told.push([it.uid, pick([...W.wearSlots(it), 0, 16, 17])]);
  if (rng() < 0.1) told.push([hex(), 1]);
  const v = W.wearVerdict(e, told);
  const verdict = v.ok ? { ok: true, bySlot: [...v.bySlot].map(([s, it]) => [s, e.items.indexOf(it)]) } : v;
  const pieces = [...W.wornPieces(e, told)].map(([s, it]) => [s, e.items.indexOf(it)]);
  const lay = rng() < 0.5 ? keep : [];
  const moved = v.ok ? W.layWorn(e, v.bySlot, lay) : null;
  add('wear', [view, table, told, lay], {
    worn, keep, key: W.wornKey(worn, keep), slots: view.items.map((it) => W.wearSlots(it)), verdict, pieces,
    moved, after: moved == null ? null : equipTableOf(e).map((x) => (x ? x.uid ?? '?' : null)),
  });
}
// a bow or a two-hander in the right hand beside anything in the left (and one-handers as the control)
{
  const { EQUIP_SLOTS } = await import('../../../src/systems/equip.js');
  for (const right of [115, 122, 123, 125, 128, 129, 130, 113, 121]) for (const left of [['Weapons', 113], ['Armor', 109], ['Armor', 111]]) {
    const e = { items: [{ group: 'Weapons', templateIndex: right, material: 0, uid: 'a'.repeat(16) },
      { group: left[0], templateIndex: left[1], material: 0, uid: 'b'.repeat(16) }], career: null };
    const view = JSON.parse(JSON.stringify(e));
    const table = tableOut(e);
    const worn = W.wornOf(e), keep = W.unnamedSlots(e);
    const told = [['a'.repeat(16), EQUIP_SLOTS.RightHand], ['b'.repeat(16), EQUIP_SLOTS.LeftHand]];
    const v = W.wearVerdict(e, told);
    const verdict = v.ok ? { ok: true, bySlot: [...v.bySlot].map(([s, it]) => [s, e.items.indexOf(it)]) } : v;
    const pieces = [...W.wornPieces(e, told)].map(([s, it]) => [s, e.items.indexOf(it)]);
    const moved = v.ok ? W.layWorn(e, v.bySlot, []) : null;
    add('wear', [view, table, told, []], {
      worn, keep, key: W.wornKey(worn, keep), slots: view.items.map((it) => W.wearSlots(it)), verdict, pieces,
      moved, after: moved == null ? null : equipTableOf(e).map((x) => (x ? x.uid ?? '?' : null)),
    });
  }
}
console.log(`rulesf s_wear_law: ${write('s_wear_law.json')} cases`);
