// The Imperial City's prebuild posts (crates/dfo-rulesu capital_prebuild): src/scenes/capitalPrebuild.js
// createCapitalPrebuild driven through scripted frames - the sweep's want and its letting go, the heading, readyToBuild's
// and firstReady's looks and the pieces they ask (`need`) - with the worker, the page's caches, the city's centre and
// its pixels stood in through the module's own seams. The slices' piece keys are the real slicePieceKeys', handed to
// the Rust as data (sliceWork's plan is not this crate's).
import { createCapitalPrebuild, slicePieceKeys, PREBUILD_REACH, NEED_AHEAD } from '../../../src/scenes/capitalPrebuild.js';
import { IMPERIAL_SPAN } from '../../../src/world/imperialCity.js';
import { fnv1a } from '../../../src/formats/fnv1a.js';
import { rulesuCases, mulberry32 } from './cases.mjs';

const { add, write } = rulesuCases();
const R = (IMPERIAL_SPAN - 1) / 2;
add('consts', [], [PREBUILD_REACH, NEED_AHEAD]);
// every slice's pieces for both views, as a count and the keys' FNV-1a (joined by '|'); a few whole
const enc = new TextEncoder();
for (let s = 0; s < IMPERIAL_SPAN * IMPERIAL_SPAN; s++)
  for (const near of [true, false]) {
    const k = slicePieceKeys(s, near);
    add('slicePieceKeys', [s, near], s % 97 === 0 ? k : [k.length, fnv1a(enc.encode(k.join('|')))]);
  }

/** A run: `ops` the frames' calls, each answered with what it returned and the worker's posts since the last. */
function run(seed, centre, ops) {
  const rng = mulberry32(seed);
  const held = new Set(), page = new Set(), posts = [];
  const host = { state: { current: null }, built: new Map() };
  const keys = {};
  const onPixel = (px, py) => {
    if (!centre) return null;
    const sx = px - centre.px + R, sy = py - centre.py + R;
    if (sx < 0 || sy < 0 || sx >= IMPERIAL_SPAN || sy >= IMPERIAL_SPAN) return null;
    const s = sy * IMPERIAL_SPAN + sx;
    for (const near of [true, false]) keys[`${s}${near ? 'n' : 'f'}`] ??= slicePieceKeys(s, near);
    return { cap: { family: true }, s };
  };
  const make = () => ({
    alive: true,
    want: (list) => posts.push(['want', list.map((w) => [w.s, w.near])]),
    need: (k) => posts.push(['need', [...k]]),
    has: (k) => held.has(k),
    dispose: () => posts.push(['dispose']),
  });
  const pb = createCapitalPrebuild(host, { make, centre: () => centre, pageHas: (k) => page.has(k), onPixel });
  const out = [];
  for (const op of ops) {
    posts.length = 0;
    let got = null;
    if (op[0] === 'at') host.state.current = op[1] ? { x: op[1][0], y: op[1][1] } : null;
    else if (op[0] === 'sweep') pb.sweep();
    else if (op[0] === 'ready') got = pb.readyToBuild(op[1], op[2]);
    else if (op[0] === 'first') {
      const q = op[1].map(([px, py]) => ({ px, py }));
      host.built = new Map(op[2].map(([px, py]) => [`${px},${py}`, {}]));
      got = [pb.firstReady(q), q.map((p) => [p.px, p.py])];
    } else if (op[0] === 'land') {
      // the worker lands (or the page makes) a share of the keys of every slice looked at so far
      for (const k of Object.values(keys).flat()) if (rng() < op[1]) (rng() < 0.5 ? held : page).add(k);
      got = [[...held].sort(), [...page].sort()];
    } else if (op[0] === 'letgo') {
      for (const k of [...held]) if (rng() < op[1]) held.delete(k);
      got = [[...held].sort(), [...page].sort()];
    } else if (op[0] === 'drop') pb.drop();
    out.push([got, posts.map((p) => [...p]), pb.heading, pb.looks, !!pb.client]);
  }
  return { out, keys };
}

const C = { px: 600, py: -400 };
const scripts = [
  [1, C, [['at', [600, -400]], ['sweep'], ['sweep'], ['at', [601, -400]], ['sweep'], ['ready', 601, -400], ['ready', 602, -400],
    ['land', 0.4], ['ready', 601, -400], ['land', 1], ['ready', 601, -400], ['ready', 900, 900], ['letgo', 0.3], ['ready', 601, -400],
    ['at', [602, -401]], ['sweep'], ['at', [600 + PREBUILD_REACH + 1, -400]], ['sweep'], ['ready', 601, -400], ['at', [601, -400]], ['sweep']]],
  [7, C, [['at', [598, -398]], ['sweep'], ['first', [[599, -398], [598, -397], [597, -399], [598, -398], [600, -400], [10, 10]], [[598, -397]]],
    ['land', 0.5], ['first', [[599, -398], [598, -397], [597, -399], [598, -398], [600, -400], [10, 10]], [[598, -397], [600, -400]]],
    ['land', 1], ['first', [[599, -398], [598, -397], [10, 10]], []], ['letgo', 0.5],
    ['first', [[10, 10], [599, -398], [598, -397]], [[599, -398]]], ['first', [], []], ['drop'], ['first', [[599, -398]], []]]],
  [9, C, [['at', [590, -410]], ['sweep'], ['first', Array.from({ length: 12 }, (_, i) => [590 + (i % 4), -410 + Math.floor(i / 4)]), [[591, -410], [592, -409]]],
    ['at', [591, -410]], ['sweep'], ['at', [591, -409]], ['sweep'], ['at', [590, -410]], ['sweep'], ['at', null], ['sweep'], ['at', [590, -410]], ['sweep']]],
  [3, null, [['at', [600, -400]], ['sweep'], ['ready', 600, -400], ['first', [[600, -400]], []]]],
];
for (const [seed, centre, ops] of scripts) {
  const { out, keys } = run(seed, centre, ops);
  add('run', [seed, centre, ops, keys], out);
}
console.log(`dfo-rulesu d_prebuild: ${write('d_prebuild.json')} cases`);
