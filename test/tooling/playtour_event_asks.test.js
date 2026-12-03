// A rite's and a Brass Colossus's foes played on the game server (game-server/src/eventAsks.js), and the rite's
// breakers taken from its kills (server/src/riteKills.js). Under GS_EVENT_ASKS=server a page's ask with a rite's tag
// is held only while that circle stands, in its cell, for the Summoner or one of the day's faithful; an ask with a
// Colossus's tag only in its fissure's cell and for the Colossus's kind. Under the default both are held as before.
// Then an honest bot fells one of the faithful on the real stage, its kill goes through the relay's door to the
// circle, and its account is a breaker; a seat that says it struck and never did is not.
import { test, after } from 'node:test';
import assert from 'node:assert/strict';
import { CELL, CELL_HOME } from '../../tools/lib/playStage.mjs';
import { staged, skip, story, untilFell } from '../../tools/lib/playTour.mjs';
import { PLAYS } from '../../tools/lib/playKinds.mjs';
import { ptrStage } from '../../tools/lib/redStage.mjs';
import { closeJudges } from '../../tools/lib/redHome.mjs';
import { fakeRooms } from '../fakeRoom.mjs';
import { eventKillsForget } from '../../server/src/eventKillsMode.js';
import { eventAsk } from '../../src/scenes/gsEventTag.js';
import { riteKillTag, riteFaithfulOf, riteNativeOf, RITE_SUMMONER_CAREER, RITE_UNITS_PER_M } from '../../src/net/gate/gateRite.js';
import { gateTimes } from '../../src/net/gate/gateLaw.js';
import { colossusKillTag, MAUL_COLOSSUS_KIND } from '../../src/net/maulProof.js';
import { worldRoom, RITE_KEY } from '../../src/net/wire.js';
import { eventAskWrong, eventAskRefusal } from '../../game-server/src/eventAsks.js';

after(() => closeJudges());

const RAT = 0;
const DAY = 200;
const IN_RITE = gateTimes(DAY).omenAt + 60_000;
/** A pixel of the stage's open-country cell, and one far from it. */
const HERE = (() => {
  for (let px = 0; px < 1000; px++) for (let py = 0; py < 500; py++) if (worldRoom(px, py) === CELL) return { px, py };
  return null;
})();
const FAR = { px: 400, py: 300 };
const FAITHFUL = riteFaithfulOf(DAY).filter((m) => !m.summoner);

test("a rite's and a Colossus's asks, judged: the day's faithful at a standing circle in its cell and the Colossus at its own fissure are held; another kind, another cell, a circle not standing are not (mutants: the rite's kind, time and cell not read; the Colossus's kind and cell not read)", () => {
  assert.ok(HERE, 'a pixel of the cell');
  const rite = (/** @type {number} */ t, at = HERE, d = DAY) => ({ t, event: { k: riteKillTag(d, at.px, at.py), r: 0 } });
  const colossus = (/** @type {number} */ t, at = HERE) => ({ t, event: { k: colossusKillTag(at.px, at.py), r: 0 } });
  assert.equal(eventAskWrong(rite(RITE_SUMMONER_CAREER), CELL, IN_RITE), null, 'the Summoner');
  for (const m of FAITHFUL) assert.equal(eventAskWrong(rite(m.career), CELL, IN_RITE), null, `one of the faithful, ${m.career}`);
  assert.equal(eventAskWrong(rite(RAT), CELL, IN_RITE), 'no foe of the rite');
  assert.equal(eventAskWrong(rite(RITE_SUMMONER_CAREER), CELL, gateTimes(DAY).omenAt - 60_000), 'no rite stands');
  assert.equal(eventAskWrong(rite(RITE_SUMMONER_CAREER, FAR), CELL, IN_RITE), 'the rite is elsewhere');
  assert.equal(eventAskWrong(colossus(MAUL_COLOSSUS_KIND), CELL, IN_RITE), null, 'the Colossus at its fissure');
  assert.equal(eventAskWrong(colossus(RAT), CELL, IN_RITE), 'no Colossus');
  assert.equal(eventAskWrong(colossus(MAUL_COLOSSUS_KIND, FAR), CELL, IN_RITE), 'the fissure is elsewhere');
  for (const law of ['page', 'log']) assert.equal(eventAskRefusal(colossus(RAT), CELL, IN_RITE, law), null, law);
  assert.equal(eventAskRefusal(colossus(MAUL_COLOSSUS_KIND, FAR), CELL, IN_RITE, 'server'), 'the fissure is elsewhere');
});

/** The bot's foe of kind `m` asked with tag `tag` beside it: answers the held foe once the server answered it. */
async function asked(/** @type {any} */ stage, /** @type {any} */ bot, /** @type {number} */ m, /** @type {string} */ tag) {
  const here = bot.at();
  const h = bot.standHeld({ m, at: [here[0] - 6, here[1], here[2] + 2 * bot.heldSeq], marks: eventAsk({ eventTag: tag }) }, stage.clock.now);
  await stage.until(() => h.i != null || h.refusals.length > 0, 300);
  return h;
}

/** Date.now inside the rite's window, moving with the real clock, until `t` ends. */
function inRite(/** @type {any} */ t) {
  const real = Date.now;
  const from = real();
  Date.now = () => IN_RITE + (real() - from);
  t.after(() => {
    Date.now = real;
  });
  return () => {
    Date.now = real;
  };
}

for (const law of ['server', 'page']) {
  test(`a rite's and a Colossus's foes played under GS_EVENT_ASKS=${law}: one of the faithful and the Colossus at its fissure are held${law === 'server' ? '; a rat with the rite\'s tag and a Colossus of a far fissure are refused' : ', and so are a rat with the tag and a far fissure\'s Colossus'}`, { skip, timeout: 240_000 }, async (t) => {
    const was = process.env.GS_EVENT_ASKS;
    t.after(() => {
      if (was === undefined) delete process.env.GS_EVENT_ASKS;
      else process.env.GS_EVENT_ASKS = was;
    });
    const stage = await staged(t);
    const bot = await stage.enter({ name: 'Brakka', room: CELL, character: { kind: 'fighter', health: 2000 }, home: CELL_HOME });
    await stage.tick(10);
    process.env.GS_EVENT_ASKS = law;
    inRite(t);
    const tag = riteKillTag(DAY, HERE.px, HERE.py);
    const held = [await asked(stage, bot, FAITHFUL[0].career, tag), await asked(stage, bot, MAUL_COLOSSUS_KIND, colossusKillTag(HERE.px, HERE.py))];
    assert.ok(held.every((h) => h.i != null), `the honest foes are held\n${story(stage, bot)}`);
    const cheats = [await asked(stage, bot, RAT, tag), await asked(stage, bot, MAUL_COLOSSUS_KIND, colossusKillTag(FAR.px, FAR.py))];
    if (law === 'server') assert.ok(cheats.every((h) => h.i == null && h.refusals.length > 0), `the forged tags are refused\n${story(stage, bot)}`);
    else assert.ok(cheats.every((h) => h.i != null), `held as before\n${story(stage, bot)}`);
  });
}

test("a rite's breakers on the real stage: the bot whose blows the game server saw fell one of the faithful is listed, through the relay's door; a seat that only says it struck is not (mutant: the word's s read)", { skip, timeout: 480_000 }, async (t) => {
  const was = process.env.GS_EVENT_ASKS;
  process.env.GS_EVENT_ASKS = 'server';
  t.after(() => {
    if (was === undefined) delete process.env.GS_EVENT_ASKS;
    else process.env.GS_EVENT_ASKS = was;
  });
  const ptr = await ptrStage(/** @type {string} */ (process.env.ARENA2_PATH));
  t.after(() => ptr.done());
  const { stage } = ptr;
  const bot = await ptr.enter({ name: 'Brakka', room: CELL, character: { kind: 'fighter', health: 2000 }, home: CELL_HOME });
  await stage.tick(10);
  const tag = riteKillTag(DAY, HERE.px, HERE.py);
  const unpin = inRite(t);
  const h = await asked(stage, bot, FAITHFUL[0].career, tag);
  unpin();
  assert.ok(h.i != null, `one of the faithful is held\n${story(stage, bot)}`);
  bot.brain = PLAYS.fighter(() => h.key, {});
  const fell = await untilFell(stage, h, 2400);
  bot.brain = null;
  await stage.tick(20);
  assert.ok(fell, `the foe fell\n${story(stage, bot)}`);
  const told = stage.events.find((/** @type {any} */ ev) => ev.ci === bot.ci && ev.k === 'kill' && ev.e === tag);
  assert.ok(told?.a, 'the game server told the kill with its striker');
  // the circle's cell, its clock in the rite's window while the kill is handed on and the idle seat speaks
  inRite(t);
  eventKillsForget();
  const world = fakeRooms({ now: () => Date.now(), vars: { EVENT_KILLS: 'server' } });
  const cell = world.room(CELL);
  ptr.realm.env.ROOMS = world.ROOMS;
  t.after(() => {
    delete ptr.realm.env.ROOMS;
  });
  const got = await ptr.handOn(bot);
  const circle = () => cell.store.get(RITE_KEY)?.c?.[`${HERE.px},${HERE.py}`] ?? null;
  assert.deepEqual(Object.keys(circle()?.h ?? {}), [told.a], `the striker is the circle's breaker; the door said ${JSON.stringify(got.door)}`);
  const [nx, nz] = riteNativeOf(DAY, HERE.px, HERE.py);
  const ws = cell.connect();
  await cell.hello(ws, 'idle', { x: nx + 3 * RITE_UNITS_PER_M, y: 0, z: nz, yaw: 0, pitch: 0 }, { tokenSub: 'acct-idle' });
  await cell.raw(ws, JSON.stringify({ t: 'rite', d: DAY, px: HERE.px, py: HERE.py, s: 1, f: 0 }));
  assert.deepEqual(Object.keys(circle().h), [told.a], 'the idle seat is not listed');
});
