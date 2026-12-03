// The play tour, the dungeons the port makes, which have no row in MAPS.BSA: an Elite castle the world's roll stands on
// Bay pixel (193, 60), the ruins it stands on Skyrim's pixel (1428, -234), a lair in Skyrim, Solitude's castle and the
// arena's undercroft, each built by the game server as its page builds it
// (game-server/src/madeDungeons.js), on a real server in this process (tools/lib/playStage.mjs). A fighter and a mage
// (tools/lib/playKinds.mjs) each fight the foes to their kind and take every piece of the bodies they leave: the
// server rolls each blow and grants each piece.
// The server counts each kind's own skill, which rises by that count alone under `skills:server` (test/skillHome.mjs).
// A blow that tells its own number lands the server's roll, and a place taken twice is granted once.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { PLAYS } from '../../tools/lib/playKinds.mjs';
import { staged, skip, story, honest, recallTo, loots, claimLine, NAMES } from '../../tools/lib/playTour.mjs';
import { SKILLS } from '../../src/systems/skills.js';
import { holdAllSkills } from '../../src/net/realm/saveOwners.js';
import { stood, usesOf, valueOf, sheetOf } from '../skillHome.mjs';
import { capitalPlaceId } from '../../src/world/tamrielCapitals.js';
import { UNDERCROFT_MAP_ID } from '../../src/world/arena/arenaCity.js';

/** Each room and the foes its page stands in it. */
const ROOMS = Object.freeze([
  // Elite Castle Ashham, a spawn on Bay pixel (193, 60), at the small size the online world draws it: three foes at
  // each of its layout's thirty records
  { name: 'a spawned dungeon of the Bay', room: 'dungeon:m1108769.s', foes: 3 * 30 },
  // the Ruins of Rlochke Orchard, a spawn on world pixel (1428, -234) in Skyrim, at the small size the online world
  // draws it: its thirty-five records, each a class foe
  { name: 'a spawned dungeon past the Bay', room: 'dungeon:m1200465300.s', foes: 35 },
  // the Ruins of Ulran Manor, a lair past the Bay in Skyrim, laid to its own plan at the small size the online world
  // draws it: its thirty-two records
  { name: 'a lair past the Bay', room: 'dungeon:m873021754.s', foes: 32 },
  // Solitude's castle, a Bay palace's halls laid whole: its guards keep the peace, its border blocks' foes do not
  { name: 'a capital’s castle', room: `dungeon:m${capitalPlaceId(1, 0)}`, foes: 29 },
  // the arena's undercroft under Daggerfall city, laid whole: the hall's four chained beasts, and past its reach the
  // keep's own foes at its deep markers
  { name: 'the arena’s undercroft', room: `dungeon:m${UNDERCROFT_MAP_ID}`, foes: 4 + 273 },
]);
const KINDS = Object.freeze({
  fighter: { skill: SKILLS.LongBlade, did: ['swing'] },
  mage: { skill: SKILLS.Destruction, did: ['shock', 'fireStorm', 'wizardsFire', 'fireball'] },
});
/** How near each kind is placed to the foe it hunts. */
const HUNT_M = Object.freeze({ fighter: 6, mage: 8 });

const counted = (stage, bot, i) => stage.events.filter((ev) => ev.ci === bot.ci && ev.k === 'use').reduce((n, ev) => n + (ev.u?.[i] ?? 0), 0);
const sum = (did, keys) => keys.reduce((n, k) => n + (did[k] ?? 0), 0);
const granted = (claims) => claims.filter((c) => c.verdict?.granted > 0).length;

/**
 * The bot fights the room's foes to its kind until `fell` of them lie dead or `ticks` run out, and takes every
 * piece of each body it comes near. Answers what it did and its claims.
 */
async function delve(stage, bot, ticks, fell) {
  const did = {};
  const claims = [];
  const tried = new Set();
  const kind = bot.kind;
  const plays = PLAYS[kind](null, did, ...(kind === 'mage' ? [{ ward: false, holds: false }] : []));
  let idle = 0;
  bot.brain = (b, now) => {
    idle = b.hostile((key) => b.sees(key)).length ? 0 : idle + 1;
    plays(b, now);
  };
  const dead = () => [...bot.foes.values()].filter((f) => !f.xs && f.d).length;
  // each hunt is of a foe not hunted before: one the bot sees but cannot walk to holds it no longer than a while
  const hunted = new Set();
  const hunt = () => {
    const key = bot.hostile().find((k) => !hunted.has(k) && stage.spotBy(bot, k, HUNT_M[kind]));
    if (key) hunted.add(key);
    return !!key && recallTo(stage, bot, key, HUNT_M[kind]);
  };
  let fallen = 0, fellAt = stage.clock.now;
  assert.ok(hunt(), `a foe of the dungeon stands where the ${kind} can be placed by it`);
  const end = stage.clock.now + ticks * 25;
  const near = () => bot.hostile((k) => bot.farOf(k) < 8 && bot.sees(k)).length > 0;
  const bodyNear = () => [...bot.foes].find(([key, f]) => !f.xs && f.d && !tried.has(key) && bot.farOf(key) < 12 && Math.abs(f.feet[1] - bot.at()[1]) < 1.5 && bot.sees(key));
  // an Elite dungeon's foes stand three to a marker: the bot fights a marker's foes out before it takes their bodies,
  // and fights on while no body it reached held a piece
  while (stage.clock.now < end && (dead() < fell || near() || !claims.length) && bot.alive) {
    await stage.tick();
    const body = near() ? null : bodyNear();
    if (body) {
      tried.add(body[0]);
      claims.push(...((await loots(stage, bot, `corpse:${body[1].i}`, body[1].feet)) ?? []));
    }
    if (dead() > fallen) [fallen, fellAt] = [dead(), stage.clock.now];
    if (idle >= 40 || stage.clock.now - fellAt > 10_000) {
      hunt();
      idle = 0;
      fellAt = stage.clock.now;
    }
  }
  bot.brain = null;
  bot.goal = null;
  for (let body = bodyNear(); body && bot.alive; body = bodyNear()) {
    tried.add(body[0]);
    claims.push(...((await loots(stage, bot, `corpse:${body[1].i}`, body[1].feet)) ?? []));
  }
  // the last uses reach the feed at the seat's next send
  await stage.tick(80);
  return { did, claims, dead: dead() };
}

/**
 * A swing that tells the server its own number, at a live foe the bot can be placed by: the first that lands, or
 * else the last the server answered (a miss).
 */
async function toldSwing(stage, bot) {
  let answered = null;
  for (const key of bot.hostile().filter((k) => (stage.serverFoe(bot.room, k)?.entity.health ?? 0) > 0).slice(0, 12)) {
    if (!recallTo(stage, bot, key, 1.2)) continue;
    await stage.tick(60);
    const foe = stage.serverFoe(bot.room, key);
    for (let k = 0; k < 30 && foe.entity.health > 0; k++) {
      const before = foe.entity.health;
      if (bot.swingAt(key, stage.clock.now, { dmg: 9999 })) {
        const q = bot.swingQ;
        await stage.until(() => bot.swings.get(q)?.verdict, 60);
        const verdict = bot.swings.get(q)?.verdict;
        if (verdict && !verdict.no) answered = { verdict, before, after: foe.entity.health };
        if (answered?.verdict.d > 0) return answered;
      }
      await stage.tick(20);
    }
  }
  return answered;
}

for (const { name, room: key, foes } of ROOMS) for (const [kind, { skill, did: frames }] of Object.entries(KINDS)) {
  test(`play tour, ${name}: a ${kind} fights the server's foes, takes their bodies, and its skill rises by what the server saw`, { skip, timeout: 300_000 }, async (t) => {
    const stage = await staged(t, { heldSwings: 'server' });
    t.after(() => holdAllSkills(false));
    const bot = await stage.enter({ name: NAMES[kind], room: key, character: { kind, health: 3000 } });
    await stage.tick(20);
    const room = stage.foes(key);
    assert.ok(room, `the server holds ${key}`);
    assert.equal(room.foes.length, foes, 'the foes its page stands, one for one');
    assert.equal(bot.foes.size >= room.foes.length, true, 'and the bot is told each');

    const got = await delve(stage, bot, 2400, 3);
    t.diagnostic(`${kind}: did ${JSON.stringify(got.did)}, ${got.dead} foes fell, ${got.claims.length} pieces claimed, ${granted(got.claims)} granted; alive ${bot.alive}`);
    assert.ok(got.dead >= 2, `the ${kind} felled the room's foes: ${JSON.stringify(got.did)}\n${story(stage, bot)}`);
    const said = bot.verdicts.filter((v) => v.kind === (kind === 'fighter' ? 'swing' : 'spell'));
    assert.ok(said.length > 0 && said.every((v) => v.known), `each blow had the server's word\n${story(stage, bot)}`);
    assert.ok(got.claims.length > 0, `the ${kind} came near a body\n${story(stage, bot)}`);
    assert.deepEqual(got.claims.filter((c) => !(c.verdict?.granted > 0)).map(claimLine), [], `every piece of each body was granted\n${story(stage, bot)}`);
    assert.ok(stage.grants.length >= granted(got.claims), 'by the server, each piece');

    // the page's rule counts a use for each swing or Destruction effect that went: so did the server
    const uses = counted(stage, bot, skill);
    assert.ok(uses > 0, `the server counted the ${kind}'s skill\n${story(stage, bot)}`);
    assert.equal(uses, sum(got.did, frames), 'one use a swing or bolt, as the page counted');

    // a cheat's page: a place already taken, asked for again, is granted nothing
    const twice = got.claims.find((c) => c.verdict?.granted > 0 && 'p' in c.place);
    assert.ok(twice, 'a place of a body was taken');
    const before = bot.takesOf(twice.k).length;
    // a cheat's page forgets its own ledger of what it took
    bot.claimedPlaces.delete(`${twice.k}|${bot.lootWords.get(twice.k).g}|${JSON.stringify({ p: twice.place.p })}`);
    bot._take(twice.k, { p: twice.place.p }, 1, stage.clock.now);
    await stage.until(() => bot.takesOf(twice.k).slice(before).every((c) => c.verdict), 80);
    assert.deepEqual(bot.takesOf(twice.k).slice(before).map((c) => c.verdict?.granted), [0], 'a taken place is not given twice');
    // and a blow that tells its own number lands the server's roll on the server's health
    if (bot.alive) {
      const told = await toldSwing(stage, bot);
      t.diagnostic(`${kind}: a swing that told 9999 landed ${told ? `${told.verdict.d}, health ${told.before} to ${told.after}` : 'nothing'}`);
      assert.ok(told, `the server answered a told swing\n${story(stage, bot)}`);
      assert.ok(told.verdict.d < 9999, 'the server rolled it');
      assert.equal(told.before - told.after, Math.min(told.before, told.verdict.d), 'and its health fell by the server\'s roll');
      await stage.tick(80);
    }
    const all = counted(stage, bot, skill);

    // what the server counted, through a home that holds every skill: the uses rise, a written value does not stick
    const { player, hello, ck, post } = await stood('skills:server');
    const a = await player(NAMES[kind]);
    const { home, ws } = await hello(a);
    const base = sheetOf(ws.ready());
    const ours = stage.events.filter((ev) => ev.ci === bot.ci && ev.k === 'use');
    const evs = ours.map((ev) => ({ ...ev, ci: a.character, n: ours[0].n }));
    assert.equal((await post(evs)).body.applied, evs.length);
    const page = { ...base, skills: [...base.skills], skillUses: [...base.skillUses] };
    page.skills[skill] = 200;
    page.skillUses[skill] = 9_000;
    await ck(home, ws, 1, page, 0);
    const kept = JSON.parse(home.held.save);
    assert.equal(usesOf(kept, skill), usesOf(base, skill) + all, 'the skill\'s uses are what the server saw, once');
    assert.equal(valueOf(kept, skill), valueOf(base, skill), 'and the written value did not stick');
    honest(t, stage, { allow: [/ fell \(/, /\d+ deaths/, /refused .* on corpse:\d+/, /loot claims refused: 1 /] });
  });
}
