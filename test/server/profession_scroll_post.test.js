// @ts-check
// The Alchemy letter: migration 0250 is the tool's own statement, its record is the Profession Scroll the shop sends,
// and run over the accounts that stand it sends one scroll to each registered account, which a claim puts in the pack.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';

import { standService } from '../accountDb.mjs';
import { seatRealm } from '../realmSeat.mjs';
import { postBoxOf } from '../../server-account/src/post.js';
import { POST_BODY_MAX, POST_SUBJECT_MAX } from '../../src/net/postLaw.js';
import { scrollOfItem, scrollRecord, scrollsHeld } from '../../src/net/scrollLaw.js';
import { stringBreach } from '../../tools/plainText.mjs';
import {
  PROFESSION_SCROLL_POST,
  PROFESSION_SCROLL_POST_RECORD,
  professionScrollPostSql,
} from '../../tools/sendServerPost.mjs';

const readRepoFile = (/** @type {string} */ path) => readFileSync(new URL(`../../${path}`, import.meta.url), 'utf8');
const TOOL = fileURLToPath(new URL('../../tools/sendServerPost.mjs', import.meta.url));
const MIGRATION = readRepoFile('server-account/migrations/0250_profession_scroll_post.sql');

test('Alchemy letter: migration 0250 is the tool\'s statement, to every registered account, holding one Profession Scroll in plain words', () => {
  const statement = MIGRATION.split('\n').filter((line) => !line.startsWith('--')).join('\n').trim();
  assert.equal(statement, professionScrollPostSql(), 'the tool\'s statement, as it prints it');
  assert.equal(execFileSync(process.execPath, [TOOL, '--migration', 'profession-scroll'], { encoding: 'utf8' }), `${professionScrollPostSql()}\n`);
  assert.doesNotMatch(statement, /handle_lc IN/, 'no account left out');

  const scroll = JSON.parse(PROFESSION_SCROLL_POST_RECORD);
  assert.deepEqual(scroll, scrollRecord('profession'), 'the record a bought scroll\'s letter holds');
  assert.equal(scrollOfItem(scroll)?.kind, 'profession');
  assert.equal(scroll.stackCount, 1, 'one scroll');

  assert.deepEqual([PROFESSION_SCROLL_POST.batch, PROFESSION_SCROLL_POST.sender], ['alchemy-profession-scroll', 'The DFO Team']);
  assert.ok(PROFESSION_SCROLL_POST.subject.length <= POST_SUBJECT_MAX && PROFESSION_SCROLL_POST.body.length <= POST_BODY_MAX);
  for (const paragraph of PROFESSION_SCROLL_POST.body.split('\n\n')) assert.equal(stringBreach(paragraph), null, `plain text: ${paragraph}`);
});

test('Alchemy letter over the accounts that stand: one scroll each, never a guest or an account made after, run again sends nothing, and a claim puts the scroll in the character\'s pack', async () => {
  const service = await standService();
  const raw = service.env.DB._raw;
  const ann = await service.registered('Ann'), bob = await service.registered('Bob');
  const guest = await service.guest();
  raw.exec(MIGRATION);
  raw.exec(MIGRATION);
  const later = await service.registered('Later');

  const letters = raw.prepare('SELECT id, to_id, sender, item FROM server_post WHERE batch = ?').all(PROFESSION_SCROLL_POST.batch);
  assert.ok(guest.id && later.id);
  assert.deepEqual(letters.map((letter) => letter.to_id).sort(), [ann.id, bob.id].sort(), 'each registered account once: no guest, none made after');
  assert.ok(letters.every((letter) => letter.sender === 'The DFO Team' && letter.item === PROFESSION_SCROLL_POST_RECORD));

  const box = await postBoxOf({ db: service.env.DB }, { id: ann.id });
  assert.deepEqual([box.post[0].from, box.post[0].subject, box.post[0].item?.name, box.unclaimed], ['The DFO Team', PROFESSION_SCROLL_POST.subject, 'Profession Scroll', 1]);

  const realmCharacter = await seatRealm(service.env, ann.secret, 'Ann', { name: 'Ann', level: 5, goldPieces: 10, items: [] });
  const annLetter = letters.find((letter) => letter.to_id === ann.id);
  const claim = await service.call('/v1/post/claim', { id: annLetter.id, character: realmCharacter.id, realm: realmCharacter.at() }, ann.secret);
  assert.equal(claim.status, 200, JSON.stringify(claim.body));
  const row = raw.prepare('SELECT obj FROM realm_characters WHERE id = ?').get(realmCharacter.id);
  const record = JSON.parse(new TextDecoder().decode(service.env.SAVES._map.get(row.obj)));
  assert.equal(scrollsHeld(record.items, 'profession'), 1, 'the scroll in the character\'s pack');
});
