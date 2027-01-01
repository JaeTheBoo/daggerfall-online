// Refining at the crafts' stations (profPages.js drawRefinery, refineBox.js): a card a good, and the box of the one picked,
// with what it is made from, what the count takes and gives, how many, and Refine.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { FORGE_FEE } from '../../../src/net/professionLaw.js';
import { FIRST_MAKE_SHARE } from '../../../src/net/recipeLaw.js';
import { hostStations, later, openPage, refinery } from '../../craftStation.mjs';

const HOME = Object.freeze({ kind: 'home', fee: 0 });
const SHOP = Object.freeze({ kind: 'shop', fee: FORGE_FEE });

/** A station's refining with goods held. @param {string} station @param {any} [setup] hostStations' */
function stand(t, station, { at = HOME, ...setup } = {}) {
  const { calls, held, book } = hostStations({ stations: { [station]: at }, ...setup });
  const page = openPage();
  t.after(page.close);
  return { page, calls, held, book, refining: refinery(page.root, station) };
}
/** Sets the count, as typed. */
const type = (refining, typed) => {
  refining.count().value = typed;
  refining.count().oninput();
};

test('the forge shows each good it refines once, on a card that says whether it can be made now, and nothing is asked until one is picked (mutants: a card for each log; a box before a pick)', (t) => {
  const { refining, page } = stand(t, 'forge', { held: { 'metal:iron': 4, 'log:oak': 2 } });
  const goods = refining.goods();
  assert.equal(goods.length, new Set(goods).size, 'each once');
  assert.deepEqual([goods[0], goods.at(-1)], ['ingot:iron', 'wood:charcoal']);
  assert.match(refining.card('ingot:iron').textContent, /can make now/);
  assert.match(refining.card('ingot:steel').textContent, /needs materials/);
  assert.equal(refining.text(), '');
  assert.equal(page.nodes('.prof-smelt').length, 0, 'no rows');
});

test('a good of several sources says what it can be made from: the first held is chosen, and another is asked where it is picked (mutants: the source unread; the count of another source)', async (t) => {
  const { refining, calls } = stand(t, 'loom', { held: { 'hide:wolf': 4, 'hide:boar': 9 } });
  refining.open();
  refining.pick('cloth:wool');
  assert.match(refining.text(), /Made from.*hide:rat.*hide:wolf.*4 held.*hide:boar.*9 held/);
  assert.match(refining.text(), /What it takeshide:wolf 2 \/ 2 \(4 stored\)You getcloth:wool/);
  refining.from('hide:boar');
  type(refining, '3');
  refining.button('Refine').onclick();
  await later();
  assert.deepEqual(calls, [{ kind: 'smelt', id: 'spin:boar', asked: 3 }]);
  refining.pick('cloth:silk');
  assert.doesNotMatch(refining.text(), /Made from/, 'one way: no choice to make');
});

test('the count repaints what it takes and gives with the field left standing, is held to the goods, and is kept for each good (mutants: the page redrawn under the field; a count past the goods asked; one count for all)', async (t) => {
  const { refining, calls } = stand(t, 'forge', {
    held: { 'metal:iron': 10, 'metal:silver': 8 },
    ranks: { smithing: 0 },
  });
  refining.pick('ingot:iron');
  const field = refining.count();
  type(refining, '3');
  assert.match(refining.text(), /metal:iron 6 \/ 6 \(10 stored\)You getingot:iron x3/);
  assert.equal(refining.count(), field, 'the same field');
  type(refining, '40');
  assert.match(refining.text(), /metal:iron 10 \/ 10.*ingot:iron x5/);
  refining.pick('ingot:silver');
  assert.equal(refining.count().value, '1');
  refining.button('Max').onclick();
  assert.match(refining.text(), /metal:silver 8 \/ 8.*ingot:silver x4/);
  refining.pick('ingot:iron');
  assert.equal(refining.count().value, '5');
  refining.button('Refine').onclick();
  await later();
  assert.deepEqual([calls[0].id, calls[0].asked], ['ingot:iron', 5]);
});

test("the experience is said for the count, and a first-time bonus where a work has one: the mason's (mutants: the bonus unsaid; a bonus on an ingot)", (t) => {
  const forge = stand(t, 'forge', { held: { 'metal:iron': 10 } });
  forge.refining.pick('ingot:iron');
  const one = Number(/(\d+) Smithing experience\./.exec(forge.refining.text())[1]);
  type(forge.refining, '4');
  assert.ok(forge.refining.notes().includes(`${one * 4} Smithing experience.`), forge.refining.notes().join('|'));

  const { refining, book, page } = stand(t, 'mason', { held: { 'stone:rough': 9 } });
  book.state.made = { crafts: new Set(), works: new Set(['mix:mortar']), brews: new Set() };
  page.draw();
  assert.equal(refining.card('stone:cut').querySelector('.prof-first').textContent, 'First-time bonus');
  refining.pick('stone:cut');
  const share = FIRST_MAKE_SHARE.building.toLocaleString('en');
  assert.ok(refining.notes().includes(`20 Building experience, plus a ${share} first-time bonus.`));
  refining.pick('stone:mortar');
  assert.ok(
    !refining.notes().some((note) => note.includes('first-time bonus.') && note.startsWith('20 ')),
    'made before',
  );
});

test('Refine is shut where the goods or the purse are short and while a work is under way, whose own box alone says so (mutants: an open Refine with no goods; the fee unread; every good under way)', async (t) => {
  const none = stand(t, 'forge');
  none.refining.pick('ingot:iron');
  assert.deepEqual([none.refining.button('Refine').disabled, none.refining.count().disabled], [true, true]);
  const poor = stand(t, 'forge', { at: SHOP, held: { 'metal:iron': 10 }, over: { purse: () => FORGE_FEE - 1 } });
  poor.refining.pick('ingot:iron');
  assert.equal(poor.refining.button('Refine').disabled, true);

  /** @type {(answer: any) => void} */
  let answer = () => {};
  const held = { 'metal:iron': 10, 'metal:silver': 10 };
  const { refining, page } = stand(t, 'forge', { held, answer: () => new Promise((resolve) => (answer = resolve)) });
  refining.pick('ingot:iron');
  refining.button('Refine').onclick();
  assert.equal(refining.button('Refining...').disabled, true);
  refining.pick('ingot:silver');
  assert.equal(refining.button('Refine').disabled, true, 'held, under its own word');
  answer({ ok: true, text: 'Made.' });
  await later();
  assert.match(page.text(), /Made\./);
  assert.equal(refining.button('Refine').disabled, false);
});

test("a good's box says what the player should know of it: Charcoal and where it is sold, and what a Daedric Ingot takes (mutants: the note on every good, or with Charcoal held; the smith's Charcoal unsold)", (t) => {
  const { refining, book, page, held } = stand(t, 'forge', {
    at: SHOP,
    held: { 'ingot:iron': 4, 'ingot:ebony': 1 },
    over: { marksOpen: () => true, marks: () => 500, stock: async () => ({ ok: true, text: '' }) },
  });
  refining.pick('ingot:steel');
  assert.ok(refining.notes().some((note) => note.startsWith('Steel needs Charcoal.')));
  assert.match(refining.text(), /Buy 1 from the smith/);
  held.set('wood:charcoal', 1);
  page.draw();
  assert.deepEqual(refining.notes().length, 1, 'with Charcoal held, its experience alone');
  held.delete('wood:charcoal');
  refining.pick('ingot:iron');
  assert.ok(!refining.notes().some((note) => note.startsWith('Steel needs Charcoal.')));
  book.embers = () => 0;
  page.draw();
  refining.pick('ingot:daedric');
  assert.match(refining.text(), /1 Deadlands Ember \(0\)/);
  assert.ok(refining.notes().some((note) => note.startsWith('A Daedric Ingot takes an Ebony Ingot')));
});

test('a station that makes gear too keeps its refining apart, the first of its lists, and opens on the gear (mutants: the refining first shown; its pick mixed with the gear)', (t) => {
  const { refining, page } = stand(t, 'workbench', { held: { 'log:pine': 2, 'plank:pine': 9 } });
  const [first] = page.nodes('.prof-family');
  assert.equal(first.textContent, 'Refining');
  page.pattern('Staff').onclick();
  assert.match(refining.text(), /^Pine Staff - rank 0/);
  refining.open();
  assert.equal(refining.text(), '', 'nothing picked there yet');
  refining.pick('plank:pine');
  assert.match(refining.text(), /log:pine 1 \/ 1 \(2 stored\)You getplank:pine x2/);
});

test('the good picked is still picked when the player comes back from the gear (mutants: one pick for both lists)', (t) => {
  for (const [station, gear, good] of [
    ['workbench', 'Staves', 'plank:pine'],
    ['loom', 'Leather', 'cloth:silk'],
  ]) {
    const { refining, page } = stand(t, station);
    refining.open();
    refining.pick(good);
    page.choice(gear).onclick();
    assert.equal(refining.text(), '', `${station}: no gear is picked by it`);
    refining.open();
    assert.ok(refining.text().startsWith(good), station);
    page.close();
  }
});

test("a good's card and its sources show their pictures (mutants: a card with no picture)", (t) => {
  const picture = (key) => ({ src: key, w: 40, h: 40 });
  const { refining } = stand(t, 'loom', { held: { 'hide:rat': 2 }, over: { picture } });
  refining.open();
  assert.equal(refining.card('cloth:wool').querySelector('img').getAttribute('src'), 'cloth:wool');
  refining.pick('cloth:wool');
  assert.deepEqual(refining.sources(), ['hide:rat', 'hide:wolf', 'hide:boar', 'hide:bear', 'hide:tiger']);
});
