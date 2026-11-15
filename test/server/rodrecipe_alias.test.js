// The Fishing Rod's recipe took the Fishing-Net's place under a new id. A craft the service made under the old id and
// asked again with its own nonce answers as the recipe it is now - the Outfitting track and the Stores it spent - never as
// no recipe (the Smithing track and nothing spent).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import '../../src/systems/professions/profTemplates.js';
import { standService, T0 } from '../accountDb.mjs';
import { seatRealm } from '../realmSeat.mjs';
import { rowRecipe } from '../../server-account/src/professions.js';
import { recipeById } from '../../src/net/recipeLaw.js';

const realNow = Date.now;
Date.now = () => T0 * 1000;
test.after(() => { Date.now = realNow; });

test('a craft row of the old Fishing-Net id answers as the Fishing Rod: its track Outfitting, its Stores the rod\'s (mutants: the alias out)', async () => {
  assert.equal(recipeById('fishingnet:linen'), null, 'the old id names no recipe now');
  assert.equal(rowRecipe('fishingnet:linen'), recipeById('fishingrod:linen'));
  assert.equal(rowRecipe('longsword:mithril'), recipeById('longsword:mithril'));
  for (const id of ['nothing:here', '__proto__', 'toString', null]) assert.equal(rowRecipe(id), null, String(id));
  const s = await standService({ PROFESSIONS_OPEN: 'on', MARKS_OPEN: 'on', BOARD_OPEN: 'on' });
  const raw = s.env.DB._raw;
  const mac = await s.registered('Mac');
  const character = (await seatRealm(s.env, mac.secret, 'Mac', { name: 'Mac', level: 5, items: [], goldPieces: 0 })).id;
  raw.prepare(`INSERT INTO prof_crafts (player, rid, char_id, recipe, quality, count, provenance, seed, xp, first, at, n)
    VALUES (?, 'net-old-0001', ?, 'fishingnet:linen', 1, 1, 'a1b2c3d4e5f60718', 1, 20, 0, ?, 'old')`).run(mac.id, character, T0);
  const r = await s.call('/v1/prof/craft', { character, recipe: 'fishingrod:linen', clean: false, name: 'Mac', rid: 'net-old-0001' }, mac.secret);
  assert.equal(r.body.ok, true, JSON.stringify(r.body));
  assert.equal(r.body.repeat, true);
  assert.equal(r.body.recipe, 'fishingnet:linen', 'the row as it was written');
  assert.equal(r.body.track.profession, 'outfitting');
  assert.ok(r.body.stores.length > 0, 'the Stores of what it spent');
});
