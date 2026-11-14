// A character's count is one count, however many rooms it passes (game-server/src/vitalsCarry.js): its health, its
// death, a foe's hold on it and its timed guards and buffs go with it through a door, over a cell's edge and onto
// another room worker. Each scenario plays it with a bot on the real wire to a real game server in this process
// (tools/lib/playStage.mjs), and reads the next room's own count the moment the bot is welcomed into it.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { openStage, HOLD, CELL, CELL_EAST, CEMETERY } from '../../tools/lib/playStage.mjs';
import { loadGameFiles } from '../../game-server/src/levels.js';
import { ROUND_MS } from '../../game-server/src/spells.js';
import { VIT_RISE_MS } from '../../game-server/src/seatVitals.js';
import { carryOut, carryIn, carryKeyOf } from '../../game-server/src/seatEvents.js';
import { isRegenerate, isShieldEffect } from '../../src/systems/effects.js';
import { respawnHealth } from '../../src/systems/deathRespawn.js';
import { GS_LINGER } from '../../src/net/gsWire.js';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const files = skip ? null : loadGameFiles(ARENA2);

const SHIELD = 17;
const TROLLS_BLOOD = 24;
const PARALYSIS = 50;
const ORC_STRENGTH = 82;
const SPELLSWORD = 129;

/**
 * A stage whose cell runs on the stage's wall clock before the scenario's bot comes out to it, as every room runs on
 * the one wall clock in play: the stage sets a room's clock once a first seat is welcomed into it, so one stands there.
 */
async function staged(t) {
  const stage = await openStage({ arena2: ARENA2, files });
  t.after(() => stage.close());
  await stage.enter({ name: 'Ward', room: CELL });
  return stage;
}

/** The bot's socket drops, and the server has seen its seat leave. */
async function dropped(stage, bot) {
  const room = stage.room(bot.room);
  await stage.drop(bot);
  for (let tries = 0; tries < 500 && room?.players.has(bot.account); tries++) await new Promise((resolve) => setTimeout(resolve, 2));
  assert.equal(room?.players.has(bot.account), false, 'the server saw the seat leave');
}

/** The bot leaves its room, `gapMs` pass, and it joins `room`. With `hop` its carries cross to another thread on the way. */
async function walkOut(stage, bot, room, { gapMs = 0, hop = false } = {}) {
  await dropped(stage, bot);
  if (hop) {
    const key = carryKeyOf(bot.account, bot.ci);
    const c = stage.gs.rooms.carries.get(key);
    // as a worker hands them back and the next takes them: plain data, each thread's clock its own origin
    stage.gs.rooms.carries.set(key, carryIn(structuredClone(carryOut(c, 5_000)), 9_000));
  }
  stage.clock.now += gapMs;
  await stage.move(bot, room);
  return stage.seat(bot);
}

/** The foe of species `t` nearest that a body can be placed beside, `metres` off, and the bot placed there. */
async function besideFoe(stage, bot, t, metres) {
  await stage.tick(20);
  const key = bot.hostile((_k, f) => f.t === t).find((k) => stage.spotBy(bot, k, metres));
  assert.ok(key, `a foe of species ${t} stands where a body can be placed beside it`);
  bot.placeAt(stage.spotBy(bot, key, metres), stage.clock.now);
  return key;
}

/** The foe casts `spell` at the bot by the server's own cast, its chance passed and the bot's save failed. */
function foeCasts(stage, bot, key, spell) {
  const foes = stage.foes(bot.room);
  const rolls = foes.rolls;
  const next = [0, 0.99];
  foes.rolls = () => (next.length ? next.shift() : rolls());
  try {
    foes.spells._foeCast(stage.serverFoe(bot.room, key), foes.spells.book.get(spell), stage.seat(bot));
  } finally {
    foes.rolls = rolls;
  }
}

const paralysisOn = (seat, magic) => magic.targetOf(seat)?.activeEffects.find((a) => a.kind === 'paralyze' && !a.ended) ?? null;

test('play vitals: a bot hurt to a fifth in a dungeon walks out, and the cell counts that fifth and its Regenerate’s rounds, not full', { skip, timeout: 120_000 }, async (t) => {
  const stage = await staged(t);
  const bot = await stage.enter({ name: 'Hale', room: HOLD, character: { level: 10, health: 300, spells: [TROLLS_BLOOD] } });
  await stage.tick(20);
  const max = bot.entity.maxHealth;
  bot.entity.health = Math.round(max / 5);
  assert.ok(await stage.until(() => stage.seat(bot).vitals.hp === bot.entity.health, 40), 'the dungeon counts the fall');
  const spell = bot.spell(TROLLS_BLOOD);
  assert.ok(spell?.effects.some((e) => e && isRegenerate(e)), 'Troll’s Blood regenerates');
  assert.ok(bot.cast(spell, null, stage.clock.now));
  assert.ok(await stage.until(() => [...bot.casts.values()].some((c) => c.verdict && !c.verdict.no), 60), 'the server took the cast');
  const L = stage.seat(bot).vitals;
  assert.ok(L.regenTo > stage.clock.now && L.regenPerS > 0, 'and credits its rounds');
  const gapMs = 4_000;
  const left = { hp: L.hp, at: stage.clock.now, regenTo: L.regenTo, regenPerS: L.regenPerS };
  const C = (await walkOut(stage, bot, CELL, { gapMs })).vitals;
  const regen = ((Math.min(left.at + gapMs, left.regenTo) - left.at) / 1000) * left.regenPerS;
  t.diagnostic(`left the dungeon at ${left.hp} of ${max}; the cell counts ${C.hp.toFixed(2)}, the Regenerate's ${regen.toFixed(2)} of ${gapMs} ms between`);
  assert.ok(regen > 0);
  assert.ok(Math.abs(C.hp - Math.min(C.max, left.hp + regen)) < 1e-6, `the cell counts ${C.hp}, not ${left.hp} and ${regen}`);
  assert.ok(C.regenTo > stage.clock.now && C.regenPerS === left.regenPerS, 'the rest of the Regenerate goes on in the cell');
  // the honest page says what it holds, and is never cut
  await stage.tick(40);
  assert.deepEqual(bot.cuts, [], 'an honest page is cut nothing');
  // back through the door three seconds on, a page that says it stands full the moment it is in is held to what the
  // count accounts for: the way was no rest, and the dungeon's memory of the character from before is not its count
  await dropped(stage, bot);
  bot.entity.health = max;
  stage.clock.now += 3_000;
  await stage.move(bot, HOLD);
  const back = stage.seat(bot).vitals;
  assert.ok(back.hp < max / 2, `the dungeon counts ${back.hp} of ${max}`);
  await stage.tick(10);
  assert.ok(bot.cuts.some((c) => c.c > 0), `a rise to full is cut\n${stage.linesOf(bot).join('\n')}`);
  assert.ok(stage.seat(bot).vitals.hp < max * 0.75, `the dungeon counts ${stage.seat(bot).vitals.hp} of ${max}`);
});

test('play vitals: a hurt bot that plays a while where the server counts none of it is counted as before in the next room, and an honest heal there is never cut', { skip, timeout: 120_000 }, async (t) => {
  const stage = await staged(t);
  const bot = await stage.enter({ name: 'Inn', room: HOLD, character: { level: 10, health: 300 } });
  await stage.tick(20);
  const max = bot.entity.maxHealth;
  bot.entity.health = Math.round(max / 5);
  assert.ok(await stage.until(() => stage.seat(bot).vitals.hp === bot.entity.health, 40));
  // out in the cell its page sends no health, so the server seats it without the foes, and its page rests there
  const hello = bot.hello;
  bot.hello = (room, tok) => {
    const { vt: _vt, ...rest } = hello.call(bot, room, tok);
    return rest;
  };
  await dropped(stage, bot);
  await stage.move(bot, CELL);
  assert.equal(stage.seat(bot).unserved, true, 'the cell counts none of it');
  bot.entity.health = max;
  await stage.tick(20);
  await dropped(stage, bot);
  bot.hello = hello;
  await stage.move(bot, CEMETERY);
  t.diagnostic(`in the next dungeon at ${bot.entity.health} of ${max}: the server counts ${stage.seat(bot).vitals.hp}`);
  await stage.tick(40);
  assert.deepEqual(bot.cuts, [], `the rest the server never saw is not cut\n${stage.linesOf(bot).join('\n')}`);
  assert.equal(stage.seat(bot).vitals.hp, max);
});

for (const hop of [false, true]) {
  const how = hop ? ', its carries crossing to another room worker on the way' : '';
  test(`play vitals: a paralysed bot steps through the dungeon’s door and is still held outside for the rest of the hold${how}`, { skip, timeout: 180_000 }, async (t) => {
    const stage = await staged(t);
    const bot = await stage.enter({ name: 'Stil', room: HOLD, character: { level: 10, health: 4000 } });
      const caster = await besideFoe(stage, bot, SPELLSWORD, 2);
    await stage.tick(30);
    foeCasts(stage, bot, caster, PARALYSIS);
    assert.ok(await stage.until(() => bot.paralysed, 40), 'the bot is held');
    const held = paralysisOn(stage.seat(bot), stage.foes(HOLD).spells.magic);
    const rounds = held.roundsRemaining;
    assert.ok(rounds >= 3, `the hold has ${rounds} rounds to run`);
    const gapMs = 1_500;
    const seat = await walkOut(stage, bot, CELL, { gapMs, hop });
    const magic = stage.foes(CELL).spells.magic;
    const outside = paralysisOn(seat, magic);
    t.diagnostic(`held with ${rounds} rounds in the dungeon; the cell holds it with ${outside?.roundsRemaining} rounds`);
    assert.ok(outside, 'the cell’s server holds the seat');
    assert.equal(outside.roundsRemaining, rounds - Math.floor(gapMs / ROUND_MS));
    assert.equal(magic.paralysed(seat), true);
    assert.equal(bot.paralysed, true, 'and its page was told with its welcome');
    assert.ok(bot.lingerLog.at(-1).l.some(([code]) => code === GS_LINGER.paralyze));
    assert.equal(paralysisOn({ account: bot.account, ci: bot.ci }, stage.foes(HOLD).spells.magic), null, 'the dungeon holds it no more');
    // it is let go by the server's word in the cell, once the rounds it had left are run
    const joined = stage.clock.now;
    assert.ok(await stage.until(() => !bot.paralysed, (rounds + 2) * (ROUND_MS / 50)), 'the cell lets it go');
    const lasted = stage.clock.now - joined;
    assert.ok(lasted >= (outside.roundsRemaining - 1) * ROUND_MS, `held ${lasted} ms of the cell’s ${outside.roundsRemaining} rounds`);
    assert.deepEqual(bot.fixes, [], 'an obeying page is never put back');
  });

  test(`play vitals: a bot’s Orc Strength and Shield go through the door with the rounds they have left${how}`, { skip, timeout: 120_000 }, async (t) => {
    const stage = await staged(t);
    const bot = await stage.enter({ name: 'Bufo', room: HOLD, character: { level: 10, health: 300, magic: 300, spells: [ORC_STRENGTH, SHIELD] } });
      await stage.tick(20);
    const cast = async (index) => {
      const before = bot.casts.size;
      await stage.until(() => bot.cast(bot.spell(index), null, stage.clock.now), 60);
      assert.ok(await stage.until(() => [...bot.casts.values()].slice(before).some((c) => c.verdict && !c.verdict.no), 60), `the server took spell ${index}`);
    };
    await cast(ORC_STRENGTH);
    await cast(SHIELD);
    assert.ok(bot.spell(SHIELD).effects.some((e) => e && isShieldEffect(e)));
    const magic = stage.foes(HOLD).spells.magic;
    const buff = magic.targetOf(stage.seat(bot)).activeEffects.find((a) => a.kind === 'fortifyAttribute');
    const G = stage.seat(bot).vitals.g;
    assert.ok(buff && G.shield > 0, 'the dungeon holds the buff and the shield');
    const was = { rounds: buff.roundsRemaining, shield: G.shield, top: G.shieldTop, left: G.shieldUntil - stage.clock.now };
    const gapMs = 6_000;
    const seat = await walkOut(stage, bot, CELL, { gapMs, hop });
    const out = stage.foes(CELL).spells.magic.targetOf(seat)?.activeEffects.find((a) => a.kind === 'fortifyAttribute');
    const g = seat.vitals.g;
    t.diagnostic(`in the dungeon: Orc Strength ${was.rounds} rounds, Shield ${was.shield} for ${was.left} ms; in the cell: ${out?.roundsRemaining} rounds, Shield ${g.shield} for ${g.shieldUntil - stage.clock.now} ms`);
    assert.equal(out?.roundsRemaining, was.rounds - Math.floor(gapMs / ROUND_MS), 'the buff stands with its rounds less the way');
    assert.deepEqual([g.shield, g.shieldTop], [was.shield, was.top], 'the Shield’s pool stands');
    assert.equal(g.shieldUntil - stage.clock.now, was.left - gapMs, 'for the time it had left');
  });
}

test('play vitals: a bot that dies in the dungeon and joins the cell is still dead there until it rises, and its death is told once', { skip, timeout: 180_000 }, async (t) => {
  const stage = await staged(t);
  const bot = await stage.enter({ name: 'Mort', room: HOLD, character: { level: 1, health: 30 } });
  const skips = await stage.enter({ name: 'Skip', room: HOLD, character: { level: 1, health: 30 } });
  assert.ok(await stage.until(() => !bot.alive && !skips.alive, 3000), 'the dungeon’s first foes felled both');
  await stage.until(() => stage.seat(bot)?.vitals.dead && stage.seat(skips)?.vitals.dead, 40);
  const deaths = () => stage.events.filter((e) => e.k === 'death').length;
  assert.equal(deaths(), 2, 'each death was told');
  const max = bot.entity.maxHealth;
  // one page lies dead as it comes out; the other stands as it comes out, as a page that skipped its death
  skips.entity.health = max;
  skips.alive = true;
  const seat = await walkOut(stage, bot, CELL, { gapMs: 1_000 });
  assert.equal(seat.vitals.dead, true, 'the cell counts the first dead');
  const other = await walkOut(stage, skips, CELL, { gapMs: 0 });
  assert.equal(other.vitals.dead, true, 'and the second, until its first report');
  await stage.tick(20);
  assert.equal(stage.seat(bot).vitals.dead, true, 'a page that lies dead is the same death');
  assert.equal(stage.foes(CELL).vitals.out(stage.seat(bot)), true, 'and out of the fight');
  assert.equal(stage.seat(skips).vitals.dead, false);
  assert.equal(stage.seat(skips).vitals.hp, respawnHealth(stage.seat(skips).vitals.max), 'the page that stands is at half, as a respawn leaves it');
  assert.ok(skips.cuts.some((c) => c.c > 0), 'and its full health is cut');
  assert.ok(stage.linesOf(skips).some((l) => l.includes('joined again after its death')), stage.linesOf(skips).join('\n'));
  assert.equal(deaths(), 2, 'no death was told a second time');
  // the first rises at its respawn's place in the open, once its death is as old as a rise asks
  await stage.until(() => stage.clock.now - bot.deaths[0].at > VIT_RISE_MS + 500, 200);
  assert.ok(bot.rise(stage.clock.now, 50));
  await stage.tick(20);
  assert.equal(stage.seat(bot).vitals.dead, false, 'the rise is heard');
  assert.ok(stage.linesOf(bot).some((l) => /rose where it fell, .*, in the open$/.test(l)), stage.linesOf(bot).join('\n'));
  assert.equal(deaths(), 2);
});

test('play vitals: a hurt, paralysed bot the judge lets go on a cautious journey arrives in the open counted rested in full, its hold run out on the road', { skip, timeout: 180_000 }, async (t) => {
  const stage = await staged(t);
  const bot = await stage.enter({ name: 'Wend', room: HOLD, character: { level: 10, health: 4000 } });
  const caster = await besideFoe(stage, bot, SPELLSWORD, 2);
  await stage.tick(30);
  foeCasts(stage, bot, caster, PARALYSIS);
  assert.ok(await stage.until(() => bot.paralysed, 40), 'the bot is held');
  const max = bot.entity.maxHealth;
  bot.entity.health = Math.round(max / 5);
  assert.ok(await stage.until(() => stage.seat(bot).vitals.hp === bot.entity.health, 40), 'the dungeon counts the fall');
  // the judge lets the character go on ten hours' journey by inns; its page arrives rested, as the cautious traveller does
  stage.gs.journeyed(bot.ci, { minutes: 600, cautious: true });
  await dropped(stage, bot);
  bot.entity.health = max;
  await stage.move(bot, CELL_EAST);
  const seat = stage.seat(bot);
  t.diagnostic(`left the dungeon at ${Math.round(max / 5)} of ${max}, held; arrived counted ${seat.vitals.hp}`);
  assert.equal(seat.vitals.hp, max, 'the cell counts it full');
  assert.equal(paralysisOn(seat, stage.foes(CELL_EAST).spells.magic), null, 'and holds it no more: the hold ran out on the way');
  await stage.tick(40);
  assert.deepEqual(bot.cuts, [], `the journey’s rest is never cut\n${stage.linesOf(bot).join('\n')}`);
  assert.equal(bot.paralysed, false);
});
