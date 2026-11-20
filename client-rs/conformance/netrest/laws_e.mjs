// The staff's commands and the Royal Tourney's fold and HUD, held to the JS: client-rs/crates/dfo-netrest/tests/
// laws_e.rs reads fixtures/netrest/laws_e.json. Run: node client-rs/conformance/netrest/laws_e.mjs
import { netCases } from './cases.mjs';
import * as SC from '../../../src/net/staffCommands.js';
import * as RL from '../../../src/net/royalLink.js';

const { add, write } = netCases();
let s0 = 0xe0e0;
const rnd = () => (s0 = (Math.imul(s0, 1103515245) + 12345) >>> 0) / 4294967296;
const ri = (lo, hi) => lo + Math.floor((hi - lo + 1) * rnd());
const pick = (a) => a[ri(0, a.length - 1)];

// ── the staff's commands ──
add('sc.consts', [], [SC.STAFF_GLYPHS, SC.STAFF_COMMANDS, SC.TP_MAP_W, SC.TP_MAP_H, SC.STAFF_HELP_LINES]);
for (const g of [null, [], ['dev'], ['x', 'dm'], ['shadowfang'], 'dev', [5]]) add('sc.isStaff', [g], SC.isStaff(g));
const lines = ['/tp', '/tp Daggerfall', '/TP  Daggerfall   Hollow ', '/tp 10 20', '/tp 999 499', '/tp 1000 5', '/tp 5 500', '/tp 10 20 30', '/tp -1 5', '/tp @', '/tp @ Bob ',
  '/tp @Bob', '/tp ' + 'x'.repeat(70), '/tpa', '/tpa @Bob', '/tpa  Bob  Two', '/god', '/god on', '/god OFF', '/god maybe', '/god on off', '/fly', '/fly off', '/heal', '/heal now',
  '/pos', '/staff', '/relay', '/relay  Foo   bar ', '/nope', 'tp x', '/tp\tA\nB', '/tpx', '/tp5', '/ tp', '/tp 007 08', '/tp ' + '😀'.repeat(40)];
for (const l of lines) for (const [god, fly] of [[false, false], [true, true]]) {
  // the relay's own words are relayCfg.js's: the line is held to what is handed on
  if (/^\/relay(\s|$)/i.test(l.trim())) add('sc.parse', [l, god, fly], { relay: l.trim().slice(6).replace(/\s+/g, ' ').trim() });
  else add('sc.parse', [l, god, fly], SC.parseStaffCommand(l, { god, fly }));
}
const places = [{ name: 'Daggerfall' }, { name: 'Daggerfall Hollow' }, { name: "Ghar'ka Hollow" }, { name: 'Old Daggerfall Road' }, { name: 'Sentinel' }, { name: 'The Wrothgarian-Mountains' },
  { name: '' }, null, { name: 5 }, { name: 'Daggerfal' }, { name: 'Ab' }, { name: 'aB' }];
for (const typed of ['daggerfall', 'DAGGERFALL', 'dagger', 'fall', 'gharka', "ghar'ka", 'wrothgarian mountains', 'wrothgarian-mountains', 'ab', 'nope', '', '  ', '5', 'hollow'])
  add('sc.findPlace', [places, typed], ((r) => (r === null ? -1 : places.indexOf(r)))(SC.findPlace(places, typed)));
const players = [{ name: 'Bob' }, { name: 'Bobby' }, { name: 'Gentle Wind' }, { name: 'bob' }, null, { name: "O'Neil" }];
for (const typed of ['bob', 'bo', 'gentle', 'gentle-wind', 'oneil', 'x', '']) add('sc.findPlayer', [players, typed], ((r) => (r === null ? -1 : players.indexOf(r)))(SC.findPlayer(players, typed)));

// ── the Royal Tourney ──
const ids = ['me', 'p1', 'p2', 'p3', '7', '12'];
const frame = (now) => {
  switch (pick(['st', 'hp', 'fell', 'bout', 'bend', 'lad', 'ask', 'ask', 'no', 'zz', null])) {
    case 'st': return { k: 'st', f: Array.from({ length: ri(0, 4) }, () => [pick(ids), ri(0, 100), pick([100, 120, 0]), pick([0, 1])]) };
    case 'hp': { const m = pick([100, 120, 0]); return { k: 'hp', id: pick(ids), h: ri(-5, m), m }; }
    case 'fell': return { k: 'fell', id: pick(ids) };
    case 'bout': { const a = pick(ids); let b = pick(ids); if (b === a) b = 'p9'; const s = now + pick([-60000, -1000, 0, 2500]); return { k: 'bout', a, b, n: ri(1, 4), s, e: s + 300000 }; }
    case 'bend': return { k: 'bend', n: ri(1, 4), w: pick(ids), l: pick(ids), c: pick([0, 1, true, false]) };
    case 'lad': return { k: 'lad', l: Array.from({ length: ri(0, 7) }, () => [pick([...ids, null, '']), ri(0, 3), ri(0, 3)]) };
    case 'ask': return { k: 'ask', id: pick(ids) };
    case 'no': return { k: 'no', m: 'Not now.' };
    case 'zz': return { k: 'zz' };
    default: return null;
  }
};
const names = { p1: 'Aldo', p2: '', '7': 'Seven', '12': 'Twelve' };
for (let i = 0; i < 40; i++) {
  let s = RL.ROYAL_STATE_EMPTY, now = 1_000_000;
  const steps = [];
  const t = { seat: pick(['Daggerfall', 'wayrest', 'Ïle']), prize: pick([0, 1500, 1234567, 12.5]), endsMs: pick([undefined, now + 3 * 86400000 + 5 * 3600000, now + 125 * 60000, now - 5]) };
  for (let j = 0; j < 25; j++) {
    now += pick([0, 500, 4000, 15000, 31000]);
    const g = frame(now);
    s = RL.foldRoyal(s, g, now);
    const watching = rnd() < 0.15;
    steps.push([g, now, watching, RL.royalHudModel(s, t, 'me', now, { watching, name: (id) => names[id] ?? '' }), s.heardAt]);
  }
  add('rl.seq', [t, steps], null);
}
add('rl.consts', [], [RL.ROYAL_HUD_ROWS, RL.ROYAL_LAST_SHOWN_MS]);

console.log('laws_e:', write('laws_e.json'));
