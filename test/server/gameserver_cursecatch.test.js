// A curse on the game server's side (game-server/src/curseCatch.js): a werebeast's or a vampire's hit rolls its
// infection on the server's rolls, the `harm` frame says it and the seat's home hears it; the judge's turn and a
// werebeast's lifted curse fill the pools their page fills, named so an answer asked again fills once; and a seat's
// count pays that refill once, live or kept for its next join, and cuts a page that claims it again.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { curseCaught, curseFillOf } from '../../game-server/src/curseCatch.js';
import { judgeSetup, judgeBody } from '../../game-server/src/actVerdict.js';
import { RoomVitals } from '../../game-server/src/seatVitals.js';
import { judgedGift, takeGifts } from '../../game-server/src/judgedGifts.js';
import { giftWaits } from '../../game-server/src/giftCarry.js';
import { openSeatEvents } from '../../game-server/src/seatEvents.js';
import { stockSheet } from '../../game-server/src/character.js';
import { playerEntity } from '../../src/characters/playerEntity.js';
import { snapshotPlayer } from '../../src/systems/save/save.js';
import { createInfection, INFECTION } from '../../src/systems/infection.js';
import { createLycanthropyCurse } from '../../src/systems/lycanthropy.js';
import { MOBILE_TYPES } from '../../src/characters/mobile/mobileTypes.js';
import { CURSE_TURN_HELD_MINUTES } from '../../src/net/realm/curseBook.js';
import { skip, room, caster } from './spellRoom.mjs';
import { registerFormulaOverride } from '../../src/combat/formulas.js';

const WOLF = INFECTION.Werewolf;
const ID = 'r0123456789abcdef0123';
const ctx = skip ? null : await judgeSetup({ arena2: process.env.ARENA2_PATH });
const judged = (body) => judgeBody(new TextEncoder().encode(JSON.stringify(body)), ctx);

test('curse catch: a werewolf\'s, a wereboar\'s or a vampire\'s hit rolls its infection at the arm\'s chance, and no other foe rolls (mutants: the chance; the arms)', () => {
  let rolled = 0;
  const at = (v) => () => (rolled++, v);
  assert.equal(curseCaught({ entity: { careerIndex: MOBILE_TYPES.Werewolf } }, at(0.005)), WOLF);
  assert.equal(curseCaught({ entity: { careerIndex: MOBILE_TYPES.Wereboar } }, at(0.006)), INFECTION.Wereboar);
  assert.equal(curseCaught({ entity: { careerIndex: MOBILE_TYPES.VampireAncient } }, at(0.001)), INFECTION.Vampirism);
  assert.equal(curseCaught({ entity: { careerIndex: MOBILE_TYPES.Werewolf } }, at(0.0061)), null, 'past 0.6 in 100');
  rolled = 0;
  assert.equal(curseCaught({ entity: { careerIndex: MOBILE_TYPES.Rat } }, at(0)), null);
  assert.equal(rolled, 0, 'a foe of no curse rolls nothing');
});

test('curse catch: a held werewolf\'s blow that hits tells the seat and its home the infection; a roll past the chance tells none (mutants: the roll not made; the frame or the event not told)', { skip }, async (t) => {
  // the blow's own roll pinned to a hit that sets off the monster's arm, as the foes' tests pin it
  registerFormulaOverride('calculateAttackDamage', (attacker, target, opts) => (opts.onMonsterHit?.(attacker, target, 10), 10));
  t.after(() => registerFormulaOverride('calculateAttackDamage', null));
  for (const [v, want] of [[0.001, WOLF], [0.5, undefined]]) {
    const { foes, used } = await room([[0.2, 0, 0]], () => v);
    const [f] = used;
    Object.assign(f.ai, { _dist: 0.2, inSight: true, _blowVerdict: null, _blowMult: undefined });
    f.entity.careerIndex = MOBILE_TYPES.Werewolf;
    const seat = caster([0, 0, 0], []);
    const told = [];
    seat.ci = ID;
    openSeatEvents(seat, (ev) => told.push(ev), new Map());
    const harm = foes.blow(f, seat, 1000);
    assert.ok(harm.dmg > 0 && harm.mh?.length, `the blow hit: ${JSON.stringify(harm)}`);
    assert.equal(harm.cu, want);
    assert.deepEqual(told.filter((ev) => ev.k === 'curse'), want ? [{ ci: ID, k: 'curse', i: WOLF, r: -1 }] : []);
  }
});

/** A save of level 5 holding `effects`, as a home holds it. */
function saveOf(effects, extra = {}) {
  const entity = Object.assign(Object.create(Object.getPrototypeOf(playerEntity)), structuredClone({ ...playerEntity }));
  Object.assign(entity, { level: 5, characterId: ID, goldPieces: 50_000, activeEffects: effects, ...extra });
  return JSON.parse(JSON.stringify(snapshotPlayer(entity)));
}

test('curse fill: the judge\'s turn fills all three pools once, named by its infection, and a page\'s own curse fills nothing (mutants: the fill unsaid; the name of the act, not the infection; the home\'s word not read)', { skip }, () => {
  const inf = { ...createInfection(WOLF, { day: 0 }), hm: 100 };
  const save = saveOf([inf]);
  const turn = (a) => judged({ id: ID, k: 'curseTurn', a, save });
  const one = turn({ h: 100 + CURSE_TURN_HELD_MINUTES, hc: 1 });
  assert.equal(one.body.ok, true, JSON.stringify(one.body));
  assert.equal(one.gift?.fill, 'hmf');
  const two = turn({ h: 200 + CURSE_TURN_HELD_MINUTES, hc: 1 });
  assert.equal(two.gift?.id, one.gift.id, 'asked again on the same infection: the same gift');
  const later = judged({ id: ID, k: 'curseTurn', a: { h: 100 + CURSE_TURN_HELD_MINUTES, hc: 1 }, save: saveOf([{ ...inf, hm: 7 }]) });
  assert.notEqual(later.gift?.id, one.gift.id, 'another infection, another gift');
  const own = turn({ h: 100 + CURSE_TURN_HELD_MINUTES });
  assert.equal(own.body.ok, false, 'a turn the home does not hold the curses for is refused');
  assert.equal(own.gift, undefined);
  assert.equal(turn({ h: 99 + CURSE_TURN_HELD_MINUTES, hc: 1 }).body.ok, false, 'a minute short of four days');
});

test('curse fill: a werebeast\'s lifted curse fills its health, a vampire\'s nothing; the rite takes the temple\'s price (mutants: the beast read after the lift; the fill\'s pools)', { skip }, () => {
  const wolf = Object.assign(Object.create(Object.getPrototypeOf(playerEntity)), structuredClone({ ...playerEntity }));
  wolf.level = 5;
  createLycanthropyCurse(wolf, 1, { now: 0, restore: true });
  const save = saveOf(wolf.activeEffects);
  const lift = judged({ id: ID, k: 'curseLift', a: { i: '0123456789abcdef', hc: 1, q: 10, g: 17 }, save });
  assert.equal(lift.body.ok, true, JSON.stringify(lift.body));
  assert.equal(lift.gift?.fill, 'h');
  assert.ok(lift.body.own && Object.values(lift.body.own).some((n) => n < 0), `the price is taken: ${JSON.stringify(lift.body.own)}`);
  assert.equal(curseFillOf('curseLift', { i: '0123456789abcdef', hc: 1 }, { inf: null, beast: false }), null, 'no beast, no fill');
  const unheld = judged({ id: ID, k: 'curseLift', a: { i: '0123456789abcdef', q: 10, g: 17 }, save });
  assert.equal(unheld.body.ok, true, "a rite where the home holds no curses is the page's cure, paid");
  assert.equal(unheld.gift, undefined, 'and fills nothing');
  const poor = judged({ id: ID, k: 'curseLift', a: { i: '0123456789abcdef', hc: 1 }, save: { ...save, goldPieces: 5 } });
  assert.equal(poor.body.ok, false, 'a purse short of the price');
});

/** A room counting under `all` with no bank, and a seat of 400 health and 300 magicka fallen to 100 health. */
function fallen() {
  const lines = [];
  const room = { log: (l) => lines.push(l), key: 'dungeon:test', nowMs: 0, foes: [{ dead: false, ai: { isHostile: true, feet: [1, 0, 0] } }], rest: new Map(), bodies: [] };
  room.vitals = new RoomVitals(room, { mode: 'all', bank: 'off' });
  const sheet = Object.assign(stockSheet(), { level: 5, maxHealth: 400, health: 400, maxMagicka: 300, magicka: 300 });
  const sent = [];
  const seat = { account: 'acct', ci: ID, name: 'Wolf', rid: 'relay', sheet, sheetFrom: 'record', level: 5, sent, send: (f) => sent.push(f), shadow: { anchored: true, motor: { pos: [0, 0, 0] } }, events: { carry: {} } };
  room.vitals.join(seat, { vt: true, signed: 5 }, 0);
  room.vitals.report(seat, { n: 1, w: 0, h: 100, hm: 400, m: 300, mm: 300, f: null, fm: null, u: [], g: [] }, 1000);
  return { vitals: room.vitals, seat };
}
/** The word a page that applied every `vit` frame names. */
const full = (seat) => seat.sent.filter((f) => f.t === 'vit').length;

test('curse fill: a seat given a turn\'s refill is paid its full report once; the same refill again, or a page that claims one, is cut (mutants: the fill not credited; a fill taken twice)', () => {
  const { vitals, seat } = fallen();
  assert.equal(judgedGift(vitals, seat, { fill: 'hmf', id: 'f1' }, 1500), true);
  vitals.report(seat, { n: 2, w: full(seat), h: 400, hm: 400, m: 300, mm: 300, f: null, fm: null, u: [], g: [] }, 2000);
  assert.equal(seat.vitals.hp, 400, 'the refill is paid');
  assert.equal(judgedGift(vitals, seat, { fill: 'hmf', id: 'f1' }, 2500), false, 'once');
  vitals.report(seat, { n: 3, w: full(seat), h: 100, hm: 400, m: 300, mm: 300, f: null, fm: null, u: [], g: [] }, 3000);
  vitals.report(seat, { n: 4, w: full(seat), h: 400, hm: 400, m: 300, mm: 300, f: null, fm: null, u: [], g: [] }, 3500);
  assert.ok(seat.vitals.hp < 200, `a refill claimed again is cut: ${seat.vitals.hp}`);
});

test('curse fill: a refill judged with no live seat waits for the next join and fills its count there once (mutants: the fill not kept; not taken)', () => {
  const { vitals, seat } = fallen();
  assert.equal(giftWaits(seat.events.carry, { fill: 'h', id: 'f2' }), true);
  assert.equal(giftWaits(seat.events.carry, { fill: 'x', id: 'f3' }), false, 'a fill of no pool waits not');
  assert.equal(takeGifts(vitals, seat, seat.vitals, 4000), 1);
  assert.equal(seat.vitals.hp, 400);
  assert.equal(giftWaits(seat.events.carry, { fill: 'h', id: 'f2' }), false, 'taken once');
});
