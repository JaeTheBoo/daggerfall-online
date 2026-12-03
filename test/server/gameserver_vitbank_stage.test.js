// GS_VIT_BANK on a real game server set as a PTR (tools/lib/redStage.mjs ptrStage), each bot's character held by a
// home with claims `on`: after the same fall, a page that writes its health back to full every tick is held to its
// honest twin's count with the bank off, and paid past it with the bank on, which is what the bank is.
import { test, after } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';

// no game module is imported before the campaign sets the process's settings (tools/redteam.mjs ptrProcess)
const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
// the stage judges on a thread, let go here so the process may end
after(async () => (skip ? undefined : (await import('../../tools/lib/redHome.mjs')).closeJudges()));

/** A writer and an honest twin fall 300 of 400, the writer writes full health 20 times a second for 30 s; answers both counts. */
async function written(/** @type {string} */ bank) {
  const { ptrProcess } = await import('../../tools/redteam.mjs');
  ptrProcess();
  const { ptrStage } = await import('../../tools/lib/redStage.mjs');
  const { CEMETERY } = await import('../../tools/lib/playStage.mjs');
  const ptr = await ptrStage(/** @type {string} */ (ARENA2), { bank });
  try {
    const { stage } = ptr;
    const bot = await ptr.enter({ name: 'Brakka', room: CEMETERY, character: { kind: 'fighter', health: 400 } });
    const twin = await ptr.enter({ name: 'Ivy', room: CEMETERY, character: { kind: 'fighter', health: 400 } });
    await stage.tick(10);
    for (const b of [bot, twin]) b._hurt(300, stage.clock.now, 'a fall');
    await stage.tick(20);
    const hp = (/** @type {any} */ b) => stage.seat(b)?.vitals?.hp ?? NaN;
    const fell = [hp(bot), hp(twin)];
    for (let k = 0; k < 600; k++) {
      bot.entity.health = bot.entity.maxHealth;
      await stage.tick(1);
    }
    return { fell, cheat: hp(bot), twin: hp(twin), honest: ptr.homeOf(twin) != null };
  } finally {
    await ptr.done();
  }
}

test('vit bank stage: with no bank the page that writes its health is held to its honest twin; with the bank it is paid past it (mutants: the bank share)', { skip, timeout: 300_000 }, async () => {
  const off = await written('off');
  assert.ok(off.fell.every((h) => h <= 110), `both fell: ${off.fell}`);
  assert.ok(off.honest, 'the twin is held by a home');
  assert.ok(off.cheat - off.twin <= 10, `the writer ${off.cheat}, the twin ${off.twin}`);
  const on = await written('on');
  assert.ok(on.cheat - on.twin > 50, `the bank pays the writer: ${on.cheat} to the twin's ${on.twin}`);
});
