// The two pearls' migration (server-account/migrations/0234_iridescent_pearl.sql) over Stores rows the service wrote
// before the split. The units the service counted stay on `gem:pearl`, the Iridescent Pearl. The loose units, put in
// from a pack past the carried count, move to `reagent:pearl`, DFU's Pearl, and stay loose.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';

import { standService } from '../accountDb.mjs';

const migration = () => readFileSync(new URL('../../server-account/migrations/0234_iridescent_pearl.sql', import.meta.url), 'utf8');

test('IRIDESCENT PEARL migration 0234: counted pearls (own, bought, gold) stay Iridescent Pearls; loose ones become loose Pearls; another loose material and a character with no loose pearls are untouched; a Pearl count already there is added to, within 5,000; the service reads the two cards (mutants: counted moved too; loose kept; moved as own; every loose material moved; no cap; the old count replaced)', async () => {
  const s = await standService({ PROFESSIONS_OPEN: 'on' });
  const raw = s.env.DB._raw;
  const ann = await s.seated('Ann');
  const eve = await s.seated('Eve');
  const ian = await s.seated('Ian');
  const give = (who, material, origin, qty) =>
    raw.prepare('INSERT INTO prof_stores (player, char_id, material, origin, qty) VALUES (?, ?, ?, ?, ?)').run(who.id, who.character, material, origin, qty);
  const stores = (who) =>
    raw.prepare('SELECT material, origin, qty FROM prof_stores WHERE player = ? AND char_id = ? ORDER BY material, origin')
      .all(who.id, who.character)
      .map((r) => [r.material, r.origin, Number(r.qty)]);

  // Ann holds pearls of every origin and loose Ivory, the other item on DFU's template group
  for (const [origin, qty] of [['own', 4], ['bought', 2], ['gold', 1], ['loose', 3]]) give(ann, 'gem:pearl', origin, qty);
  give(ann, 'reagent:ivory', 'loose', 2);
  // Eve holds only counted pearls; Ian holds loose pearls beside a Pearl count near the Stores' limit
  give(eve, 'gem:pearl', 'own', 6);
  give(ian, 'gem:pearl', 'loose', 3);
  give(ian, 'reagent:pearl', 'loose', 4999);

  raw.exec(migration());   // as the deploy applies it, once

  assert.deepEqual(stores(ann), [
    ['gem:pearl', 'bought', 2],
    ['gem:pearl', 'gold', 1],
    ['gem:pearl', 'own', 4],
    ['reagent:ivory', 'loose', 2],
    ['reagent:pearl', 'loose', 3],
  ]);
  assert.deepEqual(stores(eve), [['gem:pearl', 'own', 6]]);
  assert.deepEqual(stores(ian), [['reagent:pearl', 'loose', 5000]]);

  // the service reads what the migration left: the Iridescent Pearl's card counted, the Pearl's loose
  const state = await s.call('/v1/prof/state', { character: ann.character }, ann.secret);
  assert.equal(state.status, 200);
  const card = (key) => state.body.stores.find((c) => c.material === key);
  assert.deepEqual(card('gem:pearl'), { material: 'gem:pearl', own: 4, bought: 2, gold: 1 });
  assert.deepEqual(card('reagent:pearl'), { material: 'reagent:pearl', own: 0, bought: 0, loose: 3 });
});
