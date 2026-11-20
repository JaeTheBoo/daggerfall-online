// Part a's biography effects (crates/dfo-sysa biography), run on the real JS and recorded for
// crates/dfo-sysa/tests/a_bio.rs. Deterministic: every draw is a seeded mulberry32.
import { sysaCases } from './cases.mjs';
import { rriOn } from '../items/boot.mjs';
import * as bio from '../../../src/systems/biography.js';

const { add, write } = sysaCases();
rriOn(); // the mod on, its patches laid, as the client boots
function rng(seed) {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}
const R = rng(20261127);
const int = (lo, hi) => lo + Math.floor(R() * (hi - lo + 1));
const pick = (l) => l[Math.floor(R() * l.length)];
const clone = (v) => (v === undefined ? null : JSON.parse(JSON.stringify(v)));
const quiet = (f) => {
  const [w, l] = [console.warn, console.log];
  console.warn = console.log = () => {};
  try {
    return f();
  } finally {
    [console.warn, console.log] = [w, l];
  }
};

const effect = () =>
  pick([
    () => `${int(-2, 37)} ${pick([int(-10, 10), 'x', ''])}`,
    () => `GP ${pick(['+', '-', '', '+ ', '- '])}${pick([int(0, 500), 'x'])}`,
    () => 'GP',
    () => `IT ${int(0, 30)} ${int(-1, 20)} ${pick([int(0, 9), 12, 'x'])}`,
    () => `IT ${pick([2, 3, 6, 12, 25])} ${int(0, 18)} ${int(0, 9)}`,
    () => `r${pick([int(-1, 12), 'x', ''])} ${pick([int(-20, 20), 'y'])}`,
    () => `rf${pick([int(0, 300), 'x'])} ${int(-20, 20)}`,
    () => `${pick(['RP', 'FT', 'RR', 'RD', 'MR', 'TH'])} ${pick([int(-30, 30), 'q'])}`,
    () => `${pick(['#', '!', '?'])}${int(0, 9000)}`,
    () => pick(['AE 1', 'AF', 'AO 2', '&', '', 'Zx 1', '  7   3 ', '3.5 2', '0x1 2']),
  ])();

for (let i = 0; i < 500; i++) {
  const e = {
    ...(R() < 0.9 ? { skills: Array.from({ length: pick([35, 10]) }, () => (R() < 0.05 ? null : int(0, 100))) } : {}),
    ...(R() < 0.7 ? { goldPieces: int(0, 400) } : {}),
    ...(R() < 0.3 ? { sGroupReputations: Array.from({ length: pick([11, 3]) }, () => int(-5, 5)) } : {}),
  };
  const fx = effect();
  const before = clone(e);
  const kind = quiet(() => bio.applyBiographyEffect(e, fx, { rolls: rng(i + 1) }));
  const items = e.items ?? [];
  delete e.items;
  const item = items.length ? [items[0].group, items[0].templateIndex, items[0].material ?? null] : null;
  add('bio.apply', [before, fx], [kind, clone(e), item]);
}
for (let i = 0; i < 80; i++) {
  const fx = Array.from({ length: int(0, 8) }, effect);
  add('bio.digest', [fx], [bio.digestRepChanges(fx), bio.biographySkillBonuses(fx), fx.map((x, q) => bio.tagEffect(x, q))]);
}
for (const m of [0, 9, 10, -1, 1.5, '3']) add('bio.material', [m], bio.weaponToArmorMaterial(m));
console.log(`sysa a_bio: ${write('a_bio.json')} cases`);
