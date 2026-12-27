// @ts-check
// A color chooser the page draws itself: a field of shades to drag over, a bar of hues, the color's hex code to read,
// type or paste, and a few colors ready to press.
import { hsvToRgb, rgbToHsv } from '../formats/hsv.js';
import { t } from '../systems/textManager.js';
import { element } from './domElement.js';
import { capturePointer } from './pointerCapture.js';

/** The colors ready to press: white, the game's own, one of each hue, and black. */
export const READY_COLORS = Object.freeze([
  '#ffffff',
  '#e6dcb8',
  '#f1c04f',
  '#f58a3c',
  '#e5383b',
  '#ff7ac6',
  '#b57bff',
  '#5a9dff',
  '#56d6e0',
  '#6bd968',
  '#8c8575',
  '#000000',
]);
/** How far one press of an arrow key moves the shade, as a share of the field. */
const KEY_STEP = 0.02;
/** The digits of a whole hex code. */
const HEX_DIGITS = 6;
/** The bar's last hue: one more degree is the first again. */
const LAST_HUE = 359;

/** The chooser's style, for the sheet of the page it stands on. */
export const COLOR_CHOOSER_CSS = `
.color-button { display: flex; align-items: center; gap: 10px; min-height: 40px; padding: 6px 12px 6px 7px; font: inherit; font-size: 15px;
  color: #d8cfae; cursor: pointer; background: rgba(12,14,18,0.6); border: 2px solid rgba(125,116,96,0.55); }
.color-button:hover, .color-button:focus-visible, .color-button[aria-expanded="true"] { border-color: #c08a3e; outline: none; }
.color-chip { width: 34px; height: 22px; background: var(--color); box-shadow: 0 0 0 1px #050608, inset 0 0 0 1px rgba(255,255,255,0.2); }
.color-panel { display: grid; gap: 12px; width: min(420px, 100%); margin: 4px 0 8px auto; padding: 12px; box-sizing: border-box;
  background: rgba(12,14,18,0.85); border: 2px solid rgba(125,116,96,0.55); }
.color-panel[hidden] { display: none; }
.color-field { position: relative; height: 150px; cursor: crosshair; touch-action: none;
  background: linear-gradient(to top, #000, transparent), linear-gradient(to right, #fff, hsl(var(--hue) 100% 50%)); }
.color-thumb { position: absolute; left: var(--saturation); top: var(--shade); width: 14px; height: 14px; translate: -50% -50%; pointer-events: none;
  box-sizing: border-box; border: 2px solid #fff; border-radius: 50%; background: var(--color); box-shadow: 0 0 0 1px #000, inset 0 0 0 1px #000; }
.color-hue { appearance: none; -webkit-appearance: none; width: 100%; height: 18px; margin: 0; cursor: pointer; border-radius: 0;
  background: linear-gradient(to right, #f00, #ff0, #0f0, #0ff, #00f, #f0f, #f00); }
.color-hue::-webkit-slider-thumb { -webkit-appearance: none; width: 12px; height: 26px; background: #fff; border: 2px solid #050608; }
.color-hue::-moz-range-thumb { box-sizing: border-box; width: 12px; height: 26px; background: #fff; border: 2px solid #050608; border-radius: 0; }
.color-field:focus-visible, .color-hue:focus-visible, .color-ready button:focus-visible { outline: 2px solid #c08a3e; outline-offset: 2px; }
.color-code { display: flex; align-items: center; gap: 10px; font-size: 14px; color: #d8cfae; }
.color-hex { width: 9em; min-height: 32px; padding: 4px 8px; box-sizing: border-box; font-size: 15px; color: #1d150b; text-transform: uppercase;
  background: rgba(255,250,236,0.9); border: 2px solid rgba(125,116,96,0.6); }
.color-hex:focus { outline: none; border-color: #c08a3e; }
.color-hex[aria-invalid="true"] { border-color: #e5383b; }
.color-ready { display: grid; grid-template-columns: repeat(12, 1fr); gap: 5px; }
.color-ready button { height: 26px; padding: 0; cursor: pointer; background: var(--color); border: 1px solid #050608; box-shadow: inset 0 0 0 1px rgba(255,255,255,0.2); }
`;

/** A typed or pasted hex code as `#rrggbb`, or null: with its `#` or without, and three digits for six.
 *  @param {string} typed */
export function cleanHex(typed) {
  const digits = /^#?([0-9a-f]{3}|[0-9a-f]{6})$/i.exec(typed.trim())?.[1].toLowerCase();
  if (!digits) return null;
  return `#${digits.length === 3 ? [...digits].map((digit) => digit + digit).join('') : digits}`;
}

/** @param {string} hex `#rrggbb` */
const hexToHsv = (hex) => {
  const [r, g, b] = [1, 3, 5].map((at) => parseInt(hex.slice(at, at + 2), 16) / 255);
  return rgbToHsv(r, g, b);
};
/** @param {[number, number, number]} hsv */
const hsvToHex = (hsv) =>
  `#${hsvToRgb(...hsv)
    .map((byte) => byte.toString(16).padStart(2, '0'))
    .join('')}`;
/**
 * @typedef {object} ColorChooser
 * @property {string} name what the color is for @property {string | null} color `#rrggbb`, or null for no one answer
 * @property {string} mixed the words for no one answer @property {boolean} isOpen whether it starts open
 * @property {(isOpen: boolean) => void} keepOpen told when the player opens or shuts it
 * @property {(color: string) => void} change told each color of a drag @property {() => void} done told of the last
 * @property {string} focusKey what its controls' `data-focus` begin with, so that a repaint gives the focus back
 */
const clampShare = (/** @type {number} */ share) => Math.min(1, Math.max(0, share));

/**
 * A button that shows the color, and the panel it opens.
 * @param {ColorChooser} chooser @returns {{ button: HTMLElement, panel: HTMLElement }}
 */
export function colorChooser({ name, color, mixed, isOpen, keepOpen, change, done, focusKey }) {
  /** Hue 0..360, saturation and value 0..1: kept here, since black and the greys have no hue to read back. */
  let hsv = hexToHsv(color ?? READY_COLORS[0]);

  const button = element('button', 'color-button');
  button.type = 'button';
  button.dataset.focus = `${focusKey}-button`;
  const code = element('span', '', color?.toUpperCase() ?? mixed);
  button.append(element('span', 'color-chip'), code);

  const panel = element('div', 'color-panel');
  panel.setAttribute('role', 'group');
  panel.setAttribute('aria-label', name);
  const field = element('div', 'color-field');
  field.tabIndex = 0;
  field.dataset.focus = `${focusKey}-field`;
  field.setAttribute('role', 'slider');
  field.setAttribute('aria-label', t('menu.color.shade', 'Saturation and brightness'));
  field.append(element('div', 'color-thumb'));
  const hues = element('input', 'color-hue');
  hues.type = 'range';
  hues.min = '0';
  hues.max = String(LAST_HUE);
  hues.dataset.focus = `${focusKey}-hue`;
  hues.setAttribute('aria-label', t('menu.color.hue', 'Hue'));
  const hex = element('input', 'color-hex');
  hex.type = 'text';
  hex.spellcheck = false;
  hex.placeholder = '#FFFFFF';
  hex.dataset.focus = `${focusKey}-hex`;
  const codeLine = element('label', 'color-code', t('menu.color.hex', 'Hex code'));
  codeLine.append(hex);
  const ready = element('div', 'color-ready');

  const paintShade = () => {
    const [hue, saturation, value] = hsv;
    const now = hsvToHex(hsv);
    for (const node of [button, panel]) node.style.setProperty('--color', now);
    panel.style.setProperty('--hue', String(Math.round(hue)));
    panel.style.setProperty('--saturation', `${saturation * 100}%`);
    panel.style.setProperty('--shade', `${(1 - value) * 100}%`);
    field.setAttribute('aria-valuenow', String(Math.round(value * 100)));
    field.setAttribute('aria-valuetext', now);
    hues.value = String(Math.round(hue));
  };
  const paintCode = () => {
    const now = hsvToHex(hsv).toUpperCase();
    hex.value = now;
    hex.setAttribute('aria-invalid', 'false');
    code.textContent = now;
    button.setAttribute('aria-label', `${name}: ${now}`);
  };
  /** @param {[number, number, number]} next */
  const moveTo = (next) => {
    hsv = next;
    paintShade();
    paintCode();
    change(hsvToHex(hsv));
  };
  let isShown = isOpen;
  const showPanel = () => {
    panel.hidden = !isShown;
    button.setAttribute('aria-expanded', String(isShown));
  };

  button.onclick = () => {
    isShown = !isShown;
    showPanel();
    keepOpen(isShown);
  };
  let isDragging = false;
  const dragTo = (/** @type {PointerEvent} */ e) => {
    const box = field.getBoundingClientRect();
    moveTo([
      hsv[0],
      clampShare((e.clientX - box.left) / box.width),
      1 - clampShare((e.clientY - box.top) / box.height),
    ]);
  };
  field.onpointerdown = (e) => {
    isDragging = true;
    capturePointer(field, e.pointerId);
    dragTo(e);
  };
  field.onpointermove = (e) => {
    if (isDragging) dragTo(e);
  };
  field.onpointerup = field.onpointercancel = () => {
    if (!isDragging) return;
    isDragging = false;
    done();
  };
  /** @type {Record<string, [number, number]>} */
  const KEY_MOVES = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, 1], ArrowDown: [0, -1] };
  field.onkeydown = (e) => {
    const move = KEY_MOVES[e.key];
    if (!move) return;
    e.preventDefault();
    e.stopPropagation();
    moveTo([hsv[0], clampShare(hsv[1] + move[0] * KEY_STEP), clampShare(hsv[2] + move[1] * KEY_STEP)]);
  };
  field.onkeyup = (e) => {
    if (KEY_MOVES[e.key]) done();
  };
  hues.oninput = () => moveTo([Number(hues.value), hsv[1], hsv[2]]);
  hues.onchange = done;

  /** Take the typed code, if it is one. @param {boolean} isWhole whether the player has finished typing it */
  const takeTyped = (isWhole) => {
    const typed = cleanHex(hex.value);
    // three digits may be half of six
    if (!typed || (!isWhole && hex.value.trim().length < HEX_DIGITS)) {
      hex.setAttribute('aria-invalid', String(isWhole));
      return false;
    }
    hsv = hexToHsv(typed);
    paintShade();
    change(typed);
    return true;
  };
  hex.oninput = () => takeTyped(false);
  hex.onchange = () => {
    const isTaken = takeTyped(true);
    paintCode();
    if (isTaken) done();
  };
  // what is typed is no command to the window under it
  hex.onkeydown = (e) => {
    if (e.key !== 'Escape') e.stopPropagation();
  };

  for (const readyColor of READY_COLORS) {
    const swatch = element('button');
    swatch.type = 'button';
    swatch.dataset.focus = `${focusKey}-${readyColor}`;
    swatch.style.setProperty('--color', readyColor);
    swatch.setAttribute('aria-label', readyColor);
    swatch.onclick = () => {
      moveTo(hexToHsv(readyColor));
      done();
    };
    ready.append(swatch);
  }
  panel.append(field, hues, codeLine, ready);
  showPanel();
  paintShade();
  if (color) paintCode();
  else button.setAttribute('aria-label', `${name}: ${mixed}`);
  return { button, panel };
}
