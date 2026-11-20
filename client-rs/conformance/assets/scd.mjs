// The drawing files of scenes part D, run in Node: each section is the JS's answer over scripted inputs, as numbers or
// FNV hashes (no game bytes). Read by crates/dfo-trades/tests/wagon_parts.rs, crates/dfo-scene/tests/lpt_door.rs and
// the other scd_*.rs tests of the crates that hold each port.
import { Arch3dFile } from '../../../src/formats/arch3dFile.js';
import { dfMeshToModel } from '../../../src/world/meshReader.js';
import * as W from '../../../src/systems/wagon/wagon41214.js';
import { nearestRgba, topDownOf, lptAlphaOf } from '../../../src/systems/lowPolyTreesAssets.js';
import { fitWithin, pickLoadingShot, sortShots } from '../../../src/systems/shotGallery.js';
import * as G from '../../../src/systems/weaponGlow.js';
import { readLines, validAffix, rarityKnown } from '../../../src/systems/loot/lootRarity.js';
import { isEnchanted } from '../../../src/systems/inventory.js';
import { isHandWraps } from '../../../src/characters/handWrapsIds.js';
import { isGilded } from '../../../src/systems/gilded.js';
import { armoryKitOf, armoryKitPieces } from '../../../src/net/armoryLaw.js';
import * as I from '../../../src/systems/improvedInteriorLighting.js';
import { SOUND, swingSoundFor, hitSoundFor } from '../../../src/systems/soundClips.js';
import * as C from '../../../src/systems/combatVisuals.js';
import { RRI_SPRITES } from '../../../src/systems/roleplayRealismItems/rriIndex.js';
import { fnv, readArena2 } from './_util.mjs';
import { model } from './_mesh.mjs';

/** xorshift128 on 32-bit words, the seeded stream the fixtures share. */
function rng(seed) {
  let a = 123456789 ^ seed,
    b = 362436069,
    c = 521288629,
    d = 88675123;
  return () => {
    const t = a ^ (a << 11);
    a = b;
    b = c;
    c = d;
    d = d ^ (d >>> 19) ^ (t ^ (t >>> 8));
    return (d >>> 0) / 4294967296;
  };
}

function wagon(arena2) {
  const arch = new Arch3dFile();
  if (!arch.load(readArena2(arena2, 'ARCH3D.BSA'))) throw new Error('ARCH3D.BSA did not load');
  const m = dfMeshToModel(arch.getMesh(arch.getRecordIndex(41214)), () => ({ width: 1, height: 1 }));
  const p = W.buildWagonParts(m);
  const piece = (x) => ({ name: x.name, ...model(x) });
  // A model the builder refuses: the wagon with its first sub-mesh dropped.
  let refused = null;
  try {
    W.buildWagonParts({ ...m, subMeshes: m.subMeshes.slice(1) });
  } catch (e) {
    refused = e.message;
  }
  return {
    body: piece(p.body),
    shaftLeft: piece(p.shaftLeft),
    shaftRight: piece(p.shaftRight),
    wheelLeft: piece(p.wheelLeft),
    wheelRight: piece(p.wheelRight),
    wheelLeftPivot: p.wheelLeftPivot,
    wheelRightPivot: p.wheelRightPivot,
    wheelRadius: p.wheelRadius,
    bounds: p.bounds,
    refused,
    cargo: [0, 24, 25, 50, 74.9, 75, 90, 100].map((t) =>
      W.cargoPiecesShown(t).map((d) => W.cargoPieceName(d, W.CARGO_DEFINITIONS.indexOf(d))),
    ),
  };
}

function trees() {
  const R = rng(41);
  const pics = [];
  for (const [pw, ph, w, h] of [
    [8, 8, 8, 8],
    [16, 8, 7, 5],
    [5, 9, 13, 4],
    [64, 32, 32, 64],
  ]) {
    const data = Uint8Array.from({ length: pw * ph * 4 }, () => Math.floor(R() * 256));
    pics.push({
      pw,
      ph,
      w,
      h,
      seed: fnv(data),
      nearest: fnv(nearestRgba({ width: pw, height: ph, data }, w, h).data),
      topDown: fnv(topDownOf({ width: pw, height: ph, colors: data }).data),
    });
  }
  const alpha = [
    [true, 0.3],
    [false, null],
    [false, 0.25],
    [false, 0],
    [false, 0.9],
  ].map(([opaque, cutoff]) => [opaque, cutoff, lptAlphaOf(cutoff == null ? { opaque } : { opaque, cutoff })]);
  return { seed: 41, pics, alpha };
}

function gallery() {
  const R = rng(5);
  const fit = [
    [1920, 1080, 1920],
    [3840, 2160, 1920],
    [100, 3000, 320],
    [0, 0, 320],
    [NaN, 7.5, 320],
    [2.5, 1.5, 1],
    [1001, 333, 320],
  ].map(([w, h, e]) => [w, h, e, fitWithin(w, h, e)]);
  const shots = Array.from({ length: 9 }, (_, i) => ({ id: i + 1, at: Math.floor(R() * 4) * 1000, loading: R() < 0.6 }));
  const rolls = [0, 0.2, 0.5, 0.75, 0.999, 1, -1];
  return {
    fit: fit.map(([w, h, e, r]) => [String(w), h, e, r.w, r.h]),
    shots,
    sorted: sortShots(shots).map((s) => s.id),
    picks: rolls.map((x) => [x, pickLoadingShot(sortShots(shots), () => x)?.id ?? null]),
  };
}

function glow() {
  const el = (param, value, extra = {}) => ({ id: 'elemental', param, value, ...extra });
  const items = [
    { templateIndex: 120, affixes: [el('fire', 2)], identified: true },
    { templateIndex: 120, affixes: [el('fire', 2), el('frost', 4)], identified: true },
    { templateIndex: 120, affixes: [el('frost', 5), el('shock', 5)], identified: true },
    { templateIndex: 120, affixes: [el('shock', 8)], identified: true },
    { templateIndex: 120, affixes: [el('shock', 8)], identified: false },
    { templateIndex: 120, affixes: [el('fire', 99)], identified: true },
    { templateIndex: 120, enchantments: [{ type: 1 }] },
    { templateIndex: 120, enchantments: [{ type: 1 }], affixes: [el('fire', 3)], identified: true },
    { templateIndex: 120, rarity: 'gilded', affixes: [el('fire', 3)], identified: true },
    { templateIndex: 563, enchantments: [{ type: 1 }] },
    { templateIndex: 120, glowSet: 'frost3' },
    { templateIndex: 120, glowSet: 'arcane3', enchantments: [{ type: 1 }] },
    { templateIndex: 563, glowSet: 'edge2' },
    { templateIndex: 120 },
  ];
  const word = (s) => (s ? G.glowWord(s) : null);
  const pair = (g) => (g ? `${g.look}${g.level}` : null);
  const cases = [];
  for (const it of items)
    for (const on of [true, false])
      for (const ladder of [true, false]) {
        const known = Array.isArray(it.affixes) && rarityKnown(it);
        cases.push({
          piece: {
            glowSet: it.glowSet ?? null,
            handWraps: isHandWraps(it),
            gilded: isGilded(it),
            enchanted: isEnchanted(it),
            linesKnown: known,
            elemental: readLines(it)
              .filter((a) => a?.id === 'elemental' && validAffix(a))
              .map((a) => [a.param, a.value]),
          },
          on,
          ladder,
          plain: pair(G.weaponGlow(it, { on, ladder })),
          arcane: pair(G.weaponGlow(it, { arcane: true, on, ladder })),
          sprite: word(G.spriteGlow(it, { on, ladder })),
          mesh: word(G.meshGlow(it, { on, ladder })),
          element: G.weaponElement(it, { ladder }),
        });
      }
  const specs = [];
  for (const look of G.GLOW_LOOKS) for (const level of [0, 1, 2, 3, 4]) {
    const s = G.glowSpec(look, level);
    specs.push([look, level, s ? [s.code, s.word, fnv(Float64Array.from(s.ramp)), s.win] : null]);
  }
  const fists = ['breachbrand', 'eternaledge', null].map((k) => {
    const kit = k ? armoryKitOf({ weapon: k }) : null;
    const piece = armoryKitPieces(kit).weapon ?? null;
    return [piece, word(G.fistGlow(kit, true)), word(G.fistGlow(kit, false))];
  });
  return {
    cases,
    specs,
    fists,
    levels: [0, 3, 3.5, 6, 6.01, 10].map((t) => [t, G.glowLevel(t)]),
    words: ['fire1', 'fire4', 'gilded2', 'arcane2', 'edge3', 'x', ''].map((w) => [w, word(G.glowFromWord(w))]),
    on: [['', undefined], ['?weaponglow=off', true], ['', false], ['', true]].map(([q, p]) => [q, p ?? null, G.weaponGlowOn(q, p)]),
  };
}

function iil() {
  const R = rng(9);
  const steps = [];
  for (const [f, strength, base] of [
    [[1.5, 2.5, 0], 0.5, 0.5],
    [[3, 4.5, 0.02], 1, 1],
    [[1.5, 2.5, 0], 1.5, 0.5],
  ]) {
    const st = { intensity: base, wait: 0 };
    const rolls = [],
      dts = [],
      out = [];
    for (let i = 0; i < 40; i++) {
      const dt = [0.016, 0.005, 0.25, 0.033][i % 4];
      const r = R();
      dts.push(dt);
      rolls.push(r);
      out.push(I.stepFlicker(st, base, f, strength, dt, () => r));
    }
    steps.push({ f, strength, base, dts, rolls, out: fnv(Float64Array.from(out)), wait: st.wait });
  }
  const torch = I.iilTorch({ range: 4, color: [1, 1, 1] }).color;
  return { steps, torch };
}

function sound() {
  return {
    table: Object.entries(SOUND),
    swing: [null, { templateIndex: 563 }, { werecreatureClaws: true, templateIndex: 120 }, ...[113, 115, 121, 129, 131, 0].map((t) => ({ templateIndex: t }))].map((w) => [
      w ? (w.templateIndex === 563 || w.werecreatureClaws ? 'fist' : w.templateIndex) : 'fist',
      swingSoundFor(w),
    ]),
    hits: [0, 0.19, 0.2, 0.5, 0.99].flatMap((r) => [
      [true, r, hitSoundFor({ templateIndex: 120 }, () => r)],
      [false, r, hitSoundFor(null, () => r)],
    ]),
  };
}

function conceal() {
  const flags = [{}, { invisible: true }, { blending: true }, { shade: true }, { invisible: true, blending: true }, { blending: true, shade: true }];
  const out = [];
  for (const f of flags)
    for (const [t, hitAt] of [
      [0, -Infinity],
      [1.25, 1.0],
      [5.0, 4.9],
      [12.5, 12.15],
      [100.3, 0],
      [7, 7.2],
    ])
      for (const phase of [0, 1.7]) {
        const v = C.concealVisual(f, { t, hitAt, phase });
        out.push([f, t, hitAt === -Infinity ? null : hitAt, phase, v ? [v.mode, v.alpha, v.t, v.phase] : null]);
      }
  const foes = [];
  for (let i = 0; i < 6; i++) foes.push(C.foePhase({}));
  const peers = [];
  for (const id of ['', 'a', 'Ann', 'peer-123', '\u00e9t\u00e9', 'x'.repeat(40)])
    for (const bits of [0, 1, 2, 4, 6, 7, 9])
      for (const on of [true, false]) {
        const d = C.peerDraw(bits, on, 3.3, id);
        peers.push([id, bits, on, d.kind, d.visual ? [d.visual.mode, d.visual.alpha, d.visual.t, d.visual.phase] : null]);
      }
  return { golden: C.GOLDEN_ANGLE, visuals: out, foes, peers };
}

export default function scd(arena2) {
  return {
    wagon: wagon(arena2),
    trees: trees(),
    gallery: gallery(),
    glow: glow(),
    iil: iil(),
    sound: sound(),
    conceal: conceal(),
    rri: Object.entries(RRI_SPRITES).sort(([a], [b]) => (a < b ? -1 : a > b ? 1 : 0)),
  };
}
