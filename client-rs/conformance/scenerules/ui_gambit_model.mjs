// The King's Gambit panel's model (crates/dfo-scenerules ui/top/gambit_hud_model and gambit_table_words) against the
// JS: gambitHudModel over the setup (offline and at the online board), the army (offline, online, the gold table),
// the battle (mine, theirs, watched, staged, armed, chosen, the box) and the result, and the season board. Each case
// is [p, unit names] -> the model; the Rust reads the unit names from the case (the host's lookup).
import { gambitHudModel } from '../../../src/ui/gambitTableHud.js';
import { newGambit, KG_ROSTER, KG_KINGS } from '../../../src/net/kingsGambit.js';
import { GAMBIT_TIERS } from '../../../src/systems/gambit/gambitPatrons.js';
import { unitName, logLine, onlineRefusal, stakeRefusal, barkEnd, dealLine, seasonCounted, seasonKept } from '../../../src/ui/gambitTableWords.js';
import { sceneCases } from './cases.mjs';

const c = sceneCases();
const clone = (v) => JSON.parse(JSON.stringify(v));
const names = Object.fromEntries([...KG_ROSTER, ...KG_KINGS].map((u) => [u.id, unitName(u.id)]));
const model = (p) => c.add('model', [clone(p), names], gambitHudModel(p));

// ── the setup ──
const reg = (name, ti, nightLeft, forFun = false) => ({ name, seed: 7, chair: 1, tier: GAMBIT_TIERS[ti], nightLeft, forFun });
const REGS = [reg('Ulric', 0, 150), reg('Mara', 1, 40), reg('Bryn', 3, 0, true), reg('Tavi', 2, 5000)];
model({ phase: 'setup', regulars: [], regular: null, purse: 0 });
for (const [regular, purse, stakeMult, friendly] of [
  [null, 100, null, false], [0, 1000, null, false], [0, 1000, 2, false], [0, 15, 1, false], [0, 5, 1, false],
  [1, 1000, 1, false], [1, 1000, 5, false], [2, 1000, 1, false], [3, 250, 1, false], [3, 100000, 5, false],
  [3, 100000, 2, true], [9, 100, 1, false], [0, 1234567, 5, false],
])
  model({ phase: 'setup', regulars: REGS, regular, purse, stakeMult, friendly, crown: 'wayrest', canOnline: regular === 1, guideOpen: regular === 0, wordsOpen: true, log: ['a line'], why: purse === 5 ? 'Not enough gold.' : undefined });
model({ phase: 'setup', regulars: REGS, regular: 0, purse: 100, crown: 'nope', touch: true, more: true });

// ── the online board ──
const seats = [{ name: 'Ann', ready: true, stake: 200, mine: true }, null];
for (const [step, canSit, canBoard, boardOpen] of [['sit', true, true, false], ['full', false, true, true], ['alone', true, false, false]])
  model({ phase: 'setup', regulars: REGS, online: { seats, names: ['Ann', 'Bo'], canSit, canBoard, step, stepArgs: { name: 'Bo' }, gold: step === 'full' }, boardOpen, board: 'reading', crown: 'orsinium' });

// ── the army ──
const ids = KG_ROSTER.map((u) => u.id);
const ARMIES = [[], ids.slice(0, 3), ids.slice(0, 12), [ids[ids.length - 1], ids[0], ids[ids.length - 1]], ids.slice(5, 11)];
for (const army of ARMIES) {
  model({ phase: 'army', army, regulars: REGS, regular: 0, purse: 1000, stakeMult: 2, crown: 'sentinel' });
  model({ phase: 'army', army, regulars: REGS, regular: 2, purse: 1000, pressed: army[0] ?? ids[3], said: 'Joined.' });
}
model({ phase: 'army', army: [ids[0]], pressed: 99999 });
const stakes = [{ n: 10, enabled: true, chosen: false }, { n: 200, enabled: false, chosen: true, why: 'Too little gold.' }, { n: 50, enabled: true, chosen: false }];
for (const [army, gold, ready, staking, step, chosenAt] of [
  [[], false, false, false, 'alone', null], [ids.slice(0, 2), false, false, false, 'ready', null],
  [[], false, false, false, 'theirReady', null], [ids.slice(0, 2), true, false, false, 'ready', null],
  [ids.slice(0, 2), true, false, false, 'ready', 1], [ids.slice(0, 2), true, false, false, 'ready', 0],
  [ids.slice(0, 2), true, true, false, 'readyWait', 0], [ids.slice(0, 2), true, false, true, 'ready', 0],
]) {
  const st = clone(stakes).map((x, i) => ({ ...x, chosen: i === chosenAt }));
  model({ phase: 'army', army, online: { seats, names: ['Ann', 'Bo'], gold, ready, staking, step, stepArgs: { name: 'Bo' }, stakes: st }, crown: 'daggerfall' });
}

// ── the battle and the result ──
let s = 977;
const rand32 = () => (s = (Math.imul(s, 1664525) + 1013904223) >>> 0);
const st0 = newGambit({ armies: [ids.filter((_, i) => i % 5 === 0).slice(0, 6), ids.filter((_, i) => i % 4 === 1).slice(0, 6)], rand32 });
if (!st0) throw new Error('no game');
// bring a foe next to my second piece, put my third on a hazard, wound my first
const mineP = st0.pieces.filter((x) => x.side === 0), theirP = st0.pieces.filter((x) => x.side === 1);
theirP[1].col = mineP[1].col;
theirP[1].row = mineP[1].row - 1;
if (st0.hazards[0]) {
  mineP[2].col = st0.hazards[0].col;
  mineP[2].row = st0.hazards[0].row;
}
mineP[0].hp = Math.max(1, mineP[0].maxHp - 12);
const game = (patch = {}, stPatch = {}) => ({ state: { ...clone(st0), ...stPatch }, crowns: ['wayrest', 'sentinel'], name: 'Ulric', stake: 100, over: null, dealt: [7, 7], ...patch });
const king0 = st0.pieces.find((x) => x.side === 0 && x.king);
const BATTLES = [
  [{}, {}, {}],
  [{ selected: mineP[1].id, info: { piece: mineP[1].id } }, {}, {}],
  [{ selected: mineP[0].id, info: { piece: theirP[1].id }, touch: true }, {}, {}],
  [{ selected: king0.id, info: { piece: king0.id } }, {}, { potions: [0, 2] }],
  [{ selected: mineP[1].id, staged: { kind: 'attack', target: theirP[1].id, col: 0, row: 0 } }, {}, {}],
  [{ selected: mineP[1].id, staged: { kind: 'attack', target: 9999 } }, {}, {}],
  [{ selected: mineP[1].id, staged: { kind: 'move', col: 3, row: 3 } }, {}, {}],
  [{ info: { cell: [0, 0] }, armed: 'forfeit' }, { stake: 0 }, {}],
  [{ info: { cell: [mineP[2].col, mineP[2].row] }, armed: 'stand' }, {}, {}],
  [{ info: { cell: st0.hazards[1] ? [st0.hazards[1].col, st0.hazards[1].row] : [1, 1] } }, {}, {}],
  [{ info: { cell: [-1, 4] }, why: 'It is not your turn.' }, {}, { turn: 1 }],
  [{ selected: mineP[1].id }, {}, { turn: 0, ending: true }],
  [{}, {}, { turn: 1, ending: true, round: 3 }],
  [{}, { decided: true }, {}],
  [{}, {}, { round: 1 }],
  [{ armiesOpen: true, selected: theirP[0].id, info: { piece: 424242 } }, { dealt: [9, 6] }, {}],
];
for (const [patch, gPatch, stPatch] of BATTLES) model({ phase: 'battle', game: game(gPatch, stPatch), ...patch });
// online: a seat's clock, then a watcher
const watchOnline = { watching: true, names: ['Ann', 'Bo'], clock: 41, canSit: true, canBoard: true, step: 'sit' };
model({ phase: 'battle', game: game(), online: { names: ['Ann', 'Bo'], clock: 1, gold: true }, selected: mineP[1].id });
model({ phase: 'battle', game: game({}, { turn: 1 }), online: watchOnline, info: { piece: mineP[1].id } });
model({ phase: 'battle', game: game({ name: undefined }), online: { watching: true }, info: { piece: king0.id } });
// the result
const OVERS = [
  { winner: 0, fallen: 1, by: 'king' }, { winner: 1, fallen: 0, by: 'king' }, { winner: 1, fallen: 0, by: 'forfeit' },
  { winner: null, by: 'void' }, { winner: 0, fallen: 1, by: 'army' }, { winner: 0, by: 'king', how: 'left' },
  { winner: 0, by: 'king', how: 'idle' }, { winner: 1, by: 'king', how: 'idle' }, { winner: 0, by: 'forfeit', how: 'forfeit' },
];
for (const over of OVERS) {
  model({ phase: 'over', game: game({ over }) });
  model({ phase: 'over', game: game({ over, stake: 0, nightSpent: true }) });
  model({ phase: 'over', game: game({ over }), online: { names: ['Ann', 'Bo'], canBoard: true }, boardOpen: true, board: 'failed' });
  model({ phase: 'over', game: game({ over, pot: 400 }), online: watchOnline });
}
model({ phase: 'over', game: game({ over: undefined, pot: 0 }), online: { ...watchOnline, canSit: false } });

// ── the season board ──
const BOARD = {
  season: { n: 4 },
  rows: [{ rank: 1, name: 'Ann', rating: 1612, wins: 1, losses: 0 }, { rank: 2, name: 'Bo', rating: 1500, wins: 12, losses: 1, you: true }],
  me: { games: 13, rating: 1500, wins: 12, losses: 1 },
  champion: { name: 'Ann' },
  titleNeeds: { games: 20, foes: 1 },
};
model({ phase: 'setup', online: { seats, canBoard: true, step: 'sit' }, boardOpen: true, board: BOARD });
model({ phase: 'setup', online: { seats, canBoard: true, step: 'sit' }, boardOpen: true, board: { ...BOARD, rows: [], pinned: { rank: 31, you: true }, champion: null } });
model({ phase: 'setup', online: { seats, canBoard: true, step: 'sit' }, boardOpen: true, board: { season: null, me: { games: 0 } } });
model({ phase: 'setup', online: { seats, canBoard: true, step: 'sit' }, boardOpen: false, board: BOARD });

// ── the words the table's half says ──
const pn = (id) => (id === 3 ? 'King Gothryd' : `piece ${id}`);
for (const e of [
  { t: 'game', layout: 'ruined-keep' }, { t: 'move', side: 0, piece: 1 }, { t: 'move', side: 1, piece: 3 },
  { t: 'attack', side: 0, piece: 1, target: 3, damage: 9, killed: true }, { t: 'attack', side: 1, piece: 2, target: 1, damage: 4, shot: true },
  { t: 'attack', side: 1, piece: 2, target: 1, damage: 4 }, { t: 'potion', side: 0, piece: 1, healed: 30 }, { t: 'potion', side: 1, piece: 2, healed: 12 },
  { t: 'hazard', side: 0, piece: 1, kind: 'fire', damage: 6, killed: true }, { t: 'hazard', side: 1, piece: 2, kind: 'spikes', damage: 4 },
  { t: 'armed', cells: [1] }, { t: 'armed', cells: [1, 2] }, { t: 'warning', kind: 'poison', cells: [1, 2, 3] }, { t: 'turn', side: 0, round: 2 },
  { t: 'turn', side: 1, round: 2 }, { t: 'end', side: 0 }, { t: 'end', side: 1 }, { t: 'forfeit', side: 1 }, { t: 'forfeit', side: 0 },
  { t: 'timeout', side: 0 }, { t: 'timeout', side: 1 }, { t: 'decided', by: 'void' }, { t: 'decided', winner: 0 }, { t: 'decided', winner: 1 }, { t: 'nope' },
])
  c.add('logLine', [e], logLine(e, { regular: 'Ulric', names: pn }));
for (const w of ['link', 'stake spent', 'table differs', 'units', 'rand', 'nope']) c.add('onlineRefusal', [w], onlineRefusal(w));
for (const r of [null, { unknown: true }, { error: 'realm-gold' }, { error: 'cards-kept-full' }, { error: 'x' }]) c.add('stakeRefusal', [r], stakeRefusal(r));
for (const [won, roll] of [[true, 0], [true, 0.5], [true, 0.99], [false, 0.1], [false, 0.4], [false, 2]]) c.add('barkEnd', [won, roll], barkEnd(won, roll));
for (const stake of [0, 1500]) c.add('dealLine', ['Ulric', stake], dealLine('Ulric', stake));
for (const [r, d] of [[1500, 12], [1490, -10], [1500, 0]]) c.add('seasonCounted', [r, d], seasonCounted(r, d));
for (const cap of ['day', 'season', undefined]) c.add('seasonKept', [cap ?? null], seasonKept(cap));
console.log(`scenerules ui_gambit_model: ${c.write('ui_gambit_model.json')} cases`);
