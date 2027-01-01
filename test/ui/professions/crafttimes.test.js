// Craft x N at a station (ui/professions/profPages.js craftTimes): the run that refines once, the refining's fees beside
// the crafts', a press that throws, and what the page says while a fee waits. Driven through the stand-in document, over
// the stand-in host of test/craftStation.mjs.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { hostStations, later, openPage, refinery } from '../../craftStation.mjs';
import { recipeById } from '../../../src/net/recipeLaw.js';

const SHOP = Object.freeze({ kind: 'shop', fee: 50 });
const DAGGER = recipeById('dagger:iron');
/** The goods of `n` Iron Daggers as they are spent, and as the ore the forge refines first. */
const goodsOf = (n) => Object.fromEntries(DAGGER.inputs.map((input) => [input.key, input.n * n]));
const oreOf = (n) => {
  const { 'ingot:iron': ingots, ...rest } = goodsOf(n);
  return { ...rest, 'metal:iron': ingots * 2 };
};

/** The anvil with the Iron Dagger picked. */
function anvil(t, { held, purse = 1000, takesFees = true, over = {}, ...setup }) {
  const host = hostStations({
    held,
    ranks: { smithing: 20 },
    stations: { forge: SHOP },
    ...setup,
    over: { heatBand: () => 1, purse: () => purse, refiningTakesFees: () => takesFees, ...over },
  });
  const page = openPage();
  t.after(() => page.close());
  const box = refinery(page.root, 'anvil');
  box.pick('Dagger');
  box.from('Iron');
  const times = () => {
    const [row] = page.nodes('.prof-times');
    if (!row) return null;
    const [count] = row.querySelectorAll('input');
    return { count, go: row.querySelectorAll('button').find((button) => button.textContent.startsWith('Craft')) };
  };
  const ask = async (n) => {
    const { count } = times();
    count.value = String(n);
    count.oninput();
    await times().go.onclick();
  };
  return { ...host, page, box, times, ask };
}

test('the first craft of a run is told how many follow, so that it refines for them all; the others, and a craft alone, say nothing of a run (mutants: every craft told; none told)', async (t) => {
  const { calls, box, ask } = anvil(t, { held: oreOf(4) });
  await ask(3);
  assert.deepEqual(
    calls.map(({ id, asked }) => [id, asked.run]),
    [
      ['dagger:iron', 3],
      ['dagger:iron', undefined],
      ['dagger:iron', undefined],
    ],
  );
  calls.length = 0;
  await box.button('Quick craft').onclick();
  assert.deepEqual([calls.length, calls[0].asked.run], [1, undefined]);
});

test('a run is as long as the purse pays for: each craft its fee, and the refining a fee a work where the realm takes them (mutants: the refining left out; a fee counted where the page pays none)', (t) => {
  const most = (purse, setup = {}) => Number(anvil(t, { held: oreOf(4), purse, ...setup }).times()?.count.max ?? 1);
  assert.equal(most(1000), 4, 'the goods alone');
  assert.equal(most(200), 3, 'three crafts and the one smelt before them');
  assert.equal(most(149), 1, 'one and its smelt: no run');
  assert.equal(most(150), 2);
  assert.equal(most(200, { takesFees: false }), 4, 'the page charges the craft alone');
  assert.equal(most(200, { held: goodsOf(4) }), 4, 'nothing to refine');
  assert.equal(most(0, { stations: { forge: { kind: 'home', fee: 0 } } }), 4, 'a home asks none');
});

test("a craft whose refining the purse cannot pay says what it costs and is not offered; one it can pay says the cost too (mutants: the craft's fee alone read; the note unsaid)", (t) => {
  const poor = anvil(t, { held: oreOf(1), purse: 99 });
  assert.ok(poor.box.notes().includes('With its refining, this costs 100 gold here. You carry 99.'), poor.box.notes().join(' | '));
  assert.equal(poor.box.button('Quick craft').disabled, true);
  poor.page.close();
  const able = anvil(t, { held: oreOf(1), purse: 100 });
  assert.ok(able.box.notes().includes('With its refining, this costs 100 gold here. You carry 100.'));
  assert.equal(able.box.button('Quick craft').disabled, false);
  able.page.close();
  const held = anvil(t, { held: goodsOf(1), purse: 50 });
  assert.equal(held.box.notes().some((note) => note.startsWith('With its refining')), false);
  assert.equal(held.box.button('Quick craft').disabled, false);
});

test('a press that throws ends with a word, and the station is free again: a run, a craft and a work (mutants: each left at work)', async (t) => {
  t.mock.method(console, 'warn', () => {});
  let isBroken = true;
  const answer = () => {
    if (isBroken) throw new Error('no answer');
    return { ok: true, text: 'made' };
  };
  const { page, box, ask, calls } = anvil(t, { held: oreOf(4), answer });
  await ask(2);
  assert.match(page.text(), /Made 0 of 2\. The account service had a problem\. Try again\./);
  assert.equal(box.button('Quick craft').disabled, false);
  await box.button('Quick craft').onclick();
  await later();
  assert.equal(box.button('Quick craft').disabled, false);
  const forge = refinery(page.root, 'forge');
  forge.pick('ingot:iron');
  await forge.button('Refine').onclick();
  await later();
  assert.equal(forge.button('Refine').disabled, false);
  isBroken = false;
  await ask(2);
  assert.match(page.text(), /Made 2 of 2\./);
  assert.equal(calls.length, 5);
});

test('while a fee waits the page says so, and the answer takes its place (mutant: the wait unsaid)', async (t) => {
  let land = () => {};
  const craft = (id, { told }) => {
    told('The fee waits.');
    return new Promise((resolve) => (land = () => resolve({ ok: true, text: 'made' })));
  };
  const { page, box } = anvil(t, { held: goodsOf(2), over: { craft } });
  box.button('Quick craft').onclick();
  assert.match(page.text(), /The fee waits\./);
  land();
  await later();
  assert.doesNotMatch(page.text(), /The fee waits\./);
  assert.match(page.text(), /made/);
});
