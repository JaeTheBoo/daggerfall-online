// The small moving glyphs move in steps on one clock of the page's, not each by the browser on every frame it draws.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { createGlyphClock, GLYPH_STEPS_PER_SECOND } from '../../src/ui/glyphMotion.js';
import { glyphSvgNode, glyphBadges } from '../../src/ui/playerBadge.js';

const read = (path) => readFileSync(new URL(`../../${path}`, import.meta.url), 'utf8').replace(/\r/g, '');

/** A glyph's picture as the clock sees it: whether it is paused, and the moment it shows. */
const fakePicture = (isConnected = true) => ({
  isConnected,
  paused: false,
  shownSecond: null,
  pauseAnimations() { this.paused = true; },
  setCurrentTime(second) { this.shownSecond = second; },
});

/** A clock whose time and timer the test moves by hand. */
function handClock() {
  const hand = { ms: 0, timers: [], stopped: [] };
  hand.clock = createGlyphClock({
    now: () => hand.ms,
    startTimer: (step, everyMs) => hand.timers.push({ step, everyMs }),
    stopTimer: (timer) => hand.stopped.push(timer),
  });
  hand.step = (ms) => { hand.ms += ms; hand.timers.at(-1).step(); };
  return hand;
}

/** The page's elements, as far as a glyph's drawing asks. */
const fakeDocument = (pictures) => ({
  createElementNS: (_namespace, tag) => {
    const element = { tag, attributes: {}, children: [], style: {}, setAttribute(name, value) { this.attributes[name] = value; }, append(...nodes) { this.children.push(...nodes); } };
    if (tag !== 'svg') return element;
    const picture = Object.assign(fakePicture(false), element);
    pictures.push(picture);
    return picture;
  },
});

test('every glyph moves together on one timer, at the pace of the burning plates (mutants: a timer each; a glyph left running)', () => {
  const hand = handClock(), first = fakePicture(), second = fakePicture();
  hand.ms = 5000;
  assert.equal(hand.clock.keep(first), true);
  assert.equal(hand.clock.keep(second), true);
  assert.ok(first.paused && second.paused, 'the browser moves neither');
  assert.equal(first.shownSecond, 5, 'a glyph drawn late starts where the others are');
  assert.equal(hand.timers.length, 1);
  assert.equal(hand.timers[0].everyMs, 1000 / GLYPH_STEPS_PER_SECOND);
  hand.step(250);
  assert.deepEqual([first.shownSecond, second.shownSecond], [5.25, 5.25]);
});

test('a glyph off the page stands, and moves on where the others are when it comes back (mutant: a glyph off the page moved)', () => {
  const hand = handClock(), picture = fakePicture();
  hand.clock.keep(picture);
  picture.isConnected = false;
  hand.step(1000);
  assert.equal(picture.shownSecond, 0);
  picture.isConnected = true;
  hand.step(1000);
  assert.equal(picture.shownSecond, 2);
});

test('a glyph let go of is forgotten, and the clock stops when none is left and starts for the next (mutants: the timer never stopped; never started again)', () => {
  const realWeakRef = globalThis.WeakRef;
  const collected = new Set();
  globalThis.WeakRef = class { constructor(target) { this.target = target; } deref() { return collected.has(this.target) ? undefined : this.target; } };
  try {
    const hand = handClock(), first = fakePicture(), second = fakePicture();
    hand.clock.keep(first);
    hand.clock.keep(second);
    collected.add(first);
    hand.step(100);
    assert.equal(hand.clock.size, 1);
    assert.equal(hand.stopped.length, 0);
    collected.add(second);
    hand.step(100);
    assert.equal(hand.clock.size, 0);
    assert.equal(hand.stopped.length, 1);
    hand.clock.keep(fakePicture());
    assert.equal(hand.timers.length, 2);
  } finally { globalThis.WeakRef = realWeakRef; }
});

test('a page that cannot pause a picture leaves it to the browser', () => {
  const hand = handClock();
  assert.equal(hand.clock.keep({ isConnected: true }), false);
  assert.equal(hand.clock.keep(null), false);
  assert.equal(hand.timers.length, 0);
});

test('a small Origin is stepped; a large one, a glyph that does not move, and any glyph for less motion are not (mutants: the large one stepped; a still glyph on the clock)', () => {
  const [origin] = glyphBadges({ glyphs: ['origin'] }), [sprout] = glyphBadges({ glyphs: ['sprout'] });
  const drawn = (glyph, ...rest) => { const pictures = []; glyphSvgNode(fakeDocument(pictures), glyph, 'x', 1.6, ...rest); return pictures[0].paused; };
  const realMatchMedia = globalThis.matchMedia, realSetInterval = globalThis.setInterval;
  globalThis.setInterval = () => 0; // the page's own clock, which this test leaves unwound
  try {
    assert.equal(drawn(origin), true);
    assert.equal(drawn(origin, { smooth: true }), false);
    assert.equal(drawn(sprout), false);
    globalThis.matchMedia = () => ({ matches: true });
    assert.equal(drawn(origin), false);
  } finally { globalThis.matchMedia = realMatchMedia; globalThis.setInterval = realSetInterval; }
  assert.match(read('src/ui/enhanced/enhancedShop.js'), /'sh-bigglyph', 1\.8, \{ smooth: true \}/, 'the shop\'s large drawing turns smoothly');
});
