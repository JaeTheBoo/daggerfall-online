// Jewelcrafting as a craft of its own: the twelfth track, with the jeweler's choices off Smithing and a first-make share
// of its own; migration 0252, which starts it at 0 for everyone; and the service, where jewelry raises the new track and
// the first craft of an accessory pays again though its maker made it before the split.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';
import { DatabaseSync } from 'node:sqlite';

import {
  CRAFTS_ABOVE_JOURNEYMAN, PROFESSIONS, SPECIALISATIONS, disciplinesOf, specOk, trackOf, trackXpForRank, xpForRank,
} from '../../src/net/professionLaw.js';
import { FIRST_MAKE_SHARE, RECIPES, RECIPES_EVER, firstCraftXp, recipeById } from '../../src/net/recipeLaw.js';
import { STATION_PROFESSIONS, stationSteps } from '../../src/net/fortLaw.js';
import { standService } from '../accountDb.mjs';
import { MINT_VERSION } from '../../src/net/productRecord.js';

const MIGRATION = '0252_jewelcrafting_track.sql';
const FOLDER = new URL('../../server-account/migrations/', import.meta.url);
const EARLIER = readdirSync(FOLDER).filter((file) => file.endsWith('.sql') && file < MIGRATION).sort();
const sqlOf = (file) => readFileSync(new URL(file, FOLDER), 'utf8');

test('Jewelcrafting is a craft of its own beside Smithing, and each offers its own two choices', () => {
  assert.equal(PROFESSIONS.length, 12);
  assert.deepEqual(PROFESSIONS.filter((profession) => profession.kind === 'crafting').map((profession) => profession.id),
    ['smithing', 'jewelcrafting', 'building', 'outfitting', 'provisioning', 'alchemy', 'enchanting']);
  assert.deepEqual([trackOf('jewelcrafting'), disciplinesOf('smithing'), disciplinesOf('jewelcrafting')], ['jewelcrafting', ['smithing'], ['jewelcrafting']]);
  const choices = (track) => [50, 100].map((rank) => SPECIALISATIONS[track][rank].map((choice) => choice.id));
  assert.deepEqual(choices('smithing'), [['weaponsmith', 'armoursmith'], ['masterwright', 'quartermaster']]);
  assert.deepEqual(choices('jewelcrafting'), [['gemcutter', 'goldsmith'], ['master-jeweller', 'lapidary']]);
  assert.equal(specOk('smithing', 50, 'gemcutter'), false);
  assert.equal(CRAFTS_ABOVE_JOURNEYMAN, 3, 'it counts as one of the three crafts past Journeyman');
});

test('the first craft of an accessory pays the new track its own share, and the guild fort\'s Apothecary still helps it', () => {
  assert.equal(FIRST_MAKE_SHARE.jewelcrafting, 2000);
  assert.equal(firstCraftXp(recipeById('ring:silver')), 2000);
  assert.ok(STATION_PROFESSIONS.apothecary.includes('jewelcrafting'));
  assert.deepEqual([stationSteps('jewelcrafting', { apothecary: 2 }), stationSteps('smithing', { apothecary: 2 })], [2, 0]);
});

/** Writes a craft as the ledger keeps it: `made` its place in the ledger, `oldTrack` whether it raised Smithing. */
function writeCraft(database, { player, character, recipe, made, oldTrack = null }) {
  const mark = oldTrack === null ? ['', ''] : [', old_track', `, ${Number(oldTrack)}`];
  database.prepare(`INSERT INTO prof_crafts (player, char_id, rid, recipe, quality, count, provenance, seed, xp, first, at, n${mark[0]})
    VALUES (?, ?, ?, ?, 1, 1, ?, 7, 520, 1, 1, ''${mark[1]})`)
    .run(player, character, `before-${String(made).padStart(6, '0')}`, recipe, made.toString(16).padStart(16, '0'));
}

/** Every migration before 0252, `prepare` run on its database, then 0252. */
function migrated(prepare) {
  const database = new DatabaseSync(':memory:');
  database.exec('PRAGMA foreign_keys = OFF');
  for (const file of EARLIER) database.exec(sqlOf(file));
  prepare(database);
  database.exec(sqlOf(MIGRATION));
  return database;
}
/** The tracks 0252 leaves of `rows`, by character and track. */
function split(rows) {
  const columns = ['char_id', 'profession', 'xp', 'spec50', 'spec100', 'respec_rank', 'respec_to', 'respec_at', 'spec50_at', 'spec100_at', 'free_respec'];
  const database = migrated((before) => {
    const put = before.prepare(`INSERT INTO prof_tracks (player, updated_at, ${columns.join(', ')}) VALUES ('a', 1, ${columns.map(() => '?').join(', ')})`);
    for (const row of rows) put.run(...columns.map((column) => row[column] ?? { profession: 'smithing', xp: 0, free_respec: 0 }[column] ?? null));
  });
  const tracks = database.prepare(`SELECT ${columns.join(', ')} FROM prof_tracks`).all();
  return Object.fromEntries(tracks.map(({ char_id, profession, ...track }) => [`${char_id}|${profession}`, { ...track }]));
}
const bare = { spec50: null, spec100: null, respec_rank: null, respec_to: null, respec_at: null, spec50_at: null, spec100_at: null, free_respec: 0 };

test('0252: Smithing keeps its XP and the anvil\'s choices, the jeweler\'s come off it, and nobody starts with a Jewelcrafting track', () => {
  const tracks = split([
    { char_id: 'smith', xp: 40000, spec50: 'weaponsmith', spec100: 'masterwright', spec50_at: 7 },
    { char_id: 'jeweler', xp: 100000, spec50: 'gemcutter', spec100: 'lapidary', spec50_at: 5, spec100_at: 6 },
    { char_id: 'both', xp: 100000, spec50: 'goldsmith', spec100: 'quartermaster', spec50_at: 5, spec100_at: 6 },
    { char_id: 'stray', profession: 'jewelcrafting', xp: 30000, spec50: 'gemcutter' },
    { char_id: 'mason', profession: 'building', xp: 90000, spec50: 'carpenter' },
  ]);
  assert.deepEqual(tracks['smith|smithing'], { ...bare, xp: 40000, spec50: 'weaponsmith', spec100: 'masterwright', spec50_at: 7 });
  assert.deepEqual(tracks['jeweler|smithing'], { ...bare, xp: 100000 });
  assert.deepEqual(tracks['both|smithing'], { ...bare, xp: 100000, spec100: 'quartermaster', spec100_at: 6 });
  assert.deepEqual(tracks['mason|building'], { ...bare, xp: 90000, spec50: 'carpenter' }, 'the other tracks untouched');
  assert.deepEqual(Object.keys(tracks).filter((key) => key.endsWith('|jewelcrafting')), []);
});

test('0252: a change written for the jeweler\'s choice is dropped with its lock kept, and the anvil\'s choice it falls back to is free to change once', () => {
  const tracks = split([
    { char_id: 'to-gems', xp: 30000, spec50: 'weaponsmith', respec_rank: 50, respec_to: 'gemcutter', respec_at: 99 },
    { char_id: 'to-lapidary', xp: 100000, spec50: 'armoursmith', spec100: 'quartermaster', respec_rank: 100, respec_to: 'lapidary', respec_at: 99, free_respec: 1 },
    { char_id: 'between-gems', xp: 30000, spec50: 'goldsmith', respec_rank: 50, respec_to: 'gemcutter', respec_at: 99 },
    { char_id: 'to-anvil', xp: 30000, spec50: 'gemcutter', respec_rank: 50, respec_to: 'armoursmith', respec_at: 99 },
  ]);
  assert.deepEqual(tracks['to-gems|smithing'], { ...bare, xp: 30000, spec50: 'weaponsmith', respec_at: 99, free_respec: 1 });
  assert.deepEqual(tracks['to-lapidary|smithing'], { ...bare, xp: 100000, spec50: 'armoursmith', spec100: 'quartermaster', respec_at: 99, free_respec: 3 });
  assert.deepEqual(tracks['between-gems|smithing'], { ...bare, xp: 30000, respec_at: 99 });
  assert.deepEqual(tracks['to-anvil|smithing'], { ...bare, xp: 30000, respec_rank: 50, respec_to: 'armoursmith', respec_at: 99 }, 'a change to the anvil stands');
});

test('0252: the marked crafts are exactly the accessories', () => {
  const database = migrated((before) => {
    before.exec('BEGIN');
    RECIPES_EVER.forEach((recipe, made) => writeCraft(before, { player: 'a', character: 'c', recipe: recipe.id, made }));
    before.exec('COMMIT');
  });
  const marked = database.prepare('SELECT recipe FROM prof_crafts WHERE old_track = 1 ORDER BY recipe').all().map((row) => row.recipe);
  assert.deepEqual(marked, RECIPES_EVER.filter((recipe) => recipe.kind === 'jewel').map((recipe) => recipe.id).sort());
});

/** Mac at the service, with goods for `times` of each recipe and his tracks at `ranks`. */
async function jeweler({ ranks = {}, stock = {} } = {}) {
  const service = await standService({ PROFESSIONS_OPEN: 'on', MARKS_OPEN: 'on' });
  const database = service.env.DB._raw;
  const mac = await service.seated('Mac');
  for (const [profession, rank] of Object.entries(ranks))
    database.prepare('INSERT INTO prof_tracks (player, char_id, profession, xp, updated_at) VALUES (?, ?, ?, ?, 1)').run(mac.id, mac.character, profession, trackXpForRank(profession, rank));
  const give = database.prepare(`INSERT INTO prof_stores (player, char_id, material, origin, qty) VALUES (?, ?, ?, 'own', ?)
    ON CONFLICT (player, char_id, material, origin) DO UPDATE SET qty = qty + excluded.qty`);
  for (const [recipe, times] of Object.entries(stock)) for (const { key, n } of recipeById(recipe).inputs) give.run(mac.id, mac.character, key, n * times);
  let asked = 0;
  const craft = (recipe) => service.call('/v1/prof/craft', { character: mac.character, recipe, clean: false, mint: MINT_VERSION, name: 'Mac', rid: `split-${String(++asked).padStart(6, '0')}` }, mac.secret);
  const xpOf = (profession) => Number(database.prepare('SELECT xp FROM prof_tracks WHERE player = ? AND char_id = ? AND profession = ?').get(mac.id, mac.character, profession)?.xp ?? 0);
  return { service, database, mac, craft, xpOf };
}

test('the service: jewelry raises Jewelcrafting alone, its first craft pays once there, and one made before the split counts for nothing', async () => {
  const { service, database, mac, craft, xpOf } = await jeweler({ ranks: { smithing: 60 }, stock: { 'ring:silver:set': 3 } });
  const smithing = xpOf('smithing');
  writeCraft(database, { player: mac.id, character: mac.character, recipe: 'ring:silver', made: 1, oldTrack: true });
  const madeRings = async () => (await service.call('/v1/prof/state', { character: mac.character }, mac.secret)).body.made.crafts.filter((id) => id.startsWith('ring:'));
  assert.deepEqual(await madeRings(), [], 'the bench says the bonus is still to come');
  const first = await craft('ring:silver:set');
  assert.equal(first.status, 200, JSON.stringify(first.body));
  assert.deepEqual([first.body.first, first.body.xp, first.body.track.profession], [true, 20 + 2000, 'jewelcrafting']);
  const second = await craft('ring:silver:set');
  assert.deepEqual([second.body.first, second.body.xp], [false, 20]);
  assert.deepEqual(await madeRings(), ['ring:silver:set']);
  assert.deepEqual([xpOf('jewelcrafting'), xpOf('smithing')], [2040, smithing]);
});

test('the service: a piece asks the jeweler\'s rank, never the smith\'s, and a seventh craft takes one of the three places', async () => {
  const smith = await jeweler({ ranks: { smithing: 100 }, stock: { 'ring:gold:set': 1 } });
  assert.equal((await smith.craft('ring:gold:set')).body.error, 'prof-rank');

  const full = await jeweler({ ranks: { smithing: 60, building: 60, outfitting: 60, jewelcrafting: 50 } });
  const specialize = ({ service, mac }) => service.call('/v1/prof/specialize', { character: mac.character, profession: 'jewelcrafting' }, mac.secret);
  assert.equal((await specialize(full)).body.error, 'prof-specialize-full');
  const room = await jeweler({ ranks: { smithing: 60, building: 60, jewelcrafting: 50 } });
  const taken = await specialize(room);
  assert.deepEqual([taken.body.ok, taken.body.track.profession, taken.body.track.pastJourneyman], [true, 'jewelcrafting', true], JSON.stringify(taken.body));
  assert.equal(room.xpOf('jewelcrafting'), xpForRank(50));
});
