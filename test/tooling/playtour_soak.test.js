// The play tour, a long soak: a fighter, a ranger and a mage (tools/lib/playKinds.mjs) play ten simulated minutes
// together in a cell of the open world, and ten in the starting dungeon, on a real game server in this process
// (tools/lib/playStage.mjs). In the cell each stands a foe, fights it to its kind with its mates at times, takes
// its body whole, lets it go, walks over the cell's edge and back, and loses its socket and joins again now and
// then. In the dungeon each hunts, loots, dies and stands again. What must hold for an honest player is checked
// after every tick, and each scenario ends on every breach it found.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { CELL, CELL_EAST, CELL_EDGE_X, CELL_HOME, HOLD } from '../../tools/lib/playStage.mjs';
import { PLAYS } from '../../tools/lib/playKinds.mjs';
import { VIT_RISE_MS } from '../../game-server/src/seatVitals.js';
import { staged, skip, honest, recallTo, loots, NAMES, KIND_NAMES, seconds } from '../../tools/lib/playTour.mjs';

const TEN_MINUTES = 10 * 60_000;
/** PLAYTOUR_LAG_MS: each bot's socket lags this long each way, for a run that looks at a slow line. None by default. */
const LAG_MS = Number(process.env.PLAYTOUR_LAG_MS) || 0;
const lag = { up: LAG_MS, down: LAG_MS };
/** The foes a soaking bot stands, in turn: an orc, a rat, a spider, a giant bat, a grizzly bear. */
const SPECIES = Object.freeze([7, 0, 6, 3, 4]);
const UNASKED = /took a held foe's blow its page did not ask for/;
const DEATHS = [/ fell \(/, /rose where it fell/, /\d+ deaths/, /died on the server's count/, /joined again after its death/];
const HUNT_M = Object.freeze({ fighter: 3, ranger: 8, mage: 7 });
/** A pack for ten minutes afield: bottles to heal with, arrows by the sheaf, and Restore Power for the mage's pool. */
const SOAK_KIT = Object.freeze({ fighter: { potions: { healing: 25 } }, ranger: { potions: { healing: 25 }, arrows: 2500 }, mage: { potions: { healing: 25, restorePower: 80 } } });

/**
 * One bot's play in the cell, a step a tick: it stands a foe, fights it, takes its body, lets it go; each third
 * foe it leads over the cell's edge before it fights it, and each fifth it fights after its socket dropped and
 * joined again. `tally` counts what it did.
 */
function cellPlay(stage, bot, tally) {
  let state = 'stand';
  let h = null;
  let since = 0;
  let side = -1;
  let did = {};
  const enter = (next, now) => {
    state = next;
    since = now;
  };
  const near = (p, m) => Math.hypot(bot.at()[0] - p[0], bot.at()[2] - p[2]) < m;
  return async (now) => {
    if (!bot.open) return;
    if (!bot.alive) {
      // dead in the open: the page stands again where it fell once the server lets a death rise
      if (state !== 'dead') {
        bot.brain = null;
        bot.goal = null;
        tally.deaths++;
        enter('dead', now);
      } else if (now - since > VIT_RISE_MS + 1000) {
        bot.rise(now, 50);
        enter('fight', now);
      }
      return;
    }
    if (state === 'stand') {
      const here = bot.at();
      const k = tally.stood++;
      h = bot.standHeld({ m: SPECIES[k % SPECIES.length], at: [here[0] - 7, here[1], here[2] + (k % 2 ? 3 : -3)], asks: k % 4 !== 3 }, now);
      did = {};
      enter('held', now);
    } else if (state === 'held') {
      if (h.i != null && h.health != null) {
        // each third foe is led over the edge first, each fifth is fought across a dropped socket
        if (tally.stood % 3 === 0) {
          side = -side;
          bot.goal = [CELL_EDGE_X + side * 12, bot.at()[1], bot.at()[2]];
          enter('cross', now);
        } else {
          bot.brain = PLAYS[bot.kind](() => h.key, did, { ward: false, closes: true });
          enter('fight', now);
        }
      } else if (now - since > 12_000) {
        tally.unheld++;
        h.gone = true;
        enter('stand', now);
      }
    } else if (state === 'cross') {
      if (near(bot.goal, 0.6) && h.i != null && h.health != null) {
        tally.crossed++;
        bot.goal = null;
        bot.brain = PLAYS[bot.kind](() => h.key, did, { ward: false, closes: true });
        enter('fight', now);
      } else if (now - since > 40_000) {
        tally.stuck++;
        bot.goal = null;
        enter('fight', now);
      }
    } else if (state === 'fight') {
      if (h.dead) {
        bot.brain = null;
        bot.goal = null;
        tally.felled++;
        for (const [key, n] of Object.entries(did)) tally.acts[key] = (tally.acts[key] ?? 0) + n;
        enter('loot', now);
      } else if (tally.stood % 5 === 0 && !h.dropped && now - since > 3000) {
        h.dropped = true;
        tally.drops++;
        await stage.drop(bot);
        await stage.tick(40);
        await stage.knock(bot);
      } else if (now - since > 90_000) {
        // a foe that will not fall is taken down, as a page takes down one that wandered off
        bot.brain = null;
        bot.goal = null;
        bot.letGo(h, now);
        tally.gaveUp++;
        enter('stand', now);
      }
    } else if (state === 'loot') {
      // a body that fell as its asker crossed the edge lies in the cell it left, where a mate stands: it is not
      // this page's to take from here, and is left behind
      if (h.i == null && h.lost != null) {
        tally.leftBehind++;
        h.gone = true;
        return enter('stand', now);
      }
      if (h.pieces == null && now - since < 4000) return;
      const claims = h.pieces == null ? null : await loots(stage, bot, `enc:${h.i}`, h.at);
      if (h.pieces == null) {
        tally.noList++;
        const box = stage.foes(bot.room)?.loot.boxes.get(`enc:${h.i}`);
        tally.notes.push(`${seconds(now)} s: ${h.key} (ask ${h.n}) died at ${seconds(h.diedAt ?? 0)} s in ${bot.room}; word ${bot.lootWords.has(`enc:${h.i}`)}, list ${bot.lootLists.has(`enc:${h.i}`)}; the server ${box ? `holds its box (base ${box.base ? 'rolled' : 'not rolled'}, only ${box.only})` : 'holds no box'}, the foe ${h.key && stage.serverFoe(bot.room, h.key) ? 'in the room' : 'not in the room'}; joined ${JSON.stringify((h.rooms ?? []).map((r) => [seconds(r.at), r.dead]))}; asked ${JSON.stringify((h.askLog ?? []).map((r) => [seconds(r.at), r.room, r.dead]))}; refused ${JSON.stringify(h.refusals.map(seconds))}; set aside ${h.lost != null}; the server: ${stage.lines.filter((l) => l.line.startsWith('stand: ') && l.line.includes(bot.name)).map((l) => `${seconds(l.at)} ${l.line}`).slice(-3).join(' | ')}`);
      }
      for (const c of claims ?? []) {
        tally.claims++;
        if (c.verdict?.granted > 0) tally.granted++;
        else tally.refused.push(`${c.k} ${JSON.stringify(c.place)} ${JSON.stringify(c.verdict)}`);
      }
      bot.letGo(h, stage.clock.now);
      enter('stand', stage.clock.now);
    }
  };
}

test('play tour: ten simulated minutes of the three in a cell: foes stood, fought, looted and let go, the edge crossed, sockets dropped, and nothing breached', { skip, timeout: 600_000 }, async (t) => {
  const stage = await staged(t, { heldSwings: 'server' });
  const bots = [];
  for (const [k, kind] of KIND_NAMES.entries()) bots.push(await stage.enter({ name: NAMES[kind], room: CELL, character: { kind, renown: 30, kit: SOAK_KIT[kind] }, home: [CELL_EDGE_X - 40 - k * 14, 0, CELL_HOME[2] + k * 20], lag }));
  const tallies = bots.map(() => ({ stood: 0, felled: 0, crossed: 0, drops: 0, deaths: 0, unheld: 0, stuck: 0, gaveUp: 0, noList: 0, leftBehind: 0, claims: 0, granted: 0, refused: [], acts: {}, notes: [] }));
  const plays = bots.map((b, k) => cellPlay(stage, b, tallies[k]));
  const until = stage.clock.now + TEN_MINUTES;
  let ticks = 0;
  while (stage.clock.now < until) {
    await stage.roam(() => true, 1);
    await stage.tick();
    for (const b of bots) if (b.cell && b.open && stage.cellOf(b) !== b.room) await stage.move(b, stage.cellOf(b));
    for (const play of plays) await play(stage.clock.now);
    ticks++;
  }
  for (const b of bots) {
    b.brain = null;
    b.goal = null;
  }
  await stage.tick(60);
  for (const [k, b] of bots.entries()) {
    const T = tallies[k];
    t.diagnostic(`${b.kind}: stood ${T.stood} foes, felled ${T.felled}, led ${T.crossed} over the edge (${b.moves ?? 0} room moves, in ${b.room}), ${T.drops} dropped sockets, ${T.deaths} deaths, ${T.gaveUp} given up, ${T.unheld} never held, ${T.noList} bodies with no list, ${T.leftBehind} left behind in a mate's cell; claims ${T.granted}/${T.claims} granted; acts ${JSON.stringify(T.acts)}; ${b.harms.length} blows at it (${b.harms.filter((h) => h.held && !h.asked).length} by the clock); health ${b.entity.health}/${b.entity.maxHealth}; frames heard ${b.heardLog.length}, sent ${b.sentLog.length}`);
    for (const note of T.notes) t.diagnostic(`${b.kind}: a body with no list: ${note}`);
    assert.ok(T.felled >= 6, `the ${b.kind} felled foes all the while: ${T.felled}`);
    assert.deepEqual(T.refused, [], `every piece the ${b.kind} asked for was granted`);
    assert.equal(T.unheld + T.noList, 0, `each of the ${b.kind}'s foes was held and each body had its list`);
  }
  t.diagnostic(`${ticks} ticks, ${seconds(stage.clock.now)} s; rooms: ${[CELL, CELL_EAST].map((r) => `${r} holds ${stage.foes(r)?.rest.size ?? 0} foes`).join(', ')}; ${stage.grants.length} grants; ${stage.lines.length} server lines`);
  honest(t, stage, { allow: [UNASKED, ...DEATHS, /asked for a \d+: refused, nothing carried/, /\d+ rest asks refused/] });
});

test('play tour: ten simulated minutes of the three in the starting dungeon: hunting, looting, dying and standing again, and nothing breached', { skip, timeout: 900_000 }, async (t) => {
  const stage = await staged(t);
  const bots = [];
  for (const kind of KIND_NAMES) bots.push(await stage.enter({ name: NAMES[kind], room: HOLD, character: { kind, kit: SOAK_KIT[kind] }, lag }));
  const start = bots[0].at();
  const tallies = bots.map(() => ({ acts: {}, recalls: 0, deaths: 0, claims: 0, granted: 0, refused: [], bodies: 0, idle: 0, tried: new Set(), passed: new Set(), diedAt: null }));
  for (const [k, b] of bots.entries()) {
    const plays = PLAYS[b.kind](null, tallies[k].acts);
    b.plays = (bot, now) => {
      tallies[k].idle = bot.hostile((key) => bot.sees(key)).length ? 0 : tallies[k].idle + 1;
      plays(bot, now);
    };
    b.brain = b.plays;
  }
  const until = stage.clock.now + TEN_MINUTES;
  while (stage.clock.now < until) {
    await stage.tick();
    const now = stage.clock.now;
    for (const [k, b] of bots.entries()) {
      const T = tallies[k];
      if (!b.alive) {
        // dead in the starting dungeon: it stands again at the way in at half its health
        if (T.diedAt == null) {
          T.diedAt = now;
          T.deaths++;
          b.brain = null;
          b.goal = null;
        } else if (now - T.diedAt > VIT_RISE_MS + 1500 && b.placeAt(start, now)) {
          b.rise(now, 50);
          T.diedAt = null;
          b.brain = b.plays;
        }
        continue;
      }
      const body = [...b.foes].find(([key, f]) => !f.xs && f.d && !T.tried.has(key) && b.farOf(key) < 10 && Math.abs(f.feet[1] - b.at()[1]) < 1.5 && b.sees(key) && !b.hostile((x) => b.farOf(x) < 6 && b.sees(x)).length);
      if (body) {
        T.tried.add(body[0]);
        const claims = await loots(stage, b, `corpse:${body[1].i}`, body[1].feet);
        if (claims) T.bodies++;
        for (const c of claims ?? []) {
          T.claims++;
          if (c.verdict?.granted > 0) T.granted++;
          // a piece a mate took first is granted to nobody else, with no reason said: that is no refusal
          else if (c.verdict?.refused) T.refused.push(`${c.k} ${JSON.stringify(c.place)} ${JSON.stringify(c.verdict)}`);
        }
      }
      // eight seconds with no blow, shot or cast: the foe it stands by is one it cannot come at (a pit, a grate),
      // so it is passed over, and the next foe is hunted, as a player walks on
      const acts = Object.values(T.acts).reduce((n, v) => n + v, 0);
      if (acts !== T.acted) [T.acted, T.actedAt] = [acts, now];
      if (T.idle >= 60 || now - (T.actedAt ?? now) > 8000) {
        for (const key of b.hostile((x) => b.sees(x)).slice(0, 1)) T.passed.add(key);
        const next = b.hostile((key) => !T.passed.has(key)).find((key) => stage.spotBy(b, key, HUNT_M[b.kind]));
        if (next && recallTo(stage, b, next, HUNT_M[b.kind])) T.recalls++;
        T.idle = 0;
        T.actedAt = now;
      }
    }
  }
  for (const b of bots) {
    b.brain = null;
    b.goal = null;
  }
  await stage.tick(60);
  const foes = stage.foes(HOLD);
  for (const [k, b] of bots.entries()) {
    const T = tallies[k];
    const spells = b.harms.filter((h) => h.sp != null);
    t.diagnostic(`${b.kind}: acts ${JSON.stringify(T.acts)}, hunted on ${T.recalls} times, ${T.deaths} deaths, ${T.bodies} bodies looted, claims ${T.granted}/${T.claims} granted; ${b.harms.length} blows at it: ${b.harms.filter((h) => h.arrow).length} shafts, ${spells.length} spells (${spells.filter((h) => h.sv?.fx.length).length} left something on it), held ${b.holds.filter((h) => h.held).length} times; health ${b.entity.health}/${b.entity.maxHealth}; frames heard ${b.heardLog.length}, sent ${b.sentLog.length}`);
    assert.ok(Object.values(T.acts).reduce((n, v) => n + v, 0) >= 20, `the ${b.kind} fought all the while: ${JSON.stringify(T.acts)}`);
    assert.deepEqual(T.refused, [], `no piece the ${b.kind} asked for was refused`);
  }
  t.diagnostic(`${seconds(stage.clock.now)} s; the dungeon: ${foes.foes.filter((f) => f.dead).length} of ${foes.foes.length} foes down, ${foes.rest.size} encounters; ${stage.grants.length} grants; ${stage.lines.length} server lines`);
  honest(t, stage, { allow: DEATHS });
});
