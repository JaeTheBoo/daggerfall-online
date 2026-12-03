// The play tour, two more dungeons: a ruin of casters (hell hounds, dremora churls, daedroths, scamps) and a tower
// of archers, on a real game server in this process (tools/lib/playStage.mjs). A fighter, a ranger and a mage
// (tools/lib/playKinds.mjs) each stand by the dungeon's own casters or archers and play to their kind, so the
// foes' spells and shafts come at them by the foes' own brains: bolts, blasts, touches, silences. Each takes every piece of the bodies it leaves
// and of a pile, asks for a rest's encounter and fights it, and stands a loose foe of its own for the server to
// hold in the dungeon. No dice are set and no foe is made to cast by the test's hand.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { CASTERS_RUIN, ARCHERS_TOWER } from '../../tools/lib/playStage.mjs';
import { PLAYS } from '../../tools/lib/playKinds.mjs';
import { GS_LINGER } from '../../src/net/gsWire.js';
import { staged, skip, story, honest, recallTo, loots, lootsHeld, heldFoe, untilFell, claimLine, NAMES, KIND_NAMES, seconds } from '../../tools/lib/playTour.mjs';

/** The ruin's casters: a hell hound and a scamp (bolts), a dremora churl (a blast), a daedroth (silence by touch). */
const CASTERS = Object.freeze([285, 264, 27, 288]);
/** The tower's foes with bows. */
const ARCHERS = Object.freeze([143, 395, 139]);
const ORC = 7;
/** How near each kind is placed to the foe it hunts. */
const HUNT_M = Object.freeze({ fighter: 9, ranger: 9, mage: 8 });
/** The clock's line for a blow of a held foe nobody asked for. */
const UNASKED = /took a held foe's blow its page did not ask for/;

const sum = (did) => Object.values(did).reduce((n, v) => n + v, 0);

/**
 * One kind's delve of its room, hunting the foes of `species` first. Plays for `ms`, hunts on when nothing is in
 * sight, loots the bodies it leaves. With `stands` it first stands that many ticks by its first foe with its
 * hands down. With `seen`, it plays on past `ms`, up to twice as long, until `seen()` holds: a foe notices a player
 * by its own senses, so a stealthy kind may be a while about it. Answers what it did and what came at it.
 */
async function delve(t, stage, bot, species, ms, stands = 0, seen = () => true) {
  const kind = bot.kind;
  const did = {};
  const taken = [];
  const tried = new Set();
  let idle = 0;
  let recalls = 0;
  const plays = PLAYS[kind](null, did);
  bot.brain = (b, now) => {
    idle = b.hostile((key) => b.sees(key)).length ? 0 : idle + 1;
    plays(b, now);
  };
  const next = () => {
    for (const s of [...species, null]) {
      const key = bot.hostile((_k, f) => s == null || f.t === s).find((k) => stage.spotBy(bot, k, HUNT_M[kind]));
      if (key) return key;
    }
    return null;
  };
  const first = next();
  assert.ok(first && recallTo(stage, bot, first, HUNT_M[kind]), `a foe of the dungeon stands where the ${kind} can be placed by it`);
  // it stands a while with its hands down first, as a player who has just come round a corner: the foes act first
  if (stands) {
    const brain = bot.brain;
    bot.brain = null;
    await stage.tick(stands);
    bot.brain = brain;
  }
  const bodyNear = () => [...bot.foes].find(([key, f]) => !f.xs && f.d && !tried.has(key) && bot.farOf(key) < 12 && Math.abs(f.feet[1] - bot.at()[1]) < 1.5 && bot.sees(key) && !bot.hostile((k) => bot.farOf(k) < 6 && bot.sees(k)).length);
  const until = stage.clock.now + ms;
  const most = until + ms;
  let lastHunt = null;
  while ((stage.clock.now < until || (stage.clock.now < most && !seen())) && bot.alive) {
    await stage.tick();
    const body = bodyNear();
    if (body) {
      tried.add(body[0]);
      const claims = await loots(stage, bot, `corpse:${body[1].i}`, body[1].feet);
      if (claims) taken.push([`corpse:${body[1].i}`, claims]);
    }
    // past its time and still unseen, it seeks out the kinds it came for every five seconds
    const late = stage.clock.now >= until && !seen() && stage.clock.now - (lastHunt ?? 0) >= 5000;
    if (idle >= 40 || late) {
      const key = next();
      if (key && recallTo(stage, bot, key, HUNT_M[kind])) recalls++;
      idle = 0;
      lastHunt = stage.clock.now;
    }
  }
  const played = stage.clock.now - until + ms;
  bot.brain = null;
  bot.goal = null;
  await stage.tick(40);
  const book = stage.foes(bot.room).spells.book;
  const spells = bot.harms.filter((h) => h.sp != null);
  const byRange = {};
  for (const h of spells) byRange[book.get(h.sp)?.rangeType ?? '?'] = (byRange[book.get(h.sp)?.rangeType ?? '?'] ?? 0) + 1;
  const held = bot.holds.filter((h) => h.held).length;
  const silenced = bot.lingerLog.filter((l) => l.l.some((r) => r[0] === GS_LINGER.silenced)).length > 0;
  t.diagnostic(`${kind} in ${bot.room} for ${Math.round(played / 1000)} s: did ${JSON.stringify(did)}, hunted on ${recalls} times, ${[...bot.foes.values()].filter((f) => !f.xs && f.d).length} foes fell; ${spells.length} foes' spells landed on it by their own brains (by range ${JSON.stringify(byRange)}), ${bot.harms.filter((h) => h.arrow).length} foes' shafts (${bot.harms.filter((h) => h.arrow && h.took > 0).length} hurt), ${bot.harms.filter((h) => !h.arrow && h.sp == null && h.took > 0).length} blows hurt; held ${held} times${silenced ? ', silenced' : ''}; health ${bot.entity.health} of ${bot.entity.maxHealth}, alive ${bot.alive}; took ${taken.map(([k, c]) => `${k} ${c.filter((x) => x.verdict?.granted > 0).length}/${c.length}`).join(', ') || 'from no body'}`);
  return { did, taken, spells, byRange, held, silenced };
}

/** The first pile of the bot's dungeon, once the bot may be placed by it. Answers its claims, or null. */
async function pile(stage, bot) {
  const feet = stage.pileFeet(bot, 0);
  if (!feet || !bot.lootWords.has('loot:0') || !bot.alive) return null;
  await stage.until(() => stage.clock.now - (bot.places?.at ?? 0) > 16_000 || bot.hostile((k) => bot.farOf(k) < 6).length > 0, 340);
  return loots(stage, bot, 'loot:0', feet);
}

/** A rest broken: the bot asks for its encounter, the room stands one, and the bot fights it and takes its body. */
async function rests(t, stage, bot) {
  const before = new Set([...bot.foes.keys()].filter((k) => k[0] === 'x'));
  assert.ok(stage.rest(bot), 'the rest’s ask went up');
  const stood = await stage.until(() => [...bot.foes.keys()].some((k) => k[0] === 'x' && !before.has(k)), 100);
  const said = stage.lines.map((l) => l.line).filter((l) => l.startsWith('rest: ')).at(-1);
  if (!stood) return void t.diagnostic(`${bot.kind}: the rest's encounter did not stand: ${said}`);
  const key = [...bot.foes.keys()].find((k) => k[0] === 'x' && !before.has(k));
  const did = {};
  bot.brain = PLAYS[bot.kind](() => key, did);
  const fell = await stage.until(() => bot.foes.get(key)?.d || !bot.alive, 900);
  bot.brain = null;
  bot.goal = null;
  const f = bot.foes.get(key);
  let claims = null;
  if (fell && bot.alive) claims = await loots(stage, bot, `enc:${f.i}`, f.feet);
  t.diagnostic(`${bot.kind}: the rest's encounter, a ${f.t}, stood as ${key}; ${JSON.stringify(did)}; ${f.d ? `it fell, ${claims ? `${claims.filter((c) => c.verdict?.granted > 0).length}/${claims.length} pieces taken` : 'its body not reached'}` : 'it stands'}`);
  if (claims) assert.deepEqual(claims.filter((c) => !(c.verdict?.granted > 0)).map(claimLine), [], `every piece of the encounter's body was granted\n${story(stage, bot)}`);
  return { key, fell };
}

/** A loose foe of the bot's own stood in the dungeon for the server to hold: fought to its kind, looted, let go. */
async function looseStand(t, stage, bot) {
  const spot = stage.spotNear(bot, bot.at(), 5) ?? stage.spotNear(bot, bot.at(), 3);
  if (!spot) return void t.diagnostic(`${bot.kind}: no floor near it for a loose stand`);
  const orc = await heldFoe(stage, bot, { m: ORC, at: spot });
  const theirs = stage.serverFoe(bot.room, orc.key);
  assert.ok(theirs.led && theirs.asked && theirs.enc, 'the server holds the loose stand as a led foe');
  const did = {};
  bot.brain = PLAYS[bot.kind](() => orc.key, did, { ward: false });
  const fell = await untilFell(stage, orc, 1200);
  bot.brain = null;
  bot.goal = null;
  const blows = bot.harms.filter((h) => h.held);
  let claims = null;
  if (fell && bot.alive) claims = await lootsHeld(stage, bot, orc);
  t.diagnostic(`${bot.kind}: a loose orc in the dungeon: ${JSON.stringify(did)}; it swung ${blows.length} times (${blows.filter((h) => h.asked).length} asked for); ${fell ? `it fell, ${claims ? `${claims.filter((c) => c.verdict?.granted > 0).length}/${claims.length} pieces taken` : 'its body not reached'}` : 'it stands'}`);
  assert.ok(fell || !bot.alive, `the loose orc fell to the ${bot.kind}: ${JSON.stringify(did)}\n${story(stage, bot)}`);
  if (claims) assert.deepEqual(claims.filter((c) => !(c.verdict?.granted > 0)).map(claimLine), [], `every piece of the loose orc's body was granted\n${story(stage, bot)}`);
  if (fell) bot.letGo(orc, stage.clock.now);
  await stage.tick(10);
  return { fell, did };
}

for (const kind of KIND_NAMES) {
  test(`play tour: a ${kind} in a ruin of casters takes their bolts, blasts and touches by their own brains, loots, breaks a rest and holds a loose foe`, { skip, timeout: 300_000 }, async (t) => {
    const stage = await staged(t, { heldSwings: 'server' });
    const bot = await stage.enter({ name: NAMES[kind], room: CASTERS_RUIN, character: { kind, health: 1500 } });
    await stage.tick(20);
    const got = await delve(t, stage, bot, CASTERS, 60_000, 0, () => bot.harms.some((h) => h.sp != null));
    assert.ok(sum(got.did) >= 6, `the ${kind} fought: ${JSON.stringify(got.did)}\n${story(stage, bot)}`);
    assert.ok(got.spells.length >= 1, `a foe's spell landed on the ${kind} by the foe's own brain\n${story(stage, bot)}`);
    assert.ok(got.spells.every((h) => h.sv), 'each as the server landed it');
    const claims = got.taken.flatMap(([, list]) => list);
    assert.deepEqual(claims.filter((c) => !(c.verdict?.granted > 0)).map(claimLine), [], `every piece of each body was granted\n${story(stage, bot)}`);
    const heap = await pile(stage, bot);
    if (heap) assert.deepEqual(heap.filter((c) => !(c.verdict?.granted > 0)).map(claimLine), [], `every piece of the pile was granted\n${stage.lines.map((l) => l.line).filter((l) => l.startsWith('loot: ')).join('\n')}\n${story(stage, bot)}`);
    t.diagnostic(`${kind}: the pile ${heap ? `${heap.length} pieces` : 'not reached'}`);
    if (bot.alive) await rests(t, stage, bot);
    if (bot.alive) await looseStand(t, stage, bot);
    t.diagnostic(`${kind} at the end, ${seconds(stage.clock.now)} s: alive ${bot.alive}, deaths ${bot.deaths.length}`);
    honest(t, stage, { allow: [UNASKED, / fell \(/, /\d+ deaths/, /rest: .* asked for an encounter: no spot or no foe/] });
  });

  test(`play tour: a ${kind} in a tower of archers takes their shafts by their own brains, loots, breaks a rest and holds a loose foe`, { skip, timeout: 300_000 }, async (t) => {
    const stage = await staged(t, { heldSwings: 'server' });
    const bot = await stage.enter({ name: NAMES[kind], room: ARCHERS_TOWER, character: { kind, health: 900 } });
    await stage.tick(20);
    const got = await delve(t, stage, bot, ARCHERS, 60_000, 160);
    assert.ok(sum(got.did) >= 6, `the ${kind} fought: ${JSON.stringify(got.did)}\n${story(stage, bot)}`);
    assert.ok(bot.harms.some((h) => h.arrow), `an archer's shaft came at the ${kind} by its own brain\n${story(stage, bot)}`);
    const claims = got.taken.flatMap(([, list]) => list);
    assert.deepEqual(claims.filter((c) => !(c.verdict?.granted > 0)).map(claimLine), [], `every piece of each body was granted\n${story(stage, bot)}`);
    const heap = await pile(stage, bot);
    if (heap) assert.deepEqual(heap.filter((c) => !(c.verdict?.granted > 0)).map(claimLine), [], `every piece of the pile was granted\n${stage.lines.map((l) => l.line).filter((l) => l.startsWith('loot: ')).join('\n')}\n${story(stage, bot)}`);
    t.diagnostic(`${kind}: the pile ${heap ? `${heap.length} pieces` : 'not reached'}`);
    if (bot.alive) await rests(t, stage, bot);
    if (bot.alive) await looseStand(t, stage, bot);
    t.diagnostic(`${kind} at the end, ${seconds(stage.clock.now)} s: alive ${bot.alive}, deaths ${bot.deaths.length}`);
    honest(t, stage, { allow: [UNASKED, / fell \(/, /\d+ deaths/, /rest: .* asked for an encounter: no spot or no foe/] });
  });
}
