// Part a's classic save conversions (crates/dfo-sysa classic_save), run on the real JS and recorded for
// crates/dfo-sysa/tests/a_csave.rs. Deterministic: every draw is a seeded mulberry32.
import { sysaCases } from './cases.mjs';
import * as cs from '../../../src/systems/classicSave.js';
import { RECORD_TYPES } from '../../../src/formats/save/saveTreeFile.js';

const { add, write } = sysaCases();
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
const R = rng(20261126);
const int = (lo, hi) => lo + Math.floor(R() * (hi - lo + 1));
const pick = (l) => l[Math.floor(R() * l.length)];
const clone = (v) => JSON.parse(JSON.stringify(v));

for (let i = 0; i < 200; i++) {
  const p = {
    race: pick([int(0, 7), 8, 9, 10]),
    race2: int(0, 7),
    vampireClan: pick([157, 150, int(150, 160)]),
    currentStats: Array.from({ length: 8 }, () => int(10, 100)),
    skills: Array.from({ length: 35 }, () => int(0, 100)),
  };
  const strip = pick([0, 0, 1, 2]);
  const before = clone(p);
  const r = cs.stripTransformedRace(p, strip);
  add('cs.strip', [before, strip], [r.liveRace, r.classicTransformedRace, p.currentStats, p.skills]);
}
for (const x of [0, -0, 1, 256, -128, 2048, 77.5]) add('cs.angles', [x], [cs.classicPitchDegrees(x), cs.classicYawDegrees(x)]);
for (let i = 0; i < 40; i++) {
  const w = Array.from({ length: int(0, 12) }, () => pick([int(0, 255), 5, 6, 133, 134, -1, 300, 2.7]));
  add('cs.weather', [w], [...cs.convertClassicClimateWeathers(w)]);
}
for (const g of [[], [0, 1, 1, 0], [0, 2], [1, -0]]) {
  let out;
  try {
    out = cs.classicGlobalVars({ globalVars: g });
  } catch (e) {
    out = String(e.message);
  }
  add('cs.globals', [g], out);
}
for (let i = 0; i < 40; i++) {
  const bytes = Array.from({ length: pick([0, 12, 13, 14, 27, int(0, 120), 13 * 70]) }, () => int(0, 255));
  const bank = R() < 0.9;
  const regions = pick([62, 3, 0]);
  const rec = { recordType: bank ? RECORD_TYPES.BankAccount : 99, recordData: Uint8Array.from(bytes) };
  add('cs.bank', [bytes, bank, regions], cs.classicBankAccounts(rec, regions));
}
console.log(`sysa a_csave: ${write('a_csave.json')} cases`);
