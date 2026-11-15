// The play tour, the three together: a fighter, a ranger and a mage (tools/lib/playKinds.mjs) in one room of a
// real game server in this process (tools/lib/playStage.mjs). One's held foe is struck, shot and cast at by the
// other two; the kill is one seat's and the body all three's, each with a bonus of its own; a quest's foe's body
// is its asker's alone; a mate's ward ends a hold and a mate's heal is paid for; one dies and a mate's Resurrect
// raises it; a staff event's mini boss takes each hit at a share among those fighting it, and a raid's leader
// stands as an elite and falls to all three.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { CELL, CELL_HOME, HOLD } from '../../tools/lib/playStage.mjs';
import { PLAYS, SPELL } from '../../tools/lib/playKinds.mjs';
import { VIT_RISE_MS } from '../../game-server/src/seatVitals.js';
import { staffBossHit } from '../../src/systems/eliteFoes.js';
import { staged, skip, story, honest, heldFoe, untilFell, loots, recallTo, foeOfKind, foeCasts, claimLine, NAMES, KIND_NAMES } from '../../tools/lib/playTour.mjs';

const ORC = 7;
const SPELLSWORD = 129;
const HOME = Object.freeze([CELL_HOME[0], 0, CELL_HOME[2]]);
/** The three stand a few metres apart, as a party walks. */
const SPREAD = Object.freeze({ fighter: [0, 0], ranger: [5, 4], mage: [4, -5] });

/** The three kinds in `room`, each a `character` of its kind with what `more` adds for it. */
async function party(stage, room, more = {}) {
  const bots = {};
  for (const kind of KIND_NAMES) {
    const [dx, dz] = SPREAD[kind];
    bots[kind] = await stage.enter({ name: NAMES[kind], room, character: { kind, ...(more[kind] ?? {}) }, home: [HOME[0] + dx, 0, HOME[2] + dz] });
  }
  await stage.tick(10);
  return bots;
}

/** Each bot's verdicts on the foe `key`, by the kind of act. */
const verdictsOn = (bot, key) => bot.verdicts.filter((v) => v.key === key);
const all = (bots) => Object.values(bots);
const stories = (stage) => stage.bots.map((b) => story(stage, b)).join('\n');

test('play tour: the fighter’s held orc is struck, shot and cast at by all three, the kill is one seat’s, and the body is all three’s with a bonus each', { skip, timeout: 240_000 }, async (t) => {
  const stage = await staged(t, { heldSwings: 'server' });
  const bots = await party(stage, CELL);
  const { fighter, ranger, mage } = bots;
  const at = fighter.at();
  const orc = await heldFoe(stage, fighter, { m: ORC, at: [at[0] - 8, at[1], at[2]] });
  const theirs = stage.serverFoe(CELL, orc.key);
  theirs.entity.maxHealth = theirs.entity.health = 2500;
  // the other two see it as the fighter's: their puppet of it, named by its asker and its number
  assert.ok(await stage.until(() => [ranger, mage].every((b) => b.foes.get(orc.key)?.ld), 60), `the orc is in each mate's stream\n${stories(stage)}`);
  for (const b of [ranger, mage]) assert.deepEqual([b.foes.get(orc.key).ao, b.foes.get(orc.key).an], [fighter.rid, orc.n], 'named by its asker and its ask');
  const did = { fighter: {}, ranger: {}, mage: {} };
  for (const kind of KIND_NAMES) bots[kind].brain = PLAYS[kind](() => orc.key, did[kind], { ward: false, closes: true });
  const covered = () => (did.fighter.swing ?? 0) >= 5 && (did.ranger.shot ?? 0) >= 5 && ['wizardsFire', 'fireball', 'shock', 'fireStorm'].every((k) => (did.mage[k] ?? 0) >= 1);
  assert.ok(await stage.until(covered, 1600), `each played its kind at the orc: ${JSON.stringify(did)}\n${stories(stage)}`);
  for (const b of all(bots)) b.brain = null;
  await stage.tick(60);
  t.diagnostic(`did ${JSON.stringify(did)}; the orc at ${theirs.entity.health} of 2500; the three's health ${all(bots).map((b) => `${b.entity.health}/${b.entity.maxHealth}`).join(', ')}`);
  // every act was the server's roll, answered to the seat that made it
  for (const b of all(bots)) assert.ok(verdictsOn(b, orc.key).length >= 4 && verdictsOn(b, orc.key).every((v) => !v.no && v.known), `${b.name}'s acts were answered\n${story(stage, b)}`);
  for (const b of all(bots)) assert.ok(Math.abs((b.foes.get(orc.key)?.h ?? -1) - theirs.entity.health) < 1e-6, `${b.name}'s stream says the server's health`);
  // only its own page's player is swung at: the orc's blows are the fighter's to ask for
  assert.ok(fighter.harms.filter((h) => h.held).length >= 1, 'the orc swung at its asker');
  assert.deepEqual([ranger, mage].flatMap((b) => b.harms.filter((h) => h.key === orc.key)), [], 'and at neither mate');

  // the ranger's shaft fells it: the kill is the ranger's, by the server's word to all three
  theirs.entity.health = 1;
  ranger.brain = (b, now) => b.shootAt(orc.key, now);
  assert.ok(await untilFell(stage, orc, 400), `the orc fell\n${stories(stage)}`);
  ranger.brain = null;
  assert.equal(theirs.killedBy, stage.seat(ranger), 'the kill is credited to the ranger');
  const said = all(bots).map((b) => b.heardLog.findLast((h) => h.f.t === 'foes' && h.f.data.x?.some((r) => r.i === orc.i && r.d === 1 && r.v))?.f.data.x.find((r) => r.i === orc.i).v ?? null);
  assert.deepEqual(said, [ranger.rid, ranger.rid, ranger.rid], 'each stream names the ranger as its killer');
  const kills = stage.events.filter((ev) => ev.k === 'kill' && ev.as !== 1);
  assert.deepEqual(kills.map((ev) => ev.ci), [ranger.ci], 'and the kill went to the ranger’s home alone');
  // the two who fought it without the last blow are told it for their Renown alone, as each page pays its player
  const fought = stage.events.filter((ev) => ev.k === 'kill' && ev.as === 1).map((ev) => ev.ci);
  assert.deepEqual(fought.sort(), [fighter.ci, mage.ci].sort(), 'and its Renown to the other two');

  // the body is all three's: each walks up, and all take at once. A place goes to one of them, a bonus to its own.
  const canon = `enc:${orc.i}`;
  assert.ok(await stage.until(() => all(bots).every((b) => b.lootWords.has(canon) && b.lootLists.has(canon)), 100), `each was told the body's list\n${stories(stage)}`);
  const word = fighter.lootWords.get(canon);
  t.diagnostic(`the body: ${fighter.lootLists.get(canon).pieces.length} pieces for ${word.n ?? 1} fighters; bonuses ${all(bots).map((b) => b.lootBonus.get(canon)?.pieces.length ?? 'none').join(', ')}`);
  assert.equal(word.n, 3, 'its terms count the three who fought it');
  for (const b of all(bots)) {
    b.goal = [orc.at[0] + SPREAD[b.kind][0] * 0.2, orc.at[1], orc.at[2] + SPREAD[b.kind][1] * 0.2];
  }
  await stage.until(() => all(bots).every((b) => Math.hypot(b.at()[0] - orc.at[0], b.at()[2] - orc.at[2]) < 2), 300);
  for (const b of all(bots)) b.goal = null;
  await stage.tick(10);
  for (const b of all(bots)) b.openBox(canon, stage.clock.now);
  await stage.tick(4);
  for (const b of all(bots)) b.takeAll(canon, stage.clock.now);
  assert.ok(await stage.until(() => all(bots).every((b) => b.takesOf(canon).every((c) => c.verdict)), 100), `every claim was answered\n${stories(stage)}`);
  const places = fighter.lootLists.get(canon).pieces.length;
  for (let p = 0; p < places; p++) {
    const got = all(bots).map((b) => b.takesOf(canon).find((c) => c.place.p === p)?.verdict?.granted ?? 0);
    assert.equal(got.filter((g) => g > 0).length, 1, `place ${p} went to one of the three: ${got}`);
  }
  for (const b of all(bots)) {
    const own = b.takesOf(canon).filter((c) => 'bp' in c.place);
    assert.deepEqual(own.filter((c) => !(c.verdict.granted > 0)).map(claimLine), [], `${b.name}'s bonus was granted to it`);
  }
  t.diagnostic(`took: ${all(bots).map((b) => `${b.kind} ${b.takesOf(canon).filter((c) => c.verdict.granted > 0).length}/${b.takesOf(canon).length}`).join(', ')}; ${stage.grants.length} grants`);
  honest(t, stage);
});

test('play tour: a quest’s foe stood by the mage falls to the fighter, and its body is the mage’s alone', { skip, timeout: 240_000 }, async (t) => {
  const stage = await staged(t, { heldSwings: 'server' });
  const bots = await party(stage, CELL);
  const { fighter, ranger, mage } = bots;
  const at = mage.at();
  const foe = await heldFoe(stage, mage, { m: ORC, at: [at[0] - 3, at[1], at[2] - 3], marks: { q: 1 } });
  assert.ok(await stage.until(() => fighter.foes.get(foe.key)?.ld, 60));
  fighter.brain = PLAYS.fighter(() => foe.key);
  stage.serverFoe(CELL, foe.key).entity.health = 1;
  assert.ok(await untilFell(stage, foe, 600), `the quest's foe fell to the fighter\n${stories(stage)}`);
  fighter.brain = null;
  fighter.goal = null;
  await stage.tick(20);
  const canon = `enc:${foe.i}`;
  assert.equal(stage.serverFoe(CELL, foe.key).killedBy, stage.seat(fighter), 'the kill is the fighter’s');
  assert.deepEqual([mage, fighter, ranger].map((b) => b.lootWords.has(canon)), [true, false, false], 'only its asker is told of its body');
  t.diagnostic(`the quest foe's body holds ${foe.pieces} pieces, told to its asker alone`);
  // the fighter who felled it stands over the body and claims a place all the same: refused, and told why
  assert.ok(fighter.claim(canon, stage.clock.now));
  await stage.tick(10);
  assert.deepEqual(fighter.claims[0].verdict && [fighter.claims[0].verdict.granted, fighter.claims[0].verdict.refused], [0, 'unborn'], `the fighter's claim: ${JSON.stringify(fighter.claims[0].verdict)}`);
  const claims = await loots(stage, mage, canon, foe.at);
  assert.ok(claims, 'the mage came to its quest’s body');
  assert.deepEqual(claims.filter((c) => !(c.verdict?.granted > 0)).map(claimLine), [], 'and every piece of it was granted to the mage');
  honest(t, stage, { allow: [/refused .* on enc:\d+: unborn/, /loot claims refused: 1 unborn/] });
});

test('play tour: a mate’s Free Action ends a hold, a mate’s Heal is paid for, and a mate’s Resurrect raises the fallen ranger, who fights on', { skip, timeout: 300_000 }, async (t) => {
  const stage = await staged(t);
  const bots = await party(stage, HOLD, { fighter: { health: 2500 }, mage: { resurrect: true, health: 2500 }, ranger: { health: 70 } });
  const { fighter, ranger, mage } = bots;
  await stage.tick(20);
  const caster = foeOfKind(stage, fighter, SPELLSWORD, 2.5);
  assert.ok(caster && recallTo(stage, fighter, caster, 2.5), 'the fighter stands by a Spellsword');
  // the mage stands a step behind the fighter, and the ranger back at the way in
  const beside = () => stage.spotNear(mage, fighter.at(), 1.5);
  assert.ok(beside() && mage.placeAt(beside(), stage.clock.now), 'the mage stands by the fighter');
  // the fighter keeps its own bottle of Free Action corked: its mate's ward is what is played here
  fighter.brain = (b, now) => b.swingAt(caster, now);
  await stage.tick(30);
  // a Paralysis that takes, by the server's own cast: the fighter is held, and its mate's Free Action lets it go
  stage.serverFoe(HOLD, caster).entity.maxHealth = stage.serverFoe(HOLD, caster).entity.health = 50_000;
  let forced = 0;
  for (let k = 0; k < 400 && !fighter.paralysed && fighter.alive; k++) {
    await stage.tick();
    if (k % 40 === 0 && fighter.farOf(caster) < 2.6) {
      foeCasts(stage, fighter, caster, SPELL.paralysis, [0, 0.99]);
      forced++;
    }
  }
  assert.ok(fighter.paralysed, `the fighter is held (${forced} casts by the test's hand)\n${stories(stage)}`);
  const heldAt = stage.clock.now;
  for (const f of stage.foes(HOLD).foes) if (f.caster) f.entity.magicka = 0;
  await stage.tick(20);
  // the mate walks into touch of the held fighter and casts the ward on it
  mage.brain = (b, now) => {
    const far = Math.hypot(b.at()[0] - fighter.at()[0], b.at()[2] - fighter.at()[2]);
    b.goal = far > 1.6 ? fighter.at() : null;
    if (fighter.paralysed && far <= b.play.touchM) b.giftTo(b.spell(SPELL.freeAction), fighter, now);
  };
  assert.ok(await stage.until(() => !fighter.paralysed, 400), `the mate's Free Action ended the hold\n${stories(stage)}`);
  const freed = stage.clock.now - heldAt;
  t.diagnostic(`the fighter was held ${freed} ms: its mate's Free Action went up ${mage.gifts.length} time(s) and the server let it go`);
  assert.ok(mage.gifts.length >= 1 && freed < 30_000, 'well inside the hold’s own rounds');
  assert.equal(stage.foes(HOLD).spells.magic.paralysed(stage.seat(fighter)), false, 'the server holds it no more');
  // hurt by the fight, the fighter is healed by its mate: the health comes on its own page, and no cut follows
  await stage.until(() => fighter.entity.health < fighter.entity.maxHealth - 30, 600);
  const hurt = fighter.entity.health;
  const cuts = fighter.cuts.length;
  let healed = 0;
  mage.brain = (b, now) => {
    const far = Math.hypot(b.at()[0] - fighter.at()[0], b.at()[2] - fighter.at()[2]);
    b.goal = far > 1.6 ? fighter.at() : null;
    if (healed < 2 && far <= b.play.touchM && b.giftTo(b.spell(SPELL.heal), fighter, now)) healed++;
  };
  await stage.until(() => healed >= 2, 400);
  mage.brain = null;
  mage.goal = null;
  await stage.tick(40);
  t.diagnostic(`the mate's Heal: ${healed} casts; the fighter went from ${hurt} to ${fighter.entity.health} (the fight goes on); cuts ${fighter.cuts.length - cuts}`);
  assert.equal(fighter.cuts.length, cuts, `a mate's heal is never cut\n${stories(stage)}`);
  const gifts = [...mage.casts.values()].filter((c) => c.gift);
  assert.ok(gifts.length >= 3 && gifts.every((c) => c.verdict && !c.verdict.no), `each gift has the server's word, and none was refused\n${story(stage, mage)}`);
  fighter.brain = null;
  fighter.goal = null;

  // the ranger walks at the dungeon's first foes with its hands down and falls; the mage comes and raises it
  ranger.brain = (b) => (b.goal = b.feetOf(b.hostile()[0] ?? '') ?? null);
  assert.ok(await stage.until(() => !ranger.alive, 3000), `the ranger fell\n${story(stage, ranger)}`);
  ranger.brain = null;
  const death = ranger.deaths[0];
  await stage.until(() => stage.clock.now - (mage.places?.at ?? 0) > 16_000, 340);
  const by = stage.spotNear(mage, death.where, 2);
  assert.ok(by && mage.placeAt(by, stage.clock.now), 'the mage comes to the body');
  await stage.tick(30);
  assert.ok(mage.cast(mage.spell('Resurrection'), null, stage.clock.now, { raise: true }), `the Resurrect went up\n${story(stage, mage)}`);
  await stage.tick(10);
  assert.ok(ranger.rise(stage.clock.now));
  await stage.tick(10);
  const rose = stage.lines.map((l) => l.line).filter((l) => l.includes(`${ranger.name} in`) && l.includes('rose where it fell'));
  assert.ok(rose.length === 1 && rose[0].endsWith(', raised'), `the rise names the Resurrect: ${rose}`);
  assert.equal(stage.seat(ranger).vitals.dead, false);
  const did = {};
  ranger.brain = PLAYS.ranger(null, did);
  await stage.tick(200);
  ranger.brain = null;
  await stage.tick(40);
  t.diagnostic(`raised ${stage.clock.now - death.at} ms after its death, the ranger: ${JSON.stringify(did)}, deaths ${ranger.deaths.length}`);
  honest(t, stage, { allow: [/ fell \(/, / raised /, /rose where it fell/, /\d+ deaths/, /died on the server's count/] });
});

test('play tour: a staff event’s mini boss takes each hit of the three at a share among those fighting it, and a hold never takes on it', { skip, timeout: 240_000 }, async (t) => {
  const stage = await staged(t, { heldSwings: 'server' });
  const bots = await party(stage, CELL, { fighter: { health: 3000 } });
  const { fighter, ranger, mage } = bots;
  const at = fighter.at();
  const HP = 3000;
  const boss = await heldFoe(stage, fighter, { m: ORC, at: [at[0] - 8, at[1], at[2]], marks: { sb: 1, hp: HP } });
  const theirs = stage.serverFoe(CELL, boss.key);
  assert.equal(theirs.entity.maxHealth, HP, 'the boss stands on the health its page named');
  assert.equal(boss.max, HP, 'which the stream says');
  // alone, a blow takes at most a hundredth of its health
  fighter.brain = PLAYS.fighter(() => boss.key);
  await stage.until(() => verdictsOn(fighter, boss.key).filter((v) => v.d > 0).length >= 4, 600);
  const alone = verdictsOn(fighter, boss.key).map((v) => v.d);
  assert.ok(Math.max(...alone) <= staffBossHit(Infinity, HP, 1), `alone, each hit is held to ${staffBossHit(Infinity, HP, 1)}: ${alone}`);
  // with the three on it, each hit is held to a third of that, a spell first cut to a tenth
  const did = { ranger: {}, mage: {} };
  ranger.brain = PLAYS.ranger(() => boss.key, did.ranger);
  mage.brain = PLAYS.mage(() => boss.key, did.mage, { ward: false, closes: true });
  await stage.until(() => [ranger, mage].every((b) => verdictsOn(b, boss.key).length >= 1), 400);
  const from = stage.clock.now + 200;
  await stage.tick(500);
  for (const b of all(bots)) b.brain = null;
  await stage.tick(60);
  const share = staffBossHit(Infinity, HP, 3);
  const after = all(bots).map((b) => verdictsOn(b, boss.key).filter((v) => v.at >= from).map((v) => v.d));
  t.diagnostic(`alone ${alone}; with three on it (each hit held to ${share}): fighter ${after[0]}, ranger ${after[1]}, mage ${after[2]}; the boss at ${theirs.entity.health} of ${HP}; ${JSON.stringify(did)}`);
  for (const [k, hits] of after.entries()) assert.ok(hits.length >= 2 && Math.max(...hits) <= share, `${KIND_NAMES[k]}'s hits are held to ${share}: ${hits}`);
  assert.ok((did.mage.paralysis ?? 0) >= 1, 'the mage cast its hold at it');
  assert.equal(boss.fxLog?.length ?? 0, 0, 'and the boss was never held');
  assert.ok(theirs.entity.health < HP && Math.abs(theirs.entity.health - boss.health) < 1e-6, 'its health is the server’s, and falls');
  honest(t, stage);
});

test('play tour: a raid’s leader stands as an elite with its traits, falls to the three, and its body carries an elite’s list for each', { skip, timeout: 240_000 }, async (t) => {
  const stage = await staged(t, { heldSwings: 'server' });
  const bots = await party(stage, CELL, { fighter: { health: 3000 } });
  const { fighter } = bots;
  const at = fighter.at();
  // the plain orc first, for its health: the leader stands on more
  const plain = await heldFoe(stage, fighter, { m: ORC, at: [at[0] + 6, at[1], at[2]], leads: 'stay', asks: false });
  const plainMax = plain.max;
  fighter.letGo(plain, stage.clock.now);
  const leader = await heldFoe(stage, fighter, { m: ORC, at: [at[0] - 8, at[1], at[2]], marks: { z: 1, bt: 3, rl: 1 } });
  const theirs = stage.serverFoe(CELL, leader.key);
  t.diagnostic(`a plain orc stands on ${plainMax} health; the raid's leader on ${leader.max}, an elite ${theirs.entity.eliteFoe === true}, a leader ${!!theirs.entity.raidLeader}, traits ${JSON.stringify(theirs.entity.bossTraits)}`);
  assert.ok(theirs.entity.eliteFoe === true && !!theirs.entity.raidLeader, 'the server stood a raid’s leader');
  assert.ok(leader.max > plainMax, 'on more health than its kind’s own');
  const did = { fighter: {}, ranger: {}, mage: {} };
  for (const kind of KIND_NAMES) bots[kind].brain = PLAYS[kind](() => leader.key, did[kind], { ward: false, closes: true });
  const fell = await untilFell(stage, leader, 2400);
  for (const b of all(bots)) {
    b.brain = null;
    b.goal = null;
  }
  t.diagnostic(`${fell ? 'the leader fell' : `the leader stands at ${theirs.entity.health}`} after ${JSON.stringify(did)}; the three's health ${all(bots).map((b) => `${b.entity.health}/${b.entity.maxHealth}`).join(', ')}`);
  assert.ok(fell, `the leader fell to the three\n${stories(stage)}`);
  const canon = `enc:${leader.i}`;
  assert.ok(await stage.until(() => all(bots).every((b) => b.lootWords.has(canon) && b.lootLists.has(canon)), 100), 'each was told the body’s list');
  const taken = [];
  for (const b of all(bots).filter((x) => x.alive)) taken.push([b.kind, await loots(stage, b, canon, leader.at)]);
  t.diagnostic(`the leader's body: ${leader.pieces} pieces; ${taken.map(([k, c]) => `${k} ${c ? `${c.filter((x) => x.verdict?.granted > 0).length}/${c.length}` : 'not reached'}`).join(', ')}`);
  for (const [k, claims] of taken) assert.deepEqual((claims ?? []).filter((c) => !(c.verdict?.granted > 0)).map(claimLine), [], `every piece ${k} asked for was granted`);
  honest(t, stage);
});
