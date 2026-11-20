// The Chapters' sheet, held to the JS: client-rs/crates/dfo-netrest/tests/side_sheet.rs reads
// fixtures/netrest/side_sheet.json. Run: node client-rs/conformance/netrest/side_sheet.mjs
import { netCases } from './cases.mjs';
import { createChapterSheet, SHEET_KEPT_MS, SHEET_STOPS } from '../../../src/net/chapterSheet.js';
import { chapterRollSeatsOf, chapterPatronOf } from '../../../src/net/npcChapterLaw.js';

const { add, write } = netCases();
let s0 = 0x5ee7;
const rnd = () => (s0 = (Math.imul(s0, 1103515245) + 12345) >>> 0) / 4294967296;
const ri = (lo, hi) => lo + Math.floor((hi - lo + 1) * rnd());
const pick = (a) => a[ri(0, a.length - 1)];
const tick = () => new Promise((r) => setTimeout(r, 0));

add('sheet.consts', [], [SHEET_KEPT_MS, SHEET_STOPS]);
const seatSets = [
  [{ seat: 'officer', name: ' Ann ' }, { seat: 'master', name: 'Bran' }, { seat: 'master', name: 'Cid' }, { seat: 'officer', name: 'Dov' },
    { seat: 'officer', name: 'Eli' }, { seat: 'officer', name: 'Fay' }, { seat: 'squire', name: 'Gus' }, { seat: 'officer', name: '  ' },
    { seat: 'officer', name: 5 }, null, 'x'],
  [{ seat: 'master', name: 'N'.repeat(40) }, { seat: 'officer', name: 'é'.repeat(33) }], null, 'x', [],
];
for (const s of seatSets) add('sheet.seats', [s], chapterRollSeatsOf(s));
const patrons = [
  { id: 'g0123456789', name: ' Iron Wolves ', tag: 'IW' }, { id: 'g0123456789', name: 'X'.repeat(40), tag: 'iw' },
  { id: 'g012345678', name: 'Short' }, { id: 'G0123456789', name: 'Caps' }, { id: 'g0123456789', name: '  ' },
  { id: 'g0123456789', name: 'Tagged', tag: 'ABCDE' }, { id: 'g0123456789', name: 'T', tag: 'A1' }, null, 'x', {},
];
for (const p of patrons) add('sheet.patron', [p], chapterPatronOf(p));

const factions = [41, 40, 42, 108, 26, 999];
const regions = [5, 17, 61];
const guilds = [
  { id: 'gaaaaaaaaaa', name: 'Wolves', tag: 'WO', heraldry: { field: 'azure', border: 'gold', device: 'wolf' } },
  { id: 'gbbbbbbbbbb', name: 'Bears' }, { id: 'gcccccccccc', name: 'Asps', tag: 'AS' }, { id: 'gdddddddddd', name: 'asps' },
];
const chapter = () => {
  const c = { f: pick(factions), region: pick(regions), strength: pick([0, 3, 7.5, -2]) };
  if (rnd() < 0.1) c.f = pick([1.5, '41', null]);
  if (rnd() < 0.05) c.strength = pick(['5', null]);
  if (rnd() < 0.6) c.seats = [{ seat: 'master', name: 'M' + ri(0, 9) }, { seat: 'officer', name: 'O' }];
  if (rnd() < 0.6) c.patron = pick(guilds);
  if (rnd() < 0.5) {
    c.event = pick(['calm', 'schism', 'succession', 'rivalry', 'nope']);
    c.season = pick([0, 3, -1]);
    c.rival = pick([40, 999]);
    c.shut = pick([true, false, 1]);
    c.doctrine = pick(['training', 'shelf', 'x']);
    c.sides = pick([['training', 'shelf'], ['x', 'shelf'], null]);
    c.heir = pick([0, 2, 3]);
  }
  return c;
};
for (let run = 0; run < 14; run++) {
  let pending = null;
  let t = 0;
  const S = createChapterSheet({
    door: { list: () => new Promise((res, rej) => (pending = { res, rej })) },
    nowMs: () => t,
  });
  const ops = [], out = [];
  for (let k = 0; k < 30; k++) {
    t += pick([0, 1000, 300000, 600000, 700000]);
    const r = rnd();
    let op, ret = null;
    if (r < 0.3) {
      const a = rnd() < 0.85
        ? { ok: true, data: { chapters: Array.from({ length: ri(0, 12) }, chapter) } }
        : pick([{ ok: false, error: 'auth' }, { ok: false, error: 'net' }, { ok: true, data: {} }, null, { ok: false, error: 'chapters-closed' }]);
      op = ['answer', a, t];
      if (pending) pending.res(a);
      pending = null;
    } else if (r < 0.35) {
      op = ['fail', null, t];
      if (pending) pending.rej(new Error('x'));
      pending = null;
    } else if (r < 0.5) {
      op = ['refresh', null, t];
      ret = S.refresh();
    } else if (r < 0.65) {
      op = ['strength', [pick(factions), pick(regions)], t];
      ret = S.strengthOf(...op[1]);
    } else if (r < 0.85) {
      op = ['chapter', [pick(factions), pick(regions)], t];
      ret = S.chapterOf(...op[1]);
    } else {
      op = ['patrons', pick(regions), t];
      ret = S.patronsIn(op[1]);
    }
    await tick();
    ops.push(op);
    out.push([ret, S.stopped, !!pending]);
  }
  add('sheet.run', [ops], out);
}

console.log('side_sheet:', write('side_sheet.json'));
