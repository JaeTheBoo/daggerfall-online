// The needs' boons on the game server (game-server/src/seatBuffs.js, poolCount.js). The needs are the page's to run:
// hunger, thirst and sleep move an attribute through one entry (src/systems/survival/needs.js), down as a need goes
// unmet and up five points as one is met. A seat's record keeps that entry as the needs can make it, so a well fed
// character's Strength counts in the server's rolls as it does on its page, and a pool's most counts the needs at
// their best, so a meal eaten or a night slept while the seat sits is not read as a pool past its record.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { toldOff, needsHeld, NEEDS_TOP, DRINK_FRIENDLY_TOP } from '../../game-server/src/seatBuffs.js';
import { poolMaxOf } from '../../game-server/src/poolCount.js';
import { stockSheet } from '../../game-server/src/character.js';
import { BOON } from '../../src/systems/survival/needs.js';
import { liveStat, maxFatigue, STAT_KEYS_ORDER, FATIGUE_MULTIPLIER } from '../../src/systems/statMods.js';
import { spellPoints, spellPointMultiplier } from '../../src/systems/chargen.js';
import { RoomVitals } from '../../game-server/src/seatVitals.js';

const STATS = Object.fromEntries(STAT_KEYS_ORDER.map((k) => [k, 50]));
function seated(effects = [], more = {}) {
  const sheet = stockSheet();
  Object.assign(sheet, { stats: { ...STATS }, maxMagicka: 25, activeEffects: effects, ...more });
  return { sheet, sheetFrom: 'record' };
}

test('needs: the most the needs raise a stat is its boon\'s five points, and a drink\'s on Personality', () => {
  const boons = Object.values(BOON).flatMap((gives) => Object.entries(gives));
  for (const [stat, v] of boons) assert.equal(NEEDS_TOP[stat], v, stat);
  assert.deepEqual(Object.keys(NEEDS_TOP).sort(), [...new Set([...boons.map(([k]) => k), 'personality'])].sort());
  // the drink's top is the needs' own line
  assert.equal(NEEDS_TOP.personality, DRINK_FRIENDLY_TOP);
  const needs = readFileSync(new URL('../../src/systems/survival/needs.js', import.meta.url), 'utf8');
  assert.ok(needs.includes(`mods.personality = (mods.personality ?? 0) + Math.min(${DRINK_FRIENDLY_TOP}, d + 1);`), 'as needs.js adds it');
  assert.deepEqual(needsHeld({ strength: 5, endurance: 9, agility: -3, luck: 0, personality: 7, charm: 40 }), { strength: 5, endurance: 5, agility: -3, personality: 5 });
  assert.deepEqual(needsHeld(null), {});
});

test('needs: a record keeps a met need\'s boon and an unmet need\'s drain, and no more than the needs give', () => {
  const fed = seated([{ kind: 'survival', statMods: { strength: 5, endurance: 5, agility: -4 } }]).sheet;
  assert.equal(toldOff(fed), 0, 'the needs\' entry is no told raise');
  assert.deepEqual([liveStat(fed, 'strength'), liveStat(fed, 'endurance'), liveStat(fed, 'agility')], [55, 55, 46]);
  // the cheat: an entry told with more than the needs give is held to their five
  const told = seated([{ kind: 'survival', statMods: { strength: 60, intelligence: 45, speed: 30 } }]).sheet;
  toldOff(told);
  assert.deepEqual([liveStat(told, 'strength'), liveStat(told, 'intelligence'), liveStat(told, 'speed')], [55, 55, 55]);
  // a disease and a poison still give nothing, and a Fortify the page told is still read off
  const sick = seated([{ kind: 'disease', statMods: { strength: 9, luck: -2 } }, { kind: 'poison', statMods: { speed: 7 } }, { kind: 'fortifyAttribute', stat: 'strength', magnitude: 30 }]).sheet;
  assert.equal(toldOff(sick), 1);
  assert.deepEqual([liveStat(sick, 'strength'), liveStat(sick, 'luck'), liveStat(sick, 'speed')], [50, 48, 50]);
});

test('needs: a pool\'s most counts the needs at their best, whatever the record\'s entry said when it was read', () => {
  const most = (50 + 5 + 50 + 5) * FATIGUE_MULTIPLIER;
  const by = spellPointMultiplier(0x1000);
  const rested = 25 + spellPoints(55, by) - spellPoints(50, by);
  for (const [name, effects] of /** @type {[string, any[]][]} */ ([['no entry', []], ['well fed', [{ kind: 'survival', statMods: { strength: 5, endurance: 5 } }]], ['starved', [{ kind: 'survival', statMods: { strength: -9, endurance: -9, intelligence: -6 } }]]])) {
    const seat = seated(effects);
    toldOff(seat.sheet);
    assert.deepEqual([poolMaxOf(seat, 'f'), poolMaxOf(seat, 'm')], [most, rested], name);
    assert.ok(/** @type {number} */ (poolMaxOf(seat, 'f')) >= maxFatigue(seat.sheet), name);
  }
  // what else the record holds counts as it did: a drain no need made stays in the most
  const drained = seated([{ kind: 'drainAttribute', stat: 'strength', magnitude: 10 }]);
  assert.equal(poolMaxOf(drained, 'f'), (40 + 5 + 50 + 5) * FATIGUE_MULTIPLIER);
  // a sheet that is no record's says nothing
  assert.equal(poolMaxOf({ sheet: seated().sheet, sheetFrom: 'client' }, 'f'), null);
  assert.equal(poolMaxOf(seated([], { maxMagicka: NaN }), 'm'), null);
});

test('needs: under GS_VITALS=all a page that ate while it sat shows the fatigue of Well fed and fills it, and nothing is said or cut', () => {
  const lines = [];
  const room = { log: (l) => lines.push(l), key: 'world:6,9', nowMs: 0, foes: [], rest: new Map(), bodies: [] };
  const vitals = new RoomVitals(room, { mode: 'all' });
  const sent = [];
  // the record was read hungry: its entry gives nothing
  const seat = { account: 'a', ci: 'r1', name: 'A', ...seated([{ kind: 'survival', statMods: { agility: -2 } }], { level: 5, maxHealth: 100 }), level: 5, sent, send: (f) => sent.push(f), shadow: { anchored: true, motor: { pos: [0, 0, 0] } } };
  toldOff(seat.sheet);
  vitals.join(seat, { vt: true, signed: 5 }, 0);
  const record = maxFatigue(seat.sheet);
  const fed = record + (BOON.fed.strength + BOON.fed.endurance) * FATIGUE_MULTIPLIER;
  const base = { hm: 100, h: 100, m: null, mm: null, u: [], g: [], cv: null };
  // the page's fatigue stands at its record's most, then it eats: its most rises, and its fatigue walks up to it
  vitals.report(seat, { n: 1, w: 0, f: record, fm: record, ...base }, 1000);
  let n = 1;
  let t = 1000;
  for (let f = record; f <= fed; f += FATIGUE_MULTIPLIER) {
    t += 60_000;
    vitals.report(seat, { n: ++n, w: 0, f, fm: fed, ...base }, t);
  }
  assert.deepEqual(lines.filter((l) => /at most, past|past what the server can account for/.test(l)), []);
  assert.deepEqual(sent.filter((f) => f.t === 'vit' && (f.cf || f.cm)), [], 'no pool is cut');
  assert.equal(seat.vitals.f.v, fed, 'and the server counts the fatigue the page shows');
});
