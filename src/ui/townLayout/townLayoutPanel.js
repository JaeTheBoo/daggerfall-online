// The town layout editor's panel (scenes/townLayoutEditor.js): the town picked, named, typed and styled, or a new one
// founded; the tools and the palette of buildings the town's style may stand; the square and the switches; what the laws
// made of the layout, the services the town owes and the problems the validator finds; the buildings picked; and the
// layout saved as a file of its own, as a World Editor package of its region, or taken in. Built once over the world,
// refreshed when the editor changes. Its words are a designer's, in English, as the World Editor's are.
import { PREFABS, STYLES, SETTLEMENT_KINDS } from '../../world/gen2/settle/settlementGen.js';
import { BUILDING_ROLES } from '../../world/gen2/settle/buildingRecord.js';
import { exportPackage, importPackage } from '../../world/gen2/edit/contentPackage.js';
import { docTowns } from '../../world/gen2/edit/editLayers.js';

export const TOWN_LAYOUT_STYLE_ID = 'tle-style';
const CSS = `
.tle-side { position: fixed; top: 8px; bottom: 44px; width: 250px; overflow: auto; z-index: 30; padding: 8px; background: rgba(16, 18, 22, 0.88);
  color: #e9e4d9; font: 12px system-ui, sans-serif; border: 1px solid #2b323b; border-radius: 6px; box-sizing: border-box; }
.tle-left { left: 8px; } .tle-right { right: 8px; width: 290px; }
.tle-side h2 { font-size: 11px; margin: 12px 0 4px; color: #c08a3e; text-transform: uppercase; letter-spacing: 0.06em; }
.tle-side label { display: grid; grid-template-columns: 64px 1fr; gap: 6px; align-items: center; margin: 3px 0; }
.tle-side label.tle-check { display: flex; gap: 6px; }
.tle-side button, .tle-side select, .tle-side input { background: #1b2026; color: #e9e4d9; border: 1px solid #2b323b; padding: 3px 6px; font: inherit; border-radius: 3px; }
.tle-side button:hover { border-color: #4a5560; } .tle-side button.on { border-color: #c08a3e; background: #2a2418; }
.tle-side button:disabled { opacity: 0.4; }
.tle-row { display: flex; gap: 4px; flex-wrap: wrap; margin: 4px 0; }
.tle-grid { display: grid; grid-template-columns: repeat(3, 1fr); gap: 4px; }
.tle-grid button { padding: 5px 2px; text-align: center; line-height: 1.2; } .tle-grid small { display: block; color: #9aa3ad; font-size: 10px; }
.tle-role { grid-column: 1 / 4; color: #9aa3ad; font-size: 10px; text-transform: uppercase; margin-top: 4px; }
.tle-tally { display: grid; grid-template-columns: 1fr auto 1fr auto; gap: 2px 8px; color: #9aa3ad; } .tle-tally b { color: #e9e4d9; text-align: right; }
.tle-have { color: #4fb36b; margin-right: 8px; } .tle-need { color: #d9534f; margin-right: 8px; }
.tle-problems { margin: 0; padding-left: 16px; color: #e6b8b6; } .tle-problems li { cursor: pointer; margin: 2px 0; } .tle-problems li.tle-ok { color: #4fb36b; list-style: none; margin-left: -16px; }
.tle-none { opacity: 0.45; pointer-events: none; }
.tle-bake { font: 11px ui-monospace, monospace; background: #0b0d0f; padding: 6px; word-break: break-all; }
.tle-bar { position: fixed; left: 270px; right: 310px; bottom: 8px; z-index: 30; display: flex; gap: 14px; align-items: center; padding: 6px 10px;
  background: rgba(16, 18, 22, 0.88); color: #c9c3b6; font: 12px system-ui, sans-serif; border: 1px solid #2b323b; border-radius: 6px; }
.tle-bar .tle-why { color: #ff8a80; } .tle-bar .tle-busy { color: #c08a3e; }
.tle-keys { color: #9aa3ad; line-height: 1.8; } .tle-keys kbd { border: 1px solid #3a424c; border-bottom-width: 2px; padding: 0 4px; border-radius: 3px; font: 11px ui-monospace, monospace; }
`;

/** The ghost's codes (layoutModel.js ghostProblems), as a designer reads them. */
const GHOST_WORDS = Object.freeze({
  outside: () => "Past the town's pixel",
  water: () => 'On the water',
  steep: () => 'Too steep for a terrace',
  overlap: () => 'On another building',
  way: () => 'On a way',
  street: () => 'Its door is too far from a way',
  prefab: () => 'No such building',
});
/** The editor's notes (townLayoutEditor.js `say`). */
const NOTES = Object.freeze({
  opened: (/** @type {any} */ args) => `${args.name}: opened as you last laid it out.`,
  ready: (/** @type {any} */ args) => `${args.name}: as its bake stands it.`,
  pickTown: () => "Click the ground where the new town's square stands.",
  held: (/** @type {any} */ args) => `${args.name} holds this pixel.`,
  outsideRegions: () => 'A new town stands inside a World 2.0 region.',
  notInstalled: () => "This town's region is not in the world.",
  noTown: () => 'No World 2.0 town is in the world. Open the game with ?wg2= and a region.',
  refused: () => 'That file holds no layout these regions can take.',
});
const TOOL_HINTS = Object.freeze({
  select: () => 'Drag a building to move it. Drag the ground to select many.',
  place: () => 'Click to place. Q and E turn it. Esc stops.',
  road: () => 'Click to add points. Click twice to end.',
  street: () => 'Click to add points. Click twice to end.',
  lane: () => 'Click to add points. Click twice to end.',
  field: () => 'Drag out the field.',
  dock: () => 'Click the shore where the dock starts.',
  erase: () => 'Click what to take away.',
});

/**
 * @param {{ editor: any, onExit: (how: string) => void, doc?: Document }} deps `onExit` leaves the editor: 'back' to the
 *   body, 'here' onto the ground under the camera
 */
export function createTownLayoutPanel({ editor, onExit, doc = globalThis.document }) {
  if (!doc.getElementById(TOWN_LAYOUT_STYLE_ID)) { const sheet = doc.createElement('style'); sheet.id = TOWN_LAYOUT_STYLE_ID; sheet.textContent = CSS; (doc.head ?? doc.body).append(sheet); }
  const make = (/** @type {string} */ tag, /** @type {string} */ cls = '', /** @type {string} */ text = '') => { const node = doc.createElement(tag); if (cls) node.className = cls; if (text) node.textContent = text; return node; };
  const heading = (/** @type {string} */ text) => make('h2', '', text);
  const button = (/** @type {string} */ text, /** @type {() => void} */ act, /** @type {string} */ title = '') => { const node = /** @type {HTMLButtonElement} */ (make('button', '', text)); if (title) node.title = title; node.onclick = act; return node; };
  const labelled = (/** @type {string} */ text, /** @type {HTMLElement} */ control, check = false) => { const node = make('label', check ? 'tle-check' : ''); if (check) node.append(control, doc.createTextNode(text)); else node.append(doc.createTextNode(text), control); return node; };
  const select = (/** @type {[string, string][]} */ options) => { const node = /** @type {HTMLSelectElement} */ (make('select')); for (const [value, text] of options) node.append(new globalThis.Option(text, value)); return node; };
  const checkbox = () => { const node = /** @type {HTMLInputElement} */ (make('input')); node.type = 'checkbox'; return node; };
  const tally = (/** @type {[string, string][]} */ rows) => { const node = make('div', 'tle-tally'), cells = {}; for (const [key, text] of rows) { const value = make('b', '', '0'); cells[key] = value; node.append(make('span', '', text), value); } return { node, cells }; };

  // ── the left: the town, the tools, the palette, the square, the keys
  const left = make('div', 'tle-side tle-left'), right = make('div', 'tle-side tle-right'), bar = make('div', 'tle-bar');
  const townPick = select([]), name = /** @type {HTMLInputElement} */ (make('input')), type = select(SETTLEMENT_KINDS.map((kind) => [kind.key, kind.name])), style = select(STYLES.map((one) => [one.key, one.name]));
  townPick.onchange = () => editor.open(townPick.value);
  name.onchange = () => editor.respec({ name: name.value });
  type.onchange = () => editor.respec({ type: type.value });
  style.onchange = () => editor.respec({ style: style.value });
  const tools = make('div', 'tle-grid'), toolButtons = new Map();
  for (const [tool, key, text] of /** @type {[string, string, string][]} */ ([
    ['select', 'V', 'Select'], ['road', 'R', 'Road'], ['street', 'T', 'Street'],
    ['lane', 'L', 'Lane'], ['field', 'F', 'Field'], ['dock', 'K', 'Dock'], ['erase', 'X', 'Erase'],
  ])) {
    const node = button(text, () => editor.setTool(tool));
    node.append(make('small', '', key));
    toolButtons.set(tool, node); tools.append(node);
  }
  const palette = make('div', 'tle-grid');
  let paletteStyle = '';
  const drawPalette = (/** @type {string} */ styleKey) => {
    paletteStyle = styleKey;
    const mine = PREFABS.filter((prefab) => prefab.styles.includes('*') || prefab.styles.includes(styleKey)), out = [];
    for (const role of Object.keys(BUILDING_ROLES)) {
      const ones = mine.filter((prefab) => prefab.role === role);
      if (!ones.length) continue;
      out.push(make('div', 'tle-role', role));
      for (const prefab of ones) {
        const node = button(prefab.id, () => editor.pick(prefab.id));
        node.dataset.prefab = prefab.id;
        node.append(make('small', '', `${prefab.footprint[0]}×${prefab.footprint[1]} · ${prefab.storeys}`));
        out.push(node);
      }
    }
    palette.replaceChildren(...out);
    selPrefab.replaceChildren(...mine.map((prefab) => new globalThis.Option(prefab.id, prefab.id)));
  };
  const plaza = /** @type {HTMLInputElement} */ (make('input'));
  plaza.type = 'range'; plaza.min = '0'; plaza.max = '30'; plaza.step = '1';
  plaza.onchange = () => editor.setPlaza(Number(plaza.value));
  const walls = checkbox(), stalls = checkbox(), well = checkbox();
  walls.onchange = () => editor.setSwitch('walls', walls.checked);
  stalls.onchange = () => editor.setSwitch('stalls', stalls.checked);
  well.onchange = () => editor.setSwitch('well', well.checked);
  const keys = make('div', 'tle-keys');
  keys.innerHTML = [
    '<kbd>W</kbd><kbd>A</kbd><kbd>S</kbd><kbd>D</kbd> or the screen edge pans, the wheel zooms',
    'Middle-drag or <kbd>Z</kbd> <kbd>C</kbd> turns the camera, right-drag pans',
    '<kbd>Q</kbd> <kbd>E</kbd> turn a building, <kbd>Shift</kbd> a quarter turn',
    'Arrows move it half a metre, <kbd>Shift</kbd> two',
    '<kbd>Del</kbd> takes away, <kbd>Ctrl</kbd>+<kbd>D</kbd> copies, <kbd>Ctrl</kbd>+<kbd>A</kbd> picks all',
    '<kbd>Ctrl</kbd>+<kbd>Z</kbd> undo, <kbd>Ctrl</kbd>+<kbd>Y</kbd> redo, <kbd>Home</kbd> frames the town',
    '<kbd>O</kbd> hides the outlines, <kbd>Alt</kbd>+click places a red ghost anyway',
  ].join('<br>');
  const undoButton = button('Undo', () => editor.undo()), redoButton = button('Redo', () => editor.redo());
  const townRow = make('div', 'tle-row'), saveRow = make('div', 'tle-row'), exitRow = make('div', 'tle-row');
  left.append(
    heading('Town'), labelled('Town', townPick), labelled('Name', name), labelled('Type', type), labelled('Style', style),
    townRow, heading('Build'), tools, heading('Buildings'), palette,
    heading('Square and walls'), labelled('Square', plaza),
    labelled('Walls round the town, gates on its roads', walls, true), labelled('Market stalls on the square', stalls, true), labelled('A well on the square', well, true),
    heading('Keys'), keys,
  );
  townRow.append(
    button('From generator', () => editor.fromGenerator(), 'The town as the generator lays it'),
    button('Clear', () => editor.clear(), 'Keep the square, take everything else away'),
    button('New town', () => editor.beginNewTown({ name: name.value, type: type.value, style: style.value }), 'Then click the ground where its square stands'),
    undoButton, redoButton,
  );

  // ── the right: what the laws make, the services, the problems, the picked, saving
  const counts = tally([
    ['buildings', 'Buildings'], ['dropped', 'Left out'], ['stairs', 'Stairs'], ['pads', 'Terraces'],
    ['yards', 'Yards'], ['paths', 'Paths'], ['walls', 'Wall runs'], ['gates', 'Gates'],
    ['fields', 'Fields'], ['docks', 'Docks'], ['ms', 'Layout time (ms)'],
  ]);
  const services = make('div'), problems = make('ul', 'tle-problems'), picked = make('div', 'tle-none'), pickedCount = tally([['n', 'Picked']]);
  const selRole = select(Object.keys(BUILDING_ROLES).map((role) => [role, role])), selPrefab = select([]), selYard = checkbox();
  selRole.onchange = () => editor.changePicked({ role: selRole.value });
  selPrefab.onchange = () => editor.changePicked({ prefab: selPrefab.value });
  selYard.onchange = () => editor.changePicked({ yard: selYard.checked ? undefined : false });
  picked.append(pickedCount.node, labelled('Role', selRole), labelled('Building', selPrefab), labelled('A yard walled round it', selYard, true));
  const bake = make('div', 'tle-bake'), open = /** @type {HTMLInputElement} */ (make('input'));
  open.type = 'file'; open.accept = '.json';
  open.onchange = async () => {
    const file = open.files?.[0];
    if (!file) return;
    open.value = '';
    let got = null;
    try { got = JSON.parse(await file.text()); } catch { got = null; }
    const base = got?.doc?.region ? editor.basePrint(got.doc.region) ?? '' : '';
    const specs = got?.format ? docTowns(importPackage(got, base).doc ?? { layers: [] }).specs.map((spec) => ({ ...spec, region: spec.region ?? got.doc?.region })) : got?.spec ? [{ ...got.spec, region: got.spec.region ?? got.region }] : [];
    editor.takeIn(specs);
  };
  const download = (/** @type {string} */ file, /** @type {any} */ value) => {
    const link = /** @type {HTMLAnchorElement} */ (make('a'));
    link.href = URL.createObjectURL(new Blob([JSON.stringify(value, null, 1)], { type: 'application/json' }));
    link.download = file; link.click();
    globalThis.setTimeout(() => URL.revokeObjectURL(link.href), 2000);
  };
  const packageName = (/** @type {any} */ spec) => `${spec.region}-layouts.json`;
  right.append(
    heading('What the laws make'), counts.node, heading('Services'), services,
    heading('Problems'), problems, heading('Picked'), picked,
    heading('Save'),
    saveRow, labelled('Open', open), make('p', '', 'Bake it into its region:'), bake,
    exitRow,
  );
  saveRow.append(
    button('Layout file', () => { const snap = editor.snapshot(); if (snap.spec) download(`${snap.spec.id}-layout.json`, editor.layoutFile()); }),
    button('World Editor package', () => { const snap = editor.snapshot(); if (snap.spec) download(packageName(snap.spec), exportPackage(editor.regionDocument())); }),
  );
  exitRow.append(
    button('Back to where you were', () => onExit('back'), 'Leave the editor and return the player to where they stood'),
    button('Walk in here', () => onExit('here'), 'Leave the editor on the ground under the camera'),
  );
  const hint = make('span'), why = make('span', 'tle-why'), busy = make('span', 'tle-busy'), note = make('span');
  bar.append(hint, why, busy, note);
  const root = make('div');
  root.append(left, right, bar);
  root.style.display = 'none';

  function refresh() {
    const snap = editor.snapshot();
    if (!snap.spec) return;
    townPick.replaceChildren(...snap.towns.map((spec) => new globalThis.Option(spec.name, spec.id)));
    townPick.value = snap.spec.id;
    if (doc.activeElement !== name) name.value = snap.spec.name;
    type.value = snap.spec.type; style.value = snap.spec.style;
    if (paletteStyle !== snap.spec.style) drawPalette(snap.spec.style);
    for (const [tool, node] of toolButtons) node.classList.toggle('on', snap.tool === tool);
    for (const node of palette.querySelectorAll('button')) node.classList.toggle('on', /** @type {HTMLElement} */ (node).dataset.prefab === snap.place);
    plaza.value = String(snap.layout.plaza.r); walls.checked = !!snap.layout.walls; stalls.checked = !!snap.layout.stalls; well.checked = snap.layout.well !== false;
    undoButton.disabled = !snap.canUndo; redoButton.disabled = !snap.canRedo;
    for (const [key, cell] of Object.entries(counts.cells)) cell.textContent = String(snap.counts[key] ?? 0);
    services.replaceChildren(...snap.services.map((/** @type {any} */ one) => make('span', one.have ? 'tle-have' : 'tle-need', `${one.have ? '✓' : '✗'} ${one.service}`)));
    const items = [];
    const item = (/** @type {string} */ line, /** @type {string|null} */ key, ok = false) => { const node = make('li', ok ? 'tle-ok' : '', line); if (key) node.onclick = () => editor.focusOn(key); items.push(node); };
    for (const one of snap.dropped) item([`${one.prefab}: ${'the ground could not stand it'}`, ...one.why.map((/** @type {string} */ code) => GHOST_WORDS[code]?.() ?? code)].join(' · '), one.key);
    for (const one of snap.problems) item(one.line, one.key);
    if (!items.length) item('Sound: every law holds', null, true);
    problems.replaceChildren(...items);
    picked.classList.toggle('tle-none', !snap.picked.length);
    pickedCount.cells.n.textContent = String(snap.picked.length);
    if (snap.picked.length) { selRole.value = snap.picked[0].role; selPrefab.value = snap.picked[0].prefab; selYard.checked = snap.picked[0].yard !== false; }
    bake.textContent = `node tools/wg2Bake.mjs ${snap.spec.region} --doc ${packageName(snap.spec)}`;
    hint.textContent = snap.newTown ? NOTES.pickTown() : (TOOL_HINTS[snap.tool] ?? TOOL_HINTS.select)();
    why.textContent = snap.ghostWhy.map((/** @type {string} */ code) => GHOST_WORDS[code]?.() ?? code).join(' · '); why.dataset.codes = snap.ghostWhy.join(',');
    busy.textContent = snap.pending ? 'Laying the town…' : '';
    note.textContent = snap.note ? (NOTES[snap.note.key]?.(snap.note.args) ?? '') : '';
  }

  return {
    root,
    refresh,
    acts: null,
    /** Whether a target is the panel's own (its keys and presses are its own). @param {any} target */
    owns: (target) => !!target && root.contains(target),
    /** The ghost's problems as the pointer moves, the bar's alone. @param {string[]} codes */
    hover(codes) { why.textContent = codes.map((code) => GHOST_WORDS[code]?.() ?? code).join(' · '); why.dataset.codes = codes.join(','); },
    /** Shown while the editor is open. @param {boolean} on */
    setOn(on) { root.style.display = on ? '' : 'none'; if (on) refresh(); },
  };
}
