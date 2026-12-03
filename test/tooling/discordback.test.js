// The desktop app's way back from a Discord sign-in (app/lib/discordBack.cjs), on a real loopback listener: it hears
// only the sign-in it was told to expect, answers the browser a page, hands over the state and pass once, and closes;
// let go or run out, it hands over nothing.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createRequire } from 'node:module';

const require = createRequire(import.meta.url);
const { listenForDiscord, BACK_PATH } = require('../../app/lib/discordBack.cjs');
const STATE = 's'.repeat(32);
const PASS = 'p'.repeat(32);

test('the listener is on 127.0.0.1, hears its own sign-in alone, hands over its pass once, and closes', async () => {
  const listener = await listenForDiscord();
  const url = new URL(listener.back);
  assert.deepEqual([url.protocol, url.hostname, url.pathname], ['http:', '127.0.0.1', BACK_PATH]);
  const visit = (query) => fetch(`${listener.back}?${query}`);
  assert.equal((await visit(`state=${STATE}&pass=${PASS}`)).status, 404, 'nothing is heard before the sign-in is named');
  listener.expect(STATE);
  assert.equal((await visit(`state=${'t'.repeat(32)}&pass=${PASS}`)).status, 404, "another sign-in's visit is not this one");
  assert.equal((await visit(`state=${STATE}&pass=short`)).status, 404, 'a pass of the wrong shape is no pass');
  const came = await visit(`state=${STATE}&pass=${PASS}`);
  assert.equal(came.status, 200);
  assert.match(await came.text(), /Discord has answered/);   // a sign-in's or a link's: the card says which
  assert.deepEqual(await listener.received, { state: STATE, pass: PASS });
  await assert.rejects(visit(`state=${STATE}&pass=${PASS}`), 'the listener closes once it has its answer');
});

test('a listener let go, or run out, hands over nothing', async () => {
  const letGo = await listenForDiscord();
  letGo.expect(STATE);
  letGo.close();
  assert.equal(await letGo.received, null);
  const ranOut = await listenForDiscord({ waitMs: 20 });
  assert.equal(await ranOut.received, null);
  await assert.rejects(fetch(`${ranOut.back}?state=${STATE}&pass=${PASS}`));
});
