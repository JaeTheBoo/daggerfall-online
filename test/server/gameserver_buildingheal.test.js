// A heal cast in a building the game server counts the body in (scenes/gsMagicHost.js, game-server/src/spells.js,
// seatVitals.js). The server runs no foe of its own there, so the page lands its own spells; but a cast on the caster
// alone goes up, so the server credits the heal and takes the cost. Without it the server saw health rise with no
// cause and took the rise back.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { loadGameFiles } from '../../game-server/src/levels.js';
import { interiorLevel } from '../../game-server/src/interiors.js';
import { RoomFoes } from '../../game-server/src/foes.js';
import { stockSheet } from '../../game-server/src/character.js';
import { createGsMagicHost } from '../../src/scenes/gsMagicHost.js';
import { servedCasts, setServedCasts } from '../../src/systems/servedCasts.js';
import { readGsCast, readGsSpell } from '../../src/net/gsWire.js';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const ROOT = new URL('../../', import.meta.url);
/** Tigonus: a jeweller's in Daggerfall's own layout. */
const SHOP = 'interior:m56939654.65792';
const fx = (type, subType) => ({ type, subType, durationBase: 3, durationMod: 0, durationPerLevel: 1, chanceBase: 100, chanceMod: 0, chancePerLevel: 1, magnitudeBaseLow: 40, magnitudeBaseHigh: 50, magnitudeLevelBase: 0, magnitudeLevelHigh: 0, magnitudePerLevel: 1 });
/** Heal on the caster, and a bolt at a target: the two kinds a building tells apart. */
const HEAL = { name: 'Heal', element: 4, rangeType: 0, custom: true, effects: [fx(10, 8)] };
const BOLT = { name: 'Bolt', element: 0, rangeType: 2, custom: true, effects: [fx(1, 0)] };
/** A pool deep enough for the test's heal, whatever its price at a stock sheet's skill. */
const POOL = 5000;
const vit = (n, h, m = null, cv = undefined) => ({ n, w: 0, h, hm: 100, m, mm: m == null ? null : POOL, f: null, fm: null, u: [], g: [], cv: cv ?? null });

function seatOf(account = 'acct-a') {
  const sheet = Object.assign(stockSheet(), { level: 5, maxHealth: 100, health: 100, items: [], spells: [HEAL, BOLT] });
  const sent = [];
  return { account, ci: 'r1', name: account, rid: `relay-${account}`, sheet, sheetFrom: 'record', level: 5, sent, send: (f) => sent.push(f), shadow: { anchored: true, motor: { pos: [0, 0, 0] } } };
}

test('page: in a served building a cast on the caster alone goes up, and a cast at a target stays the page\'s own; in a dungeon both go', () => {
  const entity = { health: 40, maxHealth: 100, magicka: 50, maxMagicka: 50, spells: [HEAL, BOLT], items: [] };
  const went = (mode, spell, live = true) => {
    const sent = [];
    const magic = createGsMagicHost({ mode }, { live: () => live, send: (f) => sent.push(f) > 0, entity });
    const ok = servedCasts().cast(spell, [0, 1.6, 0], [0, 0, 1], false, false, { cost: 10 });
    magic.stop();
    return [ok, sent.map((f) => f.t)];
  };
  try {
    assert.deepEqual(went('interior', HEAL), [true, ['cast']], 'the heal goes up');
    assert.deepEqual(went('interior', BOLT), [false, []], 'the bolt is the page\'s');
    assert.deepEqual(went('interior', HEAL, false), [false, []], 'a building the server does not count sends none');
    assert.deepEqual(went('dungeon', HEAL), [true, ['cast']]);
    assert.deepEqual(went('dungeon', BOLT), [true, ['cast']]);
    assert.deepEqual(went('exterior', HEAL), [true, ['cast']], 'a cell of the open world the server counts is as a building');
    assert.deepEqual(went('exterior', BOLT), [false, []]);
    assert.deepEqual(went('exterior', HEAL, false), [false, []], 'and one it does not count sends none');
  } finally {
    setServedCasts(null);
  }
});

test('both ends: a heal cast mid-fight in a building is credited by the server, where the same rise with no cast is cut', { skip }, async () => {
  const files = loadGameFiles(ARENA2);
  const level = await interiorLevel(files, SHOP, ROOT, undefined, { foes: true });
  const room = new RoomFoes({ level, log: () => {}, vitals: 'enforce' });
  await room.stand(5);
  assert.equal(room.vitals.enforce, true);

  // the page that tells its cast: the real magic host's frame, read as the server reads it
  const told = seatOf('acct-told');
  room.vitals.join(told, { vt: true, signed: 5 }, 0);
  room.vitals.report(told, vit(1, 100, POOL), 1000);
  room.vitals.report(told, vit(2, 40, POOL), 2000);
  const entity = { health: 40, maxHealth: 100, magicka: 100, maxMagicka: 100, spells: told.sheet.spells, items: [] };
  const up = [];
  const magic = createGsMagicHost({ mode: 'interior' }, { live: () => true, send: (f) => up.push(f) > 0, entity });
  try {
    assert.equal(servedCasts().cast(HEAL, [0, 1.6, 0], [0, 0, 1], false, false, { cost: 10 }), true);
  } finally {
    magic.stop();
  }
  const cast = readGsCast(up[0]);
  assert.ok(cast, JSON.stringify(up[0]));
  const out = room.spells.cast(told, cast, 2900);
  assert.equal(out?.refused, undefined, JSON.stringify(out));
  const word = readGsSpell(told.sent.find((f) => f.t === 'spell'));
  assert.ok(word && !word.no && word.c > 0, 'the cast is answered with the cost the server took');
  // the heal lands on the page, and the next report says so: health up, magicka down by the server's cost
  assert.deepEqual(room.vitals.report(told, vit(3, 88, POOL - word.c, word.n), 3000), { hp: 88 });
  assert.deepEqual(told.sent.filter((f) => f.t === 'vit'), [], 'nothing is taken back');

  // the same rise with no cast told, as a page did before: the server takes a large share back
  const untold = seatOf('acct-untold');
  room.vitals.join(untold, { vt: true, signed: 5 }, 0);
  room.vitals.report(untold, vit(1, 100), 1000);
  room.vitals.report(untold, vit(2, 40), 2000);
  const held = room.vitals.report(untold, vit(3, 88), 3000);
  const cuts = untold.sent.filter((f) => f.t === 'vit');
  assert.ok(cuts.length === 1 && held.hp < 88, `the rise no cast explains is cut (${held.hp})`);
});
