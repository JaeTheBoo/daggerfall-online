// The spell's hands and their clock (src/combat/fpsSpellCasting.js) and the cast's rate (src/systems/castSpeed.js):
// scripted casts of every element at many rates, ticked by odd frames, some held for the Morrowind arm's key, with
// each step's frame, release and recovery; the hands' placement; the readied hands. crates/dfo-combat/tests/cast.rs
// replays them.
import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import * as C from '../../src/combat/fpsSpellCasting.js';
import { liveStat } from '../../src/systems/statMods.js';
import { castRate, speedCastRate, validCastRate, registerCastSpeedMod } from '../../src/systems/castSpeed.js';

const here = dirname(fileURLToPath(import.meta.url));
const out = join(here, 'fixtures', 'combat', 'cast');
mkdirSync(out, { recursive: true });

function rng(seed) {
  let a = 123456789 ^ seed, b = 362436069, c = 521288629, d = 88675123;
  return () => {
    const t = a ^ (a << 11);
    a = b; b = c; c = d;
    d = (d ^ (d >>> 19)) ^ (t ^ (t >>> 8));
    return (d >>> 0) / 4294967296;
  };
}
const r = rng(3);
const pick = (xs) => xs[Math.floor(r() * xs.length)];

// the rate: only the case's own modifiers
for (const name of ['pvp-armour-cast', 'lootPowers', 'firmament', 'arcanePowers']) registerCastSpeedMod(name, null);
const rates = [];
for (const speed of [-10, 0, 25, 50, 50.5, 75, 100, 130, NaN]) {
  for (const mods of [[], [10], [25, -5], [200], [-300], [NaN, 4]]) {
    for (let i = 0; i < 4; i++) registerCastSpeedMod(`fx${i}`, null);
    mods.forEach((v, i) => registerCastSpeedMod(`fx${i}`, () => v));
    const entity = { stats: { strength: 50, intelligence: 50, willpower: 50, agility: 50, endurance: 50, personality: 50, speed, luck: 50 }, activeEffects: [], items: [] };
    rates.push({ speed, live: liveStat(entity, 'speed'), mods, rate: castRate(entity), speedRate: speedCastRate(speed) });
  }
}
for (let i = 0; i < 4; i++) registerCastSpeedMod(`fx${i}`, null);
const valid = [-1, 0, 0.1, 0.5, 1, 1.37, 2, 3, NaN, Infinity].map((v) => ({ v, out: validCastRate(v), release: C.castReleaseS(v), end: C.castEndS(v) }));

const casts = [];
for (let n = 0; n < 50; n++) {
  const anim = new C.SpellCastAnim();
  const steps = [];
  let armSays = false;
  let releases = 0;
  for (let k = 0; k < 120; k++) {
    const roll = r();
    let op, res;
    if (roll < 0.18) {
      const element = pick([0, 1, 2, 3, 4, 5, -1]);
      const handler = r() < 0.8;
      const held = r() < 0.25;
      const rate = pick([1, 0.5, 2, 1.3, 0.75, 3, NaN, -1]);
      armSays = false;
      res = anim.playOneShot(element, handler ? () => { releases++; } : null, { hold: held ? () => armSays : null, rate });
      op = ['play', element, handler, held, rate];
    } else {
      if (r() < 0.1) armSays = true;
      const dt = pick([1 / 60, 1 / 144, 0.04, 0.05, 0.1, 0.3, 0, 2]);
      const before = releases;
      res = [anim.tick(dt), releases > before];
      op = ['tick', dt, armSays];
    }
    steps.push({ op, res, frame: anim.currentFrame, index: anim.frameIndex, playing: anim.isPlayingAnim, recovering: anim.recovering, held: anim.releaseHeld, element: anim.element });
  }
  casts.push(steps);
}

const rects = [];
for (const [w, h] of [[1280, 800], [1920, 1080], [301, 777]]) {
  for (let fi = 0; fi <= 5; fi++) for (const el of [0, 1, 4]) {
    const rec = { width: 90 + fi * 11, height: 70 + fi * 3 };
    const oh = pick([0, 12, 37.5]);
    rects.push({ w, h, rec, fi, el, oh, out: C.spellHandRects({ width: w, height: h }, rec, { frameIndex: fi, element: el, offsetHeight: oh }) });
  }
}
const readied = [];
for (const spell of [null, { rangeType: 0, element: 0 }, { rangeType: 1, element: 0 }, { rangeType: 2, element: 4 }, { rangeType: 3, element: 5 }, { rangeType: 1, element: -1 }]) {
  for (const playing of [false, true]) readied.push({ spell, playing, out: C.readiedHandsFrame(spell, playing) });
}

const exact = (_k, v) => (typeof v === 'number' && (!Number.isFinite(v) || Object.is(v, -0)) ? (Object.is(v, -0) ? '-0' : String(v)) : v);
writeFileSync(join(out, 'cast.json'), JSON.stringify({ rates, valid, casts, rects, readied }, exact));
