// The apparatus a mixer mixes with (systems/professions/mixApparatus.js, net/mixLaw.js mixApparatusOf): the pack's
// pieces that are apparatus, the best of each kind, the page's line naming them with a station's lent Mortar, the
// record check that saves a changed pack before a mix, and an apparatus' line on its card.
import '../chargenDom.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';

import { mixApparatusOf, mixToolsOf, mixToolsSame } from '../../src/net/mixLaw.js';
import {
  bestApparatus,
  createRecordLacks,
  mixNoMortarText,
  mixToolsLine,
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

test("THE BEST OF EACH KIND, NAMED: the highest quality of each kind in the kinds' order; the station's Apprentice Mortar and Pestle first where the pack has none, and never away (mutants: the order; the best; the lend)", () => {
  assert.deepEqual(
    bestApparatus([712, 708, 700, 703, 701, 705]).map((t) => t.template),
    [703, 705, 708, 712],
  );
  assert.deepEqual(bestApparatus([]), []);
  assert.equal(mixToolsLine([701, 706], true), 'Apparatus: Journeyman Mortar and Pestle, Master Alembic.');
  assert.equal(mixToolsLine([706], true), "Apparatus: the station's Apprentice Mortar and Pestle, Master Alembic.");
  assert.equal(mixToolsLine([], true), "Apparatus: the station's Apprentice Mortar and Pestle.");
  assert.equal(mixToolsLine([700], false), 'Apparatus: Apprentice Mortar and Pestle.');
  assert.equal(mixToolsLine([706], false), 'Apparatus: Master Alembic.', 'no station, no lend');
  assert.match(mixNoMortarText(), /Mortar and Pestle in your pack/);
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
});

test("AN APPARATUS' CARD: its quality and that a mix uses the pack's best of each kind; nothing for another item (mutants: the quality; the line drawn)", () => {
  assert.equal(apparatusCardLine(702), 'Quality 1.2. A mix uses the best of each kind in your pack.');
  assert.equal(apparatusCardLine(675), null);
  assert.equal(apparatusCardLine(720), null);
  const card = alchemyCard(piece(713));
  assert.equal(card?.textContent, 'Quality 1. A mix uses the best of each kind in your pack.');
  assert.equal(alchemyCard(piece(675)), null);
});
