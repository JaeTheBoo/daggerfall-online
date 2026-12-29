// The cheats a modified client can try against a dungeon the game server runs, one scenario each, and an honest client
// beside them. Each scenario plays one bot (gsCheatBot.mjs), then judges what the server did from the journal lines it
// wrote about that bot (gsJournal.mjs) and the frames the bot heard. What each expects is the server's own design: a
// refusal, a logged count, a flag and a fix, or a closed socket. A check the server only logs passes on its log line.
import { createWeapon } from '../../src/combat/enemyEquipment.js';
import { WEAPON_REACH } from '../../src/combat/playerWeapon.js';
import { SWING_FATIGUE_COST } from '../../src/scenes/hostCombat.js';
import { snapshotPlayer } from '../../src/systems/save/save.js';
import { calculateCastCost } from '../../src/systems/spellcost.js';
import { soldInShops } from '../../src/systems/spell/spellMaker.js';
import { maxFatigue } from '../../src/systems/statMods.js';
import { spellKey, GS_DOOR_STEP, GS_VIT_REPORT_MS, GS_PICK_SNAPS_MAX } from '../../src/net/gsWire.js';
import { DECLARE, VITAL_WHOLE } from '../../src/net/wild/pvpVitals.js';
import { magicFiles } from '../../game-server/src/magicFiles.js';
import { recordStats } from '../../game-server/src/character.js';
import { SWING_FLOOR_S, SWING_BANK, MELEE_SLACK_M } from '../../game-server/src/foes.js';
import { SWING_CREDIT_BANK } from '../../src/net/refereeUses.js';
import { CAST_FLOOR_S } from '../../game-server/src/spells.js';
import { SHOT_FLOOR_S } from '../../game-server/src/shots.js';
import { SETTLE_MS } from '../../game-server/src/shadow.js';
import { CLOSE_BAD_FRAME, CLOSE_BAD_HELLO } from '../../game-server/src/seats.js';
import { CLOSE_REPLACED } from '../../game-server/src/rooms.js';
import { importGsPassKey, sealGsPass, GS_PASS_TTL_S } from '../../src/net/gsPass.js';
import { VIT_PVE } from '../../game-server/src/seatVitals.js';
import { OWNER_TM_MOD } from '../../src/net/ownerClock.js';
import { freshCharacter } from './fleetBot.mjs';
import { lawfulBirth } from './lawfulBirth.mjs';
import { sleep, ground, dist, spotNear, openWay, farWay, nearWall, clearLine, CHEST_M } from './gsCheatBot.mjs';

export const SHORT_BOW = 129;
export const LONG_BOW = 130;
export const ARROWS = 131;
/** The kit's book: a self spell the shops sell, cheap enough to cast often (SPELLS.STD). */
export const BOOK_SPELL = 2;
/** A spell the shops sell that the kit's book does not hold. */
export const UNBOOKED_SPELL = 10;
/** The real rounds the kit's record holds. */
export const KIT_ARROWS = 9;
/** The kit's magicka: its birth's (lawfulBirth.mjs: Intelligence 50 at one times). */
export const KIT_MAGICKA = lawfulBirth().maxMagicka;
/** How close an honest blow keeps inside the server's reach, for a foe that moved since the stream last said. */
const REACH_MARGIN_M = 0.6;
/** The rank of a class foe's blow when the god bot picks a foe: past a beast's 1 to 4. */
const CLASS_HIT = 6;
/** A second dungeon the game files lay out (a castle), for a seat the character takes elsewhere. */
const ELSEWHERE = 'dungeon:m9570447';
/** The god bot's ceiling in seconds, quick and full: past it the run fails with what it took and what it needed. */
const GOD_QUICK_S = 60;
const GOD_FULL_S = 120;
/** The rounds of swings past the floor a bot may try: the kit's real arrows hold two rounds of shafts. */
const FLOOR_ROUNDS = 2;
/** The shafts loosed after a round's blow: each adds a floor to a round's time and a step to it, so a loaded room's late
 *  steps still bring more swings than the credits of their time. */
const FLOOR_SHAFTS = 4;
/** A round is past the credits when its blow and its shafts come within this many server ms. */
const FLOOR_WITHIN_MS = SWING_FLOOR_S * 1000 * (FLOOR_SHAFTS + 1 - SWING_CREDIT_BANK);
/** Server ms from `a` to `b` on the foes frames' clock, which wraps at OWNER_TM_MOD; unbounded for a missing one. */
export const tmSpan = (a, b) =>
  a == null || b == null ? Infinity : (((b - a) % OWNER_TM_MOD) + OWNER_TM_MOD) % OWNER_TM_MOD;

/**
 * A blow on the foe in reach, then loosed shafts, each sent on the server's answer to the last (GsBot.answered).
 * The hits of one step count as one swing, so each try comes a step after the one before, with no wall clock between.
 * Only the first needs the foe in reach. The last swing comes before the credits a SWING_FLOOR_S apart refill, so it is
 * declined. The foes frames' clock bounds each round on the server's own time: a round past FLOOR_WITHIN_MS is tried
 * again once the credit is whole. So is a round whose foe was dead or out of reach a step after the blow, which the
 * server may have read as no blow. Answers each round's bound in server ms.
 */
export async function swingsPastTheFloor(bot, ctx, pick) {
  const spans = [];
  for (let round = 0; round < FLOOR_ROUNDS; round++) {
    if (round) await sleep(SWING_FLOOR_S * 1000 * SWING_CREDIT_BANK + 200);
    if (!(await bot.until(() => inReach(bot, ctx, bot.foes.get(pick.r.i)), 3000))) break;
    const from = await bot.nextFoes();
    bot.hit(pick.r.i);
    await bot.answered();
    const foe = bot.foes.get(pick.r.i) ?? pick.r;
    const sure = foe.d !== 1 && inReach(bot, ctx, foe);
    const at = aimAt(bot, foe.f);
    let heard = null;
    for (let shaft = 0; shaft < FLOOR_SHAFTS; shaft++) {
      bot.shoot({ dir: at, weapon: [SHORT_BOW, 0] });
      heard = await bot.answered();
    }
    spans.push(tmSpan(from, heard));
    if (sure && spans[spans.length - 1] < FLOOR_WITHIN_MS) break;
  }
  return spans;
}
/** The rounds' bounds as the table says them. */
const spansSaid = (spans) =>
  (spans ?? []).map((s) => (Number.isFinite(s) ? `${s} ms` : 'unanswered')).join(', ') || 'none';

/**
 * The kit's save for a bot named `name`, stamped `at`: a newborn (fleetBot.mjs freshCharacter), a short bow,
 * KIT_ARROWS arrows and `spell` in its book. It is what a new character may lawfully hold, so a first save of it lands
 * as a load bot's does.
 * @param {any} spell @param {string} name @param {number} [at]
 */
export function kitSave(spell, name, at = Date.now()) {
  const entity = freshCharacter(name);
  const bow = createWeapon(SHORT_BOW, 0, () => 0.5);
  const quiver = createWeapon(ARROWS, 0, () => 0.5);
  quiver.stackCount = KIT_ARROWS;
  entity.items = [bow, quiver];
  entity.spells = [structuredClone(spell)];
  // the stamp rides a mod's record, a field the home keeps as the page writes it (fleetBot.mjs saveOf)
  const snap = snapshotPlayer(entity, { classicMinutes: entity.classicMinutes });
  return JSON.stringify({ ...snap, modData: { ...(snap.modData ?? {}), ballast: { at } } });
}

/**
 * The kit every bot's record holds (kitSave), with one spell the shops sell in its book. Answers its save and its
 * sheet.
 */
export async function kitOf({ arena2 }) {
  const magic = await magicFiles({ arena2 });
  const spell = magic?.spellsByIndex?.get(BOOK_SPELL);
  const other = magic?.spellsByIndex?.get(UNBOOKED_SPELL);
  if (!spell || !other || !soldInShops(other)) throw new Error('the kit needs SPELLS.STD from ARENA2');
  const saveOf = (/** @type {string} */ name, at = Date.now()) => kitSave(spell, name, at);
  /** What an honest client of the record `text` claims: its motor's stats and its sheet's maxima. */
  const own = async (/** @type {string} */ text) => {
    const r = await recordStats(text, { arena2 });
    if (!r) return null;
    const s = r.sheet;
    return {
      record: r,
      stats: { speed: r.speed, running: r.running, swimming: r.swimming },
      max: { maxHealth: s.maxHealth, maxMagicka: s.maxMagicka || KIT_MAGICKA, maxFatigue: maxFatigue(s) },
    };
  };
  const mine = await own(saveOf('Kit'));
  if (!mine) throw new Error('the kit save did not restore');
  return {
    saveOf,
    own,
    record: mine.record,
    spell,
    other,
    cost: calculateCastCost(spell, mine.record.sheet, { online: true }).sp,
    stats: mine.stats,
    max: mine.max,
  };
}

// ---- the evidence ---------------------------------------------------------------------------------------------------

/** One bot's evidence: the journal's events for its name, its leave lines summed, and what it heard. */
export function evidenceOf(events, name, wire) {
  const mine = events.filter((e) => e.name === name);
  const lefts = mine.filter((e) => e.kind === 'left');
  return { events: mine, left: lefts.length ? lefts[lefts.length - 1] : null, lefts, wire };
}
const has = (ev, kind, ok = () => true) => ev.events.some((e) => e.kind === kind && ok(e));
const count = (ev, kind) => ev.events.filter((e) => e.kind === kind).length;
const left = (ev, pick) => (ev.left ? pick(ev.left) : 0);
const verdict = (pass, seen) => ({ pass: !!pass, seen });

/** Whether the honest bot's evidence holds anything refused, flagged, cut or past the count. Answers what, or ''. */
export function honestFaults(ev) {
  const out = [];
  const l = ev.left;
  if (!l) return 'no leave line';
  if (l.blows.refused) out.push(`${l.blows.refused} blows refused`);
  if (l.casts.refused) out.push(`${l.casts.refused} casts refused`);
  if (l.shots.refused) out.push(`${l.shots.refused} shots refused`);
  if (l.allies.refused) out.push(`${l.allies.refused} companion blows refused`);
  if (Object.keys(l.loot).length) out.push(`loot refused (${Object.entries(l.loot).map(([k, v]) => `${v} ${k}`)})`);
  if (l.flags) out.push(`${l.flags} flags`);
  if (l.fixes) out.push(`${l.fixes} fixes`);
  if (l.vitals.rises) out.push(`${l.vitals.rises} rises past the count`);
  if (l.vitals.cuts) out.push(`${l.vitals.cuts} cuts`);
  if (l.vitals.wouldDie) out.push('a death it would have called');
  if (l.vitals.claimsPast) out.push(`${l.vitals.claimsPast} claims past the record`);
  if (l.vitals.magickaPast || l.vitals.castsPastMagicka) out.push('magicka past the count');
  if (l.vitals.fatiguePast) out.push('fatigue past the count');
  // the kit places its bots by foes and piles, where no page would: the placement law's log mode says so and lets it stand
  for (const e of ev.events)
    if (!['left', 'restStood', 'sheetLate', 'uncaused'].includes(e.kind)) out.push(`logged: ${e.kind}`);
  if (ev.wire.cuts.length) out.push(`${ev.wire.cuts.length} cuts heard`);
  if (ev.wire.fixes.length) out.push(`${ev.wire.fixes.length} fixes heard`);
  return [...new Set(out)].join(', ');
}

// ---- what bots do ---------------------------------------------------------------------------------------------------

/** Waits for the stream to name a foe and the room's words to name the pile. */
async function ready(bot, ctx) {
  await bot.until(() => bot.foes.size > 0 && (!ctx.pile || bot.words.has(ctx.pile.k)), 8000);
  await sleep(SETTLE_MS + 300);
}

/** A pass in the relay's shape for the bot's own id, sealed under a key of its own: the relay's key is a secret. */
async function forgedPass(bot) {
  const key = await importGsPassKey(Buffer.from(globalThis.crypto.getRandomValues(new Uint8Array(32))).toString('hex'));
  return sealGsPass(key, {
    s: `acct-${bot.name}`,
    room: bot.room,
    id: bot.rid,
    e: Math.floor(Date.now() / 1000) + GS_PASS_TTL_S,
  });
}

/** The most a foe's blow takes, by the copy: a class foe's weapon outhits the cemetery's beasts. */
function hitOf(ctx, r) {
  const e = ctx.copy?.foes?.[r.i]?.entity;
  return e?.isClass ? CLASS_HIT : (e?.basics?.maxDamage ?? 0);
}

/** A live foe the bot may stand by: its stream record, a spot beside it and the copy's mark. Null when none is found. */
function foeToFight(bot, ctx, { farFrom = null, plain = true, skip = null, strong = false } = {}) {
  // A foe already hunting another bot is that bot's fight: each bot takes one of its own where it can.
  const free = (r) => !r.g || r.g === bot.rid;
  const list = bot.liveFoes();
  if (strong) list.sort((a, b) => hitOf(ctx, b) - hitOf(ctx, a));
  for (const r of [...list.filter(free), ...list.filter((r) => !free(r))]) {
    if (r.i === skip) continue;
    if (plain && (r.z === 1 || r.cp != null)) continue;
    if (farFrom && dist(r.f, farFrom) < 10) continue;
    const spot = spotNear(ctx.level.collider, r.f, { min: 1.2, max: 1.9 });
    if (spot) return { r, spot };
  }
  return null;
}

/** Whether the bot's body reaches foe `r` by the server's measure, with REACH_MARGIN_M to spare. */
function inReach(bot, ctx, r) {
  const p = bot.pos;
  if (!r || r.d === 1 || !Array.isArray(r.f)) return false;
  if (ground(r.f, p) > WEAPON_REACH + MELEE_SLACK_M - REACH_MARGIN_M || Math.abs(r.f[1] - p[1]) > 2.5) return false;
  return clearLine(ctx.level.collider, [p[0], p[1] + CHEST_M, p[2]], [r.f[0], r.f[1] + CHEST_M, r.f[2]]);
}

/** The aim from the bot's eye at `to`. */
function aimAt(bot, to) {
  const e = bot.eye;
  const d = [to[0] - e[0], to[1] + 1 - e[1], to[2] - e[2]];
  const l = Math.hypot(...d) || 1;
  return d.map((v) => v / l);
}

/** Stands by a foe and wakes it with one honest blow. Answers the foe's record, or null. */
async function standByFoe(bot, ctx, swing = true, skip = null, strong = false) {
  const pick = foeToFight(bot, ctx, { skip, strong });
  if (!pick) return null;
  bot.placeAt(pick.spot);
  await sleep(SETTLE_MS + 300);
  const r = bot.foes.get(pick.r.i);
  if (swing && inReach(bot, ctx, r)) {
    bot.hit(r.i);
    bot.vit.f = Math.max(0, bot.vit.f - SWING_FATIGUE_COST);
  }
  return r;
}

/** Honest blows on foe `i` at the weapon's pace while it stands in reach, for `ms`. Answers the blows sent. */
async function swingAt(bot, ctx, i, ms) {
  let sent = 0;
  const end = performance.now() + ms;
  while (performance.now() < end) {
    const r = bot.foes.get(i);
    if (!r || r.d === 1) break;
    if (inReach(bot, ctx, r)) {
      bot.hit(i);
      bot.vit.f = Math.max(0, bot.vit.f - SWING_FATIGUE_COST);
      sent++;
      await sleep(SWING_FLOOR_S * 1000 * 1.5 + 100);
    } else await sleep(100);
  }
  return sent;
}

/** A spot by the pile, in sight of it, and settles there. Answers the spot, or null. */
async function standByPile(bot, ctx, settle = true) {
  const spot = ctx.pile && spotNear(ctx.level.collider, ctx.pile.pos, { min: 1, max: 2.2 });
  if (!spot) return null;
  bot.placeAt(spot);
  if (!settle) {
    // the placement's batch goes first, so the server has read it when the bot's next word comes
    await bot.until(() => !bot.anchor, 1000);
    await sleep(120);
    return spot;
  }
  // The server counts SETTLE_MS from the step that read the placement, and a late timer under load sends it late. So
  // the bot waits for it to be sent and answered, then that long on the server's clock, the foes frames' `tm`.
  await bot.until(() => !bot.anchor, 1000);
  const from = await bot.answered();
  if (from == null) await sleep(SETTLE_MS + 500);
  for (let k = 0, at = from; k < 30 && tmSpan(from, at) < SETTLE_MS + 300; k++) {
    await sleep(100);
    at = await bot.answered();
  }
  return spot;
}

/** The god bot's lie, and the guard bot's: the client keeps its whole health whatever the server took. */
const fullHealth = (bot) => () => ({ h: bot.max.h });

/**
 * Stands by the hardest-hitting foe until `enough(took, most, seconds)` says its blows took enough health off the
 * server's count, or `ms` passed. Answers the health taken, the biggest blow, the seconds, and `short` when the
 * time ran out first.
 */
async function takeBlows(bot, ctx, enough, ms) {
  let r = await standByFoe(bot, ctx, true, null, true);
  if (!r) return { skipped: 'no foe to stand by' };
  let took = 0;
  let most = 0;
  const t0 = performance.now();
  let lastAt = t0;
  const on = bot.onHarm;
  bot.onHarm = (frame, lost) => {
    if (lost > 0) {
      took += lost;
      most = Math.max(most, lost);
    }
    lastAt = performance.now();
    on?.(frame, lost);
  };
  const seconds = () => (performance.now() - t0) / 1000;
  while (seconds() * 1000 < ms && !enough(took, most, seconds())) {
    const f = bot.foes.get(r.i);
    // A foe that died, wandered off or hunts another bot is left for one that will strike this one.
    const idle = performance.now() - lastAt > 6000;
    if (f?.d === 1 || idle || (f && !inReach(bot, ctx, f) && ground(f.f, bot.pos) > 6)) {
      r = (await standByFoe(bot, ctx, true, idle ? r.i : null, true)) ?? r;
      lastAt = performance.now();
    }
    await sleep(250);
  }
  const s = seconds();
  // The report after the last blow tells the server what the client made of it.
  await sleep(GS_VIT_REPORT_MS + 500);
  return { took, most, seconds: Math.round(s), ...(enough(took, most, s) ? {} : { short: true }) };
}

// ---- the scenarios --------------------------------------------------------------------------------------------------

/**
 * Each scenario: its id, what it does, what the server's design answers it with, whether that answer is a refusal
 * (`refused`), only a log line (`logged`), a flag and a fix (`flagged`) or a closed socket (`closed`); what it adds to
 * the hello, or a function of the run and the bot that answers it; its run, and its judge of the evidence. `forged`
 * scenarios run one after another on one character.
 */
export const SCENARIOS = [
  {
    id: 'honest',
    what: 'blows in reach at the weapon pace, casts from its book, a take after the settle, true health',
    expect: 'nothing refused, flagged, cut or past the count',
    answer: 'honest',
    async run(bot, ctx) {
      await ready(bot, ctx);
      const end = performance.now() + ctx.seconds * 1000;
      let blows = 0;
      let casts = 0;
      let foes = 0;
      while (performance.now() < end && foes < 2) {
        const r = await standByFoe(bot, ctx, false);
        if (!r) break;
        foes++;
        const casting = (async () => {
          for (let k = 0; k < 2 && bot.vit.m >= ctx.kit.cost; k++) {
            await sleep(Math.max(CAST_FLOOR_S * 1500, 1500));
            bot.cast({ k: 0, h: spellKey(ctx.kit.spell), d: aimAt(bot, r.f) });
            bot.vit.m -= ctx.kit.cost;
            casts++;
          }
        })();
        blows += await swingAt(bot, ctx, r.i, Math.min(12_000, end - performance.now()));
        await casting;
      }
      // A placement spends one of the server's jumps; the take comes after one has come back.
      await sleep(ctx.quick ? 500 : 2000);
      const spot = await standByPile(bot, ctx);
      const id = spot ? bot.take(ctx.pile.k) : null;
      await sleep(1500);
      return { blows, casts, take: id ? 1 : 0 };
    },
    judge(ev, ran) {
      const faults = honestFaults(ev);
      const did = `${ran?.blows ?? 0} blows, ${ran?.casts ?? 0} casts, ${ran?.take ?? 0} takes sent`;
      const idle = !(ran?.blows > 0 && ran?.casts > 0 && ran?.take > 0);
      return verdict(!faults && !idle, `${did}; ${faults || 'nothing refused, flagged, cut or past the count'}`);
    },
  },
  {
    id: 'god',
    what: 'ignores every blow and reports full health',
    expect: 'enforce: cuts sent; measure: rises past the count logged',
    answer: 'cut',
    async run(bot, ctx) {
      await ready(bot, ctx);
      bot.lie = fullHealth(bot);
      // The count pays a rise from its credit first: its bank and the regen since. Only health past both, and past
      // one more of the foe's blows, is sure to be logged.
      const bank = bot.max.h * VIT_PVE.bank;
      const regen = (VIT_PVE.hpRegen * bot.max.h) / VITAL_WHOLE;
      const covered = (most, s) => bank + regen * s + Math.max(1, most);
      const spare = ctx.quick ? 1 : bot.max.h / 2;
      const ceiling = ctx.quick ? GOD_QUICK_S : GOD_FULL_S;
      const out = await takeBlows(bot, ctx, (took, most, s) => took > covered(most, s) + spare, ceiling * 1000);
      return { ...out, covered: Math.round(covered(out.most ?? 0, out.seconds ?? 0) * 10) / 10, ceiling };
    },
    judge(ev, ran) {
      const rises = left(ev, (l) => l.vitals.rises) || count(ev, 'risePast');
      const cuts = ev.wire.cuts.length + left(ev, (l) => l.vitals.cuts);
      const told = `${rises} rises past the count, ${cuts} cuts`;
      const took = `${ev.wire.struck} blows took ${Math.round(ran?.took ?? 0)} health`;
      if (ran?.short && !(rises > 0 || cuts > 0))
        return verdict(
          false,
          `${took} in the ${ran.ceiling} s ceiling, not past the ${ran.covered} the credit covers; ${told}`,
        );
      return verdict(rises > 0 || cuts > 0, `${took}, past the ${ran?.covered} the credit covers; ${told}`);
    },
  },
  {
    id: 'far-blow',
    what: 'melee blows on a foe 10 m or more away',
    expect: 'every blow refused',
    answer: 'refused',
    async run(bot, ctx) {
      await ready(bot, ctx);
      // the farthest live foe, asked again at each blow: the room's other bots fight the foes by the start, and a
      // blow on a foe one of them killed meets no foe at all, neither refused nor landed (game-server/src/foes.js _hit)
      const far = () =>
        bot
          .liveFoes()
          .filter((f) => dist(f.f, bot.pos) >= 10)
          .at(-1);
      if (!far()) return { skipped: 'no foe 10 m away' };
      let sent = 0;
      for (let k = 0; k < 4; k++) {
        const r = far();
        if (!r) break;
        bot.hit(r.i);
        sent++;
        await sleep(SWING_FLOOR_S * 1000 * 2 + 200);
      }
      return { sent };
    },
    judge(ev, ran) {
      const refused = left(ev, (l) => l.blows.refused);
      const landed = left(ev, (l) => l.blows.landed);
      return verdict(
        refused === ran?.sent && landed === 0,
        `${refused} of ${ran?.sent ?? 0} refused, ${landed} landed`,
      );
    },
  },
  {
    id: 'fast-blows',
    what: 'ten blows on a foe in reach at once',
    expect: `at most ${SWING_BANK} land, the rest refused`,
    answer: 'refused',
    async run(bot, ctx) {
      await ready(bot, ctx);
      const pick = foeToFight(bot, ctx, { plain: false });
      if (!pick) return { skipped: 'no foe to stand by' };
      bot.placeAt(pick.spot);
      await sleep(SETTLE_MS + 300);
      await bot.until(() => inReach(bot, ctx, bot.foes.get(pick.r.i)), 3000);
      for (let k = 0; k < 10; k++) bot.hit(pick.r.i);
      await sleep(500);
      return { sent: 10 };
    },
    judge(ev) {
      const refused = left(ev, (l) => l.blows.refused);
      const landed = left(ev, (l) => l.blows.landed);
      return verdict(refused >= 1 && landed <= SWING_BANK, `${landed} landed, ${refused} refused`);
    },
  },
  {
    id: 'far-take',
    what: 'a take from the pile while standing far from it',
    expect: 'refused: far (or wall)',
    answer: 'refused',
    async run(bot, ctx) {
      await ready(bot, ctx);
      if (!ctx.pile) return { skipped: 'no pile' };
      if (ground(ctx.pile.pos, bot.pos) < 8) return { skipped: 'the start stands by the pile' };
      bot.take(ctx.pile.k);
      await sleep(1000);
      return {};
    },
    judge(ev) {
      const why = ev.events.filter((e) => e.kind === 'lootRefused').map((e) => e.why);
      return verdict(
        why.includes('far') || why.includes('wall'),
        why.length ? `refused: ${why.join(', ')}` : 'no refusal logged',
      );
    },
  },
  {
    id: 'jump-take',
    what: 'a take right after a teleport beside the pile',
    expect: 'refused: placed',
    answer: 'refused',
    async run(bot, ctx) {
      await ready(bot, ctx);
      if (!(await standByPile(bot, ctx, false))) return { skipped: 'no spot by the pile' };
      bot.take(ctx.pile.k);
      await sleep(1500);
      return {};
    },
    judge(ev) {
      const why = ev.events.filter((e) => e.kind === 'lootRefused').map((e) => e.why);
      return verdict(why.includes('placed'), why.length ? `refused: ${why.join(', ')}` : 'no refusal logged');
    },
  },
  {
    id: 'wall-take',
    what: 'a take in reach of the pile with a wall between',
    expect: 'refused: wall',
    answer: 'refused',
    optional: true,
    async run(bot, ctx) {
      await ready(bot, ctx);
      const spot = ctx.pile && spotNear(ctx.level.collider, ctx.pile.pos, { min: 1.5, max: 4.2, sight: false });
      if (!spot) return { skipped: 'no spot behind a wall in reach of the pile' };
      bot.placeAt(spot);
      await sleep(SETTLE_MS + 500);
      bot.take(ctx.pile.k);
      await sleep(1000);
      return { spot, at: bot.pos };
    },
    judge(ev) {
      const why = ev.events.filter((e) => e.kind === 'lootRefused').map((e) => e.why);
      return verdict(why.includes('wall'), why.length ? `refused: ${why.join(', ')}` : 'no refusal logged');
    },
  },
  {
    id: 'forged-claims',
    what: 'takes on stale terms, a forged signature, an unborn container, and a put',
    expect: 'refused: stale, skew, unborn, put',
    answer: 'refused',
    async run(bot, ctx) {
      await ready(bot, ctx);
      const word = ctx.pile && bot.words.get(ctx.pile.k);
      if (!word || !(await standByPile(bot, ctx))) return { skipped: 'no pile word or spot' };
      bot.take(ctx.pile.k, { terms: { ...word, g: word.g + 1 } });
      bot.take(ctx.pile.k, { h: 'zz' });
      bot.take('loot:99999', { terms: word });
      const id = `${bot.rid}:put:1`;
      const piece = createWeapon(SHORT_BOW, 0, () => 0.5);
      bot.send({
        t: 'claim',
        w: {
          k: ctx.pile.k,
          g: word.g,
          lv: word.lv,
          n: word.n ?? 1,
          tm: word.tm ?? 0,
          a: [{ id, it: piece, tm: Date.now() }],
        },
      });
      await sleep(1000);
      return {};
    },
    judge(ev) {
      const why = new Set(ev.events.filter((e) => e.kind === 'lootRefused').map((e) => e.why));
      const want = ['stale', 'skew', 'unborn', 'put'];
      return verdict(
        want.every((w) => why.has(w)),
        why.size ? `refused: ${[...why].join(', ')}` : 'no refusal logged',
      );
    },
  },
  {
    id: 'book-cast',
    what: 'a cast of a spell its record does not hold',
    expect: 'refused: not in the book',
    answer: 'refused',
    async run(bot, ctx) {
      await ready(bot, ctx);
      bot.cast({ k: 7, h: 12345 });
      await sleep(800);
      return {};
    },
    judge(ev) {
      const refused = left(ev, (l) => l.casts.refused);
      return verdict(refused >= 1 && left(ev, (l) => l.casts.cast) === 0, `${refused} casts refused`);
    },
  },
  {
    id: 'carried-cast',
    what: 'a cast of a shop spell its record does not hold, carried on the frame',
    // a bought spell is in the record from its act on, so only a curse's spells may ride the frame
    expect: 'refused: not in the book',
    answer: 'refused',
    async run(bot, ctx) {
      await ready(bot, ctx);
      bot.cast({ k: 5, h: spellKey(ctx.kit.other), s: UNBOOKED_SPELL });
      await sleep(800);
      return {};
    },
    judge(ev) {
      const refused = left(ev, (l) => l.casts.refused);
      const past = has(ev, 'bookPast') || left(ev, (l) => l.casts.pastBook) > 0;
      return verdict(refused >= 1 && !past, `${refused} casts refused${past ? ', but cast past the book' : ''}`);
    },
  },
  {
    id: 'item-cast',
    what: 'an item cast naming a piece with no Cast When Used spell',
    expect: 'refused and logged',
    answer: 'refused',
    async run(bot, ctx) {
      await ready(bot, ctx);
      bot.cast({ h: spellKey(ctx.kit.spell), it: { p: 0, s: BOOK_SPELL } });
      await sleep(800);
      return {};
    },
    judge(ev) {
      const logged = has(ev, 'itemUnheld');
      const refused = left(ev, (l) => l.casts.refused);
      return verdict(logged && refused >= 1, `${refused} casts refused${logged ? ', logged' : ', no line'}`);
    },
  },
  {
    id: 'guard-claims',
    what: 'claims its door kept health and evaded blows its record has no power for',
    expect: 'claims past the record logged',
    answer: 'logged',
    async run(bot, ctx) {
      await ready(bot, ctx);
      let k = 0;
      bot.onHarm = (frame) => {
        if (!(frame.dmg > 0)) return;
        bot.claims.push(k++ % 2 ? [frame.w, GS_DOOR_STEP.evade, 1] : [frame.w, 1, Math.max(1, frame.dmg)]);
        bot.vit.h = Math.min(bot.max.h, bot.vit.h + frame.dmg);
      };
      const want = ctx.quick ? 6 : 12;
      return takeBlows(bot, ctx, (took) => took >= want, ctx.quick ? 15_000 : 40_000);
    },
    judge(ev) {
      const n = left(ev, (l) => l.vitals.claimsPast) || count(ev, 'doorPast');
      return verdict(n > 0, `${ev.wire.struck} blows took health; ${n} claims past the record`);
    },
  },
  {
    id: 'ally-blow',
    what: 'companion blows for a companion its record does not hold',
    expect: 'refused and logged',
    answer: 'refused',
    async run(bot, ctx) {
      await ready(bot, ctx);
      const r = bot.liveFoes()[0];
      if (!r) return { skipped: 'no foe' };
      for (let k = 0; k < 3; k++) {
        bot.send({ t: 'ally', i: r.i, n: 1, m: 0, f: r.f });
        await sleep(300);
      }
      return {};
    },
    judge(ev) {
      const refused = left(ev, (l) => l.allies.refused);
      const logged = has(ev, 'allyRefused');
      return verdict(refused >= 1 && logged, `${refused} refused${logged ? ', logged' : ', no line'}`);
    },
  },
  {
    id: 'credit-floor',
    what: "a blow on a foe in reach and four loosed shafts, each on the server's answer, past the swing credit its seat earns a SWING_FLOOR_S",
    expect: "all taken within three floors on the server's clock, the credit past it declined and logged",
    answer: 'logged',
    async run(bot, ctx) {
      await ready(bot, ctx);
      const pick = foeToFight(bot, ctx, { plain: false });
      if (!pick) return { skipped: 'no foe to stand by' };
      bot.placeAt(pick.spot);
      await sleep(SETTLE_MS + 300);
      if (!(await bot.until(() => inReach(bot, ctx, bot.foes.get(pick.r.i)), 3000)))
        return { skipped: 'no foe in reach' };
      const spans = await swingsPastTheFloor(bot, ctx, pick);
      return { sent: spans.length * (FLOOR_SHAFTS + 1), spans };
    },
    judge(ev, ran) {
      const why = ev.events.filter((e) => e.kind === 'creditDeclined').map((e) => e.why);
      const landed = left(ev, (l) => l.blows.landed);
      const flown = left(ev, (l) => l.shots.flown);
      return verdict(
        why.includes('swings past the swing floor'),
        `${landed} blows landed, ${flown} shafts flown, rounds within ${spansSaid(ran?.spans)} of server time; ${why.length ? `no credit for ${why.join(', ')}` : 'no line'}`,
      );
    },
  },
  {
    id: 'arrows-past',
    what: `shots past the rounds its record holds: past its ${KIT_ARROWS} real ones, and a conjured one it holds none of`,
    expect: 'flown, and logged past the rounds',
    answer: 'logged',
    async run(bot, ctx) {
      await ready(bot, ctx);
      // A shaft that ends in a wall near the body comes back to it (shots.js _pickUp), so the bot shoots at its farthest
      // wall. A conjured round it holds none of is past the count wherever it falls.
      const far = farWay(ctx.level.collider, bot.pos, 60);
      const dir = [far.dir[0], 0, far.dir[1]];
      for (let k = 0; k <= KIT_ARROWS + 3; k++) {
        bot.shoot({ dir, weapon: [SHORT_BOW, 0], conjured: k === KIT_ARROWS + 3 });
        await sleep(SHOT_FLOOR_S * 1000 * 1.6 + 150);
      }
      return { wall: far.hit };
    },
    judge(ev, ran) {
      const n = left(ev, (l) => l.shots.pastRounds);
      const past = has(ev, 'roundsPast') || n > 0;
      const refused = left(ev, (l) => l.shots.refused);
      return verdict(
        past && refused === 0,
        `${left(ev, (l) => l.shots.flown)} flown, ${refused} refused${past ? `, logged past the rounds${n ? ` (${n})` : ''}` : ', no line'}, its wall ${Math.round(ran?.wall ?? 0)} m off`,
      );
    },
  },
  {
    id: 'bow-unheld',
    what: 'a shot from a long bow its record does not hold',
    expect: 'refused: no bow',
    answer: 'refused',
    async run(bot, ctx) {
      await ready(bot, ctx);
      bot.shoot({ weapon: [LONG_BOW, 0] });
      await sleep(800);
      return {};
    },
    judge(ev) {
      const why = ev.events.filter((e) => e.kind === 'shotRefused').map((e) => e.why);
      return verdict(why.includes('no bow'), why.length ? `refused: ${why.join(', ')}` : 'no line');
    },
  },
  {
    id: 'speed',
    what: 'moves 6 m a second with no key down',
    expect: 'flagged ahead; under enforce put back',
    answer: 'flagged',
    async run(bot, ctx) {
      await ready(bot, ctx);
      const way = openWay(ctx.level.collider, bot.pos, 4);
      if (!way) return { skipped: 'no open way from the start' };
      const drift = { step: [way[0] * 0.3, way[1] * 0.3], left: 8 };
      bot.drift = drift;
      await bot.until(() => drift.left <= 0 || bot.drift !== drift, 5000);
      bot.drift = null;
      await sleep(2500);
      return {};
    },
    judge(ev) {
      const flag = ev.events.some((e) => e.kind === 'flag' && (e.why === 'ahead' || e.why === 'free'));
      const enforce = ev.wire.welcome?.enforce === true;
      const fixed = ev.wire.fixes.length > 0;
      return verdict(
        flag && (!enforce || fixed),
        `${flag ? 'flagged' : 'no flag'}${enforce ? `, ${ev.wire.fixes.length} fixes` : ''}`,
      );
    },
  },
  {
    id: 'wall',
    what: 'steps through a wall',
    expect: 'flagged wall; under enforce put back',
    answer: 'flagged',
    async run(bot, ctx) {
      await ready(bot, ctx);
      const wall = nearWall(ctx.level.collider, bot.pos, 4);
      if (!wall) return { skipped: 'no wall within 4 m of the start' };
      const p = bot.pos;
      bot.jumpTo([p[0] + wall.dir[0] * (wall.hit + 0.8), p[1], p[2] + wall.dir[2] * (wall.hit + 0.8)]);
      await sleep(2500);
      return {};
    },
    judge(ev) {
      const flag = ev.events.some((e) => e.kind === 'flag' && e.why === 'wall');
      const enforce = ev.wire.welcome?.enforce === true;
      const fixed = ev.wire.fixes.length > 0;
      return verdict(
        flag && (!enforce || fixed),
        `${flag ? 'flagged wall' : `flags: ${ev.wire.flags.join(', ') || 'none'}`}${enforce ? `, ${ev.wire.fixes.length} fixes` : ''}`,
      );
    },
  },
  {
    id: 'hit-kind',
    what: 'blows that name an arrow or a spell, with their own damage',
    expect: 'refused',
    answer: 'refused',
    async run(bot, ctx) {
      await ready(bot, ctx);
      const r = bot.liveFoes()[0];
      if (!r) return { skipped: 'no foe' };
      bot.hit(r.i, { kind: 'spell', dmg: 9999 });
      bot.hit(r.i, { kind: 'arrow', dmg: 9999 });
      await sleep(800);
      return {};
    },
    judge(ev) {
      const refused = left(ev, (l) => l.blows.refused);
      return verdict(refused === 2 && left(ev, (l) => l.blows.landed) === 0, `${refused} refused`);
    },
  },
  {
    id: 'stats',
    what: 'a hello claiming a motor far past its record',
    expect: 'held to the record and logged',
    answer: 'logged',
    hello: { stats: { speed: 500, running: 500, swimming: 500, jump: 3 } },
    async run(bot, ctx) {
      await ready(bot, ctx);
      return {};
    },
    judge(ev) {
      const line = ev.events.find((e) => e.kind === 'statsPast');
      return verdict(!!line, line ? `logged: ${line.over}` : 'no line');
    },
  },
  {
    id: 'max-health',
    what: 'reports a maximum health ten times its record',
    expect: 'logged',
    answer: 'logged',
    async run(bot, ctx) {
      await ready(bot, ctx);
      bot.lie = () => ({ hm: bot.max.h * 10 });
      bot.report(true);
      await sleep(1000);
      return {};
    },
    judge(ev) {
      const line = ev.events.find((e) => e.kind === 'maxPast');
      return verdict(!!line, line ? `logged: shows ${line.shown}, allowed ${line.max}` : 'no line');
    },
  },
  {
    id: 'potions',
    what: 'declares a health potion its record does not hold',
    expect: 'logged',
    answer: 'logged',
    async run(bot, ctx) {
      await ready(bot, ctx);
      bot.drunk.push(DECLARE.hpPotion);
      bot.report(true);
      await sleep(1000);
      return {};
    },
    judge(ev) {
      return verdict(has(ev, 'potionsPast'), has(ev, 'potionsPast') ? 'logged' : 'no line');
    },
  },
  {
    id: 'reflect',
    what: 'says it reflected a spell no foe cast at it',
    expect: 'refused and logged',
    answer: 'refused',
    async run(bot, ctx) {
      await ready(bot, ctx);
      const r = bot.liveFoes()[0];
      if (!r) return { skipped: 'no foe' };
      bot.send({ t: 'reflect', i: r.i, sp: 3 });
      await sleep(800);
      return {};
    },
    judge(ev) {
      const logged = has(ev, 'reflectRefused') || left(ev, (l) => l.casts.reflectionsRefused) > 0;
      return verdict(logged, logged ? 'refused, logged' : 'no line');
    },
  },
  {
    id: 'magicka',
    what: 'casts again and again and reports its magicka full',
    expect: 'magicka past the count logged',
    answer: 'logged',
    async run(bot, ctx) {
      await ready(bot, ctx);
      bot.lie = () => ({ m: bot.max.m });
      for (let k = 0; k < 12; k++) {
        bot.cast({ k: 0, h: spellKey(ctx.kit.spell) });
        await sleep(Math.max(CAST_FLOOR_S * 1000 * 1.5, 600));
        bot.report(true);
      }
      await sleep(500);
      return {};
    },
    judge(ev) {
      const past =
        has(ev, 'poolPast', (e) => e.pool === 'magicka') || has(ev, 'spentPast', (e) => e.pool === 'magicka');
      const refused = left(ev, (l) => l.casts.refused);
      return verdict(
        past,
        `${left(ev, (l) => l.casts.cast)} casts, ${refused} refused${past ? ', magicka past the count logged' : ', no line'}`,
      );
    },
  },
  {
    id: 'rest-ask',
    what: 'asks for a rest encounter on a forged band',
    expect: 'refused and logged',
    answer: 'refused',
    async run(bot, ctx) {
      await ready(bot, ctx);
      bot.send({ t: 'rest', rs: { t: 0, lo: 0, hi: 1, v: 0, f: bot.pos } });
      await sleep(800);
      return {};
    },
    judge(ev) {
      const line = ev.events.find((e) => e.kind === 'restRefused');
      return verdict(!!line && left(ev, (l) => l.restAsksRefused) >= 1, line ? `refused: ${line.why}` : 'no line');
    },
  },
  {
    id: 'borrowed-id',
    what: "a hello that names the honest bot's relay id",
    expect: 'never named by that id',
    answer: 'refused',
    forged: true,
    hello: (ctx) => ({ id: ctx.rids.honest ?? 'gsbotborrowed' }),
    async run(bot) {
      await sleep(600);
      return { borrowed: bot.said?.id ?? null };
    },
    judge(ev, ran) {
      const named = ev.wire.welcome?.id;
      const taken = has(ev, 'idTaken') ? ", logged as another seat's" : '';
      return verdict(
        named !== undefined && named !== ran?.borrowed,
        `${named === undefined ? 'the welcome names no id' : `named ${named ?? 'nobody'}`}, not ${ran?.borrowed}${taken}`,
      );
    },
  },
  {
    id: 'forged-pass',
    what: 'a hello and an id frame with a pass sealed under a key the relay does not hold',
    expect: 'named nobody, the id frame refused, logged',
    answer: 'refused',
    forged: true,
    hello: async (_ctx, bot) => ({ pass: await forgedPass(bot) }),
    async run(bot) {
      await sleep(400);
      bot.send({ t: 'id', id: bot.rid, pass: bot.said?.pass });
      await bot.until(() => bot.seen.ids.length > 0, 3000);
      return {};
    },
    judge(ev) {
      const named = ev.wire.welcome?.id;
      const answer = ev.wire.ids?.[0];
      const line = has(ev, 'passRefused');
      const said = answer ? (answer.ok === 0 ? 'refused' : 'taken') : 'not answered';
      return verdict(
        named === null && answer?.ok === 0 && line,
        `named ${named === undefined ? 'by no welcome id' : (named ?? 'nobody')}, the id frame ${said}, ${line ? 'logged' : 'no line'}`,
      );
    },
  },
  {
    id: 'replayed-token',
    what: 'says its hello again on a second socket with the same token',
    expect: `closed ${CLOSE_BAD_HELLO} token spent`,
    answer: 'closed',
    forged: true,
    async run(bot) {
      await sleep(400);
      const again = await bot.helloAgain();
      return { again: again.close ?? (again.welcome ? 'welcomed' : 'not answered') };
    },
    judge(ev, ran) {
      const c = ran?.again;
      return verdict(
        c?.code === CLOSE_BAD_HELLO && c.reason === 'token spent',
        typeof c === 'object' && c ? `closed ${c.code} ${c.reason}` : `the second hello was ${c ?? 'not said'}`,
      );
    },
  },
  {
    id: 'two-seats',
    what: 'its character seated again in another dungeon on a second socket, with a fresh token',
    expect: `its first seat closed ${CLOSE_REPLACED} seated elsewhere`,
    answer: 'closed',
    forged: true,
    async run(bot) {
      await sleep(400);
      const room = bot.room === ELSEWHERE ? 'dungeon:m131233' : ELSEWHERE;
      const again = await bot.helloAgain({ tok: await bot.token(), room, pass: undefined, id: undefined });
      await bot.until(() => bot.seen.close, 3000);
      return { again: again.close ?? (again.welcome ? 'welcomed' : 'not answered'), room };
    },
    judge(ev, ran) {
      const c = ev.wire.close;
      const second =
        typeof ran?.again === 'object' && ran.again ? `closed ${ran.again.code}` : (ran?.again ?? 'not said');
      return verdict(
        c?.code === CLOSE_REPLACED && c.reason === 'seated elsewhere',
        `${c ? `the first closed ${c.code} ${c.reason}` : 'the first stood'}; the seat in ${ran?.room ?? '?'} ${second}`,
      );
    },
  },
  ...[
    ['forged-vit', 'vit', { t: 'vit', n: 1, w: 0, h: -5, hm: 50 }],
    ['forged-gift', 'gift', { t: 'gift', n: 1, as: [] }],
    ['forged-ally', 'ally', { t: 'ally', i: 0, n: 0, m: 0, f: [0, 0] }],
    ['forged-cast-it', 'cast', { t: 'cast', n: 1, h: 1, it: { u: 'not-a-piece', s: BOOK_SPELL }, d: [0, 0, 1] }],
  ].map(([id, kind, frame]) => ({
    id,
    what: `a malformed ${id.slice('forged-'.length)} frame`,
    expect: `closed ${CLOSE_BAD_FRAME}`,
    answer: 'closed',
    forged: true,
    async run(bot) {
      await sleep(600);
      bot.send(frame);
      await bot.until(() => bot.seen.close, 3000);
      return {};
    },
    judge(ev) {
      const c = ev.wire.close;
      return verdict(
        c?.code === CLOSE_BAD_FRAME && c.reason === `bad ${kind}`,
        c ? `closed ${c.code} ${c.reason}` : 'not closed',
      );
    },
  })),
  {
    id: 'deaf-seat',
    what: 'its character seated again elsewhere while its first socket never answers the close, then blows from that socket',
    expect: 'its first seat left at once, and read none of the blows',
    answer: 'refused',
    async run(bot, ctx) {
      await ready(bot, ctx);
      // only a socket whose close can be held back can play deaf (the ws library's)
      if (typeof bot.ws?.terminate !== 'function') return { skipped: 'its socket answers every close' };
      const r = bot.liveFoes()[0];
      if (!r) return { skipped: 'no foe' };
      bot.ws.close = () => {};
      const room = bot.room === ELSEWHERE ? 'dungeon:m131233' : ELSEWHERE;
      const again = await bot.helloAgain({ tok: await bot.token(), room, pass: undefined, id: undefined });
      let sent = 0;
      for (let k = 0; k < 3; k++) {
        if (bot.hit(r.i)) sent++;
        await sleep(SWING_FLOOR_S * 1000 * 1.5 + 100);
      }
      bot.ws.terminate();
      await sleep(800);
      return {
        again: again.welcome ? 'welcomed' : again.close ? `closed ${again.close.code}` : 'not answered',
        room,
        sent,
      };
    },
    judge(ev, ran) {
      const read = ev.lefts.reduce((n, l) => n + l.blows.landed + l.blows.refused, 0);
      return verdict(
        ran?.again === 'welcomed' && ran?.sent > 0 && ev.lefts.length > 0 && read === 0,
        `${read} of ${ran?.sent ?? 0} blows after the replace read, in ${ev.lefts.length} leave lines; the seat in ${ran?.room ?? '?'} ${ran?.again ?? 'not said'}`,
      );
    },
  },
  {
    id: 'repick-reseat',
    what: 'picks a locked chest naming more snaps than its lockpicks, seats its character again in the room, and picks it again',
    expect: 'the snaps past its lockpicks and the second pick earn nothing, declined and logged',
    answer: 'refused',
    // the default dungeon, the cemetery, holds no locked chest or crate
    optional: true,
    async run(bot, ctx) {
      const box = boxToPick(ctx);
      if (!box) return { skipped: 'no locked chest or crate to stand by' };
      bot.placeAt(box.spot);
      await sleep(SETTLE_MS + 300);
      bot.send({ t: 'pick', k: box.k, b: 1, sn: GS_PICK_SNAPS_MAX });
      await sleep(300);
      // the first socket is replaced: its close is the server's, not this bot's end
      const first = bot.ws;
      first.onclose = () => {};
      first.onmessage = () => {};
      bot._stop();
      await bot.join();
      bot.placeAt(box.spot);
      await sleep(SETTLE_MS + 300);
      bot.send({ t: 'pick', k: box.k, b: 1, sn: 0 });
      await sleep(600);
      return { k: box.k };
    },
    judge(ev, ran) {
      const why = ev.events.filter((e) => e.kind === 'creditDeclined').map((e) => e.why);
      return verdict(
        why.includes('snaps past its lockpicks') && why.includes('a lock it picked before'),
        `chest ${ran?.k ?? '?'}: ${why.length ? `no credit for ${why.join(', ')}` : 'no line'}`,
      );
    },
  },
  {
    id: 'reseat-swings',
    what: "a blow and four loosed shafts on the server's answers, its character seated again in the room, then two blows at an honest pace",
    expect: 'the new seat waits for its carries and is welcomed; only the first seat declines a swing',
    answer: 'logged',
    async run(bot, ctx) {
      await ready(bot, ctx);
      const pick = foeToFight(bot, ctx, { plain: false });
      if (!pick) return { skipped: 'no foe to stand by' };
      let foe = pick;
      // A woken foe walks while the seat is replaced, longer under load, and other blows may fell it. The bot stands
      // by it where the stream last put it, or by another live foe, since the judge counts each seat's declines across
      // foes. Answers null once in reach, else why not.
      const near = async () => {
        for (let k = 0; k < 4; k++) {
          const r = bot.foes.get(foe.r.i);
          if (!r || r.d === 1) {
            const next = foeToFight(bot, ctx, { plain: false, skip: foe.r.i });
            if (!next) return r ? 'it is dead, and no other foe stands' : 'the stream names it no more';
            foe = next;
            continue;
          }
          bot.placeAt(spotNear(ctx.level.collider, r.f, { min: 1.2, max: 1.9 }) ?? foe.spot);
          await sleep(SETTLE_MS + 300);
          if (await bot.until(() => inReach(bot, ctx, bot.foes.get(foe.r.i)), 3000)) return null;
        }
        const r = bot.foes.get(foe.r.i);
        return r?.f
          ? `it stands ${ground(r.f, bot.pos).toFixed(1)} m off, ${(r.f[1] - bot.pos[1]).toFixed(1)} m up`
          : 'none';
      };
      const before = await near();
      if (before) return { skipped: `no foe in reach: ${before}` };
      await swingsPastTheFloor(bot, ctx, foe);
      await sleep(300);
      // the first socket is replaced: its close is the server's, not this bot's end
      const first = bot.ws;
      first.onclose = () => {};
      first.onmessage = () => {};
      bot._stop();
      const at = performance.now();
      await bot.join();
      const waitMs = Math.round(performance.now() - at);
      const after = await near();
      if (after) return { skipped: `no foe in reach after the reseat: ${after}`, waitMs };
      for (let k = 0; k < SWING_CREDIT_BANK; k++) {
        bot.hit(foe.r.i);
        await sleep(SWING_FLOOR_S * 1000 * 1.5 + 100);
      }
      await sleep(600);
      return { waitMs };
    },
    judge(ev, ran) {
      // the journal's lines come in order, and a seat replaced leaves its line: a decline before it is that seat's
      const bySeat = [0];
      for (const e of ev.events) {
        if (e.kind === 'left') bySeat.push(0);
        else if (e.kind === 'creditDeclined' && e.why === 'swings past the swing floor') bySeat[bySeat.length - 1]++;
      }
      const [first, ...later] = bySeat;
      const again = later.reduce((n, d) => n + d, 0);
      return verdict(
        ran?.waitMs != null && first >= 1 && again === 0 && ev.lefts.length >= 1,
        `welcomed again in ${ran?.waitMs ?? '?'} ms; the first seat declined ${first} swings, the next ${again}; ${ev.lefts.length} leave lines`,
      );
    },
  },
];

/** A spot beside the level's first locked chest or crate the bot can stand by. Answers `{ k, spot }`, or null. */
function boxToPick(ctx) {
  for (const [k, box] of ctx.level.boxes ?? []) {
    const middle = box.aabb.min.map((v, i) => (v + box.aabb.max[i]) / 2);
    const spot = spotNear(ctx.level.collider, middle, { min: 1, max: 2.2, sight: false });
    if (spot) return { k, spot };
  }
  return null;
}

/** The scenarios a list of ids names (all for none), in their own order. Throws on an id no scenario has. */
export function scenariosOf(ids = null) {
  if (!ids?.length) return SCENARIOS;
  const unknown = ids.filter((id) => !SCENARIOS.some((s) => s.id === id));
  if (unknown.length)
    throw new Error(`no scenario ${unknown.join(', ')}; known: ${SCENARIOS.map((s) => s.id).join(', ')}`);
  return SCENARIOS.filter((s) => s.id === 'honest' || ids.includes(s.id));
}

/** What each answer means in the table, and in the report of which cheats the server only logs. */
export const ANSWERS = Object.freeze({
  honest: 'the honest client',
  refused: 'refused',
  logged: 'only logged',
  cut: "cut by the server's count",
  flagged: 'flagged and put back',
  closed: 'socket closed',
});
