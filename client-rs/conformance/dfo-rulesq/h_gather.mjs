// src/scenes/gatherHost.js - E at a node (`press`: the lit row, a click, the cast's pass-on, `deps.choose`'s list, the
// first ready row; `pressRow` and `rowLabel`) and a finished act's node going (`finish`'s end, `blowLanded`, `fallNow`,
// `fell` and `answered`'s fall and refusal) - against the Rust (crates/dfo-rulesq gather_press).
//
// The host is a closure over some sixty seams. Its functions are read out of the source text as they stand and run in
// a scope that answers the seams these rules read; every other name is a stub that answers itself.
import { readFileSync } from 'node:fs';
const src = '../../../src/';
const { needLine } = await import(`${src}scenes/gatherHost.js`);
const { rulesqCases, mulberry32 } = await import('./cases.mjs');

const text = readFileSync(new URL(`${src}scenes/gatherHost.js`, import.meta.url), 'utf8');
const cut = (from, end) => {
  const i = text.indexOf(from);
  if (i < 0) throw new Error(`gatherHost.js: ${from} is gone`);
  const j = text.indexOf(end, i);
  return text.slice(i, j + end.length);
};
const line = (from) => cut(from, '\n');
const fn = (name) => cut(`\n  function ${name}(`, '\n  }\n');
const pressSrc = cut('\n    press({ click = false } = {}) {', '\n    },\n').replace('\n    press(', '\nfunction press(').replace(/},\n$/, '}\n');
const body = [
  line('  const pressable = '), line('  const rowLabel = '), fn('pressRow'), pressSrc,
  fn('finish'), fn('fallNow'), fn('fell'), fn('blowLanded'), fn('answered'),
].join('\n');

const U = new Proxy(function stub() {}, {
  get: (t, k) => (k === Symbol.toPrimitive ? () => 0 : k === 'then' ? undefined : U),
  apply: () => U,
});
const KEEP = new Set(['Math', 'Number', 'String', 'console', 'Promise', 'JSON', 'Object', 'Array', 'Set', 'Map', 'undefined', 'Boolean']);
/** The sliced host over `seams`: its own functions, and its seams' state as the functions leave it. */
function host(seams) {
  const scope = new Proxy(seams, {
    has: (t, k) => typeof k === 'string' && !KEEP.has(k),
    get: (t, k) => (k in t ? t[k] : typeof k === 'symbol' ? undefined : U),   // the scope's @@unscopables none
    set: (t, k, v) => { t[k] = v; return true; },
  });
  // eslint-disable-next-line no-new-func
  return new Function('scope', `with (scope) {\n${body}\nreturn { press, finish, blowLanded, answered };\n}`)(scope);
}

const { add, write } = rulesqCases();
const VERBS = ['Mine Iron', 'Skin the Bear', 'Search the Bear', 'Pick Rose'];
const RESTS = [undefined, '', 'needs Mining 25', 'being counted', 'felled today'];
for (let seed = 1; seed <= 120; seed++) {
  const rng = mulberry32(seed * 31 + 11);
  const pick = (a) => a[Math.floor(rng() * a.length)];
  const log = [];
  const rowOf = (i) => {
    const r = { id: pick(['hide', 'search', 'ore', String(i)]), verb: pick(VERBS), rest: pick(RESTS), ready: rng() < 0.45, loot: rng() < 0.15, profession: 'mining' };
    if (rng() < 0.3) r.needsRank = 25;
    if (rng() < 0.15) r.open = true;
    return r;
  };
  const asRow = (r) => [r.id, r.verb, r.rest ?? null, r.ready, r.open === true, r.loot, needLine(r, () => 7)];
  /** the rows as the kind hands them: an opening row's `open` the world's door */
  const live = (rows) => rows.map((r) => (r.open ? { ...r, open: () => log.push(['open', r.id]) } : { ...r }));
  const kind = {
    id: 'k', cracks: false, gone: () => seams.gone, goneSound: null,
    felled: (n) => log.push(['felled', n.key]),
    refused: (key, e) => log.push(['refused', key, e]),
  };
  let rowsNow = [];
  let picker = null;
  const seams = {
    act: null, target: null, worked: null, passedOn: '', passedCast: null, passedCastAt: 0, follow: null, swings: [],
    gone: false, cracks: new Map(), stood: new Map(), kinds: [kind],
    live: () => true, book: { state: { open: true }, harvest: () => new Promise(() => {}) },
    rowsFor: () => live(rowsNow), menuKey: (t) => `prof:${t.node.key}`, needLine, rank: () => 7,
    start: (t, plan, tool, byPress) => { log.push(['start', plan.id, byPress]); return true; },
    kindOf: () => kind, pixelKey: (x, y) => `${x},${y}`,
    restandOf: () => log.push(['restand']), unwork: () => log.push(['unwork']),
    feel: () => log.push(['feel']),
    ear: { say: (name) => { if (name === 'fall') log.push(['sound']); }, stop: () => log.push(['stop']), hush: (k) => log.push(['hush', k]) },
    deps: { eye: () => ({ pos: [0, 0, 0] }), pixelTranslation: () => [0, 0, 0], lit: () => seams.lit, choose: (labels, p) => { log.push(['choose', labels]); picker = p; return seams.opens; }, nowMs: () => 0 },
  };
  const h = host(seams);
  const ops = [];
  const out = [];
  let a = null;
  let n = 0;
  for (let s = 0; s < 40; s++) {
    log.length = 0;
    const w = rng();
    if (w < 0.35) {
      // E (or a click) at a node of 0..3 rows
      rowsNow = Array.from({ length: Math.floor(rng() * 4) }, (_, i) => rowOf(i));
      const ask = {
        acting: rng() < 0.08, click: rng() < 0.2, can: rng() < 0.9, yields: rng() < 0.1,
        lit: rng() < 0.3 ? pick(['hide', 'search', 'ore', '0', 'none']) : null, opens: rng() < 0.7,
      };
      Object.assign(seams, { act: ask.acting ? {} : null, target: ask.can ? { node: { key: 'n', yields: ask.yields } } : null, lit: ask.lit, opens: ask.opens });
      seams.book.state.open = true;
      picker = null;
      const took = h.press({ click: ask.click });
      ops.push(['press', ask, rowsNow.map(asRow)]);
      out.push([took, seams.passedOn, seams.passedCast != null, log.slice()]);
    } else if (w < 0.42) {
      // the list's row picked later, the node's rows read again
      if (rng() < 0.5) rowsNow = Array.from({ length: Math.floor(rng() * 4) }, (_, i) => rowOf(i));
      const i = Math.floor(rng() * 3);
      seams.passedOn = '';
      if (picker) picker(i);
      ops.push(['pick', picker != null, i, rowsNow.map(asRow)]);
      out.push([seams.passedOn, log.slice()]);
    } else if (w < 0.55 || !a) {
      // an act at its end: its blow in the air or none
      seams.gone = rng() < 0.7;
      kind.goneSound = rng() < 0.5 ? 'fall' : null;
      const stoodNow = rng() < 0.7;
      a = {
        node: { key: `node${n++}` }, loose: rng() < 0.15, dungeon: rng() < 0.1, px: 1, py: 2, harvest: 'ore', profession: 'mining',
        act: { landsIn: rng() < 0.5 ? 0.2 : 0, state: {}, report: () => ({ clean: false, finds: 0 }) },
      };
      seams.stood = new Map(stoodNow ? [['1,2', { entry: {}, nodes: [{ key: a.node.key }] }]] : []);
      h.finish(a);
      ops.push(['finish', a.loose, a.dungeon, a.act.landsIn > 0, seams.gone, kind.goneSound != null, stoodNow]);
      out.push([a.landing === true, a.fell === true, log.slice()]);
    } else if (w < 0.75) {
      seams.gone = rng() < 0.8;
      h.blowLanded(a);
      ops.push(['blow', seams.gone]);
      out.push([a.landing === true, a.fell === true, a.whiff === true, log.slice()]);
    } else {
      seams.gone = rng() < 0.6;
      const r = pick([
        { ok: true, data: { xp: 3, track: { profession: 'mining', rank: 0 } } }, { ok: true, data: { xp: 3, track: { profession: 'mining', rank: 0 } } },
        { ok: false, error: 'node-taken' }, { ok: false, error: 'prof-rank' }, { ok: false, kept: true, error: 'offline' },
        { ok: false, error: 'lapsed' }, { elsewhere: true },
      ]);
      h.answered(a, r, 0);
      ops.push(['answer', r.ok === true ? 'ok' : r.elsewhere ? 'elsewhere' : r.kept ? 'kept' : r.error, seams.gone]);
      out.push([a.landing === true, a.fell === true, a.whiff === true, log.slice()]);
    }
  }
  add('script', [ops], out);
}
console.log(`h_gather: ${write('h_gather.json')} cases`);
