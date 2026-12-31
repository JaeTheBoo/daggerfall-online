// @ts-check
// A piece's sockets, drawn as places on it: a row of round wells under the card's picture, and a pip a socket in the top
// edge of its tile, whose corners are the key's, the tier's, the count's and the rune's. An empty well is sunk and dark. A
// set one holds its gem's picture in a ring of its grade's colour, and a graded gem's own tile wears that ring.
//
// The pack makes the wells of its own piece's card pressable. The facts and the presses are lootRarity.js's and
// reforge.js's. This file draws, and owns its sheet, one for every look of the pack.
import {
  socketsOf,
  hasOpenClothSocket,
  socketLine,
  imprintLine,
  gemLine,
  affixLabel,
  GEM_NAMES,
  SOCKET_EMPTY,
  gemGrade,
  gemKindOf,
  lootRarityOn,
} from '../systems/loot/lootRarity.js';
import { imprintGemName, powerSentence } from '../systems/loot/imprintGemWords.js';
import { isImprintGem } from '../systems/loot/imprintGem.js';
import { readSetGem } from '../systems/specialGems/setGems.js';
import { setGemText } from '../systems/specialGems/specialGemWords.js';
import { specialGemOf } from '../net/specialGemLaw.js';
import { noteFirstUse } from '../systems/tutorials.js'; // TUT1: the first touch of a system pops its tutorial page

/** @param {string} tag @param {string|null} [cls] @param {string|null} [text] */
const el = (tag, cls = null, text = null) => {
  const n = document.createElement(tag);
  if (cls) n.className = cls;
  if (text != null) n.textContent = text;
  return n;
};

/** Each grade's ring - the poorer greys, DFU's own plain stone in bone, the two the port adds above it in ice and gold. */
export const GEM_GRADE_COLOURS = Object.freeze({
  chipped: '#7d776c',
  flawed: '#b3ab98',
  plain: '#e9e4d9',
  flawless: '#7fe0ff',
  perfect: '#ffd24a',
});
/** What an imprint gem has in place of a grade, and its ring: a Legendary's own orange. */
export const IMPRINT_GRADE = 'imprint';
export const IMPRINT_RING = '#e07a2e';
/** A special gem's ring, by its rarity: the last is an imprint gem's, as each is the best a socket can hold. */
export const SPECIAL_GEM_RINGS = Object.freeze({
  common: '#e9e4d9',
  uncommon: '#6f9ee8',
  rare: '#e4c34f',
  veryRare: IMPRINT_RING,
});
/** What a special gem has in place of a grade. @param {{ rarity: string }} gem */
export const specialGemGrade = ({ rarity }) => `special-${rarity}`;
/** The grade a socket's word wears: an ordinary gem's own, or a special gem's. @param {string} value */
function gradeOf(value) {
  const held = readSetGem(value);
  return held ? specialGemGrade(held.gem) : /** @type {string} */ (gemGrade(value));
}
export const SOCKET_WELLS_STYLE_ID = 'gem-socket-wells';
const gradeRules = [
  ...Object.entries(GEM_GRADE_COLOURS),
  [IMPRINT_GRADE, IMPRINT_RING],
  ...Object.entries(SPECIAL_GEM_RINGS).map(([rarity, colour]) => [specialGemGrade({ rarity }), colour]),
]
  .map(([g, c]) => `[data-gem-grade="${g}"] { --gem-ring: ${c}; }`)
  .join('\n');
export const SOCKET_WELLS_CSS = `/* GEM3: the card's wells, the chooser, and the tile's pips (ui/socketWells.js) */
${gradeRules}
.sock-wells { display: flex; justify-content: center; gap: 8px; margin: 6px 0 8px; }
.sock-well { position: relative; width: 30px; height: 30px; padding: 0; border-radius: 50%; border: 2px solid;
  border-color: #2a2620 #6a6253 #6a6253 #2a2620; background: radial-gradient(circle at 50% 60%, #050608 0 45%, #1a1712 75%);
  box-shadow: 0 0 0 1px #050608, inset 0 2px 4px rgba(0,0,0,0.85); display: inline-flex; align-items: center; justify-content: center;
  cursor: default; color: inherit; font: inherit; }
.sock-well.set { border-color: var(--gem-ring, #e9e4d9); background: radial-gradient(circle at 40% 35%, #2a2620, #050608 70%);
  box-shadow: 0 0 0 1px #050608, inset 0 1px 3px rgba(0,0,0,0.8), 0 0 8px color-mix(in srgb, var(--gem-ring, #e9e4d9) 55%, transparent); }
.sock-well img { width: 22px; height: 22px; image-rendering: pixelated; pointer-events: none; }
.sock-well.press { cursor: pointer; }
.sock-well.press:hover, .sock-well.press:focus-visible { outline: 1px solid #f3cf86; outline-offset: 1px; }
.sock-well[data-asking] { border-color: #d0604f; box-shadow: 0 0 0 1px #050608, 0 0 10px rgba(208,96,79,0.8); }
.sock-well[data-open] { border-color: #f3cf86; }
.sock-choose { margin: 0 0 8px; padding: 0; list-style: none; display: flex; flex-direction: column; gap: 4px; }
.sock-choose > li { margin: 0; }
.sock-pick { width: 100%; display: flex; align-items: center; gap: 8px; padding: 3px 8px; text-align: left; cursor: pointer;
  font: inherit; font-size: 12px; color: #e9e4d9; background: rgba(5,6,8,0.55); border: 1px solid #6a6253; }
.sock-pick:hover, .sock-pick:focus-visible { border-color: var(--gem-ring, #f3cf86); }
.sock-pick .sock-gem { color: var(--gem-ring, #e9e4d9); }
.sock-none { margin: 0 0 8px; font-size: 12px; color: #a89f88; text-align: center; }
.sock-pips { position: absolute; top: 2px; left: 50%; transform: translateX(-50%); display: flex; gap: 2px; z-index: 2;
  pointer-events: none; }
.sock-pips > i { width: 5px; height: 5px; border-radius: 50%; background: #050608; box-shadow: 0 0 0 1px #8a8170; }
.sock-pips > i.set { background: var(--gem-ring, #e9e4d9); box-shadow: 0 0 0 1px #050608, 0 0 3px var(--gem-ring, #e9e4d9); }
[data-gem-grade]:not([data-rarity]) img { filter: drop-shadow(0 0 3px var(--gem-ring)) drop-shadow(1px 1px 0 #050608); }
@media (pointer: coarse) { .sock-well { width: 40px; height: 40px; } .sock-pick { min-height: 40px; } }
`;
function ensureStyle(doc) {
  if (!doc?.getElementById || doc.getElementById(SOCKET_WELLS_STYLE_ID)) return;
  const st = doc.createElement('style');
  st.id = SOCKET_WELLS_STYLE_ID;
  st.textContent = SOCKET_WELLS_CSS;
  doc.head?.appendChild(st);
}

/** A well's word: the gem and its line ("Flawless Ruby: +4 Fire damage"), a special gem and what it does, or the empty
 *  socket's. */
export function wellText(item, value) {
  if (value === SOCKET_EMPTY) return (hasOpenClothSocket(item) && socketLine(item)) || 'Empty socket';
  const special = readSetGem(value);
  if (special) return setGemText(special.gem);
  const line = gemLine(item, value);
  return line ? `${GEM_NAMES[value]}: ${affixLabel(/** @type {any} */ (line))}` : '';
}

/** The imprint gem of a piece, by its Legendary's record id, or null. @param {any} item @returns {string | null} */
const imprintIn = (item) => (imprintLine(item) ? item.imprint : null);
/** A piece's sockets that hold no imprint gem: its own, or the empty one only Rare clothing has. @param {any} item */
const socketsShown = (item) => (hasOpenClothSocket(item) ? [SOCKET_EMPTY] : socketsOf(item));

/** The well an imprint gem fills. It is never a press: the gem is set for good.
 *  @param {string} recordId @param {any} picture the gem's picture, or null */
function imprintWell(recordId, picture) {
  const well = el('span', 'sock-well set');
  well.dataset.gemGrade = IMPRINT_GRADE;
  if (picture) well.append(picture);
  const said = `${imprintGemName({ imprint: recordId })}. ${powerSentence(recordId)}`;
  well.setAttribute('title', said);
  well.setAttribute('aria-label', said);
  return well;
}

/** What the wells take: each sort of gem's picture (null while one loads), what a press does, the wells `canPress` allows,
 *  the well `asking` before it shatters and the one whose chooser is `open`.
 *  @typedef {{ picture?: ((gem: string) => any) | null, imprintPicture?: ((recordId: string) => any) | null,
 *   specialPicture?: ((gemId: string) => any) | null,
 *   onWell?: ((at: number, value: string) => void) | null, canPress?: (value: string) => boolean,
 *   asking?: number|null, open?: number|null }} WellOptions */
/** A card's wells, or null for a piece with no socket or with the tiers off: its imprint gem's first, then one a socket
 *  in its order. @param {any} item @param {WellOptions} [options] */
export function socketWells(
  item,
  {
    picture = null,
    imprintPicture = null,
    specialPicture = null,
    onWell = null,
    canPress = () => true,
    asking = null,
    open = null,
  } = {},
) {
  if (!lootRarityOn()) return null;
  const list = socketsShown(item);
  const imprint = imprintIn(item);
  const count = list.length + (imprint ? 1 : 0);
  if (!count) return null;
  ensureStyle(globalThis.document);
  const row = el('div', 'sock-wells');
  row.setAttribute('role', 'group');
  row.setAttribute('aria-label', count === 1 ? 'Socket' : `${count} sockets`);
  if (imprint) row.append(imprintWell(imprint, imprintPicture?.(imprint) ?? null));
  list.forEach((v, at) => {
    const special = readSetGem(v);
    // a special gem is set for good, as an imprint gem is: its well is never a press
    const press = onWell && !special && canPress(v) ? onWell : null;
    const w = el(
      press ? 'button' : 'span',
      `sock-well${v === SOCKET_EMPTY ? ' empty' : ' set'}${press ? ' press' : ''}`,
    );
    w.dataset.socket = String(at);
    if (v !== SOCKET_EMPTY) {
      w.dataset.gem = special ? special.gem.id : v;
      w.dataset.gemGrade = gradeOf(v);
      const pic = (special ? specialPicture?.(special.gem.id) : picture?.(v)) ?? null;
      if (pic) w.append(pic);
    }
    const said =
      asking === at && v !== SOCKET_EMPTY ? `${wellText(item, v)}. Click again to shatter it` : wellText(item, v);
    w.setAttribute('title', said);
    w.setAttribute('aria-label', said);
    if (asking === at && v !== SOCKET_EMPTY) w.dataset.asking = '';
    if (open === at && v === SOCKET_EMPTY) w.dataset.open = '';
    if (press) {
      w.setAttribute('type', 'button');
      w.onclick = (e) => {
        e?.stopPropagation?.();
        press(at, v);
      };
    }
    row.append(w);
  });
  return row;
}

/**
 * THE CHOOSER under an open empty well: a press a gem the pack holds, each with the line it would give THIS piece, or
 * the word that there is none. `choices` - `{ id, count }` the pack's loose gems; `onPick(id)` sets one.
 * @param {any} item @param {{ id: string, count: number }[]} choices @param {(id: string) => void} onPick
 */
export function socketChooser(item, choices, onPick) {
  noteFirstUse('gem-sockets'); // TUT1
  ensureStyle(globalThis.document);
  if (!choices.length)
    return el(
      'p',
      'sock-none',
      'No gem in your pack to set. Any grade of Ruby, Emerald, Sapphire, Diamond, Jade, Turquoise, Malachite or Amber will do.',
    );
  const ul = el('ul', 'sock-choose');
  for (const { id, count } of choices) {
    const li = el('li');
    const b = el('button', 'sock-pick');
    b.setAttribute('type', 'button');
    b.dataset.gem = id;
    b.dataset.gemGrade = /** @type {string} */ (gemGrade(id));
    const line = gemLine(item, id);
    b.append(
      el('span', 'sock-gem', `${GEM_NAMES[id]}${count > 1 ? ` (${count})` : ''}`),
      el('span', null, line ? affixLabel(/** @type {any} */ (line)) : ''),
    );
    b.setAttribute('aria-label', `Set the ${GEM_NAMES[id]}: ${line ? affixLabel(/** @type {any} */ (line)) : ''}`);
    b.onclick = (e) => {
      e?.stopPropagation?.();
      onPick(id);
    };
    li.append(b);
    ul.append(li);
  }
  return ul;
}

/** The grade a loose gem's own tile wears, or null for no gem. @param {any} item @returns {string | null} */
function looseGemGrade(item) {
  const special = specialGemOf(item);
  if (special) return specialGemGrade(special);
  if (isImprintGem(item)) return IMPRINT_GRADE;
  const ordinary = gemKindOf(item);
  return ordinary ? /** @type {string} */ (gemGrade(ordinary)) : null;
}

/** THE TILE'S MARKS: a socketed piece's pips (one a socket, filled where a gem is set) in the frame's top edge, and a
 *  gem's own grade, a special gem's rarity, or an imprint gem's orange (its ring - the sheet's). Every frame is a fresh
 *  node per render, so nothing is taken off. Answers the node. */
export function markSocketFrame(node, item) {
  if (!node || !lootRarityOn()) return node;
  const ownGrade = looseGemGrade(item);
  if (ownGrade) {
    node.dataset.gemGrade = ownGrade;
    ensureStyle(globalThis.document);
    return node;
  }
  const grades = [
    ...(imprintIn(item) ? [IMPRINT_GRADE] : []),
    ...socketsShown(item).map((v) => (v === SOCKET_EMPTY ? null : gradeOf(v))),
  ];
  if (!grades.length) return node;
  ensureStyle(globalThis.document);
  node.dataset.sockets = String(grades.length);
  const pips = el('span', 'sock-pips');
  pips.setAttribute('aria-hidden', 'true');
  for (const grade of grades) {
    const i = el('i', grade ? 'set' : null);
    if (grade) i.dataset.gemGrade = grade;
    pips.append(i);
  }
  node.append(pips);
  return node;
}
