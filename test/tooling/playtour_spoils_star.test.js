// A fallen star's foes played on the game server (game-server/src/eventAsks.js): under GS_EVENT_ASKS=server a page's
// ask with a star's tag is held only for the star that is down, in its cell, and for a kind the star's own rolls
// stand in the wave the tag names. An honest owner's wave foe is held; a rat with the same tag is refused, and so are
// a tag for a star not down, for another cell, and for a wave the star has not. Under the default the rat is held.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { CELL, CELL_HOME } from '../../tools/lib/playStage.mjs';
import { staged, skip, story } from '../../tools/lib/playTour.mjs';
import { eventAsk } from '../../src/scenes/gsEventTag.js';
import { STAR_HOUR_MS, STAR_LIFE_MS, starKillTag, starTimes, starInWindow, starCircleSize } from '../../src/net/starfall/starfallLaw.js';
import { FESTIVALS } from '../../src/net/festivalLaw.js';
import { worldRoom } from '../../src/net/wire.js';
import { starWaveFoes, starMasterOf, starCircleFoes } from '../../src/systems/starfall/starCoven.js';
import { eventAskWrong, eventAskRefusal } from '../../game-server/src/eventAsks.js';

const RAT = 0;
/** A star of the festival whose pixel is in the stage's open-country cell. */
function starHere() {
  const n0 = Math.ceil(FESTIVALS[0].fromMs / STAR_HOUR_MS) + 5;
  for (let n = n0; n < n0 + 200; n++) {
    if (!starInWindow(n, 0)) continue;
    for (let px = 0; px < 1000; px++) for (let py = 0; py < 500; py++) if (worldRoom(px, py) === CELL) return { n, k: 0, px, py };
  }
  return null;
}

test("a star's ask, judged: the star's own kinds of a wave, its master and its circle are held; another kind, a star not down, another cell and a wave past the last are not (mutants: the kind is not read; the time is not read; the cell is not read)", () => {
  const site = starHere();
  assert.ok(site, 'a star over the cell');
  const at = starTimes(site.n, site.k).fallAt + 1000;
  const ask = (/** @type {number} */ t, /** @type {number} */ w, o = {}) => ({ t, event: { k: starKillTag({ ...site, ...o }, w), r: 0 } });
  const wave = starWaveFoes(site.n, site.k, 2, 3, 2);
  for (const t of wave) assert.equal(eventAskWrong(ask(t, 2), CELL, at), null, `wave foe ${t}`);
  assert.equal(eventAskWrong(ask(starMasterOf(3, site.k).career, 0), CELL, at), null, 'the master');
  for (const t of starCircleFoes(site.n, site.k, 1, starCircleSize(site.n), 1)) assert.equal(eventAskWrong(ask(t, 0), CELL, at), null, `circle foe ${t}`);
  assert.equal(eventAskWrong(ask(RAT, 2), CELL, at), 'no foe of the star');
  assert.equal(eventAskWrong(ask(wave[0], 2), CELL, at - 2 * STAR_HOUR_MS), 'no star down');
  assert.equal(eventAskWrong(ask(wave[0], 2), CELL, at + STAR_LIFE_MS + 60_000), 'no star down');
  assert.equal(eventAskWrong(ask(wave[0], 2), 'world:0,0', at), 'the star is elsewhere');
  assert.equal(eventAskWrong(ask(wave[0], 9), CELL, at), 'no such wave');
  // a tag of no star's shape is held as before, and under `page` or `log` nothing is refused
  assert.equal(eventAskWrong({ t: RAT, event: { k: 'raid:1:2:3', r: 0 } }, CELL, at), null);
  assert.equal(eventAskRefusal(ask(RAT, 2), CELL, at, 'page'), null);
  assert.equal(eventAskRefusal(ask(RAT, 2), CELL, at, 'log'), null);
  assert.equal(eventAskRefusal(ask(RAT, 2), CELL, at, 'server'), 'no foe of the star');
});

/** The bot's foe of kind `m` asked with tag `tag` beside it: answers the held foe once the server answered it. */
async function asked(/** @type {any} */ stage, /** @type {any} */ bot, /** @type {number} */ m, /** @type {string} */ tag) {
  const here = bot.at();
  const h = bot.standHeld({ m, at: [here[0] - 6, here[1], here[2] + 2 * bot.heldSeq], marks: eventAsk({ eventTag: tag }) }, stage.clock.now);
  await stage.until(() => h.i != null || h.refusals.length > 0, 300);
  return h;
}

for (const law of ['server', 'page']) {
  test(`a star's foes played under GS_EVENT_ASKS=${law}: the owner's wave foe is held${law === 'server' ? ', a rat with the star\'s tag is refused' : ', and so is a rat with its tag'} (mutant: the room does not ask)`, { skip, timeout: 240_000 }, async (t) => {
    const site = starHere();
    assert.ok(site, 'a star over the cell');
    const was = process.env.GS_EVENT_ASKS;
    const real = Date.now;
    const from = real();
    const fall = starTimes(site.n, site.k).fallAt + 1000;
    t.after(() => {
      Date.now = real;
      if (was === undefined) delete process.env.GS_EVENT_ASKS;
      else process.env.GS_EVENT_ASKS = was;
    });
    const stage = await staged(t);
    const bot = await stage.enter({ name: 'Brakka', room: CELL, character: { kind: 'fighter', health: 2000 }, home: CELL_HOME });
    await stage.tick(10);
    process.env.GS_EVENT_ASKS = law;
    // the star is down while the bot asks
    Date.now = () => fall + (real() - from);
    const tag = starKillTag(site, 1);
    const honest = await asked(stage, bot, starWaveFoes(site.n, site.k, 1, 1, 1)[0], tag);
    assert.ok(honest.i != null, `the wave's foe is held\n${story(stage, bot)}`);
    const rat = await asked(stage, bot, RAT, tag);
    if (law === 'server') assert.ok(rat.i == null && rat.refusals.length > 0, `the rat is refused\n${story(stage, bot)}`);
    else assert.ok(rat.i != null, `the rat is held as before\n${story(stage, bot)}`);
  });
}
