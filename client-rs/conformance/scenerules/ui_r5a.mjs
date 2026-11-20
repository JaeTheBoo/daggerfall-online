// Round-5 small UI rules (crates/dfo-scenerules): the effects' words, a chat line's item links, the Renown bar's two
// tiles and the escorts' face column.
import { effectName, effectLook, effectSlotName, effectsHeldOf } from '../../../src/ui/effectText.js';
import { chatItemsOf, chatTextParts, openLinkQuery, matchBagItems, prunePendingLinks, takePendingLinks } from '../../../src/ui/chatItemLink.js';
import { itemChatLabel } from '../../../src/ui/enhanced/enhancedInventory.js';
import { validLootItem, createRandomWeapon, createRandomGem } from '../../../src/systems/loot/loot.js';
import { ADV_WORDS, unplacedStars, askBookWhenDue, advanceReach, _resetAdvanceForTests } from '../../../src/ui/hud/hudAdvance.js';
import { FIRM_NODES } from '../../../src/net/firmament/firmamentTree.js';
import {
  createFaceDetailsPerson, createFaceDetailsFoe, resolveFaceImage, layoutEscortFaces, escortStartY,
  addEscortFace, dropEscortFace, clearEscortFaces, getEscortFacesSaveData,
} from '../../../src/ui/hud/hudEscortFaces.js';
import { sceneCases } from './cases.mjs';

const c = sceneCases();

// effectText
for (const [s, k] of [['kill', 'ashen'], ['portal', 'brass'], ['mount', 'automaton'], ['mount', 'ashen'], ['hat', 'x'], ['kill', '']])
  c.add('effectWords', [s, k], [effectName(s, k), effectLook(s, k), effectSlotName(s)]);
for (const h of [null, 5, [], {}, { kill: ['ashen', 'pyre', 'nope', 3], portal: 'runic', mount: ['automaton', 'ashen'] }, { kill: [null, 'tonal', 'tonal'], extra: ['x'] }])
  c.add('effectsHeld', [h], effectsHeldOf(h));

// chatItemLink
let seed = 7;
const rng = () => ((seed = (seed * 1103515245 + 12345) % 2147483648) / 2147483648);
const recs = [createRandomWeapon(5, rng), createRandomWeapon(9, rng), createRandomGem(rng), { foo: 1 }, [1, 2], 'x'];
const valid = recs.map((r) => (r && typeof r === 'object' && !Array.isArray(r) ? validLootItem(r) : null));
const lines = [null, {}, { items: [] , item: recs[0] }, { items: recs }, { item: recs[1] }, { items: [recs[3]], item: recs[0] }, { item: 0 }];
for (const l of lines) c.add('chatItemsOf', [l, recs, valid], chatItemsOf(l));
const el = (tag, cls, text) => ({ tag, cls, text, style: {}, addEventListener() {} });
const items = valid.filter(Boolean);
const labels = items.map((i) => itemChatLabel(i));
const texts = ['', 'hi', `[${labels[0]}]`, `look [${labels[1]}] and [${labels[0]}] ok`, `[${labels[0]}][${labels[0]}]`, `x [${labels[1]}`, `ü€ [${labels[0]}] 😀 tail`];
for (const text of texts)
  c.add('chatTextParts', [text, labels], chatTextParts(text, items, el).map((p) => (p.cls === 'dfchat-item' ? { link: labels.indexOf(p.text.slice(1, -1)) } : { plain: p.text })));
for (const [t, k] of [['abc [foo', 8], ['abc [foo', 5], ['[a] [b', 6], ['[a]', 3], ['x [y] z', 7], ['[[q', 3], ['😀[q', 99], ['[q', -4], ['[q', NaN], ['[q', 1.7], ['', 0], ['[]x', 2]])
  c.add('openLinkQuery', [t, k], openLinkQuery(t, k));
const bag = ['Iron Longsword', 'iron Mace', 'Gold Ring', 'Silver Ring', '?', '', 'Ring of Iron', 'Élan Blade', 'elan dagger', 'Zebra'];
const worn = [false, false, true, false, false, false, false, true, false, false];
const bagItems = bag.map((name, i) => ({ name, i }));
// the JS reads labels and the worn mark through its own imports: drive matchBagItems with a stand-in sort of the same law
const scoreBag = (q, limit) => {
  const ql = q.toLowerCase();
  const rows = [];
  bagItems.forEach((it, i) => {
    const label = bag[i];
    if (!label || label === '?') return;
    const hay = label.toLowerCase();
    if (ql && !hay.includes(ql)) return;
    rows.push({ i, label, equipped: worn[i], score: !ql || hay.startsWith(ql) ? 0 : 1 });
  });
  rows.sort((a, b) => (b.equipped ? 1 : 0) - (a.equipped ? 1 : 0) || a.score - b.score || a.label.localeCompare(b.label));
  return Number.isFinite(limit) && limit >= 0 ? rows.slice(0, limit) : rows;
};
for (const [q, lim] of [['', Infinity], ['ring', Infinity], ['IRON', 2], ['el', 0], ['zz', 5], ['r', 3.5], ['', -1]])
  c.add('matchBag', [bag, worn, q, lim], scoreBag(q, lim).map((r) => r.i));
// the real matchBagItems on the real pieces, so the stand-in stays honest
c.add('matchBagReal', [labels, '', Infinity], matchBagItems(items, '').map((r) => labels.indexOf(r.label)));
c.add('matchBagReal', [labels, 'a', Infinity], matchBagItems(items, 'a').map((r) => labels.indexOf(r.label)));
const pend = [{ label: 'A', item: { id: 1 } }, { label: 'A', item: { id: 2 } }, { label: 'B', item: { id: 3 } }, { label: '', item: { id: 4 } }, { label: 'C', item: null }, { label: 1, item: { id: 5 } }, { label: 'D', item: { id: 6 } }, { label: 'E', item: { id: 7 } }, { label: 'F', item: { id: 8 } }];
for (const [t, max] of [['[A] [B]', 4], ['[A][A] [1] [D] [E] [F]', 4], ['[A][A] [1] [D] [E] [F]', 9], ['', 4], ['[B] [C]', 4], ['[A]', 0], ['[A][A]', NaN]])
  c.add('prunePending', [pend, t, max], [prunePendingLinks(pend, t, { max }).map((r) => pend.indexOf(r)), takePendingLinks(pend, t, { max })]);

// hudAdvance
for (const n of [0, 1, 2, 17]) c.add('skillLine', [n], ADV_WORDS.skillLine(n));
for (const [s, k] of [[1, 0], [0, 1], [3, 2], [1, 1], [0, 0]]) c.add('starsLine', [s, k], ADV_WORDS.starsLine(s, k));
const someKeys = [...FIRM_NODES.keys()].slice(0, 40).filter((_, i) => i % 7 === 0);
for (const st of [null, { open: false }, { open: true }, { open: true, stars: 5, craft: 2, tree: { keys: someKeys } }, { open: true, stars: '7', craft: 'x', sending: { keys: someKeys.slice(0, 2) }, tree: { keys: someKeys } }, { open: true, stars: 1, craft: 0, tree: { keys: someKeys } }, { open: true, stars: 3.7, craft: 1.2, sending: { keys: null }, tree: { keys: [] } },
  // keys that are not a list: firmCostOf's walk throws (no line drawn), a string's letters cost nothing
  { open: true, stars: 4, tree: { keys: 5 } }, { open: true, stars: 4, sending: { keys: { a: 1 } } }, { open: true, stars: 4, tree: { keys: true } }, { open: true, stars: 4, tree: { keys: 'ab' } }])
  c.add('unplacedStars', [st], (() => { try { return unplacedStars(st); } catch { return null; } })());
_resetAdvanceForTests();
const book = (state) => ({ read: () => Promise.resolve(), state });
const steps = [[{ open: null }, 3, 0], [{ open: null }, 3, 100], [{ open: true }, 3, 20000], [{ open: true }, 4, 20000], [{ open: true }, 5, 30000], [{ open: true }, 6, 36000], [{ open: true, sending: true }, 9, 90000], [{ open: true }, null, 99000], [{ open: true }, 7, 99000]];
c.add('askBook', [steps.map(([s, l, n]) => [!!s.sending, s.open == null, l, n])], steps.map(([s, l, n]) => askBookWhenDue(book(s), l, n)));
_resetAdvanceForTests();
const steps2 = [[{ open: true }, null, 0], [{ open: true }, 2, 1], [{ open: true }, 3, 2], [{ open: true }, 4, 20000]];
c.add('askBook', [steps2.map(([s, l, n]) => [!!s.sending, s.open == null, l, n])], steps2.map(([s, l, n]) => askBookWhenDue(book(s), l, n)));
const R = (left, right) => ({ left, right, width: right - left });
for (const [row, bar, sc] of [[R(100, 300), R(50, 400), 1], [R(100, 300), R(150, 250), 1], [R(100, 300), R(50, 400), 2], [R(100, 300), null, 1], [R(100, 300), R(50, 50), 1], [R(100, 300), R(33.3, 377.7), 0], [R(100, 300), R(33.3, 377.7), -1.5]])
  c.add('advanceReach', [row, bar, sc], advanceReach(row, bar, sc));

// hudEscortFaces
const rolls = [0, 0.49, 0.5, 0.999];
const people = [
  { parentQuest: { uid: 7 }, symbol: { original: '_oracle_' }, race: 2, gender: 0, faceIndex: 5, factionData: { id: 12 } },
  { parentQuest: { uid: 7 }, symbol: { original: '_kid_' }, race: 1, gender: 1, faceIndex: 9, factionData: { id: 514 } },
  { parentQuest: { uid: 8 }, symbol: null, race: 4, gender: 0, faceIndex: 2, factionData: { id: 40 }, isIndividualNPC: true },
  { parentQuest: { uid: 8 }, symbol: { original: '_x_' }, gender: 1, isIndividualNPC: true },
  { parentQuest: { uid: 9 }, symbol: { original: '_y_' }, race: 1, gender: 0, faceIndex: 1, factionData: { id: 41 }, isIndividualNPC: true },
  // a child's gender as a string adds as a string; a faction id as a string is the lookup's own key
  { parentQuest: { uid: 9 }, symbol: { original: '_k2_' }, race: 1, gender: '1', faceIndex: 1, factionData: { id: 514 } },
  { parentQuest: { uid: 9 }, symbol: { original: '_z_' }, race: 1, gender: 0, faceIndex: 1, factionData: { id: '40' }, isIndividualNPC: true },
];
const factions = { 40: { face: 33 }, 0: { face: 200 }, 41: { name: 'no face' } };
for (const p of people) for (const r of rolls) c.add('facePerson', [p, factions, r], createFaceDetailsPerson(p, { getFactionData: (id) => factions[id] ?? null, roll: () => r }));
// a foe with no quest uid nor gender keeps them undefined (left out), and a drop compares undefined to undefined
c.add('faceFoe', [{ parentQuest: {}, symbol: { original: '_rat_' } }, 0.5], createFaceDetailsFoe({ parentQuest: {}, symbol: { original: '_rat_' } }, () => 0.5));
{
  const foe = { isFoe: true, parentQuest: {}, symbol: { original: '_wolf_' } };
  const person = { parentQuest: {}, race: 1, gender: 0, faceIndex: 1 };
  const kept = { parentQuest: { uid: 5 }, symbol: { original: '_k_' }, race: 1, gender: 0, faceIndex: 1 };
  clearEscortFaces();
  for (const r of [foe, kept]) addEscortFace(r, () => 0.25);
  dropEscortFace(person);
  c.add('faceDrop', [[foe, kept], person, 0.25], getEscortFacesSaveData());
  clearEscortFaces();
}
for (const r of rolls) c.add('faceFoe', [{ parentQuest: { uid: 3 }, symbol: { original: '_rat_' }, gender: 1 }, r], createFaceDetailsFoe({ parentQuest: { uid: 3 }, symbol: { original: '_rat_' }, gender: 1 }, () => r));
for (const f of [
  { factionFaceIndex: 0, faceIndex: 2 }, { factionFaceIndex: 60 }, { factionFaceIndex: 61 }, { factionFaceIndex: 502 }, { factionFaceIndex: 503, isChild: true, faceIndex: 3 },
  { factionFaceIndex: -1, targetRace: 2, gender: 0, faceIndex: 4 }, { factionFaceIndex: -1, targetRace: 2, gender: 1, faceIndex: 4 },
  { factionFaceIndex: -1, targetRace: 7, gender: 0, faceIndex: 1 }, { factionFaceIndex: -1, targetRace: 1, gender: 1, faceIndex: 1 }, { factionFaceIndex: null, faceIndex: 1 }, { faceIndex: 1, gender: 0 },
]) c.add('faceImage', [f], resolveFaceImage(f));
for (const [sizes, sy] of [[[], 36], [[null, { h: 30 }, { h: 48 }], 36], [[{ h: 48 }, { h: 40 }, { h: 41 }, { h: 10 }, null], 50], [[{ h: 64 }], 108]])
  c.add('faceLayout', [sizes.map((s) => s?.h ?? null), sy], layoutEscortFaces(sizes, sy));
for (const [px, sc] of [[0, 1], [100, 1], [100, 3], [400, 3], [NaN, 2], [50, 0], [50, Infinity], [-20, 1], [37.2, 1]])
  c.add('escortStartY', [px, sc], escortStartY({ clearPx: px, scale: sc }));
console.log(`scenerules ui_r5a: ${c.write('ui_r5a.json')} cases`);
