// The bow's pace mark at the crosshair: hidden while a shot is whole, else a filling ring clear of the cross and a pip
// for each stack the next shot would carry.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import {
  PACE_MARK_LINE,
  PACE_MARK_RADIUS_LEAST,
  PACE_PIP,
  paceMarkLayout,
  paceMarkSide,
  paintBowPaceMark,
  startBowPaceMark,
} from '../../src/ui/bowPaceMark.js';
import { CROSSHAIR_ARM } from '../../src/ui/hud/hudCrosshair.js';
import { hudScale } from '../../src/ui/hud/hud.js';
import { bowShotAim } from '../../src/ui/bowBloomRing.js';

/** A stand-in for an SVG element: its attributes and its style. */
const fakePart = () => ({
  attributes: /** @type {Record<string, string>} */ ({}),
  style: /** @type {Record<string, any>} */ ({}),
  setAttribute(name, value) {
    this.attributes[name] = value;
  },
});
const fakeParts = () => ({ root: fakePart(), track: fakePart(), arc: fakePart(), pips: [1, 2, 3, 4].map(fakePart) });

test('paceMarkLayout: nothing while a shot is whole; a ring and its pips while the next would lose damage', () => {
  assert.equal(paceMarkLayout({ stacks: 0, filled: 1 }, 1080).shown, false);
  assert.equal(paceMarkLayout({ stacks: 2, filled: 1 }, 1080).shown, false, 'a full ring is a whole shot');
  assert.deepEqual(paceMarkLayout({ stacks: 3, filled: 0.5 }, 1080), { shown: true, radius: 32, filled: 0.5, pips: 3 });
  assert.equal(paceMarkLayout({ stacks: 1, filled: 0 }, 720).radius, 22);
  assert.equal(paceMarkLayout({ stacks: 1, filled: 0 }, 200).radius, PACE_MARK_RADIUS_LEAST, 'never smaller than its least');
});

test('paceMarkLayout: the ring stays clear of the crosshair\'s arms on every view, whatever its pixel ratio', () => {
  for (const [width, height] of [[1280, 720], [1920, 1080], [2560, 1440], [3840, 2160], [390, 844], [844, 390], [1024, 768]]) {
    for (const pixelRatio of [1, 1.5, 2, 3]) {
      const armCss = (CROSSHAIR_ARM * hudScale(width * pixelRatio, height * pixelRatio)) / pixelRatio;
      const { radius } = paceMarkLayout({ stacks: 1, filled: 0 }, height);
      assert.ok(radius - PACE_MARK_LINE / 2 > armCss, `${width}x${height} at ${pixelRatio}: ring ${radius}, arm ${armCss}`);
    }
  }
});

test('paintBowPaceMark: hidden when not shown; else the ring centred in its square, filled from the top, and its pips in a row under it', () => {
  const parts = fakeParts();
  paintBowPaceMark(parts, { shown: false, radius: 0, filled: 1, pips: 0 });
  assert.equal(parts.root.style.display, 'none');
  paintBowPaceMark(parts, { shown: true, radius: 20, filled: 0.25, pips: 2 });
  const side = paceMarkSide(20);
  assert.equal(side, 2 * (20 + PACE_PIP.below + PACE_PIP.size + PACE_MARK_LINE));
  assert.equal(parts.root.style.display, 'block');
  assert.deepEqual([parts.root.attributes.width, parts.root.attributes.viewBox], [String(side), `0 0 ${side} ${side}`]);
  for (const ring of [parts.track, parts.arc]) assert.deepEqual([ring.attributes.cx, ring.attributes.cy, ring.attributes.r], [String(side / 2), String(side / 2), '20']);
  const length = 2 * Math.PI * 20;
  assert.equal(parts.arc.attributes['stroke-dasharray'], `${(length / 4).toFixed(2)} ${length.toFixed(2)}`, 'a quarter of the ring');
  assert.equal(parts.arc.attributes.transform, `rotate(-90 ${side / 2} ${side / 2})`, 'from the top');
  assert.deepEqual(parts.pips.map((pip) => pip.style.display), ['inline', 'inline', 'none', 'none']);
  const [first, second] = parts.pips.map((pip) => Number(pip.attributes.cx));
  assert.equal((first + second) / 2, side / 2, 'the row centred under the ring');
  assert.equal(second - first, PACE_PIP.size + PACE_PIP.gap);
  const pipBottom = Number(parts.pips[0].attributes.cy) + PACE_PIP.size / 2;
  assert.ok(pipBottom <= side && Number(parts.pips[0].attributes.cy) > side / 2 + 20, 'under the ring, inside the square');
});

test('startBowPaceMark does nothing where there is no page', () => {
  assert.equal(typeof globalThis.document, 'undefined');
  assert.doesNotThrow(() => startBowPaceMark());
});

test('a bow\'s first shot puts the mark on the page once: a square holding the track, the ring and a pip for each stack; a page with no window gets none, as the accuracy ring (mutants: the window unread)', () => {
  const element = (tag) => {
    return { tag, children: [], style: {}, attributes: {}, setAttribute(name, value) { this.attributes[name] = value; }, append(...parts) { this.children.push(...parts); } };
  };
  const body = { children: [], appendChild(part) { this.children.push(part); return part; } };
  const keep = { document: globalThis.document, requestAnimationFrame: globalThis.requestAnimationFrame, window: globalThis.window };
  globalThis.document = { body, createElement: element, createElementNS: (_namespace, tag) => element(tag) };
  globalThis.requestAnimationFrame = () => 0;
  const marksOn = () => body.children.filter((part) => part.tag === 'svg');
  try {
    // a test's page with no window, whose frames run at once (test/chargenDom.mjs): no mark, and none started
    bowShotAim([0, 0, -1]);
    assert.equal(marksOn().length, 0, 'no window, no mark');
    globalThis.window = { innerHeight: 720 };
    bowShotAim([0, 0, -1]);
    bowShotAim([0, 0, -1]);
    const marks = marksOn();
    assert.equal(marks.length, 1, 'one mark, however many shots');
    assert.deepEqual(marks[0].children.map((part) => part.tag), ['circle', 'circle', 'circle', 'circle', 'circle', 'circle']);
    assert.equal(marks[0].attributes['aria-hidden'], 'true');
    assert.equal(marks[0].style.pointerEvents, 'none');
  } finally {
    Object.assign(globalThis, keep);
    if (keep.document === undefined) delete globalThis.document;
    if (keep.requestAnimationFrame === undefined) delete globalThis.requestAnimationFrame;
    if (keep.window === undefined) delete globalThis.window;
  }
});
