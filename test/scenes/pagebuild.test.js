// The page's half of the game server's door for a page's build (src/net/pageBuild.js): the real shadow host says its
// build in its hello, and a close that calls it old asks the site for the new one (ui/updateScreen.js pageOutdated),
// which starts the forced update whatever the auto-update switch says, and nothing while the site still serves this
// build. The server's half is played in test/tooling/playpagebuild.test.js.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { PlayerMotor } from '../../src/player/motor.js';
import { colliderOfPlace } from '../../game-server/src/places.js';
import { createGsShadowHost } from '../../src/scenes/gsShadowHost.js';
import { BUILD_TAG } from '../../src/buildTag.js';
import { CLOSE_OLD_PAGE, OLD_PAGE_WORD, samePageBuild, pageBuildOf, buildTagOk } from '../../src/net/pageBuild.js';
import { pageOutdated, forcedUpdateRunning, resetForcedUpdate, OLD_PAGE_ASK_MS } from '../../src/ui/updateScreen.js';
import { resetUpdateNotice } from '../../src/net/updateNotice.js';
import { getPref } from '../../src/systems/uiPrefs.js';

const DUNGEON = 'dungeon:m123';
const STATS = { speed: 50, running: 30, swimming: 30 };
const floor = () => colliderOfPlace({ v: 1, room: DUNGEON, buckets: [{ key: 'floor', tris: [-60, 0, -60, 60, 0, -60, 60, 0, 60, -60, 0, -60, 60, 0, 60, -60, 0, 60] }] });
const NEWER = 'bbbbbbbbbbbb';

class FakeSocket {
  static last = null;
  constructor(url) {
    this.url = url;
    this.sent = [];
    FakeSocket.last = this;
  }
  send(s) { this.sent.push(JSON.parse(s)); }
  close() {}
}

/** The site, serving a built page of build `tag`, and the asks it heard. */
function site(t, tag) {
  const asked = [];
  const was = { fetch: globalThis.fetch, location: globalThis.location, document: globalThis.document };
  const el = () => ({ style: {}, remove() {}, append() {}, addEventListener() {} });
  globalThis.document = { createElement: el, body: { append() {} } };
  globalThis.location = { href: 'https://beta.example/play/' };
  globalThis.fetch = async (url, init) => {
    asked.push({ url, cache: init?.cache });
    return { ok: true, text: async () => `<html><head><meta name="build-tag" content="${tag.now}"></head></html>` };
  };
  resetForcedUpdate();
  resetUpdateNotice();
  t.after(() => {
    resetForcedUpdate();
    resetUpdateNotice();
    Object.assign(globalThis, was);
  });
  return asked;
}

const settle = () => new Promise((r) => setImmediate(r));

test('page build: a tag is a commit’s short hash; a server with none seats every page, and one with a build only a page of it', () => {
  assert.equal(buildTagOk(BUILD_TAG), true, 'the bundle’s own tag is one');
  for (const bad of ['', 'zz12345', 'abc', 'A1B2C3D4', null, 7]) assert.equal(buildTagOk(bad), false, String(bad));
  assert.equal(pageBuildOf(undefined), null);
  assert.equal(pageBuildOf('x'), null, 'a setting that is no tag holds no build');
  const commit = '92d3b4704e41' + '5bb0'.repeat(7);
  assert.equal(pageBuildOf(commit), commit, 'the whole commit, as the stack names it');
  assert.equal(samePageBuild(commit, '92d3b4704e41'), true, 'holds the page of its first twelve digits');
  assert.equal(samePageBuild(null, 'aaaaaaa'), true);
  assert.equal(samePageBuild(null, undefined), true);
  assert.equal(samePageBuild('92d3b4704e41', '92d3b4704e41'), true);
  assert.equal(samePageBuild('92d3b4704e41', '92d3b4704e415bb0'), true, 'git may shorten a commit to more digits on one side');
  assert.equal(samePageBuild('92d3b4704e41', '3737574395aa'), false);
  assert.equal(samePageBuild('92d3b4704e41', undefined), false, 'a page that names no build is no page of it');
});

test('page build: the shadow host says its build in its hello, and a server’s word that it is old takes the new build', async (t) => {
  const tag = { now: BUILD_TAG };
  const asked = site(t, tag);
  assert.equal(getPref('autoUpdates'), false, 'with the auto-update switch off, as it starts');
  const motor = new PlayerMotor(floor(), STATS);
  motor.spawn(0, 0, 0);
  const lines = [];
  let clock = 0;
  createGsShadowHost(motor, () => ({ room: DUNGEON, mintToken: async () => 'tok' }), { mode: 'dungeon', dungeonCtx: { actions: { collectSaveData: () => [], applyRemote() {} } } }, { url: 'ws://gs:8790', WebSocketImpl: FakeSocket, now: () => clock, log: (l) => lines.push(l) });
  motor.update(1 / 60, { forward: 0, strafe: 0 }, 0);
  await settle();
  const sock = FakeSocket.last;
  sock.onopen();
  await settle();
  assert.equal(sock.sent[0]?.t, 'hello');
  assert.equal(sock.sent[0].bt, BUILD_TAG, 'the hello names the page’s own build');
  // a deploy part-way: the server is of a newer build, the site still serves this one
  sock.onclose({ code: CLOSE_OLD_PAGE, reason: OLD_PAGE_WORD });
  await settle();
  await settle();
  assert.equal(asked.length, 1, 'the site is asked at once');
  assert.equal(asked[0].cache, 'no-store', 'past the cache the page came out of');
  assert.equal(forcedUpdateRunning(), false, 'and while it serves this build nothing reloads');
  assert.match(lines.join('\n'), /close 4005 this game is out of date/);
  // the new page reaches the site; the next refused knock asks again, once its wait is spent
  tag.now = NEWER;
  assert.equal(pageOutdated(Date.now()), false, 'a knock inside the wait asks nothing');
  assert.equal(pageOutdated(Date.now() + OLD_PAGE_ASK_MS), true);
  await settle();
  await settle();
  assert.equal(asked.length, 2);
  assert.equal(forcedUpdateRunning(), true, 'the new build starts the forced update, though the switch is off');
});
