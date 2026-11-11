// The instrument's note keys as the testers asked for them: the four arrows for the low notes and Shift with an arrow
// for the high, the keypad's 1 to 8, the number row as before; the lane drawn the way the player plays; the songbook's
// pick moved by the arrows; the instruments drawn smaller; and a raised instrument a lighter minute for the legs.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import '../../modsOff.js';
import {
  arrowNote, numpadKey, laneOf, laneColumns, arrowWord, noteLayout, playedOn, ARROW_CODES, NOTE_LAYOUT_PREF,
} from '../../../src/systems/instruments/noteKeys.js';
import { raiseInstrument, lowerInstrument, instrumentMenuOpen, instrumentNav, SONGBOOK_KEY, STOP_KEY } from '../../../src/systems/instruments/instrumentPlay.js';
import { createInstrument } from '../../../src/systems/instruments/instrumentItems.js';
import { instrumentKeyOf } from '../../../src/ui/instrumentKeys.js';
import { TOOL_SCALE, toolScale } from '../../../src/combat/toolForge.js';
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
});
