// The play tour, skills, levels and Renown as the server gives them: bots on a real game server in this process
// (tools/lib/playStage.mjs) and a character's home under `ownMode` `skills:server` (test/skillHome.mjs). A held
// foe's first meeting is the server's language roll (game-server/src/seatDeeds.js heldTongue): the page sees the foe
// detect its player and says so, the server rolls the check and counts the tongue, and a meeting told again, of a
// foe the server senses itself, or of no foe at all is no roll.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { CELL, CEMETERY } from '../../tools/lib/playStage.mjs';
import { staged, skip, story, heldFoe } from '../../tools/lib/playTour.mjs';
import { SKILLS } from '../../src/systems/skills.js';
import { holdAllSkills } from '../../src/net/realm/saveOwners.js';
import { stood, usesOf, sheetOf } from '../skillHome.mjs';

const S = SKILLS;
const ORC = 7;

/** What the server counted of skill `i` for the bot: every use it sent the bot's home. */
const counted = (stage, bot, i) => stage.events.filter((ev) => ev.ci === bot.ci && ev.k === 'use').reduce((n, ev) => n + (ev.u?.[i] ?? 0), 0);
/** The server's answers to the bot's meetings, by the bot's number for each. */
const tongues = (bot) => new Map(bot.heardLog.map((h) => h.f).filter((f) => f?.t === 'deed' && f.k === 'tg').map((f) => [f.q, f]));

test('play tour, levels: a held orc\'s first meeting is the server\'s Orcish roll and count; told twice, of a foe the server senses or of none, it is no roll; the home folds the count', { skip, timeout: 300_000 }, async (t) => {
  const stage = await staged(t, {});
  t.after(() => holdAllSkills(false));
  const bot = await stage.enter({ name: 'Grusk', room: CELL, character: { level: 10, skill: 60, health: 2000 } });
  await stage.tick(20);
  const here = bot.at();
  const orc = await heldFoe(stage, bot, { m: ORC, at: [here[0] + 6, here[1], here[2]], leads: 'stay' });
  const send = (/** @type {object} */ f) => bot.send({ t: 'deed', ...f });
  send({ k: 'tg', q: 1, i: orc.i, xs: 1 });
  // the cheat's: the same meeting again, a foe the room does not hold
  send({ k: 'tg', q: 2, i: orc.i, xs: 1 });
  send({ k: 'tg', q: 3, i: 999_999, xs: 1 });
  await stage.tick(80);
  const said = tongues(bot);
  t.diagnostic(`meetings: ${JSON.stringify([...said.values()])}`);
  const first = said.get(1);
  assert.ok(first && (first.ok === 0 || first.ok === 1) && first.s === S.Orcish && first.no === undefined, `the meeting was rolled by the server in Orcish\n${story(stage, bot)}`);
  assert.equal(said.get(2)?.no, 1, 'a foe met before is no roll');
  assert.equal(said.get(3)?.no, 1, 'no foe is no roll');
  const orcish = counted(stage, bot, S.Orcish);
  assert.equal(orcish, first.ok === 1 ? 3 : 1, 'three uses for a foe talked down, one for a tongue tried, as DFU tallies it');
  if (first.ok === 1) assert.equal(stage.serverFoe(bot.room, orc.key)?.ai.isHostile, false, 'and the server calmed its foe');

  // a dungeon's own foes are the server's brains: their meetings are its own, and a page's word of one is none
  const down = await stage.enter({ name: 'GruskII', room: CEMETERY, character: { level: 10, skill: 60, health: 2000 } });
  await stage.tick(20);
  down.send({ t: 'deed', k: 'tg', q: 4, i: 0 });
  await stage.tick(20);
  assert.equal(tongues(down).get(4)?.no, 1, 'a layout foe\'s meeting is the server\'s own');

  // the count through a home that holds every skill, and through one that holds the five
  for (const mode of ['skills:server', undefined]) {
    const { player, hello, ck, post } = await stood(mode);
    const a = await player('Grusk');
    const { home, ws } = await hello(a);
    const base = sheetOf(ws.ready());
    const ours = stage.events.filter((ev) => ev.ci === bot.ci && ev.k === 'use');
    const evs = ours.map((ev) => ({ ...ev, ci: a.character, n: ours[0].n }));
    assert.equal((await post(evs)).body.applied, evs.length);
    // its page writes Orcish uses of its own
    const page = { ...base, skillUses: [...base.skillUses] };
    page.skillUses[S.Orcish] = 5_000;
    await ck(home, ws, 1, page, 0);
    const kept = JSON.parse(home.held.save);
    if (mode) assert.equal(usesOf(kept, S.Orcish), usesOf(base, S.Orcish) + orcish, 'Orcish rose by what the server counted, and the page\'s uses did not stick');
    else assert.equal(usesOf(kept, S.Orcish), 5_000, 'under page the page\'s count stood, as before');
  }
});
