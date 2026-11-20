// The windows' rules of src/ui/[i-z]*.js (crates/dfo-scenerules/src/ui/top/*.rs).
import * as PW from '../../../src/ui/profileWindow.js';
import { itemLongName } from '../../../src/systems/item/itemInfo.js';
import * as ST from '../../../src/ui/saveTile.js';
import { cardById } from '../../../src/net/iliac/iliacCards.js';
import * as IL from '../../../src/ui/iliacTableHud.js';
import * as PP from '../../../src/ui/packPages.js';
import { isIngredientTemplate } from '../../../src/ui/native/nativeInventory.js';
import * as SF from '../../../src/ui/storeFilter.js';
import { isMaterialItem } from '../../../src/systems/materialsBag.js';
import { itemSaysMaterial } from '../../../src/systems/item/itemInfo.js';
import * as WS from '../../../src/ui/workSift.js';
import * as WT from '../../../src/ui/workTab.js';
import { sceneCases } from './cases.mjs';

const c = sceneCases();

// profileWindow.js
const pieces = [
  { equipSlot: 12, group: 'Armor', templateIndex: 102, material: 2, name: 'Helm' },
  { equipSlot: 4, group: 'Jewellery', templateIndex: 0, name: 'Ring' },
  { equipSlot: 5, group: 'Jewellery', templateIndex: 0, name: 'Ring' },
  { equipSlot: 19, group: 'Weapons', templateIndex: 115, material: 1, name: 'Longsword' },
  { equipSlot: 21, group: 'Armor', templateIndex: 109, name: 'Kite Shield' },
  { equipSlot: 17, group: 'Men\'s Clothing', templateIndex: 141, name: 'Shirt' },
  { equipSlot: 12, group: 'Armor', name: 'Second helm' },
  { equipSlot: 1.5, name: 'Half' },
  { equipSlot: 26, name: 'Boots' },
  { equipSlot: 14, group: 'Weapons', name: 'Odd cloak' },
  null,
  { equipSlot: 0, group: 'Jewellery', name: 'Amulet' },
];
const looks = [null, {}, { items: 'x' }, { items: pieces }, { items: pieces.slice(0, 3) }, { items: [pieces[1], pieces[2], pieces[8]] }];
for (const look of looks) {
  const names = (Array.isArray(look?.items) ? look.items : []).map((it) => (it && Number.isInteger(it.equipSlot) ? itemLongName(it) : null));
  const rows = PW.gearRows(look);
  c.add('gearRows', [look, names], rows);
  c.add('gearGroups', [rows], PW.gearGroups(rows));
}
for (const s of [0, 4, 12, 19, 21, 26]) for (const it of [null, { group: 'Weapons' }, { group: 'Armor' }, { group: 'Jewellery' }, { group: 'x' }])
  c.add('gearPartOf', [s, it], PW.gearPartOf(s, it));
for (const st of ['asking', 'answered', 'silent', 'unsupported', 'x']) for (const who of ['They', 'Ysolde'])
  c.add('profileNote', [st, who], PW.profileNote(st, who));
const records = [null, 'asking', 7, {}, { wins: 3, losses: 1 }, { wins: 0, losses: 0 },
  { gates: { closed: 4 }, raids: { defended: 1 }, serpents: { slain: 2 }, dragons: { slain: 1200 }, sds: { broken: 3 }, stars: { held: 9 }, ketch: { sailed: 5 } },
  { gates: { closed: 0 }, raids: { defended: -1 }, serpents: { slain: 2.5 }, dragons: { slain: '3' }, sds: null, stars: { held: 2 ** 53 }, ketch: { sailed: 1 } }];
for (const r of records) {
  c.add('profileDuelLine', [r], PW.profileDuelLine(r));
  c.add('profileRecordLines', [r], PW.profileRecordLines(r));
}
for (const v of [null, { level: '5' }, { level: '7' }]) for (const lv of [5, 0, 7, 3.5, 1000, -2, NaN]) {
  const out = PW.profileRenown(v, lv);
  c.add('profileRenown', [v, lv], out === v ? null : [out.level, out.levelTitle]);
}

// saveTile.js
const times = [null, {}, { gameTime: 100 }, { gameTime: 100, realTime: 5 }, { gameTime: 200, realTime: 1 }, { gameTime: 100, realTime: 9 }, { gameTime: NaN }];
for (const a of times) for (const b of times) c.add('newerBackup', [a, b], ST.newerBackup(a, b));
for (const d of [0, 1, 89, 90, 119, 120, 3599, 3600, 7199, 86399, 86400, 172800, -50, NaN, 1e9]) c.add('agoText', [1000, 1000 + d], ST.agoText(1000, 1000 + d));
c.add('agoText', [Infinity, 5], ST.agoText(Infinity, 5));
const cards = [null, { updatedAt: 500, bytes: 0 }, { updatedAt: 500, bytes: 10, gameTime: 9, realTime: 1 }, { updatedAt: 500, bytes: '3', gameTime: 7 }, { bytes: 5 }];
for (const signedIn of [false, true]) for (const characterId of [null, 'c1']) for (const card of cards) for (const busy of [false, true])
  for (const error of [null, 'denied']) for (const local of [true, false]) {
    const arg = { signedIn, characterId, card, busy, error, nowS: 9000, local, localTime: { gameTime: 7, realTime: 2 } };
    c.add('cloudStateOf', [arg], ST.cloudStateOf(arg));
  }
for (const s of [null, {}, { race: 'Breton', career: 'Mage', level: 4 }, { race: '', career: 'Thief', level: 0 }, { level: '12' }])
  { c.add('tileLine', [s], ST.tileLine(s)); c.add('tileWhen', [s], ST.tileWhen(s)); }
for (const s of [{ when: '5 Morning Star', hour: '07:05' }, { hour: '13:00' }]) c.add('tileWhen', [s], ST.tileWhen(s));
for (const card of [null, { characterId: 'a', saveName: 's1', characterName: 'Ysolde', gameTime: 600 }, { characterName: '', gameTime: NaN }])
  for (const df of [null, (m) => ({ hour: Math.floor(m / 60) % 24, minute: m % 60 })]) {
    const dt = (d) => `day of ${d.hour}`;
    const m = card?.gameTime;
    const date = Number.isFinite(m) && df ? df(m) : null;
    c.add('saveFromCard', [card, date ? [date.hour, date.minute] : null, date ? dt(date) : null], ST.saveFromCard(card, df, dt));
  }

// iliacTableHud.js
const H = (id, room, s0, s1, power) => ({ id, room, sides: [s0, s1], power });
const mkView = (viewer, extra = {}) => ({
  viewer,
  over: false,
  holdings: [H('mages-guild-hall', 4, [{ id: 'clavicus-vile' }], [], [3, 1]), H('castle-daggerfall', 2, [{ id: 'rat' }], [{ id: 'rat' }], [2, 2]), H('privateers-hold', 3, [{ id: 'clavicus-vile', down: true }, { id: 'x', form: 'clavicus-vile' }], [], [0, 5])],
  players: [{ hand: [{ id: 'frostbite' }, { id: 'shock' }, { id: 'rat' }, { id: 'giant-scorpion' }, { id: 'giant-bat' }], magicka: 3 }, { hand: [{ id: 'rat' }], magicka: 1, committed: true }],
  ...extra,
});
const views = [mkView(0), mkView(1), mkView(0, { over: true }), mkView(0, { players: [{ magicka: 1 }, {}] })];
for (const v of views) {
  for (const id of ['frostbite', 'shock', 'rat', 'giant-scorpion', 'clavicus-vile']) for (const h of [0, 1, 2]) c.add('viewCostOf', [v, id, h], IL.viewCostOf(v, cardById(id), h));
  for (const plays of [[], [{ card: 0, holding: 0 }], [{ card: 0, holding: 1 }], [{ card: 2, holding: 1 }, { card: 4, holding: 1 }], [{ card: 2, holding: 0 }, { card: 3, holding: 2 }],
    [{ card: 1, holding: 0 }, { card: 3, holding: 0 }], [{ card: 9, holding: 0 }], [{ card: 0, holding: 0 }, { card: 0, holding: 2 }], [{ card: 0, holding: 3 }], [{ card: 0.5, holding: 0 }], 'x', Array(8).fill({ card: 0, holding: 0 })]) {
    if (v.players[v.viewer].hand && Array.isArray(plays) && plays.every((x) => x.card >= 0 && x.card < 5 && Number.isInteger(x.card) && x.holding < 3)) c.add('stagedSpend', [v, plays], IL.stagedSpend(v, plays));
    c.add('stagedRefusal', [v, plays], IL.stagedRefusal(v, plays));
  }
}
c.add('stagedRefusal', [null, []], IL.stagedRefusal(null, []));
for (const card of [null, { down: true }, { down: true, id: 'rat' }, { id: 'rat' }, { id: 'rat', power: 9 }, { id: 'x', form: 'shock' }, { id: 'nope' }, { id: 'mages-guild-hall' }]) c.add('iliacFace', [card], IL.iliacFace(card));
const results = [null, { winner: null, held: [0, 1, null], total: [7, 7], by: 'power' }, { winner: 0, held: [0, 0, 1], total: [9, 4], by: 'holdings' }, { winner: 1, held: [0, 1, 1], total: [9, 4], by: 'holdings' }, { winner: 1, held: [null, null, null], total: [3, 12], by: 'power' }];
for (const r of results) for (const viewer of [0, 1, -1, undefined]) {
  const v = { ...mkView(viewer), result: r };
  for (const end of ['', 'left', 'won-left', 'void']) { c.add('resultLine', [v, end], IL.resultLine(v, end)); c.add('iliacOutcome', [v, end], IL.iliacOutcome(v, end)); }
  for (const h of [0, 1, 2]) c.add('holdingLead', [v, h], IL.holdingLead(v, h));
}
for (const end of ['', 'left']) { c.add('resultLine', [null, end], IL.resultLine(null, end)); c.add('iliacOutcome', [null, end], IL.iliacOutcome(null, end)); }
const boards = [null, { error: 'The board is down.' }, {}, { season: { n: 3, day: 12 }, rows: [{ rank: 1, name: 'Ysolde', rating: 1510, wins: 9, losses: 2, draws: 1 }, { rank: 2, rating: 1400, wins: 3, losses: 3, draws: 0, you: true }], pinned: { rank: 40, name: 'Me', rating: 1000, wins: 0, losses: 1, draws: 0, you: 1 }, champion: { name: 'Ysolde' }, me: { rating: 1000, games: 1 } },
  { season: { n: 4 }, rows: [], titleNeeds: { games: 12, foes: 6 }, me: { rating: 1200.5, games: 3 } }];
for (const b of boards) c.add('boardLines', [b], IL.boardLines(b));
for (const p of [null, {}, { card: 'rat', from: 'patron' }, { card: 'shock', from: 'deck' }, { card: 'nope' }]) for (const o of ['The regular', 'Ysolde'])
  c.add('prizeLine', [p, o], IL.prizeLine(p, o));

// packPages.js, storeFilter.js
const goods = [
  { group: 'Weapons', templateIndex: 115, material: 1, name: 'Steel Longsword', identified: true },
  { group: 'Weapons', templateIndex: 113, material: 6, name: 'Ebony Dagger', identified: true, rarity: 'rare' },
  { group: 'Armor', templateIndex: 102, material: 2, name: 'Silver Helm', identified: true },
  { group: 'Armor', templateIndex: 109, material: 0, name: 'Leather Cuirass', identified: true },
  { group: 'MensClothing', templateIndex: 141, name: 'Shirt' },
  { group: 'WomensClothing', templateIndex: 160, name: 'Dress' },
  { group: 'UselessItems1', templateIndex: 83, name: 'Potion' },
  { group: 'UselessItems1', templateIndex: 84, name: 'Junk' },
  { group: 'Gems', templateIndex: 0, name: 'Ruby' },
  { group: 'MiscItems', templateIndex: 275, name: 'Letter of credit' },
  { group: 'PlantIngredients1', templateIndex: 5, name: 'Root Tendrils' },
  { group: 'Books', templateIndex: 132, name: 'Spellbook' },
  { group: 'Books', templateIndex: 0, name: 'Book' },
  { group: 'Maps', templateIndex: 0, name: 'Map' },
  { group: 'MiscItems', templateIndex: 900, name: 'Thing', enchantments: [{ type: 1 }] },
  { group: 'MetalIngredients', templateIndex: 0, name: 'Iron ingot' },
  { group: 'MiscItems', templateIndex: 3, name: 'Rope', equipSlot: 4 },
  {},
];
for (const it of [null, ...goods]) c.add('pageOf', [it], PP.pageOf(it));
for (const i of [-1, 0, 77, 78, 5.5, NaN]) c.add('isIngredientTemplate', [i], isIngredientTemplate(i));
const tests = goods.map((it) => [isMaterialItem(it), itemSaysMaterial(it), it.name ?? '']);
// the store once: the Rust test keeps it for the store cases after it
c.add('goodsList', [goods, tests], null);
c.add('storeQuery', ['  Steel  '], SF.storeQuery('  Steel  '));
c.add('storeQuery', ['x'.repeat(50)], SF.storeQuery('x'.repeat(50)));
for (const cat of ['all', 'materials', 'weapons', 'armor', 'books', 'nope']) for (const rarity of ['all', 'rare', 'common', 'zzz'])
  for (const material of ['all', 'Steel', 'Leather', 'Ebony', 'Wood']) for (const query of ['', 'STEEL', '  e '])
    c.add('filterStore', [{ cat, rarity, material, query }], SF.filterStore(goods, { cat, rarity, material, query }).map((it) => goods.indexOf(it)));
for (const ch of ['all', 'books', 'potions', 'rare', 'gilded', 'Daedric', 'Steel']) {
  c.add('storeFilterOptions', [ch], SF.storeFilterOptions(goods, ch));
  c.add('storeRarityOptions', [ch], SF.storeRarityOptions(goods, ch));
  c.add('storeMaterialOptions', [ch], SF.storeMaterialOptions(goods, ch));
}


// workSift.js, workTab.js
const work = [
  { kind: 'court', open: true, fill: true, pay: 120, ends: 5000, name: 'Iron for the Court', words: WS.wordsOf('Iron for the Court', 'Daggerfall') },
  { kind: 'guild', open: false, fill: false, pay: 300, ends: 0, name: 'bolts of linen', words: WS.wordsOf('bolts of linen', null, 'Wayrest') },
  { kind: 'contract', open: true, fill: false, pay: NaN, ends: 2000, name: 'Ebony Dagger', words: WS.wordsOf('Ebony Dagger') },
  { kind: 'commission', open: true, fill: true, pay: 80, ends: Infinity, name: 'apple pie', words: WS.wordsOf('Apple Pie', 'Sentinel') },
  { kind: 'chapter', open: true, fill: true, pay: 80, ends: 2000, name: 'Apple pie', words: WS.wordsOf("Chapter's Ink") },
  { kind: 'court', open: true, fill: false, pay: 120, ends: 5000, name: 'Zinc', words: WS.wordsOf('Zinc') },
  { kind: 'odd', open: true, fill: true, pay: 1, ends: 1, name: 'Odd', words: 'odd' },
];
const workRow = (e) => work.indexOf(e);
// the list once: the Rust test keeps it for the siftWork and kindCounts cases after it
c.add('workList', [work], null);
for (const kind of ['all', 'court', 'commission', 'odd']) for (const find of ['', 'court', 'apple', 'chapters ink', 'zz']) for (const fill of [false, true])
  for (const sort of ['ending', 'pay', 'name', 'x']) for (const shown of [40, 2, 0, 1.5]) {
    const sift = { kind, find, fill, sort, shown };
    const r = WS.siftWork(work, sift);
    c.add('siftWork', [sift], { rows: r.rows.map(workRow), matched: r.matched });
    if (shown === 40 && sort === 'ending') c.add('kindCounts', [sift], [...WS.kindCounts(work, sift)]);
  }
for (const k of [...WS.WORK_KINDS, 'all', 'x']) c.add('kindWord', [k], WS.kindWord(k));
for (const k of [...WS.WORK_SORTS, 'x']) c.add('sortWord', [k], WS.sortWord(k));
c.add('wordsOf', [['Iron', null, '', 'Bar']], WS.wordsOf('Iron', null, '', 'Bar'));
for (const name of ['', 'the Bay', 'Daggerfall', 'Mournoth', 'twin Ss']) for (const camp of [false, true]) for (const cap of [false, true])
  c.add('seatWritPlace', [name, camp, cap], WT.seatWritPlace({ name, camp }, { cap }));
for (const d of [-5, 0, 1, 3599, 3600, 7200, 86399, 86400, 86400 * 2 + 5, 86400 * 1500]) c.add('writLeftText', [1000 + d, 1000], WT.writLeftText(1000 + d, 1000));
c.add('writLeftText', [NaN, -10], WT.writLeftText(NaN, -10));
c.add('writLeftText', [100, NaN], WT.writLeftText(100, NaN));

console.log(`scenerules ui_top_iz: ${c.write('ui_top_iz.json')} cases`);
