// The enhanced book while a book act waits for the realm. The realm's yes writes its whole book, read before the act, so
// a delete or an edit made meanwhile would come back: the book holds each one and says why (systems/spell/bookActs.js).
// Offline the act runs at once and nothing waits.
import { byClass } from '../../chargenDom.mjs';   // the suite's minimal DOM (its side effect: the globals)
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { mountEnhancedSpellbook } from '../../../src/ui/enhanced/enhancedSpellbook.js';
import { setActHome } from '../../../src/systems/realmActs.js';
import { bookAct, bookActWaits, bookWaitText } from '../../../src/systems/spell/bookActs.js';
import { buildCustomSpell, blankEffectSettings } from '../../../src/systems/spell/spellMaker.js';

globalThis.window ??= globalThis;   // the book listens on the window's keys

/** A made spell's book of `n`, the Spell Maker's own records. */
const bookOf = (n) => Array.from({ length: n }, (_, i) => buildCustomSpell({
  slots: [{ type: 0, subType: 0, settings: blankEffectSettings() }], name: `Spell ${i}`, index: -1 - i,
}));
const button = (host, text) => byClass(host, 'act').find((b) => b.textContent === text);
const one = (host, cls) => byClass(host, cls)[0];

test('book hold: while a book act waits online, the enhanced book holds a delete and an edit and says why; with none waiting, or offline, they go', async () => {
  const spells = bookOf(3);
  const entity = { magicka: 50, spells, _online: true };
  /** @type {(() => void)[]} */
  const asked = [];
  const answer = () => { for (const f of asked.splice(0)) f(); };
  setActHome({ act: () => new Promise((resolve) => { asked.push(() => resolve({ ok: false, why: 'busy' })); }) });
  const host = document.createElement('div');
  document.body.append(host);
  const view = mountEnhancedSpellbook(host, { spells: () => spells, castCost: () => 5, entity, onExit: () => {}, onReady: () => {} });
  try {
    button(host, 'Delete').onclick();   // the question asked before the act
    const edit = bookAct(entity, 'spellEdit', { x: 1, m: 'Renamed' });
    assert.equal(bookActWaits(entity), true);
    button(host, 'Yes').onclick();
    assert.equal(spells.length, 3, 'its Yes is held');
    assert.ok(host.textContent.includes(bookWaitText()), 'and the book says why');
    button(host, 'Delete').onclick();
    assert.equal(button(host, 'Yes'), undefined, 'a new delete asks nothing while the act waits');
    button(host, 'Rename').onclick();
    const form = one(host, 'sb-rename');
    const input = form.children.find((c) => c.tagName === 'INPUT');
    input.value = 'Mine'; input.oninput();
    form.onsubmit({ preventDefault() {} });
    await new Promise((resolve) => setImmediate(resolve));
    assert.equal(asked.length, 1, 'nor is an edit asked');
    // the book holds it in its own words: the realm's one-act refusal never reaches the notice
    assert.ok(host.textContent.includes(bookWaitText()) && !host.textContent.includes('your last change'), 'and the book says why');
    assert.deepEqual(spells.map((s) => s.name), ['Spell 0', 'Spell 1', 'Spell 2'], 'and no entry renamed');
    answer();
    await edit;
    assert.equal(bookActWaits(entity), false);
    button(host, 'Delete').onclick();
    button(host, 'Yes').onclick();
    assert.deepEqual(spells.map((s) => s.name), ['Spell 1', 'Spell 2'], 'with nothing waiting, the delete goes');
  } finally { view.destroy(); host.remove(); setActHome(null); }
  // offline no act waits: the realm is not asked, so no book comes back
  const offline = { magicka: 50, spells: bookOf(2) };
  const edited = bookAct(offline, 'spellEdit', { x: 0, m: 'Here' });
  assert.equal(bookActWaits(offline), false);
  assert.equal((await edited).ok, true);
  assert.equal(offline.spells[0].name, 'Here');
});
