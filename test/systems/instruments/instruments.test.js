// The bard's instruments: their rows, their Use, their eight notes and keys, the hands'
// frames, the forged art on disk, and their voices' pitch.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, readFileSync } from 'node:fs';
import { readPng } from '../../../tools/pngIO.mjs';
import { templateByIndex, templateLore, ownItemImage, itemUseHandler } from '../../../src/systems/item/itemTemplates.js';
import { customItemsForGroup } from '../../../src/systems/item/itemTemplates.js';
import {
  INSTRUMENT_TEMPLATES,
  INSTRUMENT_ICON_FILES,
  INSTRUMENT_GROUP,
  raisedText,
  useInstrument,
  createInstrument,
} from '../../../src/systems/instruments/instrumentItems.js';
import { INSTRUMENT_KINDS, INSTRUMENT_FRAMES, instrumentKind, INSTRUMENT_ARCHIVE } from '../../../src/systems/instruments/instrumentIds.js';
import {
  NOTE_ACTIONS,
  FINGERING_S,
  PLAY_FPS,
  heldInstrument,
  lowerInstrument,
  raiseInstrument,
  playNote,
  replayNote,
  instrumentTakesAction,
  instrumentHoldsKeys,
  keepInstrument,
  instrumentHand,
} from '../../../src/systems/instruments/instrumentPlay.js';
import { NOTE_SCALES, TAMBOURINE_STROKES, VOICE_RATE, noteHz, voiceSamples, voiceSeconds } from '../../../src/systems/instruments/instrumentVoices.js';
import { TOOL_FORGE, ARMOURED_TOOLS, toolFrameFile, toolTableFile, toolForgeFiles } from '../../../src/combat/toolForge.js';
import { createToolHands } from '../../../src/combat/toolArt.js';
import { RUN_SETS } from '../../../src/combat/runForge.js';
import { fistArmourOf, GAUNTLETS_TEMPLATE } from '../../../src/combat/fistArmour.js';
import { EQUIP_SLOTS } from '../../../src/systems/equip.js';
import { HOTBAR_SLOT_ACTIONS } from '../../../src/systems/inputActions.js';

const mint = (index) => createInstrument(index);
const silent = () => {};

test('INSTR1: four templates past the crossbow - Lute, Flute, Recorder, Tambourine - each its own picture of archive 566 and its own words', () => {
  assert.deepEqual(
    INSTRUMENT_TEMPLATES.map((t) => [t.index, t.name, t.baseWeight, t.basePrice, t.rarity, t.worldTextureArchive, t.worldTextureRecord]),
    [[566, 'Lute', 1.5, 180, 12, 566, 0], [567, 'Flute', 0.3, 60, 8, 566, 1], [568, 'Recorder', 0.2, 35, 6, 566, 2],
      [569, 'Tambourine', 0.6, 45, 6, 566, 3]],
  );
  assert.deepEqual(INSTRUMENT_KINDS, ['lute', 'flute', 'recorder', 'tambourine']);
  for (const [i, kind] of INSTRUMENT_KINDS.entries()) {
    const item = mint(566 + i);
    assert.equal(templateByIndex(566 + i)?.name, INSTRUMENT_TEMPLATES[i].name);
    assert.equal(instrumentKind(item.templateIndex), kind);
    assert.equal(item.group, INSTRUMENT_GROUP);
    assert.deepEqual(ownItemImage(item), { archive: INSTRUMENT_ARCHIVE, record: i });
    assert.ok(templateLore(item)?.length > 20, `${kind}: its words`);
    assert.ok(itemUseHandler(566 + i), `${kind}: a Use`);
  }
  assert.equal(instrumentKind(565), null);
  assert.equal(instrumentKind(570), null);
  assert.equal(createInstrument(565), null);
});

test('INSTR2: the General Store\'s and the Pawn Shop\'s miscellany shelves them by DFU\'s own custom loop; no other group does', () => {
  assert.deepEqual(customItemsForGroup('UselessItems2').filter((t) => t >= 566 && t <= 569), [566, 567, 568, 569]);
  assert.deepEqual(customItemsForGroup('Weapons').filter((t) => t >= 566 && t <= 569), []);
});

test('INSTR3: the pack\'s pictures are the forge\'s, on disk, small enough for a pack\'s cell', () => {
  assert.deepEqual(INSTRUMENT_ICON_FILES.map((f) => [f.archive, f.record, f.file]), [
    [566, 0, 'instruments/lute-icon.png'], [566, 1, 'instruments/flute-icon.png'],
    [566, 2, 'instruments/recorder-icon.png'], [566, 3, 'instruments/tambourine-icon.png'],
  ]);
  for (const { file } of INSTRUMENT_ICON_FILES) {
    const { width, height } = readPng(readFileSync(`public/art/${file}`));
    assert.ok(Math.max(width, height) <= 60 && Math.min(width, height) >= 20, `${file}: ${width}x${height}`);
  }
});

test('INSTR4: Use raises it into both hands and closes the pack; Use again lowers it; a second instrument takes the first\'s place', () => {
  lowerInstrument();
  const lute = mint(566), flute = mint(567);
  const said = [];
  assert.deepEqual(useInstrument(lute, null, { say: (t) => said.push(t) }), { kind: 'instrument', popToHUD: true });
  assert.equal(heldInstrument()?.kind, 'lute');
  assert.deepEqual(said, [raisedText()]);
  assert.equal(instrumentHoldsKeys(), true);
  useInstrument(flute, null, { say: silent });
  assert.equal(heldInstrument()?.kind, 'flute');
  assert.deepEqual(useInstrument(flute, null, { say: (t) => said.push(t) }), { kind: 'instrument', popToHUD: true });
  assert.equal(heldInstrument(), null, 'the same one again lowers it');
  assert.equal(said.length, 1, 'lowering says nothing');
  assert.equal(useInstrument({ templateIndex: 128 }, null, { say: silent }), null);
});

test('INSTR5: the eight notes are the first eight hotbar keys as bound, the ninth and tenth the songbook and the stop; an action that is none passes, and nothing is taken with none up', () => {
  assert.deepEqual(NOTE_ACTIONS, ['QuickUse1', 'QuickUse2', 'QuickSpell', 'QuickOffHand', 'Hotbar5', 'Hotbar6', 'Hotbar7', 'Hotbar8']);
  assert.deepEqual(NOTE_ACTIONS, HOTBAR_SLOT_ACTIONS.slice(0, 8));
  lowerInstrument();
  const played = [];
  const sound = (kind, note) => played.push([kind, note]);
  assert.equal(instrumentTakesAction('Hotbar5', 0, sound), false, 'with none up the key is the hotbar\'s');
  raiseInstrument(mint(568));
  assert.equal(instrumentTakesAction('QuickUse1', 1, sound), true);
  assert.equal(instrumentTakesAction('Hotbar8', 2, sound), true);
  assert.equal(instrumentTakesAction('Hotbar9', 3, sound), true, 'slot 9 is the songbook while one is up');
  assert.equal(instrumentTakesAction('Interact', 3, sound), false);
  assert.equal(replayNote(4, sound), true, 'the attack plays the last note again');
  assert.equal(playNote(9, 5, sound), false);
  assert.deepEqual(played, [['recorder', 1], ['recorder', 8], ['recorder', 8]]);
  assert.equal(instrumentTakesAction('Hotbar10', 6, sound), true, 'slot 10 is the stop while one is up');
  assert.equal(heldInstrument(), null, 'with no song and no songbook, the stop lowers it');
  lowerInstrument();
});

test('INSTR6: it is kept up while the hands are free - the weapon put away once as it rises; a drawn weapon, a spell, a climb, an act or the pack losing it lowers it', () => {
  const run = (o) => {
    lowerInstrument();
    raiseInstrument(mint(569));
    let sheathed = false, calls = 0;
    const sheathe = () => { calls++; sheathed = true; };
    const first = keepInstrument({ sheathed, sheathe, ...o });
    return { first, calls, sheathed, next: () => keepInstrument({ sheathed, sheathe, ...o }) };
  };
  const r = run({});
  assert.deepEqual([r.first, r.calls, r.sheathed], [true, 1, true]);
  assert.equal(r.next(), true, 'sheathed, it stays up');
  assert.equal(keepInstrument({ sheathed: false, sheathe: silent }), false, 'a weapon drawn takes the hands back');
  assert.equal(heldInstrument(), null);
  for (const why of ['spell', 'climbing', 'act']) assert.equal(run({ [why]: true }).first, false, why);
  assert.equal(run({ carried: false }).first, false, 'no longer in the pack');
  assert.equal(keepInstrument({ sheathed: true, sheathe: silent }), false, 'none up');
});

test('INSTR7: the hands\' frames - the Lute plucks and rests, a pipe holds each note\'s fingering while it sounds, the Tambourine strikes or shakes', () => {
  assert.deepEqual(INSTRUMENT_FRAMES, {
    lute: { Idle: 1, Pluck: 4 }, flute: { Idle: 1, Note: 8 }, recorder: { Idle: 1, Note: 8 },
    tambourine: { Idle: 1, Strike: 4, Shake: 4 },
  });
  lowerInstrument();
  assert.equal(instrumentHand(0), null);
  raiseInstrument(mint(566));
  assert.deepEqual(instrumentHand(0), { tool: 'lute', state: 'Idle', frame: 0 }, 'at rest before a note');
  playNote(3, 10, silent);
  assert.deepEqual([0, 1, 2, 3].map((k) => instrumentHand(10 + (k + 0.5) / PLAY_FPS).frame), [0, 1, 2, 3]);
  assert.equal(instrumentHand(10 + 4.5 / PLAY_FPS).state, 'Idle');
  raiseInstrument(mint(567));
  playNote(6, 20, silent);
  assert.deepEqual(instrumentHand(20.1), { tool: 'flute', state: 'Note', frame: 5 });
  assert.equal(instrumentHand(20 + FINGERING_S + 0.01).state, 'Idle');
  raiseInstrument(mint(569));
  playNote(1, 30, silent);
  assert.deepEqual(instrumentHand(30 + 1.5 / PLAY_FPS), { tool: 'tambourine', state: 'Strike', frame: 1 });
  playNote(8, 40, silent);
  assert.equal(TAMBOURINE_STROKES[7].shake, 1);
  assert.deepEqual(instrumentHand(40 + 5.5 / PLAY_FPS), { tool: 'tambourine', state: 'Shake', frame: 1 }, 'a shake loops its frames');
  assert.equal(instrumentHand(41.01).state, 'Idle');
  lowerInstrument();
});

test('INSTR8: the forged frames are the tools\' art\'s - every state\'s frames on disk on one canvas, its table standing it on the screen', () => {
  for (const kind of INSTRUMENT_KINDS) {
    assert.deepEqual(TOOL_FORGE[kind], INSTRUMENT_FRAMES[kind]);
    const table = JSON.parse(readFileSync(`public/${toolTableFile(kind)}`, 'utf8'));
    assert.deepEqual(Object.keys(table), Object.keys(INSTRUMENT_FRAMES[kind]));
    for (const [state, n] of Object.entries(INSTRUMENT_FRAMES[kind])) {
      const [x, y, w, h] = table[state].rect;
      assert.ok(x >= 0 && y >= 0 && x + w <= 320 && y + h <= 200, `${kind} ${state}: on the screen ${table[state].rect}`);
      for (const set of [null, ...RUN_SETS]) {   // the bare hands and each armour set's, on the one canvas
        for (let k = 0; k < n; k++) {
          const f = `public/${toolFrameFile(kind, state, k, set)}`;
          assert.ok(existsSync(f), f);
          const pic = readPng(readFileSync(f));
          assert.deepEqual([pic.width, pic.height], [w, h], `${f}: the table's canvas`);
        }
      }
    }
  }
  assert.deepEqual(ARMOURED_TOOLS, INSTRUMENT_KINDS, 'only the instruments are worn in armour');
  assert.equal(toolForgeFiles('Daedric').length, 5 + 9 + 9 + 9);
  assert.ok(toolForgeFiles('Daedric').every((f) => f.endsWith('_Daedric.png')));
});

test('INSTR10: the hands hold it in the gauntlets worn - that set\'s frames, its metal dyed as a punch\'s; the bare hands with none, and while a set\'s frames are not in', async () => {
  const drawn = [], asked = [];
  const renderer = { uploadTexture: (_k, key) => key, drawScreenQuad: (tex) => drawn.push(tex) };
  const pal = { get: () => ({ r: 9, g: 9, b: 9 }), getRed: () => 9, getGreen: () => 9, getBlue: () => 9 };
  const pic = { width: 40, height: 50, data: new Uint8Array(40 * 50 * 4).fill(200) };
  const hands = createToolHands({
    renderer, palette: () => pal, root: 'http://x/', decode: () => pic,
    fetch: async (u) => {
      asked.push(u);
      const ok = !u.includes('_Orcish');   // a set whose frames are not served
      return { ok, status: ok ? 200 : 404, arrayBuffer: async () => new ArrayBuffer(1), json: async () => ({ Idle: { rect: [100, 100, 40, 50], points: null } }) };
    },
  });
  const worn = (material) => fistArmourOf({ [EQUIP_SLOTS.Gloves]: { templateIndex: GAUNTLETS_TEMPLATE, material } });
  const canvas = { width: 320, height: 200 };
  const lute = { tool: 'lute', state: 'Idle', frame: 0 };
  assert.equal(hands.draw(canvas, lute, { flipHorizontal: false, offsetHeight: 0 }), false, 'not in yet');
  await new Promise((r) => setTimeout(r, 10));
  hands.draw(canvas, lute, { flipHorizontal: false, offsetHeight: 0, armour: worn(0x0209) });   // daedric plate
  assert.equal(drawn.at(-1), 'tool:lute:Idle:0', 'the bare hands while the set loads');
  await new Promise((r) => setTimeout(r, 10));
  assert.ok(asked.some((u) => u.endsWith('lute/Idle-0_Daedric.png')), 'the set\'s own frames asked');
  hands.draw(canvas, lute, { flipHorizontal: false, offsetHeight: 0, armour: worn(0x0209) });
  assert.match(drawn.at(-1), /^tool:lute:Daedric:\d+:Idle:0$/, 'the set\'s frames, dyed');
  hands.draw(canvas, lute, { flipHorizontal: false, offsetHeight: 0, armour: worn(0) });   // leather
  await new Promise((r) => setTimeout(r, 10));
  hands.draw(canvas, lute, { flipHorizontal: false, offsetHeight: 0, armour: worn(0) });
  assert.equal(drawn.at(-1), 'tool:lute:Leather:-:Idle:0', 'leather has no metal to dye');
  hands.draw(canvas, lute, { flipHorizontal: false, offsetHeight: 0, armour: worn(0x0208) });   // orcish, not served
  await new Promise((r) => setTimeout(r, 10));
  hands.draw(canvas, lute, { flipHorizontal: false, offsetHeight: 0, armour: worn(0x0208) });
  assert.equal(drawn.at(-1), 'tool:lute:Idle:0', 'a set that will not load: the bare hands');
  hands.draw(canvas, { tool: 'woodaxe', state: 'Idle', frame: 0 }, { flipHorizontal: false, offsetHeight: 0, armour: worn(0x0209) });
  await new Promise((r) => setTimeout(r, 10));
  assert.ok(!asked.some((u) => u.includes('woodaxe/Idle-0_')), 'a tool has no armour sets');
});

/** A note's pitch from its samples: the lag of the strongest autocorrelation over a window past the attack. */
function pitchOf(s, lo, hi) {
  const at = Math.round(0.15 * VOICE_RATE), n = Math.round(0.12 * VOICE_RATE);
  let best = 0, lag = 0;
  for (let L = Math.floor(VOICE_RATE / hi); L <= Math.ceil(VOICE_RATE / lo); L++) {
    let c = 0;
    for (let i = at; i < at + n; i++) c += s[i] * s[i + L];
    if (c > best) { best = c; lag = L; }
  }
  // the peak's place between samples, from its neighbours
  const r = (L) => { let c = 0; for (let i = at; i < at + n; i++) c += s[i] * s[i + L]; return c; };
  const a = r(lag - 1), b = r(lag), c = r(lag + 1);
  return VOICE_RATE / (lag + (0.5 * (a - c)) / (a - 2 * b + c));
}

test('INSTR9: each voice is D Dorian in its own register, sounds at its note\'s pitch, peaks at 0.7, and is the same every time', () => {
  assert.deepEqual(NOTE_SCALES, {
    lute: [50, 52, 53, 55, 57, 59, 60, 62],
    flute: [62, 64, 65, 67, 69, 71, 72, 74],
    recorder: [74, 76, 77, 79, 81, 83, 84, 86],
  });
  for (const kind of ['lute', 'flute', 'recorder']) {
    for (let note = 1; note <= 8; note++) {
      const s = voiceSamples(kind, note);
      const want = noteHz(NOTE_SCALES[kind][note - 1]);
      const got = pitchOf(s, want * 0.8, want * 1.25);
      const cents = 1200 * Math.log2(got / want);
      assert.ok(Math.abs(cents) < 15, `${kind} ${note}: ${got.toFixed(1)} Hz for ${want.toFixed(1)} (${cents.toFixed(1)} cents)`);
    }
  }
  for (const kind of INSTRUMENT_KINDS) {
    for (let note = 1; note <= 8; note++) {
      const s = voiceSamples(kind, note);
      assert.equal(s.length, Math.round(voiceSeconds(kind, note) * VOICE_RATE));
      let peak = 0;
      for (const x of s) { assert.ok(Number.isFinite(x)); peak = Math.max(peak, Math.abs(x)); }
      assert.ok(Math.abs(peak - 0.7) < 1e-6, `${kind} ${note}: peak ${peak}`);
    }
  }
  assert.equal(voiceSamples('lute', 3), voiceSamples('lute', 3), 'made once');
  assert.equal(voiceSamples('harp', 1), null);
  assert.equal(voiceSamples('lute', 9), null);
});

test('INSTRUMENTS the hotbar stands down while an instrument is up: the instrument lies across its place and its keys are the notes (a drop still finds it)', async () => {
  const { readFileSync } = await import('node:fs');
  const bar = readFileSync(new URL('../../../src/ui/enhanced/enhancedHotbar.js', import.meta.url), 'utf8');
  assert.match(bar, /const shown = on && \(dropping \|\| \(!lastHidden && !instrumentHoldsKeys\(\)\)\);/);
});
