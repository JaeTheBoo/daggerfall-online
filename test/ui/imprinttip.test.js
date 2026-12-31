// The box that says what an imprint gem does (ui/imprintTip.js), on the Reforge's Imprint page.
import { byClass, Node_ } from '../chargenDom.mjs'; // the suite's minimal DOM (its side effect: the globals)
import { test, beforeEach, afterEach } from 'node:test';
import assert from 'node:assert/strict';
import { imprintTip } from '../../src/ui/imprintTip.js';
import { mountReforgeWindow, reforgeSkinCss } from '../../src/ui/reforgeWindow.js';
import { bindHudTips, hideHudTip } from '../../src/ui/hud/hudTip.js';
import { HUD_TIP_CSS, PLUS_CSS } from '../../src/ui/enhanced/enhancedPlusStyle.js';
import { destroyEnhancedHud, drawEnhancedHud, hideEnhancedHud } from '../../src/ui/enhanced/enhancedHud.js';
import { allLegendaries, legendaryById, powerOf, SURVIVAL_OFF_NOTE } from '../../src/systems/loot/lootRarity.js';
import { setPref, _resetForTests } from '../../src/systems/uiPrefs.js';
import { SURVIVAL_PREF } from '../../src/systems/survival/switch.js';
import { imprintGem } from '../imprintPieces.mjs';

const PRESS = { stopPropagation() {}, preventDefault() {} };
const LIST_HEIGHT = 400;
const ROW_HEIGHT = 50;
const HELD = ['wyrmbane', 'nightwhisper', 'graveward'];

/** The boxes on the page: none, or one. */
const tips = () => byClass(document.body, 'hud-tip');
const tipWords = () => tips().map((tip) => tip.children[0].children.map((line) => line.textContent));

// What a browser gives every element and the suite's page does not: `closest`, and a row's place in its scrolled list.
const { prototype } = Node_;
const rectBefore = prototype.getBoundingClientRect;
beforeEach(() => {
  prototype.closest = function closest(selector) {
    for (let node = this; node; node = node.parentNode)
      if (node.className?.split(/\s+/).includes(selector.slice(1))) return node;
    return null;
  };
  prototype.getBoundingClientRect = function getBoundingClientRect() {
    const list = this.parentNode?.className === 'broker-offers' ? this.parentNode : null;
    const top = list ? list.children.indexOf(this) * ROW_HEIGHT - list.scrollTop : 0;
    const height = list ? ROW_HEIGHT : LIST_HEIGHT;
    return { left: 0, top, width: 100, height, right: 100, bottom: top + height };
  };
});
afterEach(() => {
  hideHudTip();
  delete prototype.closest;
  prototype.getBoundingClientRect = rectBefore;
  _resetForTests();
});

/** Mounts the Reforge on its Imprint page for a character who holds a gem of each of `powers`. */
const mountImprints = (powers = HELD) => {
  setPref('lootRarity', true);
  const host = document.createElement('div');
  document.body.append(host);
  const payer = { items: powers.map((id, n) => imprintGem(id, `gem ${n}`)) };
  const view = mountReforgeWindow(host, {
    page: 'imprint',
    items: () => payer.items,
    payer: () => payer,
    gold: () => 0,
    reforge: () => ({ ok: false }),
    salvage: () => ({ ok: false }),
    picture: () => null,
  });
  return {
    payer,
    view,
    list: byClass(host, 'broker-offers')[0],
    rowOf: (recordId) => byClass(host, 'imprint-held').find((row) => row.dataset.record === recordId),
    goTo: (page) =>
      byClass(host, 'reforge-tab')
        .find((tab) => tab.dataset.page === page)
        .onclick(PRESS),
    close() {
      view.unmount();
      host.remove();
    },
  };
};

test('every Legendary whose power can be imprinted has a box: the power, the Legendary it came from, and the whole of what it does as one sentence (mutants: the brief said in its place)', () => {
  const records = allLegendaries().filter((record) => powerOf(record.id));
  assert.ok(records.length > 30, `${records.length} records`);
  for (const record of records) {
    const tip = imprintTip(record.id);
    assert.equal(tip.title, powerOf(record.id).name);
    assert.equal(tip.meta, record.name);
    assert.equal(tip.lines.length, 1);
    assert.ok(tip.lines[0].startsWith(powerOf(record.id).text), record.id);
    assert.match(tip.lines[0], /[^.]\.$/, `${record.id} ends in one full stop`);
  }
  assert.equal(imprintTip('no-such-record'), null);
  assert.equal(imprintTip(undefined), null);
});

test('a power of the survival mode says when the mode is off, as its line on a piece does (mutants: the note dropped)', () => {
  const record = allLegendaries().find(({ id }) => powerOf(id)?.survival);
  assert.equal(imprintTip(record.id).lines[0], `${powerOf(record.id).text}.`, 'the mode is on by default');
  setPref(SURVIVAL_PREF, false);
  assert.equal(imprintTip(record.id).lines[0], `${powerOf(record.id).text}${SURVIVAL_OFF_NOTE}.`);
});

test('the pointer over a held gem opens its box, over another that one\'s, and off the row closes it (mutants: the rows unbound)', () => {
  const { list, rowOf, close } = mountImprints();
  try {
    assert.deepEqual(tips(), [], 'nothing until a row is pointed at');
    const words = byClass(rowOf('graveward'), 'broker-name')[0];
    list.dispatch('mouseover', { target: words });
    assert.deepEqual(tipWords(), [
      [powerOf('graveward').name, legendaryById('graveward').name, `${powerOf('graveward').text}.`],
    ]);
    list.dispatch('mouseover', { target: rowOf('nightwhisper') });
    assert.equal(tipWords()[0][0], powerOf('nightwhisper').name);
    assert.equal(tips().length, 1, 'one box at a time');
    list.dispatch('mouseover', { target: list.children[0] });
    assert.deepEqual(tips(), [], 'the heading over the rows is no gem');
    list.dispatch('mouseover', { target: rowOf('wyrmbane') });
    list.dispatch('mouseout', { target: rowOf('wyrmbane'), relatedTarget: document.body });
    assert.deepEqual(tips(), [], 'out of the list');
  } finally {
    close();
  }
});

test('of two gems of one power, the box stands over the one pointed at', () => {
  const { list, close } = mountImprints(['wyrmbane', 'wyrmbane']);
  try {
    const [first, second] = byClass(list, 'imprint-held');
    list.dispatch('mouseover', { target: first });
    const topOfFirst = tips()[0].style.top;
    list.dispatch('mouseover', { target: second });
    assert.equal(tips().length, 1);
    assert.notEqual(tips()[0].style.top, topOfFirst);
  } finally {
    close();
  }
});

test('the keys and a tap reach a held gem: it takes the focus, the focus opens its box, and a screen reader hears the words in the row (mutants: the focus unheard; the row out of reach)', () => {
  const { list, rowOf, close } = mountImprints();
  try {
    const row = rowOf('wyrmbane');
    assert.equal(row.getAttribute('tabindex'), '0');
    assert.ok(row.getAttribute('aria-label').endsWith(`${powerOf('wyrmbane').text}.`));
    assert.ok(row.getAttribute('aria-label').startsWith(powerOf('wyrmbane').name));
    list.dispatch('focusin', { target: row });
    assert.equal(tipWords()[0][0], powerOf('wyrmbane').name);
    list.dispatch('focusout', { target: row, relatedTarget: null });
    assert.deepEqual(tips(), []);
  } finally {
    close();
  }
});

test('an open box follows its row through a redraw and a scroll, and closes with the row: out of sight, spent, another page, the window shut (mutants: the box left standing)', () => {
  const { payer, view, list, rowOf, goTo, close } = mountImprints();
  const openOver = (recordId) => {
    list.dispatch('mouseover', { target: rowOf(recordId) });
    assert.equal(tips().length, 1, `${recordId}'s box is open`);
  };
  try {
    openOver('graveward');
    const topBefore = tips()[0].style.top;
    view.repaint();
    assert.equal(tipWords()[0][0], powerOf('graveward').name, 'the same box over the new row');
    list.scrollTop = ROW_HEIGHT;
    list.dispatch('scroll', {});
    assert.equal(tipWords()[0][0], powerOf('graveward').name);
    assert.notEqual(tips()[0].style.top, topBefore, 'it moved with its row');
    list.scrollTop = ROW_HEIGHT * 10;
    list.dispatch('scroll', {});
    assert.deepEqual(tips(), [], 'scrolled out of the list');
    list.scrollTop = 0;

    openOver('nightwhisper');
    payer.items = payer.items.filter((gem) => gem.imprint !== 'nightwhisper');
    view.repaint();
    assert.deepEqual(tips(), [], 'the gem was set');

    openOver('graveward');
    goTo('codex');
    assert.deepEqual(tips(), [], 'another page');
    goTo('imprint');
    openOver('graveward');
  } finally {
    close();
  }
  assert.deepEqual(tips(), [], 'the window is shut');
  list.dispatch('mouseover', { target: list.children[1] });
  assert.deepEqual(tips(), [], 'and its list is let go');
});

test('a box another part of the page opened is not the imprints\' to move or close (mutants: the key unread)', () => {
  const { view, close } = mountImprints();
  const badge = document.createElement('div');
  document.body.append(badge);
  const unbind = bindHudTips(badge, () => ({ node: badge, tip: { title: 'Hunger' }, key: 'stat:hunger' }));
  try {
    badge.dispatch('mouseover', {});
    const [before] = tips();
    view.repaint();
    assert.equal(tips()[0], before);
  } finally {
    unbind();
    badge.remove();
    close();
  }
});

test('the HUD an open window hides closes its own card every frame, and leaves the imprint\'s box up (mutants: every card closed; the HUD\'s own left up)', () => {
  const character = { health: 1, maxHealth: 1, magicka: 0, maxMagicka: 1, fatigue: 1, items: [], equip: { slots: {} } };
  drawEnhancedHud(character, 0, 0, { weapon: null, weaponSheathed: true });
  const [hud] = byClass(document.body, 'hud');
  const need = document.createElement('div');
  hud.append(need);
  const unbind = bindHudTips(need, () => ({ node: need, tip: { title: 'Hunger' }, key: 'stat:hunger' }));
  const { list, rowOf, close } = mountImprints();
  try {
    need.dispatch('mouseover', {});
    assert.equal(tips().length, 1, 'the need\'s card is up');
    hideEnhancedHud();
    assert.deepEqual(tips(), [], 'and goes with the HUD');
    list.dispatch('mouseover', { target: rowOf('graveward') });
    hideEnhancedHud();
    hideEnhancedHud();
    assert.equal(tipWords()[0]?.[0], powerOf('graveward').name, 'the window\'s card stays, frame after frame');
  } finally {
    close();
    unbind();
    destroyEnhancedHud();
  }
});

test('the classic skin dresses the box: the Reforge lays the hover card\'s rules and its frame there, and the Plus sheet carries the same rules once', () => {
  const classic = reforgeSkinCss();
  assert.ok(classic.includes(HUD_TIP_CSS));
  assert.match(classic, /\.inv-tip > \.card \{\s*border-color:/, 'the frame\'s edge');
  assert.doesNotMatch(classic, /\.pbind|\.dfsocial/, 'no other surface\'s frame');
  assert.equal(PLUS_CSS.split(HUD_TIP_CSS).length - 1, 1);
});
