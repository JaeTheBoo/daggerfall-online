// A FIRST SAVE NAMES ITS OWN CHARACTER (server-account/src/realm.js firstSaveRefusal). The level roll is seeded from the
// character's id, so the page never picks that id at birth: a first save whose characterId is not its row's is refused
// before a byte lands, a newborn's and a customs character's alike. Every honest first save names it: a birth makes
// the realm's character before its save (scenes/world.js realmCreateLegacy), customs stamps its copy (ui/enhanced/
// enhancedMenu.js customsNow), and the snapshot keeps the field. The real Worker over the real migrations.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { standService } from '../accountDb.mjs';
import { freshSave } from '../realmSeat.mjs';
import { firstSaveRefusal } from '../../server-account/src/realm.js';
import { lawfulBirth } from '../../tools/lib/lawfulBirth.mjs';

const src = (path) => readFileSync(new URL(`../../${path}`, import.meta.url), 'utf8').replace(/\r\n/g, '\n');
const born = { name: 'Newborn', goldPieces: 100, items: [], ...lawfulBirth() };
const ROW = { id: 'r1', origin_id: null };
const law = (characterId, row = ROW, options = {}) => firstSaveRefusal(JSON.stringify({ ...born, characterId }), row, options);

test("the law: a newborn's first save naming its own row lands; another's, none, or a row with none is 'realm-birth'", () => {
  assert.equal(law('r1'), null);
  for (const characterId of ['r2', 'R1', ' r1', undefined, null, '', 1, ['r1'], { id: 'r1' }]) {
    assert.deepEqual(law(characterId), { error: 'realm-birth' }, JSON.stringify(characterId) ?? 'absent');
  }
  assert.deepEqual(law(undefined, { origin_id: null }), { error: 'realm-birth' }, 'a row with no id names nothing');
  assert.deepEqual(law('', { id: '', origin_id: null }), { error: 'realm-birth' }, 'an empty id is none');
  const heir = { career: born.career, careerIndex: born.careerIndex, stats: born.stats };
  assert.equal(law('r1', ROW, { heir }), null);
  assert.deepEqual(law('r2', ROW, { heir }), { error: 'realm-birth' }, 'an heir names its own too');
});

test("the law: a customs character's first save names its realm id, not its offline one", () => {
  const row = { id: 'r1', origin_id: 'offline-1', summary: JSON.stringify({ level: 1 }) };
  assert.equal(law('r1', row, { customsOpen: true }), null);
  assert.deepEqual(law('offline-1', row, { customsOpen: true }), { error: 'customs-allowance' });
  assert.deepEqual(law(undefined, row, { customsOpen: true }), { error: 'customs-allowance' });
});

test("the service: a first save naming another character, or none, is refused and lands nothing; its own lands", async () => {
  const service = await standService();
  const guest = await service.guest();
  const make = async (name) => (await service.call('/v1/realm/create', { name }, guest.secret)).body;
  const sibling = await make('Sibling');
  const made = await make('Newborn'); // made last, so the lease is its own
  const put = async (save) => {
    const res = await service.fetch(`https://accounts.invalid/v1/realm/${made.id}/data`, {
      method: 'PUT',
      body: JSON.stringify(save),
      headers: { authorization: `Bearer ${guest.secret}`, 'x-realm-lease': made.lease, 'x-realm-seq': '1' },
    });
    return [res.status, (await res.json().catch(() => null))?.error ?? null];
  };
  for (const characterId of [sibling.id, 'r-the-page-picked', undefined]) {
    assert.deepEqual(await put(freshSave({ name: 'Newborn', characterId })), [403, 'realm-birth'], String(characterId));
  }
  const row = service.env.DB._raw.prepare('SELECT seq, bytes FROM realm_characters WHERE id = ?').get(made.id);
  assert.deepEqual([row.seq, row.bytes], [0, 0], 'nothing landed');
  assert.deepEqual(await put(freshSave({ name: 'Newborn', characterId: made.id })), [200, null]);
});

test('every honest first save names its character: made before it is saved, the id stamped, the snapshot keeping it', () => {
  const world = src('src/scenes/world.js');
  const body = (head) => world.slice(world.indexOf(head), world.indexOf('\n  }\n', world.indexOf(head)));
  for (const birth of ['async function realmBirth()', 'async function legacyRealmBirth(host)']) {
    const at = body(birth);
    const made = at.indexOf('const made = await realmCreateLegacy(io);');
    assert.ok(made > 0 && at.indexOf('realmFirstSave(io, made)') > made, `${birth}: the realm's character made, then saved`);
  }
  const make = body('async function realmCreateLegacy(io)');
  const stamped = make.indexOf('playerEntity.characterId = made.data.id;');
  assert.ok(stamped > make.indexOf('made = await realmCreate(io,') && stamped < make.indexOf('return made;'), "the entity takes the realm's id");
  assert.match(body('async function realmFirstSave(io, made)'), /worldQuickSave\(QUICK_SAVE_NAME, \{ quiet: true, sink \}\);/, 'saved from the entity');
  const customs = src('src/ui/enhanced/enhancedMenu.js');
  const crossing = customs.slice(customs.indexOf('function customsNow(save)'));
  assert.ok(crossing.indexOf('copy.characterId = made.data.id;') < crossing.indexOf('await realmPut(io, made.data.id, { lease: made.data.lease, seq: 1,'), "customs' copy names the realm's id");
  assert.match(src('src/systems/save/save.js'), /const ENTITY_FIELDS = \[[^\]]*\n\s*'characterId',/, 'the snapshot keeps the id');
});
