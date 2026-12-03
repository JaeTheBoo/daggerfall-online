// The play tour, the skills the server gives: a fighter, a ranger and a mage (tools/lib/playKinds.mjs) each fight to
// their kind in a cell of the open world and in a dungeon, on a real game server in this process
// (tools/lib/playStage.mjs). The uses the server counted for each go to a character's home under `ownMode`
// `skills:server` (test/skillHome.mjs), where they are the skill's only count: the fighter's Long Blade, the ranger's
// Archery and the mage's Destruction rise by what the server saw, at the page's own rule's rate, and a skill the page
// writes does not stick. Under `page` the same uses were dropped, since the page counted them itself.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { CELL, CEMETERY } from '../../tools/lib/playStage.mjs';
import { PLAYS } from '../../tools/lib/playKinds.mjs';
import { staged, skip, story, heldFoe, untilFell, recallTo, NAMES } from '../../tools/lib/playTour.mjs';
import { SKILLS } from '../../src/systems/skills.js';
import { holdAllSkills } from '../../src/net/realm/saveOwners.js';
import { stood, usesOf, valueOf, sheetOf } from '../skillHome.mjs';

const ORC = 7;
/** Each kind's own skill, and the frames of its own that the page's rule counts one use of it for. */
const KINDS = Object.freeze({
  fighter: { skill: SKILLS.LongBlade, did: ['swing'] },
  ranger: { skill: SKILLS.Archery, did: ['shot', 'volley'] },
  mage: { skill: SKILLS.Destruction, did: ['shock', 'fireStorm', 'wizardsFire', 'fireball'] },
});

/** What the server counted of skill `i` for the bot: every use it sent the bot's home. */
const counted = (stage, bot, i) => stage.events.filter((ev) => ev.ci === bot.ci && ev.k === 'use').reduce((n, ev) => n + (ev.u?.[i] ?? 0), 0);
const sum = (did, keys) => keys.reduce((n, k) => n + (did[k] ?? 0), 0);

/** The bot fights foes of the room for `ticks` at most, to its kind, until `enough` holds. Answers what it did. */
async function fights(stage, bot, kind, ticks, enough) {
  const did = {};
  bot.brain = PLAYS[kind](null, did, ...(kind === 'mage' ? [{ ward: false, holds: false }] : []));
  await stage.until(() => enough(did) || !bot.alive, ticks);
  bot.brain = null;
  bot.goal = null;
  // the last uses reach the feed at the seat's next send
  await stage.tick(80);
  return did;
}

for (const [kind, { skill, did: frames }] of Object.entries(KINDS)) {
  test(`play tour, skills: a ${kind}'s own skill rises by what the server saw in a cell and in a dungeon, and a skill its page writes does not stick`, { skip, timeout: 300_000 }, async (t) => {
    const stage = await staged(t, { heldSwings: 'server' });
    t.after(() => holdAllSkills(false));
    // the open country: a held orc, fought until it falls
    const out = await stage.enter({ name: NAMES[kind], room: CELL, character: { kind, health: 2000 } });
    const here = out.at();
    const orc = await heldFoe(stage, out, { m: ORC, at: [here[0] - 8, here[1], here[2]] });
    const did = {};
    out.brain = PLAYS[kind](() => orc.key, did, ...(kind === 'mage' ? [{ ward: false, holds: false }] : []));
    assert.ok(await untilFell(stage, orc), `the orc fell to the ${kind}: ${JSON.stringify(did)}\n${story(stage, out)}`);
    out.brain = null;
    out.goal = null;
    await stage.tick(80);
    const inCell = counted(stage, out, skill);
    // a dungeon: its own foes, fought for a while
    const down = await stage.enter({ name: `${NAMES[kind]}II`, room: CEMETERY, character: { kind, health: 2000 } });
    await stage.tick(20);
    const first = down.hostile().find((key) => stage.spotBy(down, key, 6));
    assert.ok(first && recallTo(stage, down, first, 6), `a foe of the dungeon stands where the ${kind} can be placed by it`);
    const didDown = await fights(stage, down, kind, 1200, (d) => sum(d, frames) >= 8);
    const inDungeon = counted(stage, down, skill);
    t.diagnostic(`${kind}: in the cell did ${JSON.stringify(did)}, the server counted ${inCell} of skill ${skill}; in the dungeon did ${JSON.stringify(didDown)}, counted ${inDungeon}`);
    assert.ok(inCell > 0, `the server counted the ${kind}'s skill in the cell\n${story(stage, out)}`);
    assert.ok(inDungeon > 0, `and in the dungeon\n${story(stage, down)}`);
    // the page's rule counts a use for each swing, shot or Destruction effect that went: so did the server
    assert.deepEqual([inCell, inDungeon], [sum(did, frames), sum(didDown, frames)], 'one use a swing, shot or bolt, as the page counted');

    // what the server counted, through a home that holds every skill, and through one that holds the five
    for (const mode of ['skills:server', undefined]) {
      const held = mode === 'skills:server';
      const { player, hello, ck, post } = await stood(mode);
      const a = await player(NAMES[kind]);
      const { home, ws } = await hello(a);
      const base = sheetOf(ws.ready());
      // the two bots play one character, a room after the other: one seat for the home
      const ours = stage.events.filter((ev) => (ev.ci === out.ci || ev.ci === down.ci) && ev.k === 'use');
      const evs = ours.map((ev) => ({ ...ev, ci: a.character, n: ours[0].n }));
      assert.equal((await post(evs)).body.applied, evs.length);
      // its page writes the skill to 200 and its uses past the server's, as a changed page would
      const page = { ...base, skills: [...base.skills], skillUses: [...base.skillUses] };
      page.skills[skill] = 200;
      page.skillUses[skill] = 9_000;
      await ck(home, ws, 1, page, 0);
      const kept = JSON.parse(home.held.save);
      if (held) {
        assert.equal(usesOf(kept, skill), usesOf(base, skill) + inCell + inDungeon, 'the skill\'s uses are what the server saw, once');
        assert.equal(valueOf(kept, skill), valueOf(base, skill), 'and the written value did not stick');
      } else assert.deepEqual([valueOf(kept, skill), usesOf(kept, skill)], [200, 9_000], 'under page the page\'s word stood, as before');
    }
  });
}
