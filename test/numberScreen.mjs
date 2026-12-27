// @ts-check
// A screen that measures its combat numbers as a page would (src/ui/combatNumbers/numberField.js): a layer of a known
// size, letters of a known width, and a clock the test moves.
import { RISE_MS, RISE_PX } from '../src/ui/combatNumbers/numberField.js';
import { NUMBER_KINDS } from '../src/ui/combatNumbers/numberKinds.js';

/** A letter's width and a line's height, as shares of the letters' size. */
const LETTER_WIDTH = 0.62;
const LINE_HEIGHT = 1.2;

/** @typedef {{ left: number, right: number, top: number, bottom: number, text: string }} DrawnBox */

/** @param {number} width @param {number} height */
export function numberScreen(width, height) {
  let time = 0;
  const createElement = () => {
    /** @type {any} */
    const node = {
      className: '',
      children: [],
      isConnected: false,
      listeners: {},
      style: {
        setProperty(/** @type {string} */ name, /** @type {string} */ value) {
          this[name] = value;
        },
      },
      ownText: '',
      get textContent() {
        return this.ownText;
      },
      set textContent(text) {
        this.ownText = text;
      },
      /** The text node the digits are in, as a page keeps them apart from the tags. */
      get firstChild() {
        const own = this;
        return {
          nodeType: 3,
          set textContent(/** @type {string} */ text) {
            own.ownText = text;
          },
        };
      },
      get offsetWidth() {
        const lines = [this, ...this.children].map((line) => line.ownText.length * Number(line.style['--num-size']));
        return Math.max(...lines) * LETTER_WIDTH;
      },
      get offsetHeight() {
        return [this, ...this.children].reduce((sum, line) => sum + Number(line.style['--num-size']) * LINE_HEIGHT, 0);
      },
      append(/** @type {any} */ child) {
        child.parent = this;
        child.isConnected = true;
        this.children.push(child);
      },
      addEventListener(/** @type {string} */ type, /** @type {() => void} */ listener) {
        this.listeners[type] = listener;
      },
      remove() {
        this.isConnected = false;
        this.parent.children = this.parent.children.filter((/** @type {any} */ child) => child !== this);
      },
    };
    return node;
  };
  const host = Object.assign(createElement(), {
    clientWidth: width,
    clientHeight: height,
    ownerDocument: { createElement },
  });
  /** When each number was put up. @type {Map<any, number>} */
  const raisedAt = new Map();
  return {
    host,
    now: () => time,
    /** Let what waits for this moment's end run: the numbers take their places. */
    settle: () => new Promise((resolve) => setImmediate(resolve)),
    /** Move the clock, ending the animation of every number whose time is up. @param {number} ms */
    pass(ms) {
      for (const node of host.children) if (!raisedAt.has(node)) raisedAt.set(node, time);
      time += ms;
      for (const node of [...host.children]) {
        if (time - (raisedAt.get(node) ?? time) >= RISE_MS) node.listeners.animationend();
      }
    },
    /** Where each number up now is drawn at its largest, off the middle of the screen across and from its top down.
     *  @returns {DrawnBox[]} */
    drawn: () =>
      host.children.map((/** @type {any} */ node) => {
        const middle = parseFloat(node.style['--dx']);
        const top = parseFloat(node.style['--top']) - ((time - (raisedAt.get(node) ?? time)) / RISE_MS) * RISE_PX;
        const { pop } = NUMBER_KINDS[node.className.split(' ')[1].replace('hitnum-', '')];
        const half = (node.offsetWidth * pop) / 2;
        const grown = (node.offsetHeight * (pop - 1)) / 2;
        const bottom = top + node.offsetHeight + grown;
        return { left: middle - half, right: middle + half, top: top - grown, bottom, text: node.ownText };
      }),
  };
}

/** The first two of some numbers that cover each other, by what they say, or null. @param {DrawnBox[]} boxes */
export function firstOverlap(boxes) {
  for (const [i, box] of boxes.entries()) {
    const other = boxes
      .slice(i + 1)
      .find(
        (later) => box.left < later.right && later.left < box.right && box.top < later.bottom && later.top < box.bottom,
      );
    if (other) return `${box.text} and ${other.text}`;
  }
  return null;
}

/** A number of a kind that says how many it is. @param {string} kind @param {number} count */
export const countedNumber = (kind, count) => ({
  kind,
  text: String(count),
  tag: kind === 'backstab' ? 'Backstab' : null,
});

/** Every kind there is, over and over. @param {number} count */
export const kindAt = (count) => Object.keys(NUMBER_KINDS)[count % Object.keys(NUMBER_KINDS).length];
