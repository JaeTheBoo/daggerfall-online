// npcChapterLaw.js chapterChronicleLine against the Rust (crates/dfo-rulesz chapter_chronicle): a chapter's seat rows,
// its Season's event and season rows and its patron rows in words, under each counted Season or none.
const src = '../../../src/';
const L = await import(`${src}net/npcChapterLaw.js`);
const { ruleszCases, mulberry32 } = await import('./cases.mjs');

const { add, write } = ruleszCases();
const rng = mulberry32(0xc4a9);
const pick = (a) => a[Math.floor(rng() * a.length)];

// guild factions, the hidden two, a knightly order, no guild, and non-numbers
const FACTIONS = [41, 40, 42, 108, 26, 368, 416, 999, 0, '41', null, 41.5];
const SEATS = [null, undefined, '', 'master', 'officer', 'member', 0, false];
const WEEKS = [null, undefined, 0, 3, 12, 36, 37, 40, 44, 52, 80, 3.5, -2, 2 ** 53];
const ZEROS = [null, 0, 36, 10];
const NAMES = ['Alda', '', null, 7, 'Bryn of the Vale', 'Ånund'];
const SEASONS = [null, undefined, -1, 0, 1, 2, 12, 13, 25, 1.5, '2'];
const EVENTS = ['decline', 'crackdown', 'rivalry', 'ascendancy', 'schism', 'succession', 'calm', 'storm', null];
const PATRONS = ['The Silver Hand', '  Ebon Oath  ', '', '   ', 7, null, 'A Very Long Guild Name That Runs Past The Cap', ' Nbsp ', 'ÆØÅ guild of the Æsir hall, long'];

const row = (r) => JSON.parse(JSON.stringify(r)); // what the service's answer carries
const zero = () => pick(ZEROS);
const line = (r, z) => add('chronicle', [row(r), z], L.chapterChronicleLine(r, z));

// every seat change, by hand
for (const f of FACTIONS) {
  for (const from of SEATS) {
    for (const to of SEATS) line({ kind: 'seat', faction: f, week: pick(WEEKS), name: pick(NAMES), data: { from, to } }, zero());
  }
}
// weeks and Seasons
for (const w of WEEKS) for (const z of ZEROS) line({ kind: 'seat', faction: 41, week: w, name: 'Alda', data: { from: null, to: 'master' } }, z);
// a seat row with no data, no name, a strange kind
line({ kind: 'seat', faction: 41, week: 3, name: 'Alda' }, null);
line({ kind: 'seat', faction: 41, week: 3, data: null }, null);
line({ kind: 'nonsense', faction: 41, week: 3, data: { from: null, to: 'master' } }, null);
line(null, null);
line({}, 0);
// Season rows: the Master's Season, each event's words
for (let i = 0; i < 400; i++) {
  const ev = pick(EVENTS);
  const data = { season: pick(SEASONS), event: ev };
  if (ev === 'decline') data.fell = pick([0, 3, 12, -1, 2.5, null]);
  if (ev === 'crackdown') data.shut = pick([true, false, 1, 0, null, 'yes', '']);
  if (ev === 'rivalry') Object.assign(data, { won: pick([true, false, null, 1]), rival: pick(FACTIONS) });
  if (ev === 'schism') data.doctrine = pick(['training', 'shelf', 'writs', 'nope', null]);
  if (ev === 'succession') data.heir = pick([0, 3, 2.5, null, '3']);
  line({ kind: pick(['event', 'event', 'season']), faction: pick(FACTIONS), week: pick(WEEKS), name: pick(NAMES), data }, zero());
}
line({ kind: 'event', faction: 41, data: null }, null);
// patron rows
for (const f of FACTIONS) {
  for (const n of PATRONS) line({ kind: 'patron', faction: f, week: pick(WEEKS), data: { season: pick(SEASONS), name: n } }, zero());
}
for (const s of SEASONS) line({ kind: 'patron', faction: 40, data: { season: s, name: 'The Silver Hand' } }, null);
line({ kind: 'patron', faction: 40 }, null);
console.log(`rulesz b_chapter: ${write('b_chapter.json')} cases`);
