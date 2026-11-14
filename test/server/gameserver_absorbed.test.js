// A foe's spell a seat absorbs, where the server lands it (game-server/src/seatMagic.js land, spells.js _landed,
// src/systems/servedSpell.js landServed). On a page that rolls its own landing an absorbed spell gives magicka back
// and says "Spell was absorbed." The server's landing must give the same: the magicka by a `gain`, credited to the
// seat's count, and the line from the frame's word.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { skip } from './spellSeats.mjs';
import { fight } from './spellPage.mjs';
import { landServed } from '../../src/systems/servedSpell.js';
import { SPELL_ABSORBED_TEXT } from '../../src/systems/effects.js';
import { GS_SPELL_WORD } from '../../src/net/gsWire.js';

const SHOCK = 8;
const SPELL_ABSORPTION = 47;

test('a seat under its own Spell Absorption absorbs a foe’s Shock: the magicka comes back on the page and the count, and the line is said', { skip }, async (t) => {
  const P = await fight(t, { character: { spells: [SPELL_ABSORPTION] } });
  const { R, ana, page } = P;
  const magic = R.foes.spells.magic;
  P.cast(SPELL_ABSORPTION);
  assert.ok(magic.of(ana.seat, R.clock.now).target.activeEffects.some((a) => a.kind === 'spellAbsorption'), 'the server holds the ward the seat cast');
  const spent = page.maxMagicka - page.magicka;
  assert.ok(spent > 0 && ana.seat.vitals.m.v === page.magicka, `the cast was paid on both (${spent})`);
  const before = { magicka: page.magicka, health: page.health, gains: ana.heard.filter((x) => x.t === 'gain').length };
  // the absorption's roll is low, under its chance
  const hit = P.struckBy(SHOCK, () => 0);
  assert.deepEqual([hit.dmg, hit.sv.o & GS_SPELL_WORD.absorbed], [0, GS_SPELL_WORD.absorbed], JSON.stringify(hit));
  const gains = ana.heard.filter((x) => x.t === 'gain').slice(before.gains);
  assert.equal(gains.length, 1, `one gain follows the landing: ${JSON.stringify(ana.heard.slice(-4))}`);
  assert.ok(gains[0].m > 0 && gains[0].h == null && gains[0].f == null, JSON.stringify(gains[0]));
  assert.ok(ana.heard.indexOf(gains[0]) > ana.heard.indexOf(hit), 'after the landing it answers');
  assert.equal(page.magicka, before.magicka + gains[0].m, 'the page holds the magicka it was given');
  assert.equal(page.health, before.health, 'and took nothing');
  assert.equal(P.lines.filter((l) => l === SPELL_ABSORBED_TEXT).length, 1, `the line: ${P.lines.join(' | ')}`);
  for (let k = 0; k < 4; k++) P.tick();
  assert.equal(ana.seat.vitals.m.v, page.magicka, 'the count takes the page’s magicka');
  assert.equal(R.lines.some((l) => /magicka past what the server can account for/.test(l)), false, R.lines.join(' | '));
  assert.equal(magic.absorbed(ana.seat), 0, 'given once');
  // a Shock that is not absorbed gives nothing back, and says no such line
  const next = P.struckBy(SHOCK, () => 0.99);
  assert.ok(next.dmg > 0 && (next.sv.o & GS_SPELL_WORD.absorbed) === 0);
  assert.equal(ana.heard.filter((x) => x.t === 'gain').length, before.gains + 1);
  assert.equal(P.lines.filter((l) => l === SPELL_ABSORBED_TEXT).length, 1);
});

test('the page says an absorbed landing’s line from the server’s word, and no other landing’s', () => {
  const said = (o) => {
    const lines = [];
    const me = { isPlayer: true, health: 40, maxHealth: 40, activeEffects: [] };
    landServed({ dmg: 0, o, fx: [] }, { name: 'Shock', index: 8, element: 3 }, me, { say: (l) => lines.push(l) });
    return lines;
  };
  assert.deepEqual(said(GS_SPELL_WORD.absorbed), [SPELL_ABSORBED_TEXT]);
  assert.deepEqual(said(GS_SPELL_WORD.absorbed | GS_SPELL_WORD.saved), [SPELL_ABSORBED_TEXT]);
  for (const o of [0, GS_SPELL_WORD.saved, GS_SPELL_WORD.resisted, GS_SPELL_WORD.reflected, GS_SPELL_WORD.failed, GS_SPELL_WORD.held]) assert.deepEqual(said(o), [], String(o));
});
