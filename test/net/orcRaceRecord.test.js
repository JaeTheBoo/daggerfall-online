// @ts-check
// A realm character's race, written on its row by its first save, is what the anvil reads for the Orc's smith margin.
import '../chargenDom.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';

import { standService } from '../accountDb.mjs';
import { freshSave } from '../realmSeat.mjs';

/**
 * A new realm character's saves at seq 1 and on, each with the race given.
 * @param {Awaited<ReturnType<typeof standService>>} service @param {{ secret: string }} who
 * @param {string} name @param {Array<string | undefined>} races one save's race each
 * @returns {Promise<string>} the character's id
 */
async function savedCharacter(service, who, name, races) {
  const made = await service.call('/v1/realm/create', { name }, who.secret);
  assert.equal(made.status, 200, `${name} is made`);
  const { id, lease } = made.body;
  for (const [index, race] of races.entries()) {
    const put = await service.fetch(`https://accounts.invalid/v1/realm/${id}/data`, {
      method: 'PUT',
      headers: { authorization: `Bearer ${who.secret}`, 'x-realm-lease': lease, 'x-realm-seq': String(index + 1) },
      body: JSON.stringify(freshSave({ name, characterId: id, ...(race ? { race } : {}) })),
    });
    assert.equal(put.status, 200, `${name}'s save ${index + 1} lands`);
  }
  return id;
}

/** @param {Awaited<ReturnType<typeof standService>>} service @param {string} id */
const raceOnRow = (service, id) => service.env.DB._raw.prepare('SELECT race FROM realm_characters WHERE id = ?').get(id).race;

test('the first save writes the character\'s race on its row, and a later save never changes it', async () => {
  const service = await standService();
  const who = await service.registered('Ghorak');
  const orc = await savedCharacter(service, who, 'Ghorak', ['Orc', 'Breton']);
  assert.equal(raceOnRow(service, orc), 'Orc', 'the race the character was born');
  const redguard = await savedCharacter(service, who, 'Iszara', ['Redguard']);
  assert.equal(raceOnRow(service, redguard), 'Redguard');
});

test('a race the table lacks is refused at birth, and a save with none keeps none', async () => {
  const service = await standService();
  const who = await service.registered('Nameless');
  const made = await service.call('/v1/realm/create', { name: 'Nameless' }, who.secret);
  const put = await service.fetch(`https://accounts.invalid/v1/realm/${made.body.id}/data`, {
    method: 'PUT',
    headers: { authorization: `Bearer ${who.secret}`, 'x-realm-lease': made.body.lease, 'x-realm-seq': '1' },
    body: JSON.stringify(freshSave({ name: 'Nameless', characterId: made.body.id, race: 'Dragon' })),
  });
  assert.equal(put.status, 403);
  assert.deepEqual(await put.json(), { error: 'realm-birth' });
  assert.equal(raceOnRow(service, await savedCharacter(service, who, 'Noone', [undefined])), null);
});
