// Part a's acts and watchers (crates/dfo-sysa): the chisel's and the axe's acts, the caravan's room, building
// greetings, blow effects and bleeds, class questions and the find banner's watch - run on the real JS and recorded
// for crates/dfo-sysa/tests/a_acts.rs. Deterministic: every draw is a seeded mulberry32.
import { sysaCases } from './cases.mjs';
import { createChiselAct } from '../../../src/systems/chiselAct.js';
import { createChopAct, ringAt, RING_PASS_S } from '../../../src/systems/chopAct.js';
import * as room from '../../../src/systems/caravanRoom.js';
import * as greet from '../../../src/systems/buildingGreeting.js';
import * as blow from '../../../src/systems/blowEffects.js';
import * as cq from '../../../src/systems/classQuestions.js';
import * as aw from '../../../src/systems/acquireWatch.js';
import { ILIAC_CARD_TEMPLATE } from '../../../src/net/card/cardWorthLaw.js';
import { ILIAC_CARDS } from '../../../src/net/iliac/iliacCards.js';
import { isAmmunition } from '../../../src/systems/item/itemTemplates.js';

const { add, write } = sysaCases();

function rng(seed) {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}
const R = rng(20261121);
const num = (lo, hi) => Math.round((lo + R() * (hi - lo)) * 1e4) / 1e4;
const int = (lo, hi) => lo + Math.floor(R() * (hi - lo + 1));
const pick = (l) => l[Math.floor(R() * l.length)];
const clone = (v) => (v === undefined ? null : JSON.parse(JSON.stringify(v)));

// the chisel: a seeded act driven by a recorded run of ticks, aims and strikes
for (let run = 0; run < 60; run++) {
  const seed = int(1, 1e9);
  const opts = { strikes: pick([4, 7, 0, 2.7]), markS: pick([1.2, 2.0]), gentle: R() < 0.15 };
  const act = createChiselAct({ ...opts, rng: rng(seed) });
  const log = [[act.mark, act.state.next, act.onMark]];
  const ops = [];
  for (let k = 0; k < 40 && !act.state.done; k++) {
    const r = R();
    let out = null;
    let op;
    if (r < 0.4) op = ['tick', pick([num(0, 0.5), 0, -1, num(0, 3)])], act.tick(op[1]);
    else if (r < 0.55) op = ['aim', pick([int(-1, 6), 1.5])], act.aim(op[1]);
    else if (r < 0.7) op = ['move', pick([-1, 1, 2, 0.5])], act.move(op[1]);
    else op = ['strike', pick([0, num(0, 0.2), -1])], (out = act.strike(op[1]));
    ops.push(op);
    log.push([out, act.mark, act.state.next, act.state.at, act.onMark, act.state.markLeft, act.state.t, act.state.done]);
  }
  add('chisel.run', [seed, opts.strikes, opts.markS, opts.gentle, ops], [log, act.report()]);
}

// the axe
add('chop.pass', [], RING_PASS_S);
for (let i = 0; i < 50; i++) {
  const t = num(0, 2);
  add('chop.ring', [t], ringAt(t));
}
for (let run = 0; run < 40; run++) {
  const opts = { tier: int(1, 6), rank: pick([0, 50, 100, 140, -5]), band: pick([1, 1.2, 0.8]), lumberjack: R() < 0.3, gentle: R() < 0.15 };
  const act = createChopAct(opts);
  const ops = [];
  const log = [];
  for (let k = 0; k < 50; k++) {
    if (R() < 0.05) act.cancel(), ops.push(['cancel']);
    const dt = pick([0.05, 0.1, num(0, 0.3), 0, -0.1]);
    const attack = R() < 0.4;
    act.tick(dt, { attack });
    ops.push(['tick', dt, attack]);
    const s = act.state;
    log.push([s.points, s.chops, s.cuts, s.done, s.ring, s.swing, s.last, s.landed, s.creaked, act.progress, act.inBand, act.swing, act.landsIn, act.ring]);
  }
  add('chop.run', [opts, ops], [act.state.need, act.state.band, log, act.report()]);
}

// the caravan's room
for (let i = 0; i < 80; i++) {
  const a = num(-720, 720),
    b = num(-720, 720);
  add('room.gap', [a, b], room.turnGap(a, b));
  const p = [num(-10, 10), num(-3, 3), num(-10, 10)];
  const turn = pick([num(-360, 360), 0, 90, -0]);
  add('room.saved', [p, turn], [room.roomToSaved(p, turn), room.savedToRoom(p, turn)]);
}
for (const v of [
  { v: 1, kind: 'caravan', origin: [1, 2, 3], step: [0, 0, 1], yaw: 90 },
  { v: 2, kind: 'caravan', origin: [1, 2, 3], step: [0, 0, 1], yaw: 90, turn: 15 },
  { v: 2, kind: 'caravan', origin: [1, 2, 3], step: [0, 0, 1], yaw: 90 },
  { v: 3, kind: 'caravan', origin: [1, 2, 3], step: [0, 0, 1], yaw: 90 },
  { v: 1, kind: 'cart', origin: [1, 2, 3], step: [0, 0, 1], yaw: 90 },
  { v: 1, kind: 'caravan', origin: [1, 2], step: [0, 0, 1], yaw: 90 },
  { v: 1, kind: 'caravan', origin: [1, 2, 3e10], step: [0, 0, 1], yaw: 90 },
  null,
]) add('room.read', [v], clone(room.readCaravanRoom(v)));
for (let i = 0; i < 40; i++) {
  const pile = () => (R() < 0.15 ? pick([null, 3]) : { pos: R() < 0.8 ? [num(-5, 5), num(0, 2), num(-5, 5)] : pick(['x', [1, 2]]), n: int(0, 9) });
  const data = { name: 'Caravan', droppedPiles: Array.from({ length: int(0, 3) }, pile), decor: Array.from({ length: int(0, 3) }, () => ({ ...pile(), rot: pick([[num(-180, 180), 0, 0], undefined, ['x', 1]]) })) };
  if (R() < 0.5) data.droppedTorches = Array.from({ length: int(0, 2) }, () => ({ position: [num(-5, 5), 1, num(-5, 5)] }));
  if (R() < 0.2) delete data.decor;
  const turn = pick([num(-360, 360), 0, 45]);
  add('room.turn', [clone(data), turn], clone(room.turnCaravanScene(data, turn)));
}

// building greetings
for (let i = 0; i < 200; i++) {
  const b = { buildingType: int(0, 22), quality: int(0, 21), factionId: pick([0, 42, 108, 5]), buildingUnlocked: R() < 0.6, isBrokenIn: R() < 0.2, houseOwned: R() < 0.2, isShop: R() < 0.5 };
  add('greet', [b], greet.buildingGreeting(b));
}
for (const s of [0, 1, 2, 3, -1]) add('greet.shown', [s], greet.shopQualityPresentation(s));

// blow effects: a frame's queue through a recording motor, then bleeds
for (const k of ['lunge', 'charge', 'slam', 'ring', 'leap', 'sweep', 'jab']) for (const iron of [false, true]) add('blow.of', [k, iron], blow.blowEffectOf(k, iron));
for (let run = 0; run < 60; run++) {
  blow._resetBlowEffectsForTests();
  const ops = [];
  let now = 0;
  const entity = { health: int(20, 80) };
  for (let k = 0; k < 40; k++) {
    now += pick([0.1, 0.5, 1, 2, 6]);
    const r = R();
    if (r < 0.45) {
      const fx = R() < 0.1 ? null : blow.blowEffectOf(pick(['lunge', 'charge', 'slam', 'sweep', 'ring', 'jab']), R() < 0.5);
      const dmg = pick([int(1, 20), 0]);
      const dir = pick([[num(-1, 1), num(-1, 1)], [0, 0], null]);
      blow.queueBlowEffect(fx, dmg, dir, R() < 0.5 ? { id: 'f' } : null);
      ops.push(['queue', clone(fx), dmg, dir]);
    } else if (r < 0.75) {
      const calls = [];
      const refuse = R() < 0.2;
      const motor = R() < 0.9 ? { blowKnockDown: (s, d) => (calls.push(['down', s, d]), !refuse), blowPush: (x, z) => calls.push(['push', x, z]), blowRattle: (s, w) => calls.push(['rattle', s, w]), isDown: () => true } : null;
      blow.drainBlowEffects({ motor, entity, shake: (m) => calls.push(['shake', m]), now });
      ops.push(['drain', now, motor !== null, refuse, entity.health, calls, clone(entity.bleed ?? null), blow.knockedDown(now)]);
    } else {
      const before = entity.health;
      if (R() < 0.1) entity.health += 5;
      const hurt = (n) => (entity.health -= n);
      const marks = [];
      const dealt = blow.tickBleed(entity, hurt, now);
      ops.push(['tick', now, before, entity.health, dealt, clone(entity.bleed ?? null), blow.knockedDown(now)]);
      void marks;
    }
  }
  add('blow.run', [], ops);
}

// class questions
{
  const text = Array.from({ length: 42 }, (_, q) => `${q}. Question ${q}?\na) one 12.x\nb) two\n\nc) three`).join('{');
  const lib = cq.parseQuestionLibrary({ hasRecord: () => true, plainText: () => [text] });
  add('cq.plain', [text], lib);
  const recs = Array.from({ length: 40 }, (_, q) => [`${q + 1}. Locale ${q}`, 'a) yes', 'b) 3.no 4.x', 'c) maybe']);
  const libL = cq.parseQuestionLibrary({ localeTokensByKey: (k) => { const q = Number(k.split('.')[1]); return q <= 40 ? recs[q - 1].map((text) => ({ text })) : null; } });
  add('cq.locale', [recs], libL);
  for (const t of lib.slice(0, 6)) add('cq.show', [t], cq.displayQuestion(t));
  for (let i = 0; i < 40; i++) {
    const seed = int(1, 1e9);
    add('cq.pick', [seed, pick([40, 12, 10])], cq.pickQuestionIndices(pick([40]), rng(seed)));
  }
  for (let q = 0; q < 40; q++) for (let c = 0; c < 3; c++) add('cq.weight', [q, c], cq.answerWeightIndex(q, c));
  for (let i = 0; i < 40; i++) {
    const data = Array.from({ length: 18 + 66 * 3 }, () => int(0, 255));
    for (let k = 0; k < 18; k++) data[k] = int(0, 255);
    const at = int(0, 65);
    const w = R() < 0.8 ? [data[18 + at * 3], data[19 + at * 3], data[20 + at * 3]] : [int(0, 10), int(0, 10), int(0, 10)];
    add('cq.class', [data, w], [cq.getHeaderIndex(data, w), cq.resolveClassIndex(data, w)]);
  }
}

// the find banner's watch: an entity's lists over frames
{
  const cards = ILIAC_CARDS.slice(0, 6).map((c) => c.id);
  let k = 0;
  const mint = () => {
    const r = R();
    if (r < 0.3) return { k: k++, templateIndex: ILIAC_CARD_TEMPLATE, group: 'UselessItems2', card: pick(cards), stackCount: pick([1, 2, 3, 0, 1.5]) };
    return { k: k++, group: pick(['Weapons', 'Armor', 'Jewellery', 'Ingredients', 'Books']), templateIndex: pick([131, 3, 140, 1]), rarity: pick(['common', 'rare', 'legendary', 'aetheric', 'magic', undefined]), artifact: R() < 0.05 ? true : undefined, stackCount: pick([1, 2]) };
  };
  for (let run = 0; run < 25; run++) {
    const watch = aw.createAcquireWatch();
    let entity = { chargenDone: R() < 0.9, items: [], wagonItems: R() < 0.5 ? [] : undefined, bagItems: [] };
    const frames = [];
    let eid = 0,
      iid = 0;
    for (let f = 0; f < 12; f++) {
      const r = R();
      if (r < 0.1) (entity = { chargenDone: true, items: [], bagItems: [] }), eid++, iid++;
      else if (r < 0.15) (entity.items = [...entity.items]), iid++;
      else if (r < 0.2) entity.chargenDone = !entity.chargenDone;
      for (let n = int(0, 3); n > 0; n--) {
        const list = pick([entity.items, entity.bagItems, entity.wagonItems ?? entity.items]);
        list.push(mint());
      }
      // a card moved between lists, or a stack grown
      if (R() < 0.3 && entity.items.length && entity.bagItems) {
        const it = entity.items.splice(int(0, entity.items.length - 1), 1)[0];
        entity.bagItems.push(it);
      }
      if (R() < 0.2) for (const it of entity.items) if (it.card) it.stackCount = (it.stackCount || 1) + 1;
      const reset = R() < 0.05;
      if (reset) watch.reset();
      const lists = [entity.items, entity.wagonItems, entity.bagItems].filter(Array.isArray);
      const tiers = {};
      for (const l of lists) for (const it of l) tiers[it.k] = [aw.acquiredTier(it) ?? null, isAmmunition(it)];
      const before = clone(lists);
      const out = watch.observe(entity);
      frames.push([reset, eid, iid, before, tiers, entity.chargenDone, out.map((a) => [a.item.k, a.count, a.tier]), lists.map((l) => l.map((it) => it.acquired === true))]);
    }
    add('aw.run', [], frames);
  }
  for (const it of [{ group: 'Weapons', templateIndex: 131 }, { group: 'Armor' }, { group: 'Books', artifact: true }, null, { group: 'Weapons', templateIndex: 1 }]) add('aw.markable', [it, !!it && isAmmunition(it)], aw.markable(it));
}

console.log(`sysa a_acts: ${write('a_acts.json')} cases`);
