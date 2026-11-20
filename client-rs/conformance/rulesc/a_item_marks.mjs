// item/itemLock.js, itemJunk.js, itemBound.js and itemKinds.js against crates/dfo-rulesc/src/systems/item/marks.rs:
// fixtures/rulesc/a_item_marks.json. Every template registrar loaded first (knownItemsOnly.js imports them), as the
// client holds them.
import '../../../src/systems/item/knownItemsOnly.js';
import * as L from '../../../src/systems/item/itemLock.js';
import * as J from '../../../src/systems/item/itemJunk.js';
import * as B from '../../../src/systems/item/itemBound.js';
import * as K from '../../../src/systems/item/itemKinds.js';
import { rulescCases } from './cases.mjs';

const { add, write } = rulescCases();
const snap = (v) => (v === undefined ? null : JSON.parse(JSON.stringify(v)));

const items = [
  null, 0, 'x', [], {}, { locked: true }, { locked: 'yes', junk: true }, { junk: true, locked: true, group: 'Weapons' },
  { group: 'Armor', templateIndex: 107 }, { group: 'Armor', questItem: 1 }, { group: 'Armor', bound: true },
  { group: 'Weapons', templateIndex: 570 }, { group: 'Jewellery', templateIndex: 580, uid: 'u1' }, { group: 'MensClothing', uid: 'u2' },
  { group: 'WomensClothing', provenance: 'p1', bound: true }, { group: 'Books', uid: 'u2' }, { templateIndex: 575 }, { templateIndex: 2000.5 },
  { group: 'UselessItems2', templateIndex: 247 }, { group: 'UselessItems2', templateIndex: 248 }, { group: 'UselessItems2', templateIndex: 253 },
  { group: 'UselessItems2', templateIndex: 252 }, { group: 'ReligiousItems', templateIndex: 269 }, { group: 'UselessItems2', templateIndex: 269 },
  { group: 'UselessItems1', templateIndex: 83 }, { group: 'UselessItems1', templateIndex: '83' }, { group: 'Weapons', templateIndex: 0, uid: 'u3' },
];
const ways = ['drop', 'sell', 'trade', 'wagon', 'storage', 'room', ''];
for (const locked of [[], ['u1', 'u2', 'p1', 'u3']]) {
  B.setRealmLocked(locked);
  items.forEach((it, i) => {
    const copy = () => snap(it);
    const toggled = (f) => { const c = copy(); const r = f(c); return [r, snap(c)]; };
    add('marks', [locked, i, it], {
      locked: L.isLocked(it), lockRefuses: ways.map((w) => L.lockRefuses(it, w)),
      setLockedOn: toggled((c) => L.setLocked(c, true)), setLockedOff: toggled((c) => L.setLocked(c, false)),
      toggleLocked: toggled(L.toggleLocked),
      junk: J.isJunk(it), junkable: J.junkable(it), setJunkOn: toggled((c) => J.setJunk(c, true)), setJunkOff: toggled((c) => J.setJunk(c, false)),
      toggleJunk: toggled(J.toggleJunk), lockLiftsJunk: toggled((c) => J.lockLiftsJunk(c)),
      realmLocked: B.isRealmLocked(it), byNature: B.isBoundByNature(it), bound: B.isBound(it), packOnly: B.isPackOnly(it),
      refusesPut: ways.map((w) => B.boundRefusesPut(it, w)), tradeText: B.boundTradeText(it), boundText: B.boundText('Axe', it),
      boundLine: B.boundLine(it), light: K.isLightSource(it), potion: K.isPotion(it),
    });
  });
  add('unbound', [locked], B.unbound(items.filter((x) => x && typeof x === 'object' && !Array.isArray(x))));
}
add('texts', [], [L.lockedText(''), L.lockedText('Axe'), L.LOCKED_LINE, J.JUNK_LINE, B.boundText(''), B.realmLockedText('Axe'), B.packOnlyText(''),
  B.packOnlyText('Wallet'), B.BOUND_LINE, B.BOUND_TRADE_TEXT, J.JUNK_GROUPS, L.LOCK_CLOSES, B.BOUND_KEEPS, K.TEMPLATES]);
console.log(`a_item_marks: ${write('a_item_marks.json')} cases`);
