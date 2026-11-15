// Play tests of the game server's door for a page's build (src/net/pageBuild.js, game-server/src/pageGate.js): scripted
// players (tools/lib/playBot.mjs) on a stage (tools/lib/playStage.mjs), a real game server in this process reached over
// real sockets. A server deployed with a build seats a page of that build, and refuses one of an older build with its
// word, before its token is read; a server with no build seats any page. The page's half, which takes the new build
// once refused, is tested beside it (test/scenes/pagebuild.test.js).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { openStage, CEMETERY } from '../../tools/lib/playStage.mjs';
import { loadGameFiles } from '../../game-server/src/levels.js';
import { BUILD_TAG } from '../../src/buildTag.js';
import { CLOSE_OLD_PAGE, OLD_PAGE_WORD } from '../../src/net/pageBuild.js';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const files = skip ? null : loadGameFiles(ARENA2);
const OLD = 'aaaaaaaaaaaa';

async function staged(t, opts = {}) {
  const stage = await openStage({ arena2: ARENA2, files, ...opts });
  t.after(() => stage.close());
  return stage;
}

test('play, page build: a server of this build seats this build’s page, which plays, and refuses an older page with its word', { skip }, async (t) => {
  const stage = await staged(t, { build: BUILD_TAG });
  const now = await stage.enter({ name: 'Una', room: CEMETERY });
  assert.equal(now.open, true, 'the page of the server’s build is welcomed');
  await stage.tick(20);
  assert.ok(now.hostile().length > 0, 'and the server runs its room’s foes for it');
  await assert.rejects(stage.enter({ name: 'Ola', room: CEMETERY, build: OLD }), /was not welcomed/);
  const old = stage.bots.find((b) => b.name === 'Ola');
  assert.deepEqual([old.link.closed?.code, old.link.closed?.reason], [CLOSE_OLD_PAGE, OLD_PAGE_WORD], 'closed as a page of another build');
  assert.equal(stage.seat(old), null, 'and seated nowhere');
  const said = stage.lines.map((l) => l.line).filter((l) => l.startsWith('page: '));
  assert.deepEqual(said, [`page: a page of build ${OLD} was refused: this server plays build ${BUILD_TAG}`]);
  // a page that knocks again while it waits for the new build is refused again, and the log names its tag once
  await assert.rejects(stage.knock(old, CEMETERY), /was not welcomed/);
  assert.equal(stage.lines.filter((l) => l.line.startsWith('page: ')).length, 1, 'the log names each tag once');
});

test('play, page build: a page whose hello names no build is refused by a server that holds one', { skip }, async (t) => {
  const stage = await staged(t, { build: BUILD_TAG });
  await assert.rejects(stage.enter({ name: 'Ina', room: CEMETERY, build: 'not-a-tag' }), /was not welcomed/);
  const bot = stage.bots.find((b) => b.name === 'Ina');
  assert.equal(bot.link.closed?.code, CLOSE_OLD_PAGE);
});

test('play, page build: a server with no build seats a page of any build', { skip }, async (t) => {
  const stage = await staged(t);
  const old = await stage.enter({ name: 'Ola', room: CEMETERY, build: OLD });
  assert.equal(old.open, true);
});
