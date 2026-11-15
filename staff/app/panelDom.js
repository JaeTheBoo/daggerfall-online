// @ts-check
// The panel's way to make DOM: every word goes in as text, so nothing a player wrote is ever read as markup.

/**
 * Make an element. `props` sets attributes (`class`, `href`, `type`...), `on<event>` listeners, and `hidden`,
 * `disabled`, `checked`, `value` as properties. Children are nodes or text.
 * @param {string} tag @param {Record<string, any>|null} [props] @param {...(Node|string|number|null|undefined|false)} kids
 * @returns {any}
 */
export function make(tag, props = null, ...kids) {
  const node = document.createElement(tag);
  for (const [name, value] of Object.entries(props ?? {})) {
    if (value == null || value === false) continue;
    if (name.startsWith('on') && typeof value === 'function') node.addEventListener(name.slice(2), value);
    else if (name === 'hidden' || name === 'disabled' || name === 'checked' || name === 'value') /** @type {any} */ (node)[name] = value;
    else node.setAttribute(name, value === true ? '' : String(value));
  }
  for (const kid of kids) {
    if (kid == null || kid === false) continue;
    node.append(kid instanceof Node ? kid : document.createTextNode(String(kid)));
  }
  return node;
}

/** Replace a node's children. @param {Element} node @param {...(Node|string|null|undefined|false)} kids */
export function fill(node, ...kids) {
  node.replaceChildren(...kids.filter((kid) => kid != null && kid !== false).map((kid) => (kid instanceof Node ? kid : document.createTextNode(String(kid)))));
  return node;
}

/** A moment as staff read it: the local date and time, to the minute. @param {number} atS seconds */
export function when(atS) {
  if (!Number.isFinite(atS) || atS <= 0) return '';
  if (atS >= 253402300799) return 'never';
  const at = new Date(atS * 1000);
  const two = (/** @type {number} */ n) => String(n).padStart(2, '0');
  return `${at.getFullYear()}-${two(at.getMonth() + 1)}-${two(at.getDate())} ${two(at.getHours())}:${two(at.getMinutes())}`;
}

/** How long ago, in the largest unit that fits. @param {number} atS @param {number} [nowS] */
export function ago(atS, nowS = Date.now() / 1000) {
  const span = Math.max(0, Math.floor(nowS - atS));
  if (span < 60) return `${span} s ago`;
  if (span < 3600) return `${Math.floor(span / 60)} min ago`;
  if (span < 86400) return `${Math.floor(span / 3600)} h ago`;
  return `${Math.floor(span / 86400)} d ago`;
}

/** A line that says what happened: `bad` for a refusal, `good` for done. @param {Element|null} node @param {string} text @param {''|'bad'|'good'} [tone] */
export function say(node, text, tone = '') {
  if (!node) return;
  node.textContent = text;
  node.className = `said ${tone}`.trim();
}

/**
 * A button that asks once more before it acts: the first press changes its words, the second calls `act`. It
 * forgets the first press after a few seconds.
 * @param {string} text @param {(button: HTMLButtonElement) => any} act @param {{ cls?: string, sure?: string }} [how]
 */
export function sureButton(text, act, { cls = 'btn danger', sure = 'Press again to confirm' } = {}) {
  let armed = 0;
  const button = make('button', {
    class: cls,
    type: 'button',
    onclick: () => {
      if (Date.now() - armed < 4000) {
        armed = 0;
        button.textContent = text;
        return act(button);
      }
      armed = Date.now();
      button.textContent = sure;
      setTimeout(() => {
        if (armed && Date.now() - armed >= 4000) {
          armed = 0;
          button.textContent = text;
        }
      }, 4100);
      return undefined;
    },
  }, text);
  return button;
}
