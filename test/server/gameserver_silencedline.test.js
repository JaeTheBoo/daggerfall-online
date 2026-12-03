// What a player reads of a silence the server holds on its seat (src/systems/servedSpell.js landServed,
// src/scenes/gsMagicHost.js verdict, game-server/src/spells.js _cast). A silence says "You are silenced." as it
// begins, as a landing the page rolls says it. A cast the server refused for a silence says the silence too, never
// "Your spell fizzles.", and the page is told again what lingers, so it holds its next cast itself.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { skip } from './spellSeats.mjs';
import { fight } from './spellPage.mjs';
import { landServed, clearServedLingering } from '../../src/systems/servedSpell.js';
import { hasActiveEffect, BUFF_START_TEXT } from '../../src/systems/effects.js';
import { SPELL_REFUSED_TEXT } from '../../src/scenes/gsMagicHost.js';
import { midScreenText, setMidScreenText } from '../../src/ui/midScreenText.js';
import { GS_LINGER } from '../../src/net/gsWire.js';

const SHOCK = 8;
const SILENCE = 23;
const SILENCED = BUFF_START_TEXT.silenced;
/** The chance passes on a low roll, and the save fails on a high one. */
const takes = () => {
  const list = [0];
  return () => (list.length ? list.shift() : 0.99);
};

test('a foe’s Silence says so as it begins, and the page then holds its own cast and says why', { skip }, async (t) => {
  const P = await fight(t, { character: { spells: [SHOCK] } });
  const { R, ana, page } = P;
  const magic = R.foes.spells.magic;
  assert.equal(SILENCED, 'You are silenced.');
  const hit = P.struckBy(SILENCE, takes());
  assert.deepEqual([hit.sv.fx.some((r) => r[0] === GS_LINGER.silenced), magic.silenced(ana.seat), hasActiveEffect(page, 'silenced')], [true, true, true]);
  assert.equal(P.lines.filter((l) => l === SILENCED).length, 1, `the landing said it: ${P.lines.join(' | ')}`);
  // a second Silence on a seat that has one begins nothing, and says nothing again
  P.struckBy(SILENCE, takes());
  assert.equal(P.lines.filter((l) => l === SILENCED).length, 1);
  // the page's own gate: the cast does not leave, and the line is said
  const casts = () => ana.heard.filter((x) => x.t === 'spell').length;
  const before = casts();
  P.cast(SHOCK);
  assert.equal(casts(), before, 'no cast went up');
  assert.equal(P.lines.filter((l) => l === SILENCED).length, 2);
});

test('a cast the server refused for a silence says the silence, gives the magicka back, and tells the page what lingers', { skip }, async (t) => {
  const P = await fight(t, { character: { spells: [SHOCK] } });
  const { R, ana, page } = P;
  const magic = R.foes.spells.magic;
  P.struckBy(SILENCE, takes());
  // the page lost the server's word of it, as a page that missed a frame has
  clearServedLingering(page);
  assert.deepEqual([magic.silenced(ana.seat), hasActiveEffect(page, 'silenced')], [true, false]);
  setMidScreenText('');
  const full = page.magicka;
  const heard = ana.heard.length;
  P.cast(SHOCK);
  const since = ana.heard.slice(heard).filter((x) => x.t === 'fx' || x.t === 'spell');
  assert.deepEqual(since.map((x) => [x.t, x.no ?? 0]), [['fx', 0], ['spell', 1]], 'what lingers is said, then the refusal');
  assert.ok(since[0].l.some((r) => r[0] === GS_LINGER.silenced));
  assert.equal(midScreenText.text, SILENCED, 'the player reads why');
  assert.equal(page.magicka, full, 'and the cast cost nothing');
  assert.equal(hasActiveEffect(page, 'silenced'), true, 'the page shows the silence again');
  // so its next cast is held by the page itself
  const up = ana.heard.filter((x) => x.t === 'spell').length;
  P.cast(SHOCK);
  assert.equal(ana.heard.filter((x) => x.t === 'spell').length, up);
  // a cast refused for any other cause still says that it fizzled
  for (let k = 0; k < 400 && magic.silenced(ana.seat); k++) P.tick(1000);
  assert.equal(hasActiveEffect(page, 'silenced'), false);
  setMidScreenText('');
  P.host.verdict({ t: 'spell', n: 99, c: 0, no: 1 });
  assert.equal(midScreenText.text, SPELL_REFUSED_TEXT);
});

test('the page says a silence only when the landing begins one', () => {
  const lines = [];
  const me = { isPlayer: true, health: 40, maxHealth: 40, activeEffects: [] };
  const sinks = { say: (l) => lines.push(l) };
  const spell = { name: 'Silence', index: SILENCE, element: 4 };
  landServed({ dmg: 0, o: 0, fx: [[GS_LINGER.paralyze, 3]] }, spell, me, sinks);
  assert.deepEqual(lines, [], 'a hold of another kind is no silence');
  landServed({ dmg: 0, o: 0, fx: [[GS_LINGER.paralyze, 3], [GS_LINGER.silenced, 4]] }, spell, me, sinks);
  assert.deepEqual(lines, [SILENCED]);
  landServed({ dmg: 0, o: 0, fx: [[GS_LINGER.silenced, 4]] }, spell, me, sinks);
  assert.deepEqual(lines, [SILENCED], 'one that stands is not said again');
  landServed({ dmg: 0, o: 1, fx: [] }, spell, me, sinks);
  landServed({ dmg: 0, o: 0, fx: [[GS_LINGER.silenced, 2]] }, spell, me, sinks);
  assert.deepEqual(lines, [SILENCED, SILENCED], 'a new one after the last ended is');
});
