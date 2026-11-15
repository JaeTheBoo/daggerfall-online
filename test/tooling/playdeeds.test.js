// The play tour, the uses a page alone saw before: a thief on a real game server in this process (tools/lib/
// playStage.mjs) picks pockets, talks in both tones, pleads, picks a front door and lifts a held foe's purse, and the
// server rolls each pocket and counts each skill as the game tallies it (game-server/src/seatDeeds.js). Its home
// under `ownMode` `skills:server` (test/skillHome.mjs) folds those uses with the night it takes (Medical) and the
// trade it prices (Mercantile), and they are the skills' only count: each rises as the page's own tally rose before,
// and a skill the page writes does not stick. Under `page` the server's count is dropped, as the page counts itself.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { CELL } from '../../tools/lib/playStage.mjs';
import { staged, skip, story, heldFoe } from '../../tools/lib/playTour.mjs';
import { SKILLS } from '../../src/systems/skills.js';
import { holdAllSkills } from '../../src/net/realm/saveOwners.js';
import { BUILDING_TYPES } from '../../src/world/buildingNames.js';
import { stacks } from '../../src/net/realm/pieceBook.js';
import { STOCK_PATH } from '../../src/net/realm/stockBook.js';
import { createStock } from '../../game-server/src/stock.js';
import { stockRolledBody } from '../../game-server/src/stockRolls.js';
import { calculatePickpocketingChance } from '../../src/combat/formulas.js';
import { NIGHT_MEDICAL_USES } from '../../server/src/homeSkills.js';
import { stood, usesOf, valueOf, sheetOf } from '../skillHome.mjs';

const S = SKILLS;
/** A class foe: a thief's mark among the held foes (enemyBasics.js, 128 and up are classes). */
const BARD = 129;
const SHOP = 'interior:m4242.7';
const SHELF = { k: 'shelf', i: 1, bt: BUILDING_TYPES.Armorer };

/** What the server counted of skill `i` for the bot: every use it sent the bot's home. */
const counted = (stage, bot, i) => stage.events.filter((ev) => ev.ci === bot.ci && ev.k === 'use').reduce((n, ev) => n + (ev.u?.[i] ?? 0), 0);
/** The server's answers to the bot's pockets, by the bot's number for each. */
const answers = (bot) => new Map(bot.heardLog.map((h) => h.f).filter((f) => f?.t === 'deed' && f.k === 'pp').map((f) => [f.q, f]));

test('play tour, deeds: a thief\'s pockets are the server\'s roll, and Pickpocket, Etiquette, Streetwise and Lockpicking rise by what the server counted; a written skill does not stick', { skip, timeout: 300_000 }, async (t) => {
  const stage = await staged(t, {});
  t.after(() => holdAllSkills(false));
  const thief = await stage.enter({ name: 'Quill', room: CELL, character: { level: 10, skill: 60, health: 2000 } });
  await stage.tick(20);
  const send = (/** @type {object} */ f) => thief.send({ t: 'deed', ...f });
  // five townsfolk's pockets, and the first one again: a person is tried once
  for (let q = 1; q <= 5; q++) send({ k: 'pp', q, m: `p${q}` });
  send({ k: 'pp', q: 6, m: 'p1' });
  // a conversation in both tones, the polite one asked twice; a second conversation, polite again
  send({ k: 'tk', m: 's77', c: 1, o: 0 });
  send({ k: 'tk', m: 's77', c: 1, o: 2 });
  send({ k: 'tk', m: 's77', c: 1, o: 0 });
  send({ k: 'tk', m: 's77', c: 2, o: 0 });
  // a plea of Not Guilty by debate, told twice for one court
  send({ k: 'pl', c: 9, o: 0 });
  send({ k: 'pl', c: 9, o: 0 });
  // a front door picked in the street, then the same door again, and one the game's files do not hold in this street
  send({ k: 'dr', m: '44:Stifylir_s_Guard:16777216', sn: 0 });
  send({ k: 'dr', m: '44:Stifylir_s_Guard:16777216', sn: 0 });
  send({ k: 'dr', m: '44:Stifylir_s_Guard:65536', sn: 0 });
  send({ k: 'dr', m: '12:3456', sn: 0 });
  // a held foe's purse, within reach; a monster's has none
  const here = thief.at();
  const bard = await heldFoe(stage, thief, { m: BARD, at: [here[0] + 1.5, here[1], here[2]], leads: 'stay' });
  send({ k: 'pp', q: 7, i: bard.i, xs: 1 });
  send({ k: 'pp', q: 8, i: bard.i, xs: 1 });
  await stage.tick(80);
  const said = answers(thief);
  t.diagnostic(`pockets: ${JSON.stringify([...said.values()])}`);
  for (let q = 1; q <= 5; q++) {
    const a = said.get(q);
    assert.ok(a && (a.ok === 0 || a.ok === 1) && a.no === undefined, `pocket ${q} was rolled by the server\n${story(stage, thief)}`);
    assert.ok(a.g >= 0 && a.g <= 6 && (a.ok === 1 || a.g === 0), `and its gold is the game's: ${JSON.stringify(a)}`);
  }
  assert.equal(said.get(6)?.no, 1, 'a pocket tried before is no attempt');
  assert.equal(said.get(7)?.no, undefined, 'the held foe\'s purse was rolled');
  assert.equal(said.get(8)?.no, 1, 'and is tried once');
  assert.ok(calculatePickpocketingChance(60, 10, null) === 60, 'a townsperson is no level against the thief');
  // the server counted each act once in its own unit, as DFU tallies it
  const got = { pp: counted(stage, thief, S.Pickpocket), et: counted(stage, thief, S.Etiquette), sw: counted(stage, thief, S.Streetwise), lp: counted(stage, thief, S.Lockpicking) };
  assert.deepEqual(got, { pp: 6, et: 3, sw: 1, lp: 1 }, `pockets 5 and the foe's, Etiquette twice in talk and once in court, Streetwise once, the door once\n${story(stage, thief)}`);

  // the uses through a home that holds every skill, with the night it takes and the trade it prices; then through one
  // that holds the five
  for (const mode of ['skills:server', undefined]) {
    const held = mode === 'skills:server';
    const { player, hello, ck, post, env } = await stood(mode);
    const stock = createStock({ run: async (bytes) => stockRolledBody(JSON.parse(Buffer.from(bytes).toString('utf8'))) });
    Object.assign(env, { CLAIMS: 'log', GS_JUDGE_KEY: 'k'.repeat(32) });
    env.JUDGE = { fetch: async (/** @type {Request} */ req) => (req.url.endsWith(STOCK_PATH) ? new Response(JSON.stringify((await stock.ask(await req.json())).body)) : new Response('{}', { status: 503 })) };
    const a = await player('Quill');
    const { home, ws } = await hello(a);
    const base = sheetOf(ws.ready());
    const ours = stage.events.filter((ev) => ev.ci === thief.ci && ev.k === 'use');
    const evs = ours.map((ev) => ({ ...ev, ci: a.character, n: ours[0].n }));
    assert.equal((await post(evs)).body.applied, evs.length);
    // a trade at the armorer's counter
    await home._seat(SHOP, true);
    await home.webSocketMessage(ws, JSON.stringify({ t: 'roll', q: 1, s: [SHELF] }));
    const piece = ws.all('rolled').at(-1).ls[0].find((/** @type {any} */ it) => !stacks(it));
    await home.webSocketMessage(ws, JSON.stringify({ t: 'pack', q: 2, as: [{ i: '00000000000000a1', k: 'find', it: piece, at: 'shelf:1' }] }));
    assert.ok(ws.all('packed').at(-1).rs[0].cost > 0, 'the home priced the piece');
    // a night, and the page writing its Pickpocket to 200 with uses past the server's
    const page = { ...base, skills: [...base.skills], skillUses: [...base.skillUses] };
    const clock = Math.floor(Number(base.classicMinutes) || 0) + 480;
    Object.assign(page, { classicMinutes: clock, restNightAt: clock });
    page.skills[S.Pickpocket] = 200;
    page.skillUses[S.Pickpocket] = 9_000;
    await ck(home, ws, 1, page, 0);
    // the page applied every change told, and checkpoints again
    const told = ws.all('own').filter((f) => Number.isSafeInteger(f.n));
    const again = { ...page, skills: [...base.skills], skillUses: [...base.skillUses] };
    for (const f of told) for (const [s, n] of Object.entries(f.u ?? {})) again.skillUses[Number(s)] += n;
    await ck(home, ws, 2, again, told.at(-1)?.n ?? 0);
    const kept = JSON.parse(home.held.save);
    const rose = (/** @type {number} */ i) => usesOf(kept, i) - usesOf(base, i);
    if (held) {
      assert.deepEqual(
        { pp: rose(S.Pickpocket), et: rose(S.Etiquette), sw: rose(S.Streetwise), lp: rose(S.Lockpicking), med: rose(S.Medical), merc: rose(S.Mercantile) },
        { ...got, med: NIGHT_MEDICAL_USES, merc: 1 },
        'each skill rose by what the server and the home judged, once',
      );
      assert.equal(valueOf(kept, S.Pickpocket), valueOf(base, S.Pickpocket), 'and the written Pickpocket did not stick');
    } else assert.deepEqual([rose(S.Etiquette), rose(S.Medical), rose(S.Mercantile)], [0, 0, 0], 'under page the server\'s count was dropped');
  }
});
