// The captain's ledger, against the Rust (crates/dfo-rulesn ledger): random scripts of the real createCaptainLedger's
// doors - deeds, regard, the log's counts, the marque, contracts held and moved by the sea's events, charts, the
// exchange's dealing, the Eltheric record, the captain's sky, and the save's three (a save read back whole, and one
// spoiled field by field). Each case is one script: its ops `[name, args]` and each op's answer, the save's at the end.
await import('../../../test/modsOff.js');
const L = await import('../../../src/systems/naval/captainLedger.js');
const { CAPTAIN_STARS } = await import('../../../src/systems/naval/captainTree.js');
const { rulesnCases, mulberry32 } = await import('./cases.mjs');

const { add, write } = rulesnCases();
const rng = mulberry32(8812);
const pick = (xs) => xs[Math.floor(rng() * xs.length)];
const int = (a, b) => a + Math.floor(rng() * (b - a + 1));
const maybe = (p, v) => (rng() < p ? v : undefined);

const CROWNS = ['Daggerfall', 'Wayrest', 'Sentinel', 'Daggerfall', 'Wayrest', 'Sentinel', 'Nowhere', 'constructor'];
const KINDS = ['bounty', 'hunt', 'delivery', 'salvage', 'survey'];
const IDS = ['c1', 'c2', 'c3', 'c4', 'c5', 'c6'];
const PORTS = ['daggerfall', 'wayrest', 'sentinel', 'tomb'];
const STARS = CAPTAIN_STARS.map((s) => s.id);

function contract() {
  const kind = rng() < 0.9 ? pick(KINDS) : 'raid';
  const c = { id: rng() < 0.95 ? pick(IDS) : 7, kind, crown: pick(CROWNS), title: 'A job', words: 'Do it.' };
  c.until = int(0, 3000);
  if (rng() < 0.03) delete c.until;
  c.pay = pick([100, 0, 250.6, 1e7, -50]);
  if (rng() < 0.1) delete c.pay;
  c.days = 3;
  if (rng() < 0.03) delete c.days;
  c.standing = pick([3, 70, -2, 4.6]);
  if (rng() < 0.1) delete c.standing;
  if (kind === 'hunt') c.need = int(1, 5);
  if (kind === 'salvage' || kind === 'survey') c.need = int(2, 6);
  if (rng() < 0.05) c.need = 3.5;
  if (rng() < 0.5) c.done = int(0, 3);
  if ((kind === 'bounty' || kind === 'salvage') && rng() < 0.95)
    c.target = { px: int(-40, 900), py: int(-40, 500), seed: int(0, 1e6) };
  if (kind === 'delivery') {
    if (rng() < 0.95) c.to = { key: pick(PORTS), name: 'Port' };
    c.boat = pick([null, 1, 2]);
  }
  if (kind === 'survey' && rng() < 0.5) c.seen = [1, 2, 2, -1, 3.5, 2 ** 32].slice(0, int(0, 6));
  if (rng() < 0.08) c.task = true;
  return c;
}
const event = () => {
  const ev = { type: pick(['end', 'study', 'haul', 'settled', 'lost', 'berth', 'wrecked', 'unported', 'other']) };
  if (rng() < 0.6) ev.bounty = pick(IDS);
  if (rng() < 0.6) ev.faction = pick(['pirate', 'merchant']);
  if (rng() < 0.7) ev.crown = pick(CROWNS);
  if (rng() < 0.6) ev.act = pick(['sink', 'board', 'fire']);
  if (rng() < 0.5) ev.seed = pick([1, 2, 3, 2 ** 32 + 2, -1]);
  if (rng() < 0.5) ev.site = pick(IDS);
  if (rng() < 0.6) ev.port = pick(PORTS);
  if (rng() < 0.6) ev.boat = pick([1, 2, null]);
  if (rng() < 0.4) ev.id = pick(IDS);
  return ev;
};
const isle = () => (rng() < 0.05 ? pick([5, '12345,1', 'a,b']) : `${int(0, 12)},${int(0, 12)}`);
const day = () => pick([0, 3, 400, 1200, 5000, 20000, 7.6, NaN]);

const OPS = {
  deed: () => [
    pick(['fire', 'sink', 'board', 'repel', 'wave']),
    rng() < 0.1 ? null : { faction: pick(['pirate', 'merchant', 'navy', 'monster']), cargo: maybe(0.8, pick([1, 2, 3, 4, 7, 0])) },
    {
      crown: pick([null, ...CROWNS]),
      marque: rng() < 0.7 ? null : pick(['', ...CROWNS]),
      trade: rng() < 0.6 ? null : pick(['pirate', 'merchant', 'navy', 'ether', 'legend']),
      legend: rng() < 0.75 ? null : pick(['Kraken', 'Sea Wyrm', 'Maw', '']),
    },
  ],
  regard: () => [pick(CROWNS), pick([5, -3, 0, 12.6, 400, -400, NaN, 60])],
  note: () => {
    const f = pick([...KINDS, 'repelled', 'claimed', 'plunder', 'earned', 'traded', 'maps', 'islands', 'deepest', 'sailed', 'legends', 'bogus']);
    return rng() < 0.3 ? [f] : [f, pick([1, 2.7, 0, -1, 1e20, NaN, 500])];
  },
  sailed: () => [pick([10.5, 0, -5, 2e5, 99999.9, NaN, Infinity, 4828])],
  deepest: () => (rng() < 0.2 ? [pick([3.7, 0, 2000])] : [pick([3.7, 0, 2000, -1, NaN, 40]), day()]),
  prize: () => [pick(['Gold Hind', null, 'x'.repeat(60), 42]), pick([100, 50.5, 0, -3, NaN, 1e6])],
  takeRankChanges: () => [],
  marque: () => [pick([0, 100, 5000, NaN])],
  setMarque: () => [pick(CROWNS), pick([0, 200.7, 9000, NaN])],
  tearMarque: () => [],
  contracts: () => [],
  taken: () => [],
  holdContract: () => [rng() < 0.05 ? null : contract()],
  contractEvent: () => [rng() < 0.03 ? null : event()],
  expireContracts: () => [pick([0, 1000, 2500, 4000, NaN])],
  abandonContract: () => [pick(IDS)],
  charts: () => [],
  markChart: () => [
    rng() < 0.05 ? null : { id: rng() < 0.95 ? pick(IDS) : 3, px: int(0, 900), py: int(0, 500), seed: int(0, 1e6), near: 'Wayrest' },
  ],
  raiseChart: () => [pick(IDS)],
  wasRaised: () => [pick(IDS)],
  dealtAt: () => [pick(['daggerfall', 'wayrest', '12', '3', 5]), pick([1, 2])],
  deal: () => [
    rng() < 0.15 ? `p${int(0, 80)}` : pick(['daggerfall', 'wayrest', '12', '3', 5]),
    pick([1, 2, 1, 1, NaN]),
    pick(['fish', 'wine', '7', 3]),
    pick([2, 5.9, -1, 0]),
    pick(['bought', 'sold', 'bought', 'x']),
  ],
  chartIsle: () => [isle()],
  isCharted: () => [isle()],
  charted: () => [],
  chartedCount: () => [],
  endLegend: () => [pick(['kraken', 'maw', 'wyrm', 7]), day()],
  legendDay: () => [pick(['kraken', 'maw', 'wyrm', 'toString'])],
  endFleet: () => [pick([1, 2, 3, 4, 5, 6, -1, 1.5, 2 ** 53])],
  fleetEnded: () => [pick([1, 2, 3, 4, 5, 6])],
  haulWrack: () => [rng() < 0.05 ? 'w'.repeat(50) : `w${int(0, 20)}`],
  wrackHauled: () => [`w${int(0, 20)}`],
  gathered: () => [rng() < 0.03 ? 9 : `${int(0, 14)},${int(0, 14)}`, day()],
  gatheredDay: () => [`${int(0, 14)},${int(0, 14)}`],
  setCrossedFrom: () => [rng() < 0.05 ? null : { px: int(-9000, 9000) + pick([0, 0.5]), py: int(-9000, 9000) }],
  crossedFrom: () => [],
  crossed: () => [],
  hearLegend: () => [rng() < 0.05 ? 'h'.repeat(30) : `l${int(0, 40)}`],
  heard: () => [],
  crossings: () => [],
  season: () => [],
  captain: () => [],
  tree: () => [],
  setTree: () => [Array.from({ length: int(0, 8) }, () => (rng() < 0.1 ? 'nope' : pick(STARS)))],
  stats: () => [],
  crowns: () => [],
  log: () => [],
  standing: () => [pick(CROWNS)],
  rank: () => [pick(CROWNS)],
  save: () => [],
  newSave: () => [],
};
const NAMES = Object.keys(OPS);

/** A save spoiled: a field or two swapped for what an old or broken save may hold. */
function spoil(s) {
  const r = structuredClone(s);
  const n = int(0, 4);
  for (let i = 0; i < n; i++) {
    switch (int(0, 16)) {
      case 0: r.standing = { Daggerfall: pick(['40', 2000, -500, null, true, 12.5]), Wayrest: 'x' }; break;
      case 1: r.marque = pick([null, { crown: 'Wayrest', until: 5e9 }, { crown: 'Nope', until: 3 }, { crown: 'Sentinel', until: 77.7 }]); break;
      case 2: r.contracts = Array.from({ length: int(0, 6) }, contract); break;
      case 3: r.taken = ['a', 3, 'b', ...Array.from({ length: int(0, 70) }, (_, k) => `t${k}`)]; break;
      case 4: r.dealt = pick([
        { day: 3.5, port: 'wayrest', bought: { fish: 2.5, wine: -1, x: 'y' }, sold: null },
        { day: 4, at: { '9': { bought: { a: 1 } }, b: { sold: { '2': 3 } }, a: null } },
        { day: 'x', at: {} },
        { day: 2, at: Object.fromEntries(Array.from({ length: 70 }, (_, k) => [`q${k}`, { bought: { f: k + 1 } }])) },
      ]); break;
      case 5: r.charts = [{ id: 'k', px: 1.5, py: 2, seed: -1, near: 5 }, { id: 'k', px: 1, py: 1, seed: 1 }, { id: 2, px: 1, py: 1, seed: 1 }, ...Array.from({ length: int(0, 10) }, (_, k) => ({ id: `m${k}`, px: k, py: k, seed: k, words: 'w' }))]; break;
      case 6: r.raised = ['a', 'a', 5, 'r'.repeat(70), ...Array.from({ length: int(0, 70) }, (_, k) => `r${k}`)]; break;
      case 7: r.ether = { ...r.ether, charted: ['1,2', '1,2', '12345,1', 'x', 3, '0,0'] }; break;
      case 8: r.ether = { ...r.ether, legends: { a: 3.5, b: 'x', c: 9, ...Object.fromEntries(Array.from({ length: int(0, 40) }, (_, k) => [`L${k}`, k])) } }; break;
      case 9: r.ether = { ...r.ether, harvested: Object.fromEntries(Array.from({ length: int(0, 140) }, (_, k) => [`${k},1`, k + 0.5])) }; break;
      case 10: r.ether = { ...r.ether, from: pick([null, { px: 3.5, py: 4 }, { px: 9000, py: 1 }]), crossings: pick([-4, 7.9, 'x']) }; break;
      case 11: r.ether = { ...r.ether, heard: ['a', 'a', 'z'.repeat(30), 4, ...Array.from({ length: int(0, 40) }, (_, k) => `h${k}`)] }; break;
      case 12: r.ether = { ...r.ether, season: pick([null, { n: 2, deepest: 30, legends: 1 }, { n: 0, deepest: 1, legends: 1 }, { n: 3, deepest: 5000, legends: 1 }]) }; break;
      case 13: r.ether = { ...r.ether, fleets: [1, 1, -2, 1.5, 7, 8, 9, 10, 11], wrack: ['a', 'a', 'w'.repeat(49), ...Array.from({ length: 20 }, (_, k) => `w${k}`)] }; break;
      case 14: r.log = { ...r.log, sunk: { pirate: 3.7, navy: -2, merchant: 'x' }, repelled: 1e20, sailed: pick([-1, 2e10, 300.5]), legends: ['a', 4, 'b'.repeat(60)], best: pick([null, { name: 'n', worth: 5.5 }, { name: 3, worth: 1 }]), departed: pick([null, { port: 'x', sailed: 5 }, { port: '', sailed: 1 }, { port: 'y', sailed: 1e12 }]) }; break;
      case 15: r.tree = pick([null, ['helm', 'nope', ...STARS.slice(0, int(0, 12))], 'helm']); break;
      default: return pick([null, 5, 'x', {}, { log: null }]);
    }
  }
  return r;
}

let ops = 0;
for (let k = 0; k < 80; k++) {
  const led = L.createCaptainLedger();
  // each script leans on a few doors, so a long one fills the lists past their keeps
  const lean = Array.from({ length: int(1, 4) }, () => pick(NAMES));
  const len = k % 10 === 0 ? int(100, 150) : int(10, 50);
  const script = [];
  const answers = [];
  let lastSave = null;
  for (let i = 0; i < len; i++) {
    let name = rng() < 0.5 ? pick(lean) : pick(NAMES);
    if (rng() < 0.04) name = 'restore';
    let args;
    if (name === 'restore') args = [lastSave && rng() < 0.7 ? spoil(lastSave) : spoil(led.getSaveData())];
    else args = OPS[name]();
    script.push(structuredClone([name, args]));
    let got;
    if (name === 'save') got = lastSave = led.getSaveData();
    else if (name === 'newSave') got = led.newSaveData();
    else if (name === 'restore') got = led.restoreSaveData(...args);
    else if (name === 'log') got = led.log;
    else if (name === 'crossings') got = led.crossings;
    else got = led[name](...args);
    answers.push(structuredClone(got === undefined ? null : got));
  }
  answers.push(led.getSaveData());
  ops += len;
  add('script', script, answers);
}
console.log(`dfo-rulesn l_ledger: ${write('l_ledger.json')} cases, ${ops} ops`);
