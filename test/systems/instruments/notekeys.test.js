// The instrument's note keys: the four arrows for the low notes and Shift with an arrow for the high, the keypad's 1 to
// 8, the number row as bound; the player's own bindings first; the lane drawn the way the player plays; the songbook's
// pick moved by the arrows; the instruments drawn smaller; and a raised instrument a lighter minute for the legs.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import '../../modsOff.js';
import {
  arrowNote, numpadKey, laneOf, laneColumns, arrowWord, noteLayout, playedOn, ARROW_CODES, NOTE_LAYOUT_PREF,
} from '../../../src/systems/instruments/noteKeys.js';
import { raiseInstrument, lowerInstrument, instrumentMenuOpen, instrumentNav, SONGBOOK_KEY, STOP_KEY } from '../../../src/systems/instruments/instrumentPlay.js';
import { createInstrument } from '../../../src/systems/instruments/instrumentItems.js';
import { instrumentKeyOf, installInstrumentKeys } from '../../../src/ui/instrumentKeys.js';
import { bindings, setBindings } from '../../../src/ui/input.js';
import { createBindings, resetDefaults, setBinding } from '../../../src/systems/inputActions.js';
import { LUTE_TEMPLATE } from '../../../src/systems/instruments/instrumentIds.js';
import { TOOL_SCALE, toolScale, toolAnchorX, ARMOURED_TOOLS, TOOL_FORGE, toolFrameFile, toolTableFile } from '../../../src/combat/toolForge.js';
import { createToolHands } from '../../../src/combat/toolArt.js';
import { readPng } from '../../../tools/pngIO.mjs';
import { readFileSync } from 'node:fs';
import { setPref, _resetForTests } from '../../../src/systems/uiPrefs.js';
import { tickPlayerMinutes } from '../../../src/systems/worldTick.js';

test('NOTEKEYS: a plain arrow is a low note and Shift with it a high one, left to right in the lane\'s order; the keypad\'s 1 to 8 the notes, 9 the songbook, 0 the stop', () => {
  assert.deepEqual(ARROW_CODES.map((c) => arrowNote(c)), [1, 2, 3, 4]);
  assert.deepEqual(ARROW_CODES.map((c) => arrowNote(c, true)), [5, 6, 7, 8]);
  assert.equal(arrowNote('KeyA'), 0, 'no arrow, no note');
  assert.deepEqual([1, 2, 3, 4, 5, 6, 7, 8].map((n) => numpadKey(`Numpad${n}`)), [1, 2, 3, 4, 5, 6, 7, 8]);
  assert.equal(numpadKey('Numpad9'), SONGBOOK_KEY);
  assert.equal(numpadKey('Numpad0'), STOP_KEY);
  assert.equal(numpadKey('NumpadAdd'), 0, 'the keypad\'s plus stays Eye of the Beholder\'s');
});

test('NOTEKEYS: the arrows\' lane is four columns, a square for a plain arrow and a round for Shift; the numbers\' is eight, all square', () => {
  assert.equal(laneColumns('arrows'), 4);
  assert.equal(laneColumns('numbers'), 8);
  assert.deepEqual([1, 4, 5, 8].map((n) => laneOf(n, 'arrows')), [
    { column: 0, shape: 'square' }, { column: 3, shape: 'square' }, { column: 0, shape: 'round' }, { column: 3, shape: 'round' },
  ]);
  assert.deepEqual(laneOf(6, 'numbers'), { column: 5, shape: 'square' });
  assert.equal(arrowWord(1), '←');
  assert.equal(arrowWord(8), '⇧→', 'a high note names Shift');
});

test('NOTEKEYS: the lane is drawn the way the player last played, the arrows before any, kept on the prefs\' shelf', () => {
  _resetForTests();
  assert.equal(noteLayout(), 'arrows');
  assert.equal(playedOn('numbers'), true);
  assert.equal(noteLayout(), 'numbers');
  assert.equal(playedOn('numbers'), false, 'written only when it changes');
  assert.equal(playedOn('drums'), false, 'no such way');
  setPref(NOTE_LAYOUT_PREF, 'arrows');
  assert.equal(noteLayout(), 'arrows');
});

test('NOTEKEYS: the listener reads an arrow, Shift with it, the keypad and the bound number row; the songbook\'s arrows move its pick; an arrow bound to walking stays the player\'s', () => {
  _resetForTests();
  lowerInstrument();
  raiseInstrument(createInstrument(566));
  try {
    assert.deepEqual(instrumentKeyOf({ code: 'ArrowLeft' }), { key: 1, layout: 'arrows' });
    assert.deepEqual(instrumentKeyOf({ code: 'ArrowRight', shiftKey: true }), { key: 8, layout: 'arrows' });
    assert.deepEqual(instrumentKeyOf({ code: 'Numpad6' }), { key: 6, layout: 'numbers' });
    assert.deepEqual(instrumentKeyOf({ code: 'Numpad9' }), { key: SONGBOOK_KEY, layout: null });
    assert.deepEqual(instrumentKeyOf({ code: 'Digit5' }), { key: 5, layout: 'numbers' }, 'the number row as bound');
    assert.equal(instrumentKeyOf({ code: 'KeyQ' }), null);
    assert.equal(instrumentMenuOpen(), false);
    assert.equal(instrumentNav('down'), false, 'no songbook open, no pick to move');
  } finally {
    lowerInstrument();
  }
});

test('NOTEKEYS: the instruments stand smaller than they were forged, about the foot of their canvas; every other tool at its own size', () => {
  assert.ok(TOOL_SCALE.lute < 0.7, 'the Lute no longer spans the screen');
  assert.ok(TOOL_SCALE.tambourine < 0.7, 'nor the Tambourine its height');
  for (const k of ['lute', 'flute', 'recorder', 'tambourine']) assert.ok(toolScale(k) > 0.4 && toolScale(k) < 1, k);
  assert.equal(toolScale('woodaxe'), 1);
  assert.equal(toolScale('rod'), 1);
  assert.equal(toolAnchorX('woodaxe'), 160, 'a tool at its own size has no side to keep');
});

test('NOTEKEYS: a smaller instrument still rises from the screen\'s bottom, and an arm that left the screen at a side still leaves it there - no sleeve ends in a cut', async () => {
  const drawn = [];
  const renderer = { uploadTexture: (_k, key) => key, drawScreenQuad: (tex, quad) => drawn.push(quad) };
  const pal = { get: () => ({ r: 9, g: 9, b: 9 }), getRed: () => 9, getGreen: () => 9, getBlue: () => 9 };
  const disk = (u) => readFileSync(`public${new URL(u).pathname}`);
  const hands = createToolHands({
    renderer, palette: () => pal, root: 'http://x/', decode: readPng,
    fetch: async (u) => ({ ok: true, status: 200, arrayBuffer: async () => disk(u), json: async () => JSON.parse(String(disk(u))) }),
  });
  const canvas = { width: 320, height: 200 };
  let sides = 0;
  for (const tool of ARMOURED_TOOLS) {
    const table = JSON.parse(readFileSync(`public/${toolTableFile(tool)}`, 'utf8'));
    const anchors = new Set();
    for (const state of Object.keys(TOOL_FORGE[tool])) {
      const [x, , w] = table[state].rect;
      for (let k = 0; k < TOOL_FORGE[tool][state]; k++) {
        const pic = readPng(readFileSync(`public/${toolFrameFile(tool, state, k)}`));
        const opaque = (col) => Array.from({ length: pic.height }, (_, row) => pic.data[(row * pic.width + col) * 4 + 3]).some((a) => a > 0);
        for (let i = 0; i < 20 && !hands.draw(canvas, { tool, state, frame: k }, { flipHorizontal: false, offsetHeight: 0 }); i++)
          await new Promise((r) => setTimeout(r, 5));
        const quad = drawn.at(-1);
        const at = `${tool} ${state}-${k}`;
        anchors.add((quad.x - x * toolScale(tool)).toFixed(6));   // where the screen's x 0 lands: one place for every state
        assert.ok(Math.abs(quad.y + quad.h - 200) < 1e-9, `${at}: its foot on the screen's bottom`);
        if (x <= 0 && opaque(0)) {
          sides++;
          assert.ok(Math.abs(quad.x) < 1e-9, `${at}: the arm off the left edge still leaves it (${quad.x})`);
        }
        if (x + w >= 320 && opaque(pic.width - 1)) {
          sides++;
          assert.ok(Math.abs(quad.x + quad.w - 320) < 1e-9, `${at}: the arm off the right edge still leaves it (${quad.x + quad.w})`);
        }
      }
    }
    assert.equal(anchors.size, 1, `${tool}: every state shrinks toward the same point, so it never jumps as it moves`);
  }
  assert.ok(sides >= 2, 'the Lute\'s right arm and the Tambourine\'s left hand are among them');
});

test('NOTEKEYS: a raised instrument lightens the minute\'s band a step - a walk costs nothing, a run the walk\'s price - and a climb or a swim keeps its own', () => {
  const minute = (activity) => {
    let n = 0;
    tickPlayerMinutes({
      entity: { level: 1, health: 50, maxHealth: 50, fatigue: 6400, magicka: 0, stats: {}, skills: new Array(35).fill(30), skillUses: [], items: [], activeEffects: [] },
      classicMinutes: 59.99, dt: 0.05, activity, fatigueMultiplier: 1, rolls: () => 0.5, sinks: { drainFatigue: (d) => { n += d; } },
    });
    return n;
  };
  lowerInstrument();
  assert.deepEqual([minute({}), minute({ running: true })], [8, 66], 'with none up, the walk and the run');
  raiseInstrument(createInstrument(567));
  try {
    assert.equal(minute({}), 0, 'strolling with a flute: nothing');
    assert.equal(minute({ running: true }), 8, 'running with it: the walk\'s price');
    assert.equal(minute({ standing: true }), 0);
    assert.equal(minute({ climbing: true }), 16, 'a climb keeps its own');
  } finally {
    lowerInstrument();
  }
  const swim = minute({ swimming: true });
  assert.ok(swim > 8, 'a failed swim roll costs more than a walk');
  raiseInstrument(createInstrument(567));
  try {
    assert.equal(minute({ swimming: true }), swim, 'a swim keeps its own');
    assert.equal(minute({ swimming: true, running: true }), swim, 'and a run in the water with one up is a swim, never the walk\'s price');
  } finally {
    lowerInstrument();
  }
});

test('NOTEKEYS: the player\'s bindings come first - a key bound to a hotbar slot plays that slot, an arrow or keypad key bound to walking stays theirs', () => {
  const was = bindings();
  const store = createBindings();
  resetDefaults(store);
  setBindings(store);
  raiseInstrument(createInstrument(LUTE_TEMPLATE));
  try {
    assert.deepEqual(instrumentKeyOf({ code: 'ArrowLeft' }), { key: 1, layout: 'arrows' }, 'turning is lent to the notes');
    setBinding(store, 'ArrowLeft', 'MoveLeft');
    setBinding(store, 'Numpad8', 'MoveForwards');
    assert.equal(instrumentKeyOf({ code: 'ArrowLeft' }), null, 'an arrow bound to a move walks');
    assert.equal(instrumentKeyOf({ code: 'Numpad8' }), null, 'and so does a keypad key');
    assert.deepEqual(instrumentKeyOf({ code: 'Numpad7' }), { key: 7, layout: 'numbers' }, 'its neighbours still play');
    setBinding(store, 'ArrowRight', 'Hotbar9');
    assert.deepEqual(instrumentKeyOf({ code: 'ArrowRight' }), { key: SONGBOOK_KEY, layout: null }, 'a key bound to the songbook\'s slot opens it');
  } finally {
    lowerInstrument();
    setBindings(was);
  }
});

test('NOTEKEYS: the listener takes a note on the page, never from a focused page control, a repeat or a chord with Ctrl', () => {
  const handlers = {};
  const win = { addEventListener: (type, fn) => { handlers[type] = fn; } };
  assert.equal(installInstrumentKeys(win), true);
  const press = (o) => {
    const e = { code: 'ArrowUp', shiftKey: false, repeat: false, target: { tagName: 'BODY' }, stopped: false, ...o };
    e.preventDefault = () => {};
    e.stopImmediatePropagation = () => { e.stopped = true; };
    handlers.keydown(e);
    return e.stopped;
  };
  raiseInstrument(createInstrument(LUTE_TEMPLATE));
  try {
    setPref(NOTE_LAYOUT_PREF, 'numbers');
    assert.equal(press({}), true, 'on the page: the note\'s');
    assert.equal(noteLayout(), 'arrows', 'an arrow played: the lane drawn by the arrows');
    assert.equal(press({ code: 'Numpad3' }), true);
    assert.equal(noteLayout(), 'numbers', 'the keypad played: by the numbers');
    assert.equal(press({ target: { tagName: 'BUTTON' } }), false, 'a window\'s focused button keeps its arrows');
    assert.equal(press({ target: { tagName: 'SELECT' } }), false, 'and a list its own');
    assert.equal(press({ target: { tagName: 'INPUT', type: 'text' } }), false, 'and a field its text');
    assert.equal(press({ ctrlKey: true }), false, 'a chord with Ctrl is the browser\'s');
    assert.equal(press({ repeat: true }), true, 'a held key\'s repeat is swallowed');
  } finally {
    lowerInstrument();
  }
  assert.equal(press({}), false, 'with none up, nothing is taken');
});
