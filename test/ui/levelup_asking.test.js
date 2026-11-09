// The level-up screens while the realm answers (systems/realmActs.js doAct), against the judge-backed home of
// test/levelupHome.mjs. Each skin says it is asking and holds its presses; Escape and Tab leave, with the level still
// owed after a refusal; an answer that comes after the window is gone still lands, is said on the HUD's line, and
// works out the level's latch; a refusal box never covers a window opened while the realm answered. The enhanced
// window is mounted on a fake DOM (test/chargenDom.mjs) and pressed as a player presses it.
import { keydown } from '../chargenDom.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { boot, AWAY, STATS } from '../levelupHome.mjs';
import { setActHome, actAskingText } from '../../src/systems/realmActs.js';
import { registerPresenter, _resetNotifyForTests } from '../../src/systems/notify.js';
import { LevelUpScreen, CharSheet, CHARSHEET_RECTS } from '../../src/ui/charsheet.js';
import { mountEnhancedLevelUp } from '../../src/ui/enhanced/enhancedLevelUp.js';
import { closeTopOverlay, clearOverlays } from '../../src/ui/enhanced/enhancedOverlays.js';

const flush = async (n = 8) => { for (let i = 0; i < n; i++) await new Promise((r) => setImmediate(r)); };
const LEVEL_2 = 'You are now level 2.';

/** The HUD's line as a host takes it: what it was told. */
function hud() {
  _resetNotifyForTests();
  /** @type {string[]} */
  const said = [];
  registerPresenter({ hudText: (/** @type {string} */ line) => { said.push(line); return true; } });
  return said;
}

/** The enhanced window over a fresh screen for `page`, closed by its exit as the hosts close it (the view destroyed). */
function mount(page) {
  const screen = new LevelUpScreen(page, undefined, { fanfare: false });
  const host = document.createElement('div');
  document.body.append(host);
  const w = { screen, exits: 0, /** @type {any} */ view: null };
  w.view = mountEnhancedLevelUp(host, { screen, entity: page, onExit: () => { w.exits++; w.view.destroy(); } });
  const root = host.children[0];
  const [minus, plus] = root.querySelectorAll('.lv-press');
  return { ...w, get exits() { return w.exits; }, ok: root.querySelector('.lv-ok'), plate: root.querySelector('.lv-refuse'), minus, plus };
}

/** The rows the canvas screen draws its glyphs on, at scale 1: each row's count of glyphs. */
const STUB_FONT = { fnt: { glyphs: new Map(), ascent: 6, lineHeight: 8, fixedHeight: 8, fixedWidth: 6, glyphWidth: () => 5, glyphSpacing: 1 }, tex: 'T' };
function glyphRows(scr) {
  /** @type {Map<number, number>} */
  const rows = new Map();
  scr.draw({ drawScreenQuad: (tex, dst) => { if (tex === 'T') rows.set(dst.y, (rows.get(dst.y) ?? 0) + 1); } }, { width: 320, height: 200 }, STUB_FONT, 1);
  return rows;
}
const glyphs = (text) => [...text].filter((c) => c !== ' ').length;

test('the enhanced window: Ascend waits for the realm, saying so on its button and its plate, and closes on the yes (mutants: the close after the yes; the wait unhandled)', async () => {
  clearOverlays();
  const { page } = boot();
  const w = mount(page);
  for (let i = 0; i < 5; i++) w.plus.click();
  assert.equal(w.screen.pool, 0);
  w.ok.click();
  assert.equal(w.exits, 0, 'the window waits for the answer');
  assert.deepEqual([w.ok.textContent, w.ok.getAttribute('aria-busy'), w.plate.textContent], [actAskingText(), 'true', actAskingText()], 'and says it is asking');
  assert.equal(w.minus.disabled, true, 'its presses stand down');
  assert.equal(page.level, 1, 'nothing landed before the answer');
  await flush();
  assert.deepEqual([w.exits, page.level, page.stats.strength], [1, 2, STATS.strength + 5], 'the yes closes it, the level landed');
  setActHome(null);
});

test('the enhanced window with the realm away: the refusal shows, and Escape and Tab each leave with the level still owed (mutants: Escape or Tab asking again)', async () => {
  clearOverlays();
  const { home, page } = boot();
  home.away = true;
  for (const [how, go] of /** @type {const} */ ([['Escape', () => keydown('Escape')], ['Tab', () => closeTopOverlay()]])) {
    const w = mount(page);
    for (let i = 0; i < 5; i++) w.plus.click();
    w.ok.click();
    await flush();
    assert.deepEqual([w.plate.textContent, w.exits, w.screen.done], [AWAY, 0, false], `${how}: the refusal shows and the window stands`);
    go();
    await flush();
    assert.equal(w.exits, 1, `${how} leaves`);
    assert.deepEqual([page.level, page.stats.strength, page.readyToLevelUp, page.pendingLevel], [1, STATS.strength, true, 2], `${how}: nothing taken, the level still owed`);
  }
  setActHome(null);
});

test('the enhanced window: Escape while the realm answers leaves at once; the answer lands all the same, said on the HUD, and the latch is worked out from it (mutants: Escape held while asked; the screen not told it is gone)', async () => {
  clearOverlays();
  const said = hud();
  const { home, page } = boot();
  home.hold = true;
  const w = mount(page);
  for (let i = 0; i < 5; i++) w.plus.click();
  w.ok.click();
  keydown('Escape');
  assert.deepEqual([w.exits, w.screen.done, page.level], [1, true, 1], 'Escape leaves before the answer, and the screen knows it is gone');
  home.release();
  await flush();
  assert.deepEqual([page.level, page.stats.strength, page.readyToLevelUp, page.pendingLevel], [2, STATS.strength + 5, false, null], 'the level landed, its latch let go');
  assert.deepEqual(said, [LEVEL_2], "the answer said on the HUD's line");
  assert.equal(w.exits, 1, 'the window it left closes once');
  setActHome(null);
  _resetNotifyForTests();
});

test('the canvas level-up screen draws its asking line under its foot, then the realm\'s refusal; Escape leaves while asked (mutants: the line undrawn)', async () => {
  const said = hud();
  const { home, page } = boot();
  home.away = true;
  home.hold = true;
  const scr = new LevelUpScreen(page, undefined, { fanfare: false });
  const foot = Math.max(...glyphRows(scr).keys());
  for (let i = 0; i < 5; i++) scr.input('plus');
  scr.input('confirm');
  const asked = glyphRows(scr);
  const below = Math.max(...asked.keys());
  assert.ok(below > foot, 'a line under the foot');
  assert.equal(asked.get(below), glyphs(actAskingText()), 'the asking line');
  home.release();
  await flush();
  assert.equal(scr.actRefusal, AWAY);
  assert.equal(glyphRows(scr).get(below), glyphs(AWAY), "then the realm's refusal");
  assert.deepEqual(said, [], 'said on the screen, not the HUD');
  const again = new LevelUpScreen(page, undefined, { fanfare: false });
  for (let i = 0; i < 5; i++) again.input('plus');
  again.input('confirm');
  again.input('back');
  assert.equal(again.done, true, 'Escape leaves while the realm answers');
  home.release();
  await flush();
  assert.deepEqual([again.asking, again.actRefusal, page.readyToLevelUp], [null, null, true], 'the refusal that came after is not the screen\'s, and the level stays owed');
  assert.deepEqual(said, [AWAY], "it is said on the HUD's line");
  setActHome(null);
  _resetNotifyForTests();
});

test('the classic sheet while the realm answers its close: it says so and its buttons wait; Escape leaves, and the yes that comes after lands with no crossing, said on the HUD (mutants: the click let through; Escape held; the crossing after the sheet is gone)', async () => {
  const said = hud();
  const { home, page } = boot();
  home.hold = true;
  let opened = 0;
  const pack = { done: false, input() {}, click() {}, draw() {} };
  const sheet = new CharSheet(page, { inventory: () => { opened++; return pack; } }, () => 0);
  for (let i = 0; i < 5; i++) sheet.input('plus');
  sheet.input('F6');
  assert.ok(sheet.asking, 'the crossing to the pack asks the realm first');
  assert.equal(sheet.notice, actAskingText(), 'and the sheet says so');
  const [x, y] = CHARSHEET_RECTS.inventory;
  assert.equal(sheet.click(x + 2, y + 2), true, 'a click is taken');
  assert.deepEqual([opened, sheet.child], [0, null], 'and the Items button waits for the answer');
  sheet.input('back');
  assert.equal(sheet.done, true, 'Escape leaves while the realm answers');
  home.release();
  await flush();
  assert.equal(opened, 0, 'the yes crosses to nothing once the sheet is gone');
  assert.deepEqual([page.level, page.readyToLevelUp, sheet.asking], [2, false, null], 'the level landed, its latch let go');
  assert.deepEqual(said, [LEVEL_2], "said on the HUD's line");
  setActHome(null);
  _resetNotifyForTests();
});

test('the classic sheet: a refusal box never covers a window put up while the realm answered; the refusal is said on the HUD (mutants: the box over it)', async () => {
  const said = hud();
  const { home, page } = boot();
  home.away = true;
  home.hold = true;
  const sheet = new CharSheet(page, {}, () => 0);
  for (let i = 0; i < 5; i++) sheet.input('plus');
  sheet.input('back');
  assert.ok(sheet.asking);
  const over = { done: false, input() {}, click() {}, draw() {} };
  sheet.child = over;
  home.release();
  await flush();
  assert.equal(sheet.child, over, 'the window stands');
  assert.deepEqual(said, [AWAY], "the refusal said on the HUD's line");
  assert.deepEqual([page.level, page.readyToLevelUp, sheet.asking], [1, true, null], 'the level still owed');
  setActHome(null);
  _resetNotifyForTests();
});
