// @ts-check
// The page hands the player's sign-in only to a realm's own relay or game server, or to one on this machine. A link's
// ?server= or the Relay setting that names any other relay is never joined, and the page plays on its realm's own.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createRequire } from 'node:module';
import { REALM_HOSTS, isRealmServer, firstRealmServer } from '../../src/net/realmHosts.js';
import { REALM_HOSTS as BOX_REALM_HOSTS } from '../../infra/realm/realms.mjs';
import { realmRelayOf } from '../../src/scenes/realmHomeHost.js';
import { DEFAULT_SERVER } from '../../src/net/online.js';
import { getPref, setPref } from '../../src/systems/uiPrefs.js';

const require = createRequire(import.meta.url);
const { REALMS: APP_REALMS } = require('../../app/lib/realm.cjs');

/** A page's query, as realmRelayOf reads it. @param {string} query */
const linkOf = (query) => {
  const params = new URLSearchParams(query);
  return { get: (/** @type {string} */ name) => params.get(name) };
};

test('a realm\'s own relay and game server take the sign-in over wss, and a server on this machine does too', () => {
  for (const hosts of Object.values(REALM_HOSTS)) {
    assert.equal(isRealmServer(`wss://${hosts.relay}`, 'relay'), true, hosts.relay);
    assert.equal(isRealmServer(`wss://${hosts.gameServer}`, 'gameServer'), true, hosts.gameServer);
    assert.equal(isRealmServer(`wss://${hosts.gameServer}`, 'relay'), false, 'a game server is no relay');
    assert.equal(isRealmServer(`wss://${hosts.relay}`, 'gameServer'), false, 'a relay is no game server');
    assert.equal(isRealmServer(`ws://${hosts.relay}`, 'relay'), false, 'never in the clear');
  }
  for (const local of ['ws://localhost:8787', 'ws://127.0.0.1:7777', 'wss://localhost']) {
    assert.equal(isRealmServer(local, 'relay'), true, local);
    assert.equal(isRealmServer(local, 'gameServer'), true, local);
  }
});

test('every other address is refused, however it is dressed', () => {
  const refused = [
    'wss://evil.example',
    'wss://relay.daggerfalljs.dev.evil.example',
    'wss://relay.daggerfalljs.dev@evil.example',
    'wss://evil.example/relay.daggerfalljs.dev',
    'wss://evil.example/?gs=wss://gs.daggerfalljs.dev',
    'https://relay.daggerfalljs.dev',
    'http://localhost:8787',
    'ws://192.168.1.20:7777',
    'not an address',
    '',
    null,
    undefined,
    42,
  ];
  for (const address of refused) {
    assert.equal(isRealmServer(address, 'relay'), false, `relay ${String(address)}`);
    assert.equal(isRealmServer(address, 'gameServer'), false, `game server ${String(address)}`);
  }
});

test('the first candidate the page may trust wins, and none is null', () => {
  const beta = `wss://${REALM_HOSTS.beta.relay}`;
  assert.equal(firstRealmServer(['wss://evil.example', beta, 'ws://localhost:8787'], 'relay'), beta);
  assert.equal(firstRealmServer(['wss://evil.example', null, ''], 'relay'), null);
});

test('the page plays on a realm\'s own relay: a link or a setting that names another is passed over', () => {
  const kept = getPref('onlineServer');
  try {
    setPref('onlineServer', '');
    assert.equal(realmRelayOf(linkOf('server=wss://evil.example')), DEFAULT_SERVER, 'a link to a stranger');
    assert.equal(realmRelayOf(linkOf('')), DEFAULT_SERVER);
    assert.equal(realmRelayOf(linkOf(`server=wss://${REALM_HOSTS.beta.relay}`)), `wss://${REALM_HOSTS.beta.relay}`);
    assert.equal(realmRelayOf(linkOf('server=ws://localhost:8787')), 'ws://localhost:8787');
    setPref('onlineServer', 'wss://evil.example');
    assert.equal(realmRelayOf(linkOf('')), DEFAULT_SERVER, 'a Relay setting that names a stranger');
    setPref('onlineServer', `wss://${REALM_HOSTS.beta.relay}`);
    assert.equal(realmRelayOf(linkOf('server=wss://evil.example')), `wss://${REALM_HOSTS.beta.relay}`, 'the setting stands where the link cannot');
  } finally {
    setPref('onlineServer', kept);
  }
});

test('the boxes, the page and the desktop\'s test realm name the same servers', () => {
  assert.equal(BOX_REALM_HOSTS, REALM_HOSTS, 'one table');
  for (const realm of Object.values(APP_REALMS)) {
    assert.equal(isRealmServer(realm.relay, 'relay'), true, `${realm.id}'s relay`);
    assert.equal(isRealmServer(realm.gameServer, 'gameServer'), true, `${realm.id}'s game server`);
  }
});
