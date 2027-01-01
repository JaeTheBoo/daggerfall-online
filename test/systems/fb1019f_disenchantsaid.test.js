// FIELD BUGS 2026-10-19f (DISENCHANT-SAID) - a player's private report: crafted greaves and pauldrons could not be
// disenchanted. PROF12 (bible/06-Systems/Professions-Arc.md 9.3, 37) gives a piece its DFU template's enchantment points,
// one Arcane Essence a hundred: Greaves 50, either Pauldron 40 - none at any metal (net/alchemyLaw.js piecePoints,
// essenceOf), and the service refuses them (server-account/src/alchemy.js, prof-no-essence). The Enchanting Station's
// list dropped them in the host (scenes/world.js, `essence > 0`), and the page explained only a list with nothing on it,
// so the greaves vanished without a word. The owner (2026-10-19): "List them greyed with the reason" - no change to the
// law or the service. HOST-SPLIT: the list is made by the page's own module (ui/professions/disenchant/
// disenchantPieces.js) and the host keeps one wiring line. Every piece the real producer's (systems/smithItems.js mintPiece).
import '../chargenDom.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { RECIPES } from '../../src/net/recipeLaw.js';
import { equipItem } from '../../src/systems/equip.js';
import { setLocked } from '../../src/systems/item/itemLock.js';
import { xpForRank, trackOf, ENCHANT_FEE } from '../../src/net/professionLaw.js';
import { DISENCHANTER, ESSENCE_POINTS } from '../../src/net/alchemyLaw.js';
import { LEGENDARIES } from '../../src/systems/loot/lootRarity.js';
import { imprintLostLine } from '../../src/systems/loot/imprintGemWords.js';
import { setProfessionsPages, resetProfPages } from '../../src/ui/professions/profPages.js';
import { disenchantableOf } from '../../src/ui/professions/disenchant/disenchantPieces.js';
import { underOneLine } from '../../src/ui/professions/disenchant/disenchantBench.js';
import { drawStationPages } from '../craftStation.mjs';
import { craftedPiece, disenchantBench, pressAnswer, runDone } from '../disenchantStation.mjs';
import { hostText } from '../hostText.mjs';

/** A crafted piece of `recipe` alone, as the tests' lists of recipes hand it. */
const piece = (recipe) => craftedPiece(recipe);

/** The Professions book as profBook's: its Enchanting track at `rank`, its spec at 50. */
const bookOf = ({ rank = 0, spec50 = null } = {}) => {
  const tracks = new Map([['enchanting', { profession: 'enchanting', xp: xpForRank(rank), rank, specs: { 50: spec50, 100: null } }]]);
  return {
    state: { open: true, day: 1, character: 'c', account: 'a', readAt: Date.now(), stores: new Map(), tracks, today: {}, caps: {}, hunt: { hides: 0, high: 0 } },
    stale: () => false, refresh: async () => ({ ok: true }), held: () => 0, pendingWithdrawals: 0, pendingCrafts: 0, choose: async () => ({ ok: true }),
    track: (p) => tracks.get(trackOf(p)) ?? { profession: trackOf(p), xp: 0, rank: 0, specs: { 50: null, 100: null } },
  };
};
const el = (tag, cls, text) => { const x = document.createElement(tag); if (cls) x.className = cls; if (text != null) x.textContent = text; return x; };
const kit = { el, divider: (w) => el('h3', null, w), meter: () => el('div') };
/** The Stores page at a Mages Guild hall's enchanting station, its list the real list of `pack`; the disenchants it asks, kept. */
function station(pack, book = bookOf()) {
  resetProfPages();
  const calls = [];
  setProfessionsPages({
    book, name: (k) => k, withdraw: async () => ({ ok: true, text: '' }), purse: () => 1000,
    enchanter: () => ({ kind: 'shop', fee: ENCHANT_FEE }),
    disenchantable: () => disenchantableOf(pack, { book }),
    disenchant: async (provenances) => { calls.push(...provenances); return pressAnswer(provenances); },
  });
  let root = null;
  const draw = () => { root?.remove?.(); root = el('div'); document.body.append(root); drawStationPages(root, draw, kit); };
  draw();
  return {
    calls, text: () => root.textContent, bench: disenchantBench(() => root),
    done() { root?.remove?.(); setProfessionsPages(null); },
  };
}
const NONE = 'No crafted piece in your pack has enough enchantment to give Essence.';   // PIN MOVED (the merges of main): VOICE2's words, then PLAIN-SWEEP's

test('DISENCHANT-SAID: the station\'s list keeps a piece under one Essence - the Greaves (50) and Pauldrons (40), at every metal and of chain and leather, Essence 0; a Cuirass 4 and Boots 1 as before; a Disenchanter\'s twice; a form with no points (a dish, a tool), loot, a worn, a locked and a kept piece left off (mutants: the essence filter back; a form with none listed; the Disenchanter unread)', () => {
  const [greaves, lp, rp, cuirass, boots, chain, leather, stew, pick, worn, locked, kept] = ['greaves:iron', 'lpauldron:iron', 'rpauldron:silver', 'cuirass:iron',
    'boots:iron', 'chain-greaves:steel', 'leather-greaves:cured', 'stew:north', 'pickaxe:iron', 'greaves:steel', 'cuirass:steel', 'greaves:daedric'].map(piece);
  const player = { items: [] };
  player.items.push(worn);
  equipItem(player, worn);
  assert.notEqual(worn.equipSlot, undefined, 'the worn greaves are worn');
  setLocked(locked, true);
  const loot = { ...greaves, provenance: undefined, recipe: undefined };
  const pack = [greaves, lp, rp, cuirass, boots, chain, leather, stew, pick, worn, locked, kept, loot];
  const listed = disenchantableOf(pack, { kept: (pv) => pv === kept.provenance });
  assert.deepEqual(listed.map((x) => [x.name, x.points, x.essence, x.recipe]), [
    ['Iron Greaves', 50, 0, 'greaves:iron'], ['Iron Left Pauldron', 40, 0, 'lpauldron:iron'], ['Silver Right Pauldron', 40, 0, 'rpauldron:silver'],
    ['Iron Cuirass', 400, 4, 'cuirass:iron'], ['Iron Boots', 175, 1, 'boots:iron'], ['Chain Greaves', 50, 0, 'chain-greaves:steel'], ['Leather Greaves', 50, 0, 'leather-greaves:cured'],
  ]);
  assert.deepEqual(listed[0], { provenance: greaves.provenance, name: 'Iron Greaves', item: greaves, points: 50, essence: 0, recipe: 'greaves:iron' }, 'its provenance, the one the service is asked by');
  // a Disenchanter's twice - and twice nothing is nothing
  const twice = disenchantableOf(pack, { kept: (pv) => pv === kept.provenance, book: bookOf({ rank: 50, spec50: DISENCHANTER }) });
  assert.deepEqual(twice.map((x) => x.essence), [0, 0, 0, 8, 2, 0, 0]);
  // every recipe's leg and shoulder pieces - each metal's plate, mail and Brigandine, the leather - listed under one: the law's (a
  // hundred points an Essence), 50 and 40
  const legs = RECIPES.filter((r) => /^((leather-)?(greaves|lpauldron|rpauldron)|mail-(chausses|[lr]spaulder)|brigandine-(cuisse|[lr]vambrace)):/.test(r.id)).map((r) => piece(r.id));
  assert.equal(legs.length, 99, 'eleven metals\' plate, ten metals\' mail and Brigandine, and the leather\'s two');
  assert.deepEqual(disenchantableOf(legs).map((x) => [x.recipe, x.points, x.essence]), legs.map((x) => [x.recipe, /greaves|chausses/.test(x.recipe) ? 50 : 40, 0]));
  assert.equal(ESSENCE_POINTS, 100);
});

test('DISENCHANT-SAID: the page lists the Greaves and Pauldrons greyed with the reason, and refuses them - no button, so never chosen and never asked; the Cuirass and the Boots listed first and taken apart; nothing that gives Essence, the station still says so and has no Disenchant button (mutants: the greyed card drawn as any other; its card a button; the reason unsaid; the none line read off the length)', async () => {
  const [greaves, lp, cuirass, boots] = ['greaves:iron', 'lpauldron:iron', 'cuirass:iron', 'boots:iron'].map(piece);
  let page = station([greaves, lp, cuirass, boots]);
  try {
    const { bench } = page;
    assert.deepEqual(bench.names(), ['Iron Cuirass', 'Iron Boots', 'Iron Greaves', 'Iron Left Pauldron'], 'every crafted piece listed, those that give Essence first');
    for (const [name, points] of [['Iron Greaves', 50], ['Iron Left Pauldron', 40]]) {
      const card = bench.card(name);
      assert.ok(card.classList.contains('off'), `${name}: greyed`);
      assert.deepEqual(bench.warnings(name), [`${points} points. One Arcane Essence needs 100.`], `${name}: the reason`);
      assert.equal(underOneLine(points), `${points} points. One Arcane Essence needs 100.`);
      assert.deepEqual([card.tagName, card.onclick ?? null], ['DIV', null], `${name}: never pressed`);
    }
    assert.deepEqual([bench.card('Iron Cuirass').tagName, bench.card('Iron Cuirass').classList.contains('off')], ['BUTTON', false]);
    assert.match(bench.gives('Iron Cuirass'), /^400 points: 4 Arcane Essence, \+\d+ Enchanting experience$/);
    assert.match(bench.gives('Iron Boots'), /^175 points: 1 Arcane Essence, \+\d+ Enchanting experience$/, 'one Essence is one: listed as before');
    assert.equal(page.text().includes(NONE), false, 'a piece gives Essence: no none line');
    bench.choose('Iron Cuirass');
    assert.equal(bench.button('go').disabled, false);
    bench.pressTwice();
    await runDone();
    assert.deepEqual(page.calls, [cuirass.provenance], 'the cuirass, pressed twice, asked once');
  } finally { page.done(); }
  // the Greaves and Pauldrons alone: the station says nothing gives Essence, and each card why
  page = station([greaves, lp]);
  try {
    assert.ok(page.text().includes(NONE));
    assert.deepEqual(page.bench.names(), ['Iron Greaves', 'Iron Left Pauldron']);
    assert.ok(page.bench.card('Iron Greaves').classList.contains('off'));
    assert.equal(page.bench.button('go'), null, 'nothing to choose: no button');
  } finally { page.done(); }
  // the Boots alone (one Essence): no none line
  page = station([boots]);
  try { assert.equal(page.text().includes(NONE), false); } finally { page.done(); }
});

test('a piece with an imprint gem set in it says the gem is destroyed with it, and no other piece does', () => {
  const [cuirass, boots] = ['cuirass:iron', 'boots:iron'].map(piece);
  cuirass.rarity = 'rare';
  cuirass.imprint = LEGENDARIES.find((record) => record.group === 'Armor').id;
  const listed = disenchantableOf([cuirass, boots]);
  assert.deepEqual(listed.map((row) => row.loses), [imprintLostLine(), undefined]);
  const page = station([cuirass, boots]);
  try {
    assert.deepEqual(page.bench.warnings('Iron Cuirass'), [imprintLostLine()]);
    assert.deepEqual(page.bench.warnings('Iron Boots'), []);
  } finally { page.done(); }
});

test('DISENCHANT-SAID: the host wires the list and makes none of it - one line, no filter of its own (HOST-SPLIT)', () => {
  const w = hostText('src/scenes/world.js');
  assert.match(w, /\n\s*disenchantable: \(\) => disenchantableOf\(playerEntity\.items, \{ kept: pieceKept, book: profBook \}\),\n/);
  assert.equal(/x\.essence > 0/.test(w), false, 'the host\'s filter gone');
  assert.equal(/essenceOf\(|piecePoints\(/.test(w), false, 'no Essence reckoned in the host');
});
