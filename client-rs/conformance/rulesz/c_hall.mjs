// hallOfRecords.js hallOfRecordsRoll against the Rust (crates/dfo-rulesz hall_roll): the Roll of Arms - each guild a
// Chronicle row's line names, once by its tag now, in the order the lines name them, with its arms in words. `armsOf`
// is a table by tag (with the name it answers to, or any name), as the host's heraldry index is.
const src = '../../../src/';
const { hallOfRecordsRoll } = await import(`${src}ui/hallOfRecords.js`);
const { ruleszCases, mulberry32 } = await import('./cases.mjs');

const { add, write } = ruleszCases();
const rng = mulberry32(0x4a11);
const pick = (a) => a[Math.floor(rng() * a.length)];

const SEATS = [
  { key: 3021, name: 'Anticlere', region: 21, tier: 'palace', pixel: [402, 151] },
  { key: 4410, name: 'Wayrest', region: 23, tier: 'palace', pixel: [800, 200], charter: 'the Charter of Wayrest' },
  { key: 9001, name: 'Solitude', region: 63, tier: 'keep', pixel: [2400, -1800] },
];
const GUILDS = [
  { name: 'The Silver Hand', tag: 'SH' },
  { name: 'Ebon Oath', tag: 'EO' },
  { name: 'Iron Circle', tag: 'IC' },
  { name: 'Ghost', tag: 'GH' },
  { name: 'Silver', tag: 'SV' },
  { name: 'The Silver Hand', tag: 'SH2' },
  { name: 'Øresund Rovers', tag: 'ØR' },
];
const ARMS = [
  { field: 'azure', border: 'gold', device: 'tower' },
  { field: 'crimson', border: 'argent', device: 'wolf' },
  { field: 'vert', border: 'sable', device: 'axe' },
  { field: 'azure', border: 'gold', device: 'eagle', division: 'quarterly', field2: 'crimson' },
  { field: 'sable', border: 'argent', device: 'owl', charge: 'gold' },
  { field: 'ash', border: 'gold', device: 'wolf' }, // no heraldry: a field of Ash
  { field: 'azure', border: 'azure', device: 'wolf' }, // no heraldry
];
const KINDS = ['claim', 'contested', 'right', 'held', 'season-end', 'relinquish', 'strike', 'neglect', 'late', 'lapse',
  'edict', 'siege-taken', 'siege-held', 'siege-forfeit', 'siege-absent', 'tourney-won', 'revolt', 'revolt-down',
  'siege-void', 'siege-voided', 'conscription', 'conscripted', 'fealty-sworn', 'fealty-broken', 'fealty-tribute',
  'fealty-lapsed', 'fort-begun', 'nonsense'];
const KEYS = ['guild', 'a', 'b', 'holder', 'from', 'against', 'vassal', 'liege', 'breaker', 'crown'];

const guild = () => {
  const g = { ...pick(GUILDS) };
  const r = rng();
  if (r < 0.15) g.now = { ...pick(GUILDS) }; // renamed since
  else if (r < 0.2) g.now = { tag: 'NW' }; // a now with no name: none
  else if (r < 0.23) delete g.tag;
  return g;
};
const rowOf = () => {
  const data = {};
  for (const k of KEYS) data[k] = guild(); // the service writes every guild a kind names
  if (rng() < 0.2) data.battle = pick(['siege', 'tourney', 'revolt']);
  if (rng() < 0.3) data.carried = rng() < 0.5;
  if (rng() < 0.3) data.restored = rng() < 0.5;
  if (rng() < 0.1) data.junk = pick([7, 'x', null, [1, 2]]);
  data.total = 6100;
  return { kind: pick(KINDS), week: Math.floor(rng() * 40), data };
};

// a table: tag -> [name or null (any), arms]
const tableOf = () => {
  const t = {};
  for (const g of [...GUILDS, { tag: 'NW', name: 'Nw' }]) {
    if (rng() < 0.75) t[g.tag] = [rng() < 0.3 ? g.name : rng() < 0.15 ? 'Some Other' : null, pick(ARMS)];
  }
  return t;
};
const armsOfTable = (t) => (tag, name) => {
  const e = t[tag];
  return e && (e[0] === null || e[0] === name) ? e[1] : null;
};

for (let i = 0; i < 500; i++) {
  const rows = Array.from({ length: Math.floor(rng() * 6) }, rowOf);
  const seat = pick(SEATS);
  const table = tableOf();
  add('roll', [rows, seat, table], hallOfRecordsRoll(rows, seat, armsOfTable(table)));
}
// no lookup, no rows
const rows = [rowOf(), rowOf()];
add('roll', [rows, SEATS[0], null], hallOfRecordsRoll(rows, SEATS[0], null));
add('roll', [null, SEATS[0], {}], hallOfRecordsRoll(null, SEATS[0], () => null));
add('roll', [[null, 7, { kind: 'nonsense' }], SEATS[0], { SH: [null, ARMS[0]] }], hallOfRecordsRoll([null, 7, { kind: 'nonsense' }], SEATS[0], armsOfTable({ SH: [null, ARMS[0]] })));
console.log(`rulesz c_hall: ${write('c_hall.json')} cases`);
