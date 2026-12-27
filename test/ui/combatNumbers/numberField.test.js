// @ts-check
// A field of combat numbers (src/ui/combatNumbers/numberField.js): no two of them ever cover each other, whatever the
// fight, the screen and the player's own sizes.
import { afterEach, test } from 'node:test';
import assert from 'node:assert/strict';
import { createNumberField } from '../../../src/ui/combatNumbers/numberField.js';
import {
  _forgetNumberStylesForTests,
  resetNumberStyle,
  setNumberStyle,
} from '../../../src/ui/combatNumbers/numberStyles.js';
import { NUMBER_KIND_IDS } from '../../../src/ui/combatNumbers/numberKinds.js';
import { PREF_DEFAULTS, setPref } from '../../../src/systems/uiPrefs.js';
import { EG_ACCESS_PREFS } from '../../../src/ui/eliteGates/egAccess.js';
import { countedNumber, firstOverlap, kindAt, numberScreen } from '../../numberScreen.mjs';

/** One frame at 60 a second, in milliseconds. */
const FRAME_MS = 1000 / 60;

afterEach(() => {
  resetNumberStyle();
  _forgetNumberStylesForTests();
});

/** A sequence of numbers from 0 to 1 that is the same every run. */
function steadyRandom(seed = 1) {
  let state = seed;
  return () => {
    state = (state * 16807) % 2147483647;
    return state / 2147483647;
  };
}

/** A fight of `frames` frames with about `perSecond` numbers a second, checked on every one of them.
 *  @param {{ width: number, height: number, perSecond: number, frames?: number }} fight */
async function fight({ width, height, perSecond, frames = 240 }) {
  const screen = numberScreen(width, height);
  const field = createNumberField(screen.host, { now: screen.now });
  const random = steadyRandom(perSecond + width);
  let count = 0;
  let most = 0;
  for (let frame = 0; frame < frames; frame++) {
    while (random() < perSecond / (60 + perSecond))
      field.show(countedNumber(kindAt(count), count++), { scatter01: random });
    await screen.settle();
    const drawn = screen.drawn();
    most = Math.max(most, drawn.length);
    assert.equal(firstOverlap(drawn), null, `frame ${frame}`);
    screen.pass(FRAME_MS);
  }
  return { most, count };
}

test('a fight against a crowd: no two numbers cover each other on any frame', async () => {
  const { most } = await fight({ width: 1920, height: 1080, perSecond: 40 });
  assert.ok(most >= 30, `${most} up at once is no crowd`);
});

test('on a phone, and with every number at its largest, none cover each other', async () => {
  await fight({ width: 390, height: 780, perSecond: 25 });
  setNumberStyle(NUMBER_KIND_IDS, { size: 2.5 });
  await fight({ width: 1280, height: 720, perSecond: 30 });
});

test('twenty numbers from one moment all stand, apart and near the reticle', async () => {
  const screen = numberScreen(1920, 1080);
  const field = createNumberField(screen.host, { now: screen.now });
  for (let count = 0; count < 20; count++) field.show(countedNumber('hit', 100 + count), { scatter01: () => 0.5 });
  await screen.settle();
  const drawn = screen.drawn();
  assert.equal(drawn.length, 20);
  assert.equal(firstOverlap(drawn), null);
  for (const { left, right, top } of drawn)
    assert.ok(Math.max(-left, right) < 480 && top > 270, 'within a quarter of the screen');
});

test('with no room left the oldest numbers give way, and the newest all stand', async () => {
  const screen = numberScreen(800, 300);
  const field = createNumberField(screen.host, { now: screen.now });
  const last = 1039;
  for (let count = 1000; count <= last; count++) {
    field.show(countedNumber('crit', count), { scatter01: () => 0.5 });
    await screen.settle();
  }
  const words = screen.drawn().map(({ text }) => Number(text));
  assert.ok(words.length > 2 && words.length < 40, `${words.length} are up`);
  assert.deepEqual(
    words,
    words.map((_, i) => last - words.length + 1 + i),
    'the last blows, none missing',
  );
  assert.equal(firstOverlap(screen.drawn()), null);
});

test('a word that joins a number, and a number that grows, move it clear of its neighbours', async () => {
  const screen = numberScreen(1280, 720);
  const field = createNumberField(screen.host, { now: screen.now });
  const nodes = [0, 1, 2].map((count) => field.show(countedNumber('hit', count), { scatter01: () => 0.5 }));
  await screen.settle();
  screen.pass(200);
  field.tag(nodes[0], 'A very long word for a small number');
  field.retell(nodes[1], '1234567890');
  await screen.settle();
  assert.deepEqual(
    screen.drawn().map(({ text }) => text),
    ['0', '1234567890', '2'],
  );
  assert.equal(firstOverlap(screen.drawn()), null);
});

test('a kind the player turned off draws nothing, and combat words turned off take the tags with them', () => {
  const screen = numberScreen(1280, 720);
  const field = createNumberField(screen.host, { now: screen.now });
  setNumberStyle(['miss', 'word'], { shown: false });
  assert.equal(field.show({ kind: 'miss', text: 'Miss', tag: null }), null);
  assert.equal(field.show({ kind: 'word', text: 'Stagger', tag: null }), null);
  const backstab = field.show(countedNumber('backstab', 21));
  field.tag(backstab, 'Stagger');
  assert.deepEqual(
    screen.host.children.map((/** @type {any} */ node) => [node.textContent, node.children.length]),
    [['21', 0]],
  );
});

test('with reduced motion a number stands still, and still has a place of its own', async () => {
  setPref(EG_ACCESS_PREFS.motion, true);
  try {
    const screen = numberScreen(1280, 720);
    const field = createNumberField(screen.host, { now: screen.now });
    const first = field.show(countedNumber('hit', 1), { scatter01: () => 0.5 });
    assert.equal(first.className, 'hitnum hitnum-hit hitnum-still');
    await screen.settle();
    screen.pass(600);
    const second = field.show(countedNumber('hit', 2), { scatter01: () => 0.5 });
    await screen.settle();
    assert.equal(first.style['--top'], second.style['--top'], 'one row');
    assert.notEqual(first.style['--dx'], second.style['--dx'], 'side by side');
  } finally {
    setPref(EG_ACCESS_PREFS.motion, PREF_DEFAULTS[EG_ACCESS_PREFS.motion]);
  }
});
