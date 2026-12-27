// Play tests: scripted players (tools/lib/playBot.mjs) on a stage (tools/lib/playStage.mjs), a real game server in
// this process reached over real sockets, with a foe's spells landed by the server and a held foe's swings on the
// server's clock. Each scenario plays one piece of the game as an honest page plays it and reads what the server
// did: the frames each bot heard, the server's own log, and the server's count of each bot. What must hold for an
// honest player is checked after every tick, and every breach is kept: a scenario fails with all of them.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { openStage, HOLD, CEMETERY, CELL, recipeOf } from '../../tools/lib/playStage.mjs';
import { loadGameFiles } from '../../game-server/src/levels.js';
import { GS_LINGER } from '../../src/net/gsWire.js';
import { ROUND_MS } from '../../game-server/src/spells.js';
import { ledSlowestMs, LED_CLOCK_GRACE_MS } from '../../game-server/src/ledFoes.js';
import { VIT_RISE_MS } from '../../game-server/src/seatVitals.js';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const files = skip ? null : loadGameFiles(ARENA2);
const TRACE = process.env.PLAYBOTS_TRACE === '1';

/** The stock spells the bots cast and the foes cast at them, by their place in SPELLS.STD. */
const SHOCK = 8;
const WIZARDS_FIRE = 7;
const FREE_ACTION = 10;
const FIREBALL = 14;
const SILENCE = 23;
const FIRE_STORM = 25;
const MEDUSAS_GAZE = 35;
const PARALYSIS = 50;
const HAND_OF_SLEEP = 53;
const HEAL = 64;
/** The foes the scenarios look for: a class foe that casts, one with a bow, and an orc to stand in a cell. */
const SPELLSWORD = 129;
const ARCHER = 141;
const ORC = 7;
/** The health of a foe that must stand through every swing a scenario counts. */
const OUTLASTS_THE_SWINGS = 4000;

async function staged(t, opts = {}) {
  const stage = await openStage({ arena2: ARENA2, files, ...opts });
  t.after(() => stage.close());
  return stage;
}

const count = (list, key) => list.reduce((m, x) => ((m[key(x)] = (m[key(x)] ?? 0) + 1), m), {});
const seconds = (at) => ((at - 100_000) / 1000).toFixed(2);

/** What a bot did and heard, for a failed scenario's message and a traced run. */
function story(stage, bot) {
  const seat = stage.seat(bot);
  return [
    `${bot.name}: health ${bot.entity.health} (server ${seat?.vitals?.hp}), magicka ${bot.entity.magicka}, alive ${bot.alive}`,
    `  heard ${JSON.stringify(count(bot.heardLog, (h) => h.f.t))}`,
    `  sent ${JSON.stringify(count(bot.sentLog, (s) => s.f.t))}`,
    `  skips ${JSON.stringify(bot.skips)}`,
    `  verdicts ${JSON.stringify(count(bot.verdicts, (v) => `${v.kind}${v.no ? ':refused' : v.d > 0 ? ':hit' : ':miss'}`))}`,
    `  harms ${JSON.stringify(count(bot.harms, (h) => `${h.how}${h.arrow ? ':arrow' : ''}${h.held ? (h.asked ? ':asked' : ':unasked') : ''}`))}`,
    `  foe spells ${bot.harms.filter((h) => h.sp != null).map((h) => `${seconds(h.at)}s sp${h.sp} dmg${h.dmg} o${h.sv?.o} ${JSON.stringify(h.sv?.fx ?? null)}`).join('; ')}`,
    `  lingering ${bot.lingerLog.map((l) => `${seconds(l.at)}s ${JSON.stringify(l.l)}`).join('; ')}`,
    `  casts ${[...bot.casts.values()].map((c) => `${c.spell.name}${c.verdict ? (c.verdict.no ? `:refused(c ${c.verdict.c}, m ${c.verdict.m}, the bot ${c.verdict.mine}${c.whiff ? ', met nobody' : ''})` : '') : ':no word'}`).join(', ')}`,
    `  server lines: ${stage.linesOf(bot).join(' | ') || 'none'}`,
  ].join('\n');
}

/** The scenario's end: nothing breached, or every breach in one message. `but` names the kinds a scenario allows. */
function honest(t, stage, but = []) {
  const left = stage.violations.filter((v) => !but.includes(v.kind));
  if (TRACE || left.length) for (const bot of stage.bots) t.diagnostic(story(stage, bot));
  if (TRACE) t.diagnostic(`server log:\n${stage.lines.map((l) => `[${seconds(l.at)}] ${l.line}`).join('\n')}`);
  assert.equal(left.length, 0, `${left.length} breaches:\n${stage.report()}\n${stage.bots.map((b) => story(stage, b)).join('\n')}`);
}

/** The body is placed beside a foe as a Recall would place it: `metres` off, on a floor, the foe in sight. */
function recallTo(stage, bot, key, metres) {
  const spot = stage.spotBy(bot, key, metres);
  if (spot) bot.placeAt(spot, stage.clock.now);
  return !!spot;
}

/** The nearest foe of species `t` the stream named that a place beside it can be found for. */
function foeOfKind(stage, bot, t, metres) {
  return bot.hostile((_key, f) => f.t === t).find((key) => stage.spotBy(bot, key, metres)) ?? null;
}

/** The casts of a bot that were refused though they met a foe: a touch that met nobody is refused by today's rule. */
const refusedCasts = (bot) => [...bot.casts.values()].filter((c) => !c.verdict || (c.verdict.no && !c.whiff));

test('play bots: a fighter in a dungeon walks, swings, shoots and casts each range at the server’s foes, and its count never leaves the server’s', { skip, timeout: 120_000 }, async (t) => {
  const stage = await staged(t);
  const bot = await stage.enter({ name: 'Ada', room: HOLD, character: { level: 10, health: 400, spells: [SHOCK, WIZARDS_FIRE, FIRE_STORM, FIREBALL, HEAL], kit: { bow: true, arrows: 40 } } });
  assert.deepEqual([bot.served, bot.counted, bot.enforce], [true, true, true]);
  const did = { swing: 0, touch: 0, area: 0, shot: 0, missile: 0, far: 0, heal: 0, recalls: 0 };
  let idle = 0;
  // a range is cast until one of its spells lands: the bot's own swing may fell the foe before a spell leaves its hands
  const landed = (range) => [...bot.casts.values()].some((c) => c.range === range && c.blows.length);
  const wants = (what, range) => did[what] < 2 || (did[what] < 6 && !landed(range));
  bot.brain = (b, now) => {
    const k = b.hostile((key) => b.sees(key))[0];
    if (!k) {
      b.goal = null;
      idle++;
      return;
    }
    idle = 0;
    const far = b.farOf(k);
    b.goal = far > b.play.meleeM - 0.3 ? b.feetOf(k) : null;
    if (b.entity.health < b.entity.maxHealth && did.heal < 2 && b.cast(b.spell(HEAL), null, now)) return void did.heal++;
    const casts = (what, index) => b.cast(b.spell(index), k, now) && ++did[what];
    if (far <= b.play.meleeM) {
      if (b.swingAt(k, now)) did.swing++;
      if (wants('touch', 1) && (did.touch <= did.area || !wants('area', 3))) casts('touch', SHOCK);
      else if (wants('area', 3)) casts('area', FIRE_STORM);
    } else if (far > 4) {
      if (b.shootAt(k, now)) did.shot++;
      if (wants('missile', 2) && (did.missile <= did.far || !wants('far', 4))) casts('missile', WIZARDS_FIRE);
      else if (wants('far', 4)) casts('far', FIREBALL);
    }
  };
  const covered = () => did.swing >= 3 && did.touch >= 1 && did.area >= 1 && did.shot >= 2 && did.missile >= 1 && did.far >= 1 && did.heal >= 1 && bot.harms.some((h) => h.arrow) && [1, 2, 3, 4].every(landed);
  for (let k = 0; k < 1600 && !covered() && bot.alive; k++) {
    await stage.tick();
    // nothing in sight for two seconds: a Recall to the next foe, a few times, as a player would hunt on
    if (idle >= 40 && did.recalls < 4) {
      for (const kind of bot.harms.some((h) => h.arrow) ? [null] : [ARCHER, null]) {
        const next = bot.hostile((_key, f) => kind == null || f.t === kind).find((key) => stage.spotBy(bot, key, 7));
        if (next && recallTo(stage, bot, next, 7)) {
          did.recalls++;
          idle = 0;
          break;
        }
      }
    }
  }
  bot.brain = null;
  await stage.tick(40);
  t.diagnostic(`did ${JSON.stringify(did)}; ${bot.harms.filter((h) => h.arrow).length} foes' shafts and ${bot.harms.filter((h) => h.sp != null).length} foes' spells came at it`);
  // each kind of act went up, and each was answered
  assert.ok(did.swing >= 3 && did.touch >= 1 && did.area >= 1 && did.shot >= 2 && did.missile >= 1 && did.far >= 1 && did.heal >= 1, `${JSON.stringify(did)}\n${story(stage, bot)}`);
  const swings = [...bot.swings.values()];
  assert.ok(swings.every((s) => s.verdict), 'every swing has its verdict');
  assert.ok(swings.some((s) => s.verdict.d > 0), 'a blow landed');
  assert.ok(bot.verdicts.some((v) => v.kind === 'shot'), 'a shaft the server flew met a foe');
  const casts = [...bot.casts.values()];
  assert.deepEqual(refusedCasts(bot), [], `every cast that met a foe has the server's word, and none was refused\n${story(stage, bot)}`);
  for (const range of [1, 2, 3, 4]) assert.ok(casts.some((c) => c.range === range && c.blows.length), `a spell of range ${range} landed on a foe`);
  // the magicka the server says after a cast is what the page holds once it set its own cost right
  for (const c of casts.filter((x) => !x.verdict.no)) assert.ok(Math.abs(c.verdict.m - c.verdict.mine) <= 1, `${c.spell.name}: the server says ${c.verdict.m} magicka, the bot holds ${c.verdict.mine}`);
  assert.ok(bot.harms.some((h) => h.how === 'landed' && h.took > 0), 'a foe’s blow took health');
  assert.ok(bot.vit.sent > 3 && bot.batches > 100);
  assert.deepEqual(stage.linesOf(bot), [], 'the server said nothing of an honest fighter');
  honest(t, stage);
});

/** A bot beside a Spellsword that paces to and fro and swings at what comes into reach, as a page at the keys. */
async function besideCaster(stage, bot, { run = false } = {}) {
  await stage.tick(20);
  const caster = foeOfKind(stage, bot, SPELLSWORD, 5);
  assert.ok(caster, 'a Spellsword stands where a body can be placed beside it');
  assert.ok(recallTo(stage, bot, caster, 5));
  const from = bot.at();
  bot.run = run;
  bot.brain = (b, now) => {
    // the caster is left standing: the bot fights whatever else comes into reach
    const k = b.hostile((key) => key !== caster && b.sees(key) && b.farOf(key) <= b.play.meleeM)[0];
    if (k) b.swingAt(k, now);
    // a pace of two metres each way: the hold must find a body in motion
    b.goal = [from[0] + (Math.floor(now / 1000) % 2 ? 2 : -2), from[1], from[2]];
  };
  return caster;
}

/**
 * The foe `key` casts `spell` at the bot, by the server's own cast (spells.js _foeCast): the test's hand chooses
 * the spell where the foe's brain would roll for one. With `dice` the room's next rolls are those, as the server's
 * own tests set them: a low roll passes a chance, a high one fails a save.
 */
function foeCasts(stage, bot, key, spell, dice = null) {
  const foes = stage.foes(bot.room);
  const f = stage.serverFoe(bot.room, key);
  const rolls = foes.rolls;
  const next = dice ? [...dice] : [];
  foes.rolls = () => (next.length ? next.shift() : rolls());
  try {
    foes.spells._foeCast(f, foes.spells.book.get(spell), stage.seat(bot));
  } finally {
    foes.rolls = rolls;
  }
}

/** Whether the bot's last batch carried a step forward: its body is in motion as the server last heard it. */
const walking = (bot) => bot.sentLog.findLast((s) => s.f.t === 'in')?.f.f.some((f) => f[3] !== 0) === true;

/**
 * Plays until the bot is held paralysed. The foe's own brain casts as it will for ten seconds; past that the
 * test's hand has it cast a Paralysis that takes, while the bot walks beside it. Answers the casts by hand.
 */
async function untilHeld(stage, bot, caster, most = 2400) {
  let forced = 0;
  let forcedAt = -Infinity;
  for (let k = 0; k < most && bot.alive && !bot.paralysed; k++) {
    await stage.tick();
    const f = stage.serverFoe(bot.room, caster);
    const near = f && !f.dead && Math.hypot(f.ai.feet[0] - bot.at()[0], f.ai.feet[2] - bot.at()[2]) < 2.5;
    if (!bot.paralysed && k > 200 && near && walking(bot) && stage.clock.now - forcedAt > 2000) {
      forcedAt = stage.clock.now;
      foeCasts(stage, bot, caster, PARALYSIS, [0, 0.99]);
      forced++;
    }
  }
  // one cast's hold is what is measured: a foe that casts Paralysis again renews it, chance or no chance
  for (const f of stage.foes(bot.room).foes) if (f.caster) f.entity.magicka = 0;
  return forced;
}

/** Plays until the bot was held paralysed and let go again; `whenHeld` is called as the hold begins. */
async function heldAndFreed(stage, bot, caster, { most = 4000, whenHeld = null } = {}) {
  const forced = await untilHeld(stage, bot, caster);
  if (bot.paralysed) whenHeld?.();
  await stage.until(() => !bot.alive || (bot.holds.length >= 2 && !bot.holds.at(-1).held), most);
  return forced;
}

/** The hold's own checks: it began by a harm that said so, no fix came in it, and it ended by the server's word. */
function holdHeld(t, stage, bot, { early = false } = {}) {
  const [began, ended] = bot.holds;
  assert.ok(began?.held && ended && !ended.held, `the bot was held and let go: ${JSON.stringify(bot.holds)}\n${story(stage, bot)}`);
  const landing = bot.harms.find((h) => h.sv?.fx.some((r) => r[0] === GS_LINGER.paralyze));
  assert.ok(landing, 'a harm frame said the hold');
  const rounds = landing.sv.fx.find((r) => r[0] === GS_LINGER.paralyze)[1];
  const lasted = ended.at - began.at;
  t.diagnostic(`${bot.name} was held ${lasted} ms; the landing said ${rounds} rounds`);
  // the rounds run on the room's clock: the first is cut short by the landing, and an entry holds through its last
  if (early) assert.ok(lasted < rounds * ROUND_MS - 1000, `ended early: ${lasted} ms of ${rounds} rounds`);
  else assert.ok(lasted <= (rounds + 1) * ROUND_MS + 100 && lasted >= rounds * ROUND_MS - 100, `held ${lasted} ms for ${rounds} rounds\n${story(stage, bot)}`);
  const within = (x) => x.at >= began.at && x.at <= ended.at + 1000;
  assert.deepEqual(bot.fixes.filter(within), [], 'an obeying page is never put back');
  assert.equal(bot.sentLog.some((s) => (s.f.t === 'hit' || s.f.t === 'shot') && s.at > began.at && s.at < ended.at), false, 'no swing or shot went up in the hold');
  const moved = bot.sentLog.filter((s) => s.f.t === 'in' && s.at > began.at && s.at < ended.at).flatMap((s) => s.f.f);
  assert.ok(moved.length > 0 && moved.every((f) => f[3] === 0 && f[4] === 0 && f[5] === 0), 'its batches carried no input in the hold');
}

test('play bots: a foe’s Paralysis holds an obeying player for its rounds and lets it go by the server’s word, with no fix', { skip, timeout: 180_000 }, async (t) => {
  const stage = await staged(t);
  const bot = await stage.enter({ name: 'Bea', room: HOLD, character: { level: 10, health: 4000, spells: [HEAL] } });
  const caster = await besideCaster(stage, bot);
  const forced = await heldAndFreed(stage, bot, caster);
  t.diagnostic(`the foe's brain cast ${bot.harms.filter((h) => h.sp != null).length - forced} spells at the bot; the test's hand had it cast ${forced}`);
  holdHeld(t, stage, bot);
  // every spell that came was landed by the server: its damage on a word, its outcome said
  const spells = bot.harms.filter((h) => h.sp != null);
  assert.ok(spells.length > 0 && spells.every((h) => h.sv), 'each foe spell came as the server landed it');
  assert.ok(spells.filter((h) => h.dmg > 0).every((h) => h.w != null), 'a spell that hurt carries the count’s word');
  await stage.tick(20);
  assert.deepEqual(stage.linesOf(bot), []);
  honest(t, stage);
});

/** The same hold on a player whose socket lags `ms` each way and who walks as the hold lands. */
async function heldUnderLag(t, ms) {
  const stage = await staged(t);
  const bot = await stage.enter({ name: 'Lag', room: HOLD, character: { level: 10, health: 4000, spells: [HEAL] }, lag: { up: ms, down: ms } });
  const caster = await besideCaster(stage, bot);
  await heldAndFreed(stage, bot, caster);
  // the frames already on their way when the page heard of the hold carried steps the server replayed with none
  const began = bot.holds[0]?.at ?? 0;
  const late = bot.sentLog.filter((s) => s.f.t === 'in' && s.at > began - 2 * ms && s.at <= began).flatMap((s) => s.f.f).filter((f) => f[3] !== 0).length;
  t.diagnostic(`${late} frames with a step forward left the page in the ${2 * ms} ms before it heard of the hold; fixes ${JSON.stringify(bot.fixes.map((f) => f.why))}, flags ${JSON.stringify(bot.flags.map((f) => `${f.why} ${f.metres} m`))}`);
  holdHeld(t, stage, bot);
  await stage.tick(20);
  assert.deepEqual(stage.linesOf(bot), []);
  honest(t, stage);
}

test('play bots: the same hold on a walking player with a twentieth of a second of lag each way', { skip, timeout: 180_000 }, (t) => heldUnderLag(t, 50));

// The steps already on their way when the page hears of a hold are its own for the hold's grace (seatMagic.js
// holdGraceMs), so a line this slow puts nobody back.
test('play bots: the same hold with a tenth of a second of lag each way puts no obeying player back', { skip, timeout: 180_000 }, (t) => heldUnderLag(t, 100));

test('play bots: a Free Action potion ends the hold at once, a healing potion is paid for, and a ring of Free Action lets no hold stand', { skip, timeout: 180_000 }, async (t) => {
  const stage = await staged(t);
  const FREE = recipeOf('freeAction');
  const bot = await stage.enter({ name: 'Dot', room: HOLD, character: { level: 10, health: 4000, spells: [HEAL], kit: { potions: { freeAction: 2, healing: 2 } } } });
  const caster = await besideCaster(stage, bot);
  // held: a second later the bottle is drunk, and the next report names it
  let drankAt = null;
  await heldAndFreed(stage, bot, caster, { whenHeld: () => bot.later.push({ at: stage.clock.now + 1000, run: (now) => (drankAt = bot.drink(FREE) ? now : null) }) });
  holdHeld(t, stage, bot, { early: true });
  assert.ok(drankAt != null, 'the bottle was drunk');
  const freed = bot.holds[1].at - drankAt;
  assert.ok(freed >= 0 && freed <= 600, `the hold ended ${freed} ms after the bottle`);
  // hurt by now: a healing potion's health is paid from the potion's credit, and no cut comes
  const before = bot.entity.health;
  assert.ok(before < bot.entity.maxHealth, 'the fight has hurt the bot');
  assert.ok(bot.drink(recipeOf('healing'), 'health'));
  assert.ok(bot.entity.health > before, 'the potion healed');
  await stage.tick(20);
  assert.equal(bot.cuts.length, 0, 'and nothing was cut');
  assert.deepEqual(stage.linesOf(bot), []);
  // a second player, a ring of Free Action on its finger: the same foe's Paralysis lands and holds nothing
  const ringed = await stage.enter({ name: 'Eve', room: HOLD, character: { level: 10, health: 4000, kit: { ring: FREE_ACTION } } });
  await stage.tick(10);
  assert.ok(recallTo(stage, ringed, caster, 2));
  await stage.tick(30);
  const f = stage.serverFoe(HOLD, caster);
  f.entity.magicka = 500;
  let cast = 0;
  for (let k = 0; k < 600 && cast < 3 && !f.dead; k++) {
    await stage.tick();
    if (k % 30 !== 0 || ringed.farOf(caster) > 2.5) continue;
    const had = ringed.harms.length;
    foeCasts(stage, ringed, caster, PARALYSIS, [0, 0.99]);
    await stage.tick(2);
    if (ringed.harms.slice(had).some((h) => h.sp === PARALYSIS)) cast++;
  }
  assert.equal(cast, 3, `three casts of Paralysis reached the ringed bot\n${story(stage, ringed)}`);
  assert.deepEqual(ringed.holds, [], 'none held it');
  assert.ok(ringed.harms.filter((h) => h.sp === PARALYSIS).every((h) => h.sv.fx.length === 0), 'and no landing said a hold');
  assert.deepEqual(stage.linesOf(ringed), []);
  honest(t, stage);
});

test('play bots: a foe’s Silence stops a silenced player’s casts until the server says it is over, and a sleep’s drain takes fatigue by the round', { skip, timeout: 180_000 }, async (t) => {
  const stage = await staged(t);
  // at this level the dungeon's Spellswords cast Silence by touch
  const bot = await stage.enter({ name: 'Flo', room: HOLD, character: { level: 5, health: 4000, spells: [SHOCK, HEAL] } });
  await stage.tick(20);
  const caster = foeOfKind(stage, bot, SPELLSWORD, 4);
  assert.ok(caster && recallTo(stage, bot, caster, 4));
  // the caster is made to last the bot's own spells
  const f = stage.serverFoe(HOLD, caster);
  f.entity.maxHealth = f.entity.health = 100_000;
  let cast = 0;
  bot.brain = (b, now) => {
    const k = b.hostile((key) => b.sees(key) && b.farOf(key) <= b.play.touchM)[0];
    if (k && b.entity.magicka > 60 && b.cast(b.spell(SHOCK), k, now)) cast++;
  };
  const silenced = () => bot.lingerLog.some((l) => l.l.some((r) => r[0] === GS_LINGER.silenced));
  let forced = 0;
  for (let k = 0; k < 2400 && bot.alive && !(silenced() && !bot.silenced); k++) {
    await stage.tick();
    if (!silenced() && k > 200 && k % 40 === 0 && bot.farOf(caster) < 2.5) {
      foeCasts(stage, bot, caster, SILENCE, [0, 0.99]);
      forced++;
    }
  }
  t.diagnostic(`${forced} casts of Silence by the test's hand; ${cast} casts of the bot's own went up`);
  assert.ok(silenced() && !bot.silenced, `silenced, and over\n${story(stage, bot)}`);
  assert.ok((bot.skips['cast: silenced'] ?? 0) > 0, 'the bot held its casts while silenced');
  const from = bot.lingerLog.find((l) => l.l.some((r) => r[0] === GS_LINGER.silenced)).at;
  const to = bot.lingerLog.find((l) => l.at > from && !l.l.some((r) => r[0] === GS_LINGER.silenced)).at;
  assert.equal(bot.sentLog.some((s) => s.f.t === 'cast' && s.at > from + 400 && s.at < to), false, 'no cast went up while silenced');
  // a sleep by touch: a fatigue drain a round, told with each round
  const fatigue = bot.entity.fatigue;
  for (let k = 0; k < 600 && !bot.linger.has(GS_LINGER.continuousDamageFatigue); k++) {
    await stage.tick();
    if (k % 40 === 0 && bot.farOf(caster) < 2.5) foeCasts(stage, bot, caster, HAND_OF_SLEEP);
  }
  assert.ok(bot.linger.has(GS_LINGER.continuousDamageFatigue), `the drain lingers\n${story(stage, bot)}`);
  // each round throws its save afresh, so a round may take nothing: the drain is watched for its rounds
  const took = () => bot.heardLog.some((h) => h.f.t === 'fx' && h.f.f > 0) && bot.entity.fatigue < fatigue;
  const lingered = stage.clock.now;
  await stage.until(took, Math.ceil((ROUND_MS * 10) / 50));
  t.diagnostic(`a round of the drain took fatigue ${stage.clock.now - lingered} ms after it lingered`);
  assert.ok(took(), 'a round took fatigue');
  // free again, the bot's cast lands: the caster's own brain may silence it once more meanwhile
  const after = cast;
  await stage.until(() => cast > after && [...bot.casts.values()].at(-1).verdict, 1600);
  assert.ok(cast > after, `free, it casts again
${story(stage, bot)}`);
  // a cast that left the hands as the Silence landed, before its page heard of it, is the server's to refuse
  const unheard = (c) => c.sent >= from && c.sent < from + 400;
  assert.deepEqual(refusedCasts(bot).filter((c) => !unheard(c)), [], `no cast of the bot's that met a foe was refused\n${story(stage, bot)}`);
  assert.deepEqual(stage.linesOf(bot), []);
  honest(t, stage);
});

/** A bot in a cell with an orc it stands for the server to hold, made tough so the fight lasts. */
async function withHeldOrc(stage, name, { asks = true, leads = 'come', spells = [], kit = {}, tough = 5000 } = {}) {
  const bot = await stage.enter({ name, room: CELL, character: { level: 10, health: 1500, spells, kit } });
  const here = bot.at();
  const orc = bot.standHeld({ m: ORC, at: [here[0] + 6, here[1], here[2]], asks, leads }, stage.clock.now);
  assert.ok(await stage.until(() => orc.i != null && orc.health != null, 200), `the server holds the orc\n${story(stage, bot)}`);
  const theirs = stage.serverFoe(CELL, orc.key);
  assert.ok(theirs.led && theirs.asked && !theirs.caster);
  if (tough) theirs.entity.maxHealth = theirs.entity.health = tough;
  return { bot, orc, theirs };
}

/** The room's dice for the next spell a seat lands on a foe: the chance passes and the save fails, once. */
function nextStrikeTakes(stage, room) {
  const spells = stage.foes(room).spells;
  const strike = spells._strike;
  spells._strike = function (...args) {
    spells._strike = strike;
    const rolls = this.room.rolls;
    const dice = [0, 0.99];
    this.room.rolls = () => (dice.length ? dice.shift() : rolls());
    try {
      return strike.apply(this, args);
    } finally {
      this.room.rolls = rolls;
    }
  };
}

test('play bots: in a cell every swing, spell and shaft at a held foe is the server’s roll and is answered, and a held foe swings when its page asks', { skip, timeout: 180_000 }, async (t) => {
  const stage = await staged(t, { heldSwings: 'server' });
  const { bot, orc, theirs } = await withHeldOrc(stage, 'Cora', { spells: [SHOCK, WIZARDS_FIRE, FIRE_STORM, FIREBALL, PARALYSIS, MEDUSAS_GAZE, HEAL], kit: { bow: true, arrows: 40 } });
  const did = { swing: 0, touch: 0, area: 0, missile: 0, far: 0, shot: 0 };
  const turn = ['swing', 'touch', 'shot', 'area', 'missile', 'swing', 'far', 'shot'];
  let at = 0;
  bot.brain = (b, now) => {
    if (orc.dead || now - Math.max(b.lastSwing, b.lastCast, b.lastShot) < 700) return;
    const what = turn[at % turn.length];
    const index = { touch: SHOCK, area: FIRE_STORM, missile: WIZARDS_FIRE, far: FIREBALL }[what];
    const went = what === 'swing' ? b.swingAt(orc.key, now) : what === 'shot' ? b.shootAt(orc.key, now) : b.cast(b.spell(index), orc.key, now);
    if (went) {
      did[what]++;
      at++;
    }
  };
  assert.ok(await stage.until(() => at >= 16, 1200), `${JSON.stringify(did)}\n${story(stage, bot)}`);
  bot.brain = null;
  await stage.tick(60);
  t.diagnostic(`did ${JSON.stringify(did)}; the orc at ${orc.health} of ${orc.max}`);
  // each act has its verdict: a swing by its number, a shaft by its shot's, a spell by its cast's
  assert.ok([...bot.swings.values()].every((s) => s.verdict && !s.verdict.no), `every swing was rolled\n${story(stage, bot)}`);
  assert.ok([...bot.shots.values()].every((s) => s.sent && s.verdict && !s.verdict.no), `every shaft was rolled\n${story(stage, bot)}`);
  const casts = [...bot.casts.values()];
  assert.ok(casts.every((c) => c.verdict && !c.verdict.no && c.blows.length >= 1 && c.blows.every((x) => x.key === orc.key && !x.no)), `every spell was landed on the orc\n${story(stage, bot)}`);
  for (const range of [1, 2, 3, 4]) assert.ok(casts.some((c) => c.range === range), `range ${range} was cast`);
  assert.ok(theirs.entity.health < 5000 && Math.abs(theirs.entity.health - orc.health) < 1e-6, 'the health the stream says is the server’s');
  // the orc swung only when its page asked, and each ask was answered by a blow the server rolled
  const blows = bot.harms.filter((h) => h.held);
  assert.ok(blows.length >= 5 && blows.every((h) => h.asked), `each of the orc's ${blows.length} blows was asked for\n${story(stage, bot)}`);
  assert.ok(bot.swingAsks - blows.length <= 1, `${bot.swingAsks} asks, ${blows.length} blows`);
  assert.equal(stage.lines.some((l) => l.line.includes('did not ask for')), false, 'the clock swung nothing at a page that asks');
  // hurt by the orc, the bot heals itself: a self cast goes up from a cell too, and its health is paid for
  const hurt = bot.entity.health;
  assert.ok(hurt < bot.entity.maxHealth && bot.cast(bot.spell(HEAL), null, stage.clock.now));
  await stage.tick(30);
  const heal = [...bot.casts.values()].at(-1);
  assert.ok(heal.self && heal.verdict && !heal.verdict.no && bot.cuts.length === 0, `the heal was taken\n${story(stage, bot)}`);

  // Paralysis by touch, then by a missile: the record says what the server holds, and a held orc's swing is refused
  for (const [spell, range] of [[PARALYSIS, 1], [MEDUSAS_GAZE, 2]]) {
    theirs.entity.maxHealth = theirs.entity.health = 5000;
    const logged = orc.fxLog?.length ?? 0;
    nextStrikeTakes(stage, CELL);
    let went = false;
    bot.brain = (b, now) => {
      if (!went) went = b.cast(b.spell(spell), orc.key, now);
    };
    assert.ok(await stage.until(() => bot.heldParalysed(orc), 400), `the orc's record says it is held by the spell of range ${range}\n${story(stage, bot)}`);
    bot.brain = null;
    const cast = [...bot.casts.values()].at(-1);
    assert.ok(cast.range === range && cast.verdict && !cast.verdict.no && cast.blows.length === 1 && !cast.blows[0].no, 'the cast was answered');
    assert.deepEqual(orc.fxLog[logged].fx.map((r) => r[0]), [GS_LINGER.paralyze], 'its record carries the hold');
    assert.ok(stage.serverFoe(CELL, orc.key).entity.activeEffects.some((a) => a.kind === 'paralyze'), 'which is the server’s own');
    const heldFrom = stage.clock.now;
    const before = bot.harms.length;
    // an honest page's brain holds a paralysed foe; this one asks all the same, as a frame already on its way would
    orc.asksHeld = true;
    assert.ok(await stage.until(() => !bot.heldParalysed(orc), 2400), 'the hold ends by the record’s word');
    orc.asksHeld = false;
    const asks = orc.asked.filter((a) => a.held && a.at >= heldFrom).length;
    assert.ok(asks >= 2, `${asks} swings were asked of the held orc`);
    assert.equal(bot.harms.length, before, 'the server swung none of them');
    assert.ok(stage.clock.now - heldFrom >= ROUND_MS - 100, `held ${stage.clock.now - heldFrom} ms`);
    await stage.tick(80);
    assert.ok(bot.harms.length > before, 'free again, it swings when asked');
  }

  // the orc falls by the server's word, its body's list comes, a place of it is claimed and granted
  theirs.entity.health = 1;
  bot.brain = (b, now) => {
    if (!orc.dead) b.swingAt(orc.key, now);
  };
  assert.ok(await stage.until(() => orc.dead, 600), `the orc fell\n${story(stage, bot)}`);
  bot.brain = null;
  assert.ok(await stage.until(() => bot.lootWords.has(`enc:${orc.i}`) && orc.pieces != null, 200), 'the body’s word and its list came');
  t.diagnostic(`the orc's body holds ${orc.pieces} pieces`);
  if (orc.pieces > 0) {
    assert.ok(bot.claim(`enc:${orc.i}`, stage.clock.now));
    assert.ok(await stage.until(() => bot.claims[0].verdict, 100), 'the claim was answered');
    assert.ok(bot.claims[0].verdict.granted > 0, `granted: ${JSON.stringify(bot.claims[0].verdict)}`);
  }
  bot.letGo(orc, stage.clock.now);
  await stage.tick(10);
  assert.deepEqual(refusedCasts(bot), []);
  assert.deepEqual(stage.linesOf(bot), []);
  honest(t, stage);
});

/** A bot that strikes its held orc each second from melee reach and never asks for its swings, for `ms`. */
async function neverAsks(stage, name, ms) {
  const { bot, orc } = await withHeldOrc(stage, name, { asks: false, spells: [PARALYSIS] });
  bot.brain = (b, now) => b.swingAt(orc.key, now);
  assert.ok(await stage.until(() => [...bot.swings.values()].some((s) => s.verdict), 400), 'the first blade reached the orc');
  const from = stage.clock.now;
  await stage.tick(ms / 50);
  return { bot, orc, from };
}

test('play bots: a page that never asks for its held foe’s swings is hit at the foe’s own pace by the server’s clock', { skip, timeout: 180_000 }, async (t) => {
  const stage = await staged(t, { heldSwings: 'server' });
  const { bot, orc, from } = await neverAsks(stage, 'Gil', 30_000);
  const wait = ledSlowestMs(stage.seat(bot)) + LED_CLOCK_GRACE_MS;
  const blows = bot.harms.filter((h) => h.held);
  t.diagnostic(`${blows.length} blows nobody asked for in 30 s, at ${blows.map((h) => seconds(h.at)).join(', ')} s; the clock's wait is ${Math.round(wait)} ms`);
  assert.equal(bot.swingAsks, 0);
  assert.ok(blows.length >= 4 && blows.every((h) => !h.asked), `the clock swung\n${story(stage, bot)}`);
  // the first comes one wait after the fight began, and each next one wait after the last
  assert.ok(Math.abs(blows[0].at - from - wait) <= 1500, `the first blow came ${blows[0].at - from} ms into the fight`);
  for (let k = 1; k < blows.length; k++) assert.ok(Math.abs(blows[k].at - blows[k - 1].at - wait) <= 150, `blow ${k} came ${blows[k].at - blows[k - 1].at} ms after the last`);
  assert.ok(blows.some((h) => h.took > 0) && blows.every((h) => h.dmg === 0 || h.w != null), 'its blows are rolled, and come off the count');
  // the orc the bot's own spell holds paralysed is swung by no clock, and is swung again once the hold is over
  nextStrikeTakes(stage, CELL);
  let went = false;
  bot.brain = (b, now) => {
    if (!went) went = b.cast(b.spell(PARALYSIS), orc.key, now);
    else b.swingAt(orc.key, now);
  };
  assert.ok(await stage.until(() => bot.heldParalysed(orc), 400), `the orc is held\n${story(stage, bot)}`);
  const heldAt = stage.clock.now;
  assert.ok(await stage.until(() => !bot.heldParalysed(orc), 2400));
  const freedAt = stage.clock.now;
  await stage.tick(Math.ceil((wait + 1000) / 50));
  const inHold = bot.harms.filter((h) => h.at > heldAt + 100 && h.at <= freedAt);
  const after = bot.harms.filter((h) => h.at > freedAt);
  t.diagnostic(`the orc was held ${freedAt - heldAt} ms: ${inHold.length} blows in the hold, the next ${after[0] ? after[0].at - freedAt : '-'} ms after it`);
  assert.deepEqual(inHold, [], 'no blow from a paralysed orc');
  assert.ok(after.length >= 1 && after[0].at - freedAt >= wait - 150, 'and one wait after the hold the clock swings it again');
  assert.deepEqual([...new Set(stage.linesOf(bot).map((l) => l.replace(/\(\d+ so far\).*$/, '')))], [`foes: Gil in ${CELL} took a held foe's blow its page did not ask for `]);
  honest(t, stage);
});

test('play bots: with the clock only logging, the same page is hit by nothing and the log says what it would have taken', { skip, timeout: 180_000 }, async (t) => {
  const stage = await staged(t, { heldSwings: 'log' });
  const { bot } = await neverAsks(stage, 'Hal', 30_000);
  assert.deepEqual(bot.harms, [], 'no blow came');
  assert.equal(bot.entity.health, bot.entity.maxHealth);
  assert.deepEqual(stage.linesOf(bot).map((l) => l.replace(/\(\d+ so far\).*$/, '')), [`foes: Hal in ${CELL} would have taken a held foe's blow its page did not ask for `]);
  honest(t, stage);
});

test('play bots: a player falls, its claim is refused while it lies dead, a mate’s Resurrect raises it, and the log says each', { skip, timeout: 180_000 }, async (t) => {
  const stage = await staged(t);
  const fallen = await stage.enter({ name: 'Ivy', room: CEMETERY, character: { level: 10, health: 60 } });
  const mate = await stage.enter({ name: 'Jon', room: CEMETERY, character: { level: 10, health: 4000, resurrect: true } });
  const where = stage.foes(CEMETERY).key;
  const said = (start) => stage.lines.filter((l) => l.line.startsWith(start)).map((l) => l.line);
  await stage.tick(20);
  // the two stand by a foe: it fells the weak one, and the strong one keeps it busy after
  const foe = fallen.hostile().find((key) => stage.spotBy(fallen, key, 2));
  assert.ok(foe, 'a hostile foe stands where a body can be placed beside it');
  assert.ok(recallTo(stage, fallen, foe, 2) && recallTo(stage, mate, foe, 4));
  assert.ok(await stage.until(() => !fallen.alive, 2400), `the foe felled the bot\n${story(stage, fallen)}`);
  const death = fallen.deaths[0];
  await stage.tick(10);
  assert.equal(said(`vitals: Ivy in ${where} fell (its own)`).length, 1, `the death was said\n${stage.lines.map((l) => l.line).join('\n')}`);
  assert.equal(stage.seat(fallen).vitals.dead, true);
  // dead, it claims a pile: nothing is granted, and the log says a seat out of the fight claimed
  const granted = stage.grants.length;
  assert.ok(fallen.claim('loot:0', stage.clock.now));
  await stage.tick(20);
  assert.ok(fallen.lootSaid.some((s) => s.n.some(([id, why]) => id === fallen.claims[0].id && why === 'dead')), 'the claim is answered refused, by its reason');
  assert.ok(!(fallen.claims[0].verdict?.granted > 0), 'with nothing in it');
  assert.equal(stage.grants.length, granted, 'and nothing was granted');
  assert.deepEqual(said(`vitals: Ivy in ${where} sent a `), [`vitals: Ivy in ${where} sent a claim while out of the fight`]);
  assert.equal(fallen.link.closed, null, 'the dead seat’s socket stands');
  // the mate casts Resurrect by the body, and the fallen rises where it fell once its death is as old as the server asks
  mate.brain = (b, now) => {
    const k = b.hostile((key) => b.farOf(key) <= b.play.meleeM)[0];
    if (k) b.swingAt(k, now);
  };
  assert.ok(Math.hypot(...mate.at().map((v, i) => v - death.where[i])) < 8, 'the mate stands by the body');
  await stage.until(() => stage.clock.now - death.at > VIT_RISE_MS + 500, 200);
  assert.ok(mate.cast(mate.spell('Resurrection'), null, stage.clock.now, { raise: true }), `the Resurrect went up\n${story(stage, mate)}`);
  await stage.tick(20);
  assert.deepEqual(said(`vitals: Jon in ${where} raised`), [`vitals: Jon in ${where} raised Ivy`], `the raise was said\n${stage.lines.map((l) => l.line).join('\n')}`);
  assert.ok(fallen.rise(stage.clock.now));
  await stage.tick(20);
  const rose = said(`vitals: Ivy in ${where} rose where it fell`);
  assert.ok(rose.length === 1 && rose[0].endsWith(', raised'), `the rise names the Resurrect: ${rose}`);
  assert.equal(stage.seat(fallen).vitals.dead, false);
  assert.ok(fallen.alive && fallen.entity.health === Math.floor(60 * 0.3));
  // it falls again and rises with no Resurrect, long after the first: the log tells the two apart
  if (await stage.until(() => !fallen.alive, 1200)) {
    const again = fallen.deaths[1];
    await stage.until(() => stage.clock.now - again.at > VIT_RISE_MS + 20_000, 600);
    assert.ok(fallen.rise(stage.clock.now, 50));
    await stage.tick(20);
    assert.ok(said(`vitals: Ivy in ${where} rose where it fell`).at(-1).endsWith(', no Resurrect heard'), said(`vitals: Ivy in ${where} rose`).join('\n'));
  }
  const expected = [/ fell \(its own\)/, / sent a claim while out of the fight$/, / refused \S+ on loot:\d+: dead$/, / raised Ivy$/, / rose where it fell/];
  assert.deepEqual(stage.linesOf(fallen).filter((l) => !expected.some((re) => re.test(l))), [], 'nothing else was said of the fallen');
  assert.deepEqual(stage.linesOf(mate).filter((l) => !expected.some((re) => re.test(l))), [], 'nor of the mate');
  honest(t, stage);
});

// ─── what the play found ────────────────────────────────────────────────────────────────────────────────────────

test('play bots: a touch cast that meets nobody costs the page what it costs the server', { skip, timeout: 120_000 }, async (t) => {
  const stage = await staged(t);
  const bot = await stage.enter({ name: 'Wyn', room: CELL, character: { level: 10, spells: [SHOCK] } });
  await stage.tick(20);
  const P = stage.seat(bot).vitals.m;
  const credit = P.credit;
  let casts = 0;
  bot.brain = (b, now) => {
    if (casts < 3 && b.cast(b.spell(SHOCK), null, now)) casts++;
  };
  await stage.tick(100);
  const said = [...bot.casts.values()].map((c) => c.verdict);
  t.diagnostic(`three touches at nobody: the server's words ${JSON.stringify(said.map((v) => ({ c: v.c, m: v.m, no: v.no })))}; the bot holds ${bot.entity.magicka} of ${bot.entity.maxMagicka}; the server's credit fell from ${credit.toFixed(1)} to ${P.credit.toFixed(1)}`);
  // either the cast stands and costs both, or it is refused and costs neither
  for (const v of said) assert.ok(v.no ? v.c === 0 : v.mine === v.m, `the word ${JSON.stringify(v)}`);
  assert.ok(P.credit >= credit - 1, `the count's credit paid for nothing: ${credit.toFixed(1)} to ${P.credit.toFixed(1)}`);
});

test('play bots: a player whose socket drops in a hold and joins again is told at once that it is still held', { skip, timeout: 180_000 }, async (t) => {
  const stage = await staged(t);
  const bot = await stage.enter({ name: 'Rej', room: HOLD, character: { level: 10, health: 4000, spells: [HEAL] } });
  const caster = await besideCaster(stage, bot);
  await untilHeld(stage, bot, caster);
  assert.ok(bot.paralysed, 'the bot is held');
  await stage.tick(30);
  // the socket drops; three seconds on the page joins the room again, as its own retry does
  await stage.drop(bot);
  await stage.tick(60);
  await stage.knock(bot);
  const joined = stage.clock.now;
  const magic = stage.foes(HOLD).spells.magic;
  await stage.tick(2);
  const told = bot.paralysed;
  await stage.tick(100);
  const word = bot.heardLog.find((h) => h.at >= joined && h.f.t === 'fx');
  t.diagnostic(`the server holds the seat again from its welcome; the page heard of it ${word ? word.at - joined : 'never in 5 s'} ms after; fixes ${JSON.stringify(bot.fixes.filter((f) => f.at >= joined).map((f) => f.why))}; server lines ${JSON.stringify(stage.linesOf(bot))}`);
  assert.equal(magic.paralysed(stage.seat(bot)), true, 'the server holds the seat that joined again');
  assert.equal(told, true, 'and its page was told so with its welcome');
  assert.deepEqual(bot.fixes.filter((f) => f.at >= joined), [], 'so it was put back by no fix');
  assert.deepEqual(stage.linesOf(bot), []);
});

test('play bots: a paralysed player’s own Free Action ends the hold, and two held foes of which one waits its turn bring no blow of the clock’s', { skip, timeout: 180_000 }, async (t) => {
  const stage = await staged(t, { heldSwings: 'server' });
  // paralysis stops no cast: the player's own Free Action goes up, the server judges it and lets the seat go
  const bot = await stage.enter({ name: 'Kay', room: HOLD, character: { level: 10, health: 4000, spells: [FREE_ACTION] } });
  const caster = await besideCaster(stage, bot);
  let castAt = null;
  await heldAndFreed(stage, bot, caster, { whenHeld: () => bot.later.push({ at: stage.clock.now + 1000, run: (now) => (castAt = bot.cast(bot.spell(FREE_ACTION), null, now) ? now : null) }) });
  holdHeld(t, stage, bot, { early: true });
  const freed = bot.holds[1].at - castAt;
  assert.ok(castAt != null && freed >= 0 && freed <= 800, `the hold ended ${freed} ms after the cast began`);
  assert.deepEqual(refusedCasts(bot), []);
  assert.deepEqual(stage.linesOf(bot), []);
  // in a cell: one orc swings when its page asks; the other stands in reach, is struck, and waits its turn
  const { bot: two, orc, theirs } = await withHeldOrc(stage, 'Lee');
  const here = two.at();
  const waits = two.standHeld({ m: ORC, at: [here[0] - 6, here[1], here[2]], asks: false }, stage.clock.now);
  assert.ok(await stage.until(() => waits.i != null && waits.health != null, 200));
  const other = stage.serverFoe(CELL, waits.key);
  other.entity.maxHealth = other.entity.health = theirs.entity.maxHealth;
  two.brain = (b, now) => b.swingAt(waits.key, now);
  await stage.tick(600);
  const blows = two.harms.filter((h) => h.held);
  t.diagnostic(`in 30 s the asking orc swung ${blows.filter((h) => h.key === orc.key).length} times and the waiting one ${blows.filter((h) => h.key === waits.key).length}; ${[...two.swings.values()].filter((s) => s.verdict?.d > 0).length} of the bot's blows landed on the waiting one`);
  assert.ok(blows.length >= 10 && blows.every((h) => h.key === orc.key && h.asked), `only the asking orc swung\n${story(stage, two)}`);
  assert.ok([...two.swings.values()].filter((s) => s.verdict).length >= 20, 'the waiting orc was struck all the while');
  assert.deepEqual(stage.linesOf(two), []);
  honest(t, stage);
});

test('play bots: a Resurrect cast a second after the death lets the raised player fight at once', { skip, timeout: 120_000 }, async (t) => {
  const stage = await staged(t);
  const fallen = await stage.enter({ name: 'Ivy', room: CEMETERY, character: { level: 10, health: 60 } });
  const mate = await stage.enter({ name: 'Jon', room: CEMETERY, character: { level: 10, health: 4000, resurrect: true } });
  await stage.tick(20);
  const foe = fallen.hostile().find((key) => stage.spotBy(fallen, key, 2));
  assert.ok(foe && recallTo(stage, fallen, foe, 2) && recallTo(stage, mate, foe, 4));
  // the raised player's first blow, from behind, can fell this foe, and the next one stands out of its reach
  const struck = stage.serverFoe(CEMETERY, foe);
  struck.entity.maxHealth = struck.entity.health = OUTLASTS_THE_SWINGS;
  assert.ok(await stage.until(() => !fallen.alive, 2400));
  const death = fallen.deaths[0];
  await stage.until(() => stage.clock.now - death.at >= 1000, 100);
  assert.ok(mate.cast(mate.spell('Resurrection'), null, stage.clock.now, { raise: true }));
  await stage.tick(10);
  // the page says its rise at once, so a swing made in the very next tick is already a living seat's
  assert.ok(fallen.rise(stage.clock.now));
  assert.equal(fallen.riseOwed, false, 'the rise’s report went the moment it rose');
  fallen.brain = (b, now) => {
    const k = b.hostile((key) => b.farOf(key) <= b.play.meleeM)[0];
    if (k) b.swingAt(k, now);
  };
  await stage.tick(100);
  const swings = [...fallen.swings.values()];
  assert.ok(swings[0].at - death.at < VIT_RISE_MS, 'the first of them inside the wait a death holds an unraised count');
  t.diagnostic(`the raised bot's swings, by the time since its death: ${swings.map((s) => `${s.at - death.at} ms ${s.verdict ? 'answered' : 'no word'}`).join(', ')}`);
  assert.ok(swings.length >= 2 && swings.every((s) => s.verdict), 'each swing of the raised player has its verdict');
  assert.deepEqual(stage.linesOf(fallen).filter((l) => /out of the fight/.test(l)), []);
});

test('play bots: a rise in the starting dungeon is said to be the starting dungeon’s own', { skip, timeout: 120_000 }, async (t) => {
  const stage = await staged(t);
  const bot = await stage.enter({ name: 'New', room: HOLD, character: { level: 1, health: 30 } });
  assert.ok(await stage.until(() => !bot.alive, 2400), 'the dungeon’s first foes fell the newcomer');
  await stage.until(() => stage.clock.now - bot.deaths[0].at > VIT_RISE_MS + 500, 200);
  assert.ok(bot.rise(stage.clock.now, 50));
  await stage.tick(20);
  const rose = stage.lines.map((l) => l.line).filter((l) => l.includes('rose where it fell'));
  t.diagnostic(`the room is ${HOLD} and its foes are keyed ${stage.foes(HOLD).key}; the log says: ${rose.join(' | ')}`);
  assert.ok(rose.length === 1 && rose[0].endsWith(', the starting dungeon'), rose.join('\n'));
});
