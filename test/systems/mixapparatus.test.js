// The apparatus a mixer mixes with (systems/professions/mixApparatus.js, net/mixLaw.js mixApparatusOf): the pack's
// pieces that are apparatus, the choices of each kind the Potion Maker offers, the apparatus chosen as the law reads
// them, the record check that saves a changed pack before a mix, and an apparatus' line on its card.
import '../chargenDom.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';

import { MIX_TOOL_KINDS, mixApparatusOf, mixToolsChosen, mixToolsOf, mixToolsSame } from '../../src/net/mixLaw.js';
import {
  apparatusOfKind,
  createRecordLacks,
  mixNoMortarText,
  packTools,
} from '../../src/systems/professions/mixApparatus.js';
import { apparatusCardLine } from '../../src/systems/mixShown.js';
import { alchemyCard } from '../../src/ui/alchemyCard.js';

const piece = (templateIndex) => ({ templateIndex, group: 'UselessItems2', name: `piece ${templateIndex}` });

test("THE PACK'S APPARATUS: each piece that is one, in pack order, and nothing else - the mason's Mortar (675), an ingredient, a bare number, a missing pack (mutants: the filter; the field read)", () => {
  const pack = [piece(701), piece(675), piece(720), piece(712), null, 7, { templateIndex: '700' }, piece(701)];
  assert.deepEqual(mixApparatusOf(pack), [701, 712, 701]);
  assert.deepEqual(mixApparatusOf(null), []);
  assert.deepEqual(mixApparatusOf({ items: [piece(700)] }), []);
  assert.deepEqual(packTools(pack), { mortar: 1, alembic: 0, retort: 0, calcinator: 0.5 });
  assert.deepEqual(packTools([], true), mixToolsOf([], true), "a station's lent Mortar");
});

test('TWO SETS ALIKE: the same quality of each kind, a missing kind read as none (mutants: a kind unread)', () => {
  const a = { mortar: 1, alembic: 0.5, retort: 0, calcinator: 0 };
  assert.equal(mixToolsSame(a, { ...a }), true);
  assert.equal(mixToolsSame({ mortar: 1, alembic: 0.5 }, a), true);
  for (const kind of ['mortar', 'alembic', 'retort', 'calcinator'])
    assert.equal(mixToolsSame(a, { ...a, [kind]: 1.5 }), false, kind);
});

test("THE CHOICES OF A KIND: each piece of the kind the pack holds, once, the best first; none of another kind (mutants: the kind unread; the order; a piece twice)", () => {
  const pack = [700, 712, 702, 701, 702, 706];
  assert.deepEqual(apparatusOfKind(pack, 'mortar').map((t) => t.template), [702, 701, 700]);
  assert.deepEqual(apparatusOfKind(pack, 'alembic').map((t) => t.template), [706]);
  assert.deepEqual(apparatusOfKind(pack, 'retort'), []);
  assert.deepEqual(apparatusOfKind([], 'mortar'), []);
  assert.deepEqual(MIX_TOOL_KINDS, ['mortar', 'alembic', 'retort', 'calcinator']);
  assert.match(mixNoMortarText(), /Mortar and Pestle in your pack/);
});

test("THE APPARATUS CHOSEN: one of each kind at most and each held, read at its own quality; a kind not chosen is none, but a station lends its Mortar; anything else refused (mutants: a kind twice; a piece not held; the lend)", () => {
  const held = [700, 702, 706, 713];
  assert.deepEqual(mixToolsChosen(held, [700, 706]), { mortar: 0.5, alembic: 1.2, retort: 0, calcinator: 0 }, 'the Apprentice Mortar, though a Master is held');
  assert.deepEqual(mixToolsChosen(held, [702]), { mortar: 1.2, alembic: 0, retort: 0, calcinator: 0 }, 'the Alembic and Calcinator set aside');
  assert.deepEqual(mixToolsChosen(held, [], true), mixToolsOf([], true), "a station's lent Mortar");
  assert.deepEqual(mixToolsChosen(held, [], false), mixToolsOf([], false), 'away, none');
  assert.deepEqual(mixToolsChosen(held, [702], true).mortar, 1.2, 'a Mortar held beats the lend');
  assert.equal(mixToolsChosen(held, [700, 702]), null, 'two of one kind');
  assert.equal(mixToolsChosen(held, [701]), null, 'not held');
  assert.equal(mixToolsChosen(held, [675]), null, 'no apparatus');
  assert.equal(mixToolsChosen(held, [700, 706, 713, 702, 700]), null, 'more than four');
  assert.equal(mixToolsChosen(held, /** @type {any} */ ('700')), null, 'not a list');
});

test("THE RECORD'S APPARATUS: the last landed save's pack against the live one - alike, nothing to save; a piece bought or sold since, a save first; no landing yet, a save first; no realm session, never; each landing parsed once (mutants: the session unread; the landing unread; the compare)", () => {
  const session = { landedText: /** @type {string|null} */ (null) };
  const lacks = createRecordLacks(session);
  assert.equal(lacks([piece(700)]), true, 'nothing has landed yet');
  session.landedText = JSON.stringify({ items: [piece(700), piece(720)] });
  assert.equal(lacks([piece(720), piece(700)]), false, 'the same apparatus');
  assert.equal(lacks([piece(700), piece(701)]), true, 'a Journeyman Mortar bought since');
  assert.equal(lacks([]), true, 'the Mortar sold since');
  session.landedText = JSON.stringify({ items: [piece(701)] });
  assert.equal(lacks([piece(700), piece(701)]), false, 'the next landing holds it');
  session.landedText = '{not a save';
  assert.equal(lacks([piece(701)]), true, 'a landing that does not parse');
  const landed = { landedText: JSON.stringify({ items: [piece(704)] }) };
  const parsedOnce = createRecordLacks(landed);
  const realParse = JSON.parse;
  let parses = 0;
  JSON.parse = (...args) => (parses++, realParse(...args));
  try {
    assert.deepEqual([parsedOnce([piece(704)]), parsedOnce([piece(704)]), parsedOnce([])], [false, false, true]);
  } finally {
    JSON.parse = realParse;
  }
  assert.equal(parses, 1, 'one landing, parsed once');
  assert.equal(createRecordLacks(null)([piece(700)]), false, 'no realm session, no record to save');
  // the apparatus chosen: only what the mix uses must be in the record
  const chosen = createRecordLacks({ landedText: JSON.stringify({ items: [piece(700), piece(706)] }) });
  assert.equal(chosen([piece(700), piece(706), piece(703)], [700, 706]), false, 'the Grandmaster Mortar bought since is not used');
  assert.equal(chosen([piece(700), piece(706), piece(703)], [703, 706]), true, 'the one chosen is not in the record yet');
  assert.equal(chosen([piece(700), piece(706), piece(703)], []), false, 'none chosen');
});

test("AN APPARATUS' CARD: its quality, and that the Potion Maker uses the best of each kind unless another is chosen; nothing for another item (mutants: the quality; the line drawn)", () => {
  assert.equal(apparatusCardLine(702), 'Quality 1.2. The Potion Maker uses the best of each kind you carry unless you choose another.');
  assert.equal(apparatusCardLine(675), null);
  assert.equal(apparatusCardLine(720), null);
  const card = alchemyCard(piece(713));
  assert.equal(card?.textContent, 'Quality 1. The Potion Maker uses the best of each kind you carry unless you choose another.');
  assert.equal(alchemyCard(piece(675)), null);
});
