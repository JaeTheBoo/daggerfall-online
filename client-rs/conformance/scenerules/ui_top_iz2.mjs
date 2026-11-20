// More of the rules of the files directly in src/ui (name_cone.rs, pack_picker.rs, revenant_stars_window.rs,
// stats_card.rs, tutorial_popup.rs, use_magic_item_window.rs).
import { nameOffDeg, nameConeTarget, nameConeStep } from '../../../src/ui/nameCone.js';
import { siftEntries } from '../../../src/ui/packPicker.js';
import * as RV from '../../../src/ui/revenantStarsWindow.js';
import { flipEdgeMs, FLIP_EDGE_MS } from '../../../src/ui/statsCard.js';
import { keyWord } from '../../../src/ui/tutorialPopup.js';
import { buttonText } from '../../../src/systems/controlsConfig.js';
import { usableMagicItems } from '../../../src/ui/useMagicItemWindow.js';
import { isMaterialItem } from '../../../src/systems/materialsBag.js';
import { itemSaysMaterial } from '../../../src/systems/item/itemInfo.js';
import { RVN_STARS } from '../../../src/systems/revenant/revenantStars.js';
import { sceneCases } from './cases.mjs';

const c = sceneCases();

// nameCone.js
const views = [
  null,
  [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1],
  [0.8, 0.1, -0.6, 0, 0, 0.98, 0.17, 0, 0.6, -0.15, 0.78, 0, -3.5, 1.2, -20.25, 1],
];
for (const v of views) for (const p of [null, [0, 0, -10], [3, 1, -2], [0, 0, 5], [-12.5, 4, 7.25], [0, 0, 0]]) c.add('nameOffDeg', [v, p], nameOffDeg(v, p));
for (const off of [null, NaN, 0, 16.9, 17, 18.5, 20, 22.9, 23, 40, -5]) for (const near of [false, true])
  c.add('nameConeTarget', [off, near], nameConeTarget(off === null ? { near } : { off, near }));
c.add('nameConeTarget', [null, false, 'none'], nameConeTarget(null));
for (const was of [NaN, Infinity, 0, 0.3, 1]) for (const want of [0, 0.5, 1]) for (const dt of [-5, 0, 16, 100, 1000])
  c.add('nameConeStep', [was, want, dt], nameConeStep(was, want, dt));

// statsCard.js
c.add('flipEdgeMs', [900, [0.3, 0.7, 0.25, 1], 0.45, 6], FLIP_EDGE_MS);
for (const ms of [500, 900, 1234]) for (const e of [[0.3, 0.7, 0.25, 1], [0.42, 0, 0.58, 1], [0, 0, 1, 1]]) for (const mid of [0.3, 0.5]) for (const past of [0, 6, 30])
  c.add('flipEdgeMs', [ms, e, mid, past], flipEdgeMs(ms, e, mid, past));

// tutorialPopup.js: the Controls page's words beside, for the codes keyWord hands on
const codes = ['Backspace', 'Escape', 'Space', 'Quote', 'Backslash', 'ShiftRight', 'ArrowUp', 'NumpadAdd', 'NumpadEnter', 'Mouse3', 'Mouse4',
  'KeyA', 'KeyZ', 'Keya', 'KeyAB', 'Digit0', 'Digit9', 'Digit10', 'Numpad5', 'Numpad55', 'F1', 'F12', 'F123', 'F', 'Mouse0', 'Mouse1', 'Mouse2',
  'CapsLock', 'Minus', 'Equal', 'Joystick0Button1', 'Shift+KeyA', '', 'NumpadDecimal', 'IntlBackslash', 'ContextMenu'];
for (const code of codes) c.add('keyWord', [code, buttonText(code, true)], keyWord(code));

// useMagicItemWindow.js
const pack = [
  null,
  { group: 'UselessItems1', templateIndex: 83, name: 'Potion' },
  { group: 'UselessItems1', templateIndex: 84, name: 'Junk' },
  { group: 'Weapons', templateIndex: 113, enchantments: [{ type: 0, param: 5 }] },
  { group: 'Weapons', templateIndex: 113, enchantments: [{ type: 1, param: 5 }, { type: 0, param: 2 }, { type: 0, param: 3 }] },
  { group: 'Weapons', templateIndex: 113, enchantments: [{ type: 2 }] },
  { group: 'Armor', templateIndex: 102, enchantments: [] },
  { group: 'UselessItems1', templateIndex: 83, enchantments: [{ type: 1 }] },
  { group: 'UselessItems1', templateIndex: 83, customEnchantments: [{ effect: 'x' }] },
  { group: 'Jewellery', templateIndex: 133, customEnchantments: [{ effect: 'x' }], enchantments: [{ type: 0 }] },
  { group: 'Jewellery', templateIndex: 133, enchantments: [null, { type: '0' }, { type: 0 }] },
  {},
];
c.add('usableMagicItems', [pack], usableMagicItems(pack).map((it) => pack.indexOf(it)));
for (let i = 0; i < pack.length; i++) c.add('usableMagicItems', [[pack[i]]], usableMagicItems([pack[i]]).map((it) => [pack[i]].indexOf(it)));

// packPicker.js: the store filter's tests as ui_top_iz's
const goods = [
  { group: 'Weapons', templateIndex: 115, material: 1, name: 'Steel Longsword', identified: true },
  { group: 'Weapons', templateIndex: 113, material: 6, name: 'Ebony Dagger', identified: true, rarity: 'rare' },
  { group: 'Armor', templateIndex: 102, material: 2, name: 'Silver Helm', identified: true },
  { group: 'Armor', templateIndex: 109, material: 0, name: 'Leather Cuirass', identified: true },
  { group: 'MensClothing', templateIndex: 141, name: 'Shirt' },
  { group: 'UselessItems1', templateIndex: 83, name: 'Potion' },
  { group: 'Books', templateIndex: 0, name: 'Book' },
  { group: 'MetalIngredients', templateIndex: 0, name: 'Iron ingot' },
];
const tileNames = ['Steel Longsword', 'ebony dagger', 'Silver Helm', 'Leather Cuirass', 'Shirt of STEEL', 'Potion', 'Book', 'Iron ingot'];
const tests = goods.map((it) => [isMaterialItem(it), itemSaysMaterial(it)]);
c.add('packGoods', [goods, tileNames, tests], null);
const entries = goods.map((item, i) => ({ item, name: tileNames[i] }));
for (const cat of ['all', 'materials', 'weapons', 'armor', 'nope']) for (const rarity of ['all', 'rare', 'common'])
  for (const material of ['all', 'Steel', 'Ebony']) for (const query of ['', 'STEEL', '  e ', 'zz']) {
    const s = { query, cat, rarity, material };
    c.add('siftEntries', [s], siftEntries(entries, s).map((e) => entries.indexOf(e)));
  }

// revenantStarsWindow.js
for (const s of RVN_STARS) {
  c.add('rvnStarName', [s.id], RV.rvnStarName(s.id));
  c.add('rvnStarKindWords', [s.id], RV.rvnStarKindWords(s));
  c.add('rvnStarLines', [s.id], RV.rvnStarLines(s));
}
c.add('rvnStarName', ['nope'], RV.rvnStarName('nope'));
c.add('rvnStarKindWords', [null], RV.rvnStarKindWords(null));
c.add('rvnStarKindWords', [{ kind: 'small', sec: 'sea' }], RV.rvnStarKindWords({ kind: 'small', sec: 'sea' }));
for (const key of ['health', 'blows', 'art', 'haste', 'awaken', 'bold', 'odds', 'haul', 'road', 'loyal', 'rest', 'odd'])
  for (const v of [0.05, -0.1, 0, 0.255, 1, -0.5, 0.07]) c.add('rvnStarStatWords', [key, v], RV.rvnStarStatWords(key, v));
const ids = RVN_STARS.map((s) => s.id);
const skies = [null, [], ['oath'], ['b_hp1', 'b_hp2'], ['g_pow1', 'g_pow2', 'g_focus', 'r_odd1'], ids.slice(0, 12), ids, ['r_far', 'b_hp1']];
for (const h of skies) {
  c.add('rvnSkySummary', [h], RV.rvnSkySummary(h));
  for (const id of ['oath', 'b_hp1', 'b_hp3', 'b_deathless', 'g_wake', 'r_vigil', 'zz'])
    for (const points of [0, 1, 3, 10, 2.5]) c.add('rvnStarRefusal', [h, id, points], RV.rvnStarRefusal(h, id, points));
}
const rvns = [null, { id: 'rv-1', mobileType: 0 }, { id: 'rv-2', mobileType: 3 }, { id: 'x', mobileType: 28 }];
for (let i = 0; i < 40; i++) rvns.push({ id: `sworn-${i}`, mobileType: [0, 3, 13, 16, 22, 28, 32, 255][i % 8], sworn: true, rank: 5, companion: i % 3 === 0 ? { xp: 1e9, stars: ['g_pow1', 'g_pow2', 'g_focus', 'g_pow3', 'g_pact', 'g_hst1', 'g_wake'] } : undefined });
for (const r of rvns) c.add('rvnArtNote', [r], RV.rvnArtNote(r));
console.log(`scenerules ui_top_iz2: ${c.write('ui_top_iz2.json')} cases`);
