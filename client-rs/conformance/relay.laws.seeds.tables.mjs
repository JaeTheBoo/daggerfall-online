// More inputs for the tables family's laws (relay.laws.mjs), by law name: each one a law's whole input.

const STAKE = 'abcdef0123456789';
const HEX = '0123456789abcdef';
const DECK = Array.from({ length: 30 }, (_, i) => ['rat', 'orc', 'imp', 'lich', 'heal'][i % 5]);

// Iliac Hand: a view as the relay deals it (three holdings, two players), the room's (viewer -1) or a seat's.
const card = (uid, id) => ({ uid, id });
const holding = (id) => ({ id, room: 4, sides: [[card(1, 'rat')], [{ uid: 2, down: true }]], power: [1, 0] });
const view = (viewer) => ({
  turn: 2,
  viewer,
  holdings: [holding('daggerfall'), holding('sentinel'), holding('wayrest')],
  players: [
    { handCount: 3, deckCount: 20, magicka: 2, hand: [card(5, 'orc'), { uid: 6, id: 'x', form: 'imp' }], discard: [] },
    { handCount: 4, deckCount: 19, magicka: 2 },
  ],
});
const iliacState = (game) => ({
  chairs: 4,
  seats: [{ id: 'a', name: 'Ann', chair: 0 }, null],
  gameNo: 3,
  clockAt: 1000,
  last: { winner: null, how: 'draw', view: view(-1) },
  game,
});

// King's Gambit: a board all floor, two kings and a unit, mid-game.
const piece = (id, side, col, row, king) => ({
  id, side, col, row, king, ranged: false, unit: king ? (side ? 143 : 145) : 12, level: 3, maxHp: 30, hp: 20, atk: 5,
});
const gstate = {
  layout: 'open-field',
  tiles: new Array(15 * 13).fill(0),
  hazards: [{ col: 3, row: 4, kind: 'fire', active: true }],
  pieces: [piece(0, 0, 7, 0, true), piece(1, 1, 7, 12, true), piece(2, 0, 5, 2, false)],
  turn: 0,
  actions: 1,
  round: 2,
  ending: false,
  potions: [3, 2],
  over: null,
};
const gseat = (id, chair) => ({ id, name: id, chair, crown: 1, ready: true, stake: 50 });
const gambitOut = (state, events = []) => ({ table: 1, n: 4, events, state });

const fighter = (id, side) => [id, 'Brakk', side, 80, 100, '', id[0] === 'a' ? 1 : 0, 12, 50, 'Daggerfall', ''];

export const SEEDS = {
  validHoldemIn: [
    { op: 'sit', table: 3, chair: 5, chairs: 6, bb: 50, stake: 'order' },
    { op: 'void', table: 1, stake: 'x' },
    { op: 'topup', table: 15, stake: 'order' },
    { op: 'ack', table: 0, j: STAKE },
    { op: 'act', table: 4, action: { type: 'call', to: 9 } },
    { op: 'act', table: 4, action: { type: 'raise', to: 0 } },
    { op: 'look', table: 7 },
    { op: 'stand', table: 0 },
  ],
  validHoldemOut: [
    { table: 2, error: 'not your turn' },
    { table: 2, cashout: 'receipt' },
    { table: 2, n: 5, hole: { handNo: 3, cards: [0, 51] } },
    { table: 2, turn: { handNo: 3, legal: { check: true }, clockAt: 1234.5 } },
    { table: 2, n: 6, events: [{ t: 'sit' }], delta: { chairs: 3, bb: 10, seats: [null, { id: 'a', name: 'A', stack: 10 }] } },
    {
      table: 2,
      events: [],
      state: {
        chairs: 2, bb: 2, seats: [{ id: 'a', name: 'A', stack: 100 }, null], handNo: 1, button: 0, seed: -5, clockAt: 9,
        gold: false, handSeats: [0, 1], hand: { board: [1, 2, 3], seats: [{}, {}] },
      },
    },
    { table: 2, events: [], state: { chairs: 3, bb: 50, seats: [null, null, null], button: -1, hand: null } },
  ],
  validIliacIn: [
    { op: 'sit', table: 2, chair: 1, chairs: 2, deck: DECK, order: 'ord' },
    { op: 'sit', table: 2, chair: 0, chairs: 6, deck: DECK },
    { op: 'commit', table: 1, gameNo: 0, turn: 6, plays: [{ card: 6, holding: 0 }, { card: 0, holding: 2, x: 1 }] },
    { op: 'stand', table: 1, gameNo: 4 },
    { op: 'stand', table: 1 },
    { op: 'vouch', table: 1, order: 'o' },
    { op: 'ack', table: 1, j: HEX },
    { op: 'look', table: 15 },
  ],
  validIliacOut: [
    { table: 1, error: 'taken' },
    { table: 1, receipt: 'r' },
    { table: 1, mine: { gameNo: 3, seat: 1, clockAt: 5, view: view(1) } },
    { table: 1, events: [{ t: 'commit', seat: 0 }] },
    {
      table: 1,
      events: [
        { t: 'sit', seat: 0, chair: 1, name: 'A' }, { t: 'leave', seat: 1 }, { t: 'game', gameNo: 2, holdings: ['a', 'b', 'c'] },
        { t: 'end', winner: null, how: 'x' }, { t: 'turn', turn: 2 }, { t: 'reveal' },
      ],
      state: iliacState(view(-1)),
    },
    { table: 1, events: [], state: iliacState(null) },
  ],
  validGambitIn: [
    { op: 'sit', table: 2, chair: 1, chairs: 2, crown: 3 },
    { op: 'ready', table: 2, army: [1, 2, 12], crown: 0, stake: 'ord' },
    { op: 'ready', table: 2, army: [] },
    { op: 'act', table: 2, gameNo: 1, cmd: { type: 'move', piece: 2, col: 14, row: 12 } },
    { op: 'act', table: 2, gameNo: 1, cmd: { type: 'attack', piece: 2, target: 1 } },
    { op: 'act', table: 2, gameNo: 1, cmd: { type: 'potion', piece: 2 } },
    { op: 'act', table: 2, gameNo: 1, cmd: { type: 'end' } },
    { op: 'forfeit', table: 2, gameNo: 1 },
    { op: 'stand', table: 2 },
    { op: 'unready', table: 2 },
  ],
  validGambitOut: [
    { table: 1, error: 'refused' },
    { table: 1, receipt: 'r' },
    gambitOut({ chairs: 2, seats: [gseat('a', 0), gseat('b', 1)], pot: 100, gameNo: 2, clockAt: 5, endAt: 9, last: null, game: gstate }),
    gambitOut(
      { chairs: 4, seats: [gseat('a', 3), null], gameNo: 2, clockAt: 0, last: { winner: 1, how: 'king', game: gstate }, game: null },
      [
        { t: 'sit', seat: 0, chair: 3, name: 'a', crown: 1 }, { t: 'game', gameNo: 2, layout: 'ruined-keep', crowns: [0, 3] },
        { t: 'result', winner: null, how: 'draw' }, { t: 'move', side: 1, piece: 2, from: [1, 2], to: [2, 2] },
        { t: 'attack', side: 0, piece: 2, target: 1, damage: 4 }, { t: 'potion', side: 0, piece: 2, healed: 5 },
        { t: 'hazard', side: 1, piece: 1, kind: 'spikes', damage: 2 }, { t: 'end', side: 0 }, { t: 'leave', seat: 1 },
      ],
    ),
  ],
  validArenaIn: [
    { k: 'q', lv: 30, b: 'red', u: 1 },
    { k: 'y', o: HEX },
    { k: 'in', r: 'f', tier: 9, bout: 3, lv: 12, mh: 400, b: 'blue', z: HEX },
    { k: 'in', r: 's' },
    { k: 'hit', i: 'p1', d: 0, r: 2, w: -1, m: 15, q: 2147483647 },
    { k: 'ch', c: -1 },
    { k: 'ps', a: 'join', bn: 'red' },
    { k: 'ps', a: 'pick', r: 'm12', b: '' },
    { k: 'ps', a: 'kick', m: 'm3' },
    { k: 'ps', a: 'lock', l: 0 },
    { k: 'ps', a: 'go' },
    { k: 'out' },
  ],
  readArenaOut: [
    { k: 'qx', m: 'left' },
    { k: 'of', o: HEX, vs: { n: 'Brakk', r: 1200, t: 'champion', b: 'red', m: 30 }, until: 99, u: 1 },
    { k: 'go', o: HEX, side: 1, vs: { n: 'Brakk', t: null, b: null } },
    {
      k: 'live',
      l: [
        { o: HEX, kind: 'pvp', a: { n: 'A' }, b: { n: 'B', r: 3 }, tier: 2, u: 1, sp: 4, at: 5 },
        { o: HEX, kind: 'ex', h: 7, a: { b: 'red' }, b: { b: 'green' }, sp: 0, at: 1.5 },
        { o: HEX, kind: 'pve', a: { n: 'A' }, b: null, sp: 60, at: 0 },
      ],
    },
    {
      k: 'st', o: HEX, kind: 'pvp', u: 1, ph: 'fight', pa: 10, fa: 12, lim: 90000, f: [fighter('p0', 0), fighter('a1', 1)],
      me: 'p0', sp: 3, tier: 1, bout: 2, res: { side: null, how: 'judges' },
    },
    { k: 'st', o: HEX, kind: 'ex', h: 5, ph: 'wait', pa: 0, lim: 1, f: [], me: '', sp: 99 },
    { k: 'ev', e: [{ k: 'hit', at: 5, a: 'p0', b: 'a1', dmg: 7, n: -1, side: null, how: 'fall' }, { k: 'cheer', at: 1 }] },
    { k: 'hp', h: [['p0', 5, 10], ['a3', 0, 1]] },
    { k: 'mv', i: 'a0', x: 1, z: -2.5, tx: 3, tz: 4, v: 0, at: 9 },
    { k: 'atk', i: 'a2', at: 1, x: 0, z: 0, tg: 'p1', s: 'sweep', yw: -3.1, ox: 1, oz: 2 },
    { k: 'atk', i: 'a2', at: 1, x: 0, z: 0, tg: 'a0' },
    { k: 'blow', i: 'a1', d: 9, to: 'p0' },
    { k: 'rc', r: 'receipt' },
    { k: 'cr', c: 1, n: 60 },
    { k: 'sp', n: 0 },
    {
      k: 'pss', c: 'ABC234', hn: 'Host', hm: 'm1', h: 1, me: 'm1', r: 'm1', b: '', o: HEX, ph: 'fight',
      m: [['m1', 'Host', 0, 1, 'champion', 'red'], ['m22', 'Guest', 1, 0, '', '']], f: ['m1', 'm22'],
      hist: [['Host', 'Guest', -1, 'judges']], lo: 1,
    },
    { k: 'pss', c: 'ZZZZZZ', hn: 'H', hm: '', h: 0, me: 'm999', r: '', b: '', o: '', ph: '', m: [], f: [], hist: [], lo: 0 },
  ],
};
