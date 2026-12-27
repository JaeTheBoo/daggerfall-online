// @ts-check
// A field of combat numbers: a layer on which numbers rise, each in a place of its own. The game has one over the world
// and the settings' preview has another.
import { egReducedMotion } from '../eliteGates/egAccess.js';
import { NUMBER_KINDS, TAG_SIZE } from './numberKinds.js';
import { findNumberPlace } from './numberPlacement.js';
import { dressNumber, numberStyle } from './numberStyles.js';

/** How long a number lives, and how far it rises in that time. Every number's speed is the same, so numbers that start
 *  apart stay apart (numberPlacement.js). */
export const RISE_MS = 950;
export const RISE_PX = 64;
/** A tab in the background runs no animation; the clock takes its numbers away this long after they should be gone. */
const LATE_MS = 250;
/** A lone number starts up to this far to either side, in pixels, so a flurry looks alive. */
const SCATTER_PX = 36;
/** Numbers keep this far from the edges of the screen, in pixels, for as long as they live. */
const EDGE_PX = 8;
/** The lowest a number may start, as a share of the screen's height: over the vitals and the hotbar. */
const LOWEST = 0.8;
/** A letter's width and a line's height, as shares of the letters' size, where the page cannot be measured. */
const LETTER_WIDTH = 0.6;
const LINE_HEIGHT = 1.2;

/**
 * A number that is up, at the largest it grows to. `x` and `top` are where it started: its middle, off the screen's,
 * and its top edge once `isPlaced`. Its letters start `popInset` inside that edge, as it grows round its middle.
 * @typedef {object} StandingNumber
 * @property {any} node @property {string} kind @property {number} startedAt @property {boolean} isPlaced
 * @property {number} x @property {number} top @property {number} width @property {number} height @property {number} popInset
 */
/** The classes a number of a kind wears on the page. @param {string} kindId */
export const numberClasses = (kindId) => ['hitnum', `hitnum-${kindId}`].join(' ');

/** @typedef {{ kind: string, text: string, tag: string | null }} CombatNumber */
/**
 * @param {any} host the layer the numbers are drawn on
 * @param {{ now?: () => number }} [options] `now` the clock, in milliseconds
 */
export function createNumberField(host, { now = () => performance.now() } = {}) {
  /** @type {StandingNumber[]} */
  let standing = [];
  /** @type {Set<StandingNumber>} */
  const waiting = new Set();
  const createNode = (/** @type {string} */ tag) => (host.ownerDocument ?? document).createElement(tag);

  /** @param {StandingNumber} number */
  function takeAway(number) {
    standing = standing.filter((other) => other !== number);
    waiting.delete(number);
    if (number.node.isConnected) number.node.remove();
  }

  /** @param {StandingNumber} number */
  function measure(number) {
    const { size, pop } = NUMBER_KINDS[number.kind];
    const style = numberStyle(number.kind);
    const letters = size * style.size;
    const outlines = 2 * style.outline;
    const height = number.node.offsetHeight || letters * LINE_HEIGHT + outlines;
    const width = number.node.offsetWidth || number.node.textContent.length * letters * LETTER_WIDTH + outlines;
    number.width = width * pop;
    number.height = height * pop;
    number.popInset = (number.height - height) / 2;
  }

  /** How far a number has risen by `at`. @param {StandingNumber} number @param {number} at */
  const risenBy = (number, at) => (egReducedMotion() ? 0 : ((at - number.startedAt) / RISE_MS) * RISE_PX);

  /** Give a number the free place nearest the one it has, the oldest numbers making way when there is none.
   *  @param {StandingNumber} number @param {{ width: number, height: number }} screen @param {number} at */
  function settle(number, screen, at) {
    const kind = NUMBER_KINDS[number.kind];
    const risen = number.isPlaced ? risenBy(number, at) : 0;
    const wanted = { x: number.x, y: number.isPlaced ? number.top - risen : kind.top * screen.height };
    const bounds = {
      left: EDGE_PX - screen.width / 2,
      right: screen.width / 2 - EDGE_PX,
      top: EDGE_PX + RISE_PX,
      bottom: screen.height * LOWEST,
    };
    for (;;) {
      const others = standing.filter((other) => other !== number && other.isPlaced);
      const taken = others.map((other) => {
        const top = other.top - risenBy(other, at);
        return { left: other.x - other.width / 2, right: other.x + other.width / 2, top, bottom: top + other.height };
      });
      const { width, height } = number;
      const place = findNumberPlace({ width, height, wanted, spread: kind.spread, bounds, taken });
      if (place) {
        number.x = Math.round(place.x);
        number.top = Math.round(place.y + risen);
        break;
      }
      if (!others.length) break;
      takeAway(others[0]);
    }
    number.isPlaced = true;
    number.node.style.setProperty('--dx', `${number.x}px`);
    number.node.style.setProperty('--top', `${number.top + number.popInset}px`);
  }

  function placeWaiting() {
    const numbers = [...waiting].filter((number) => number.node.isConnected);
    waiting.clear();
    if (!numbers.length || !host.clientWidth) return;
    // every read before the first write, so a crowd of numbers lays the page out once
    numbers.forEach(measure);
    const screen = { width: host.clientWidth, height: host.clientHeight };
    const at = now();
    for (const number of numbers) settle(number, screen, at);
  }

  /** Have a number placed once this moment's blows have all been told, and still before the page is drawn: a word that
   *  joins the number has then widened it. @param {StandingNumber} number */
  function askForPlace(number) {
    if (!waiting.size) queueMicrotask(placeWaiting);
    waiting.add(number);
  }

  /** @param {any} node @param {string} words */
  function appendTag(node, words) {
    if (!numberStyle('word').shown) return;
    const tag = createNode('small');
    tag.className = 'hitnum-tag';
    tag.textContent = words;
    dressNumber(tag, 'word', TAG_SIZE);
    node.append(tag);
  }

  return {
    /** The layer the numbers are drawn on. */
    host,

    /** Raise a number, unless the player has its kind turned off; answers its node. `scatter01` picks where a lone number
     *  starts, 0 to 1 from left to right. @param {CombatNumber | null} number @param {{ scatter01?: () => number }} [options] */
    show(number, { scatter01 = Math.random } = {}) {
      if (!number || !numberStyle(number.kind).shown) return null;
      const node = createNode('span');
      node.className = numberClasses(number.kind) + (egReducedMotion() ? ' hitnum-still' : '');
      node.textContent = number.text;
      dressNumber(node, number.kind);
      if (number.tag) appendTag(node, number.tag);
      const x = Math.round((scatter01() * 2 - 1) * SCATTER_PX);
      node.style.setProperty('--dx', `${x}px`);
      node.style.setProperty('--top', `${NUMBER_KINDS[number.kind].top * 100}%`);
      node.style.setProperty('--rise-ms', `${RISE_MS}ms`);
      node.style.setProperty('--rise-px', `${RISE_PX}px`);
      host.append(node);
      /** @type {StandingNumber} */
      const raised = {
        node,
        kind: number.kind,
        x,
        top: 0,
        width: 0,
        height: 0,
        popInset: 0,
        startedAt: now(),
        isPlaced: false,
      };
      standing.push(raised);
      askForPlace(raised);
      node.addEventListener('animationend', () => takeAway(raised), { once: true });
      setTimeout(() => takeAway(raised), RISE_MS + LATE_MS);
      return node;
    },

    /** Put a word under a number that is up. @param {any} node @param {string} words */
    tag(node, words) {
      appendTag(node, words);
      const number = standing.find((other) => other.node === node);
      if (number) askForPlace(number);
    },

    /** Say something else in a number that is up, its tags kept. @param {any} node @param {string} text */
    retell(node, text) {
      const words = node.firstChild;
      if (words && words.nodeType === TEXT_NODE) words.textContent = text;
      else if (!words) node.textContent = text;
      const number = standing.find((other) => other.node === node);
      if (number) askForPlace(number);
    },
  };
}

/** The DOM's own number for a piece of text among a node's children. */
const TEXT_NODE = 3;
