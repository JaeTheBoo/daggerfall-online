// The spell maker window's rules (crates/dfo-scenerules ui/top/spell_maker_window): the real SpellMakerWindow driven
// through scripted presses, its slots, allowed buttons, selection, icon, held slot and box read back after each.
import { SpellMakerWindow } from '../../../src/ui/spell/spellMakerWindow.js';
import { SPELL_MAKER_EFFECTS } from '../../../src/systems/spell/spellEffects.js';
import { MB_BUTTONS } from '../../../src/ui/messageBox.js';
import { sceneCases } from './cases.mjs';

const c = sceneCases();
const fx = (k) => SPELL_MAKER_EFFECTS.find((e) => e.key === k);
const book = { group: 'MiscItems', templateIndex: 132 };
const runs = [
  { items: [book], gold: 100000, ops: [['buy'], ['add', '23,0'], ['close'], ['target', 0], ['target', 2], ['element', 0], ['element', 4], ['buy'], ['name', 'Shade '], ['buy']] },
  { items: [], gold: 0, ops: [['add', '3,0'], ['close'], ['add', '5,255'], ['close'], ['add', '9,1'], ['close'], ['addEffect'], ['add', '7,5'], ['element', 1], ['target', 4], ['editOrDelete', 1], ['delete'], ['editOrDelete', 1], ['editOrDelete', 0], ['cancel'], ['buy']] },
  { items: [book], gold: 1, ops: [['add', '40,255'], ['close'], ['add', '10,1'], ['close'], ['target', 1], ['target', 3], ['element', 2], ['icon', -1], ['icon', -1], ['icon', 1], ['icon', 1], ['name', 'x'], ['buy'], ['editOrDelete', 0], ['delete'], ['editOrDelete', 1], ['delete'], ['target', 3]] },
  { items: [book], gold: 5, ops: [['icon', 70], ['icon', 1], ['add', '11,9'], ['close'], ['add', '46,255'], ['close'], ['add', '33,0'], ['close'], ['addEffect'], ['editOrDelete', 2], ['delete'], ['addEffect'], ['buy']] },
];
for (const run of runs) {
  const entity = { items: run.items, gold: run.gold, goldPieces: run.gold, maxMagicka: 50, skills: {}, level: 5 };
  const w = new SpellMakerWindow({ entity, rows: (id) => [{ text: `T${id}`, center: true }] });
  const states = [];
  for (const op of run.ops) {
    if (op[0] !== 'delete' && op[0] !== 'cancel') w.box = null;
    if (op[0] === 'add') w._addAndEditSlot(fx(op[1]));
    if (op[0] === 'close') w.editor?.deps.onClose();
    if (op[0] === 'addEffect') { w._addEffect(); w.picker = null; }
    if (op[0] === 'target') w._setTarget(op[1]);
    if (op[0] === 'element') w._setElement(op[1]);
    if (op[0] === 'icon') { if (op[1] === 70) w.icon = 68; else w._stepIcon(op[1]); }
    if (op[0] === 'name') w.name = op[1];
    if (op[0] === 'editOrDelete') w._editOrDeleteSlot(op[1]);
    if (op[0] === 'delete') w._dismissBox(MB_BUTTONS.Delete);
    if (op[0] === 'cancel') w._dismissBox(null);
    if (op[0] === 'buy') { w._making = true; w._buy(); w._making = false; }
    states.push({
      slots: w.slots.map((s) => (s ? s.key : null)),
      targets: w.allowedTargets,
      elements: w.allowedElements,
      range: w.rangeType,
      element: w.element,
      icon: w.icon,
      held: w.editOrDeleteSlot,
      box: w.box ? w.box.rows.map((r) => r.text) : null,
      zero: w.usedSlots().length === 0 ? [w.totalGoldCost, w.totalSpellPointCost] : null,
    });
  }
  c.add('run', [run.ops, run.items.length > 0, run.gold, SPELL_MAKER_EFFECTS.filter((e) => run.ops.some((o) => o[1] === e.key)).map((e) => [e.key, e.type, e.subType])], states);
}
console.log(`scenerules ui_spellmaker: ${c.write('ui_spellmaker.json')} cases`);
