// The game server's judge of the realm acts (game-server/src/actJudge.js): the relay's homes ask it to run an act's
// rule on the server's copy of a character's save. Each act's rule on a built save, allowed and refused; a boot that
// answers the server's fields alone; and the door: its key, its bound, a shape it refuses, a full queue, an act that
// waited too long and a thread past its time. Only the judge on the game's files needs ARENA2_PATH.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { request } from 'node:http';
import { playerEntity } from '../../src/characters/playerEntity.js';
import { snapshotPlayer } from '../../src/systems/save/save.js';
import { SKILLS } from '../../src/systems/skills.js';
import { createBankAccounts } from '../../src/systems/banking.js';
import { REALM_EMPIRE_ACCOUNT } from '../../src/net/realm/realmGoldLaw.js';
import { SERVER_FIELDS, PAGE_FIELDS, CLIENT_FIELDS, ownerOf } from '../../src/net/realm/saveOwners.js';
import { ACT_KINDS, BOOT_KIND, JUDGE_KEY_HEADER, JUDGE_PATH, JUDGE_BODY_MAX, goldKind } from '../../src/net/realm/actKinds.js';
import { judgeSetup, judgeBody, giftIdOf } from '../../game-server/src/actVerdict.js';
import { levelHealthGain } from '../../src/systems/levelUpAct.js';
import { LEVELING_CLASSIC, LEVELING_VIRTUE } from '../../src/systems/oblivionLeveling.js';
import { onlineLevelFor } from '../../src/systems/levelClimb.js';
import { ARTIFACTS } from '../../src/systems/artifactEffects.js';
import { createActJudge, judgeFromEnv, judgePortFromEnv, judgeWorkersFromEnv, keyCheck, JUDGE_PORT, JUDGE_WORKERS } from '../../game-server/src/actJudge.js';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const KEY = '5f'.repeat(32);
const STUB = new URL('./actJudgeStub.mjs', import.meta.url);
const ID = 'r0123456789abcdef0123';
const { Medical, Destruction: DES, Restoration: RES, Alteration: ALT, Illusion: ILL, Thaumaturgy: THA, Mysticism: MYS } = SKILLS;
const { ShortBlade: SB, LongBlade: LB, Archery: AR, HandToHand: HH, Axe: AX, BluntWeapon: BL } = SKILLS;
const STATS = { strength: 50, intelligence: 55, willpower: 45, agility: 60, endurance: 52, personality: 40, speed: 48, luck: 50 };
/** Five points on Strength, as a spread. */
const FIVE = [5, 0, 0, 0, 0, 0, 0, 0];
/** A start and a stored sum of `start`: under the skills' 240, 230 owes level 2 and 240 owes none. */
const sums = (start) => ({ startingLevelUpSkillSum: start, currentLevelUpSkillSum: start });

/** A realm character's save as its page writes it: a spellsword whose class holds two schools and two blades, all its
 *  skills at 40 (a live level sum of 240). `extra` is written over the sheet before it is saved. */
function saveOf({ skills = {}, mastered = [], arcanePath = null, martialPath = null, gold = 0, bank = 0, extra = {} } = {}) {
  const entity = Object.assign(Object.create(Object.getPrototypeOf(playerEntity)), structuredClone({ ...playerEntity }));
  entity.skills = new Array(35).fill(40);
  for (const [id, v] of Object.entries(skills)) entity.skills[id] = v;
  entity.career = { name: 'Spellsword', hitPointsPerLevel: 20, primarySkills: [DES, ALT, LB], majorSkills: [SB, RES, AR], minorSkills: [ILL, THA, MYS, HH, AX, BL] };
  Object.assign(entity, { masteredSkills: mastered, arcanePath, martialPath, goldPieces: gold, characterId: ID }, extra);
  entity.bankAccounts = createBankAccounts();
  entity.bankAccounts[REALM_EMPIRE_ACCOUNT].accountGold = bank;
  return JSON.parse(JSON.stringify(snapshotPlayer(entity)));
}

const ctx = await judgeSetup();
/** The judge's answer to `body`, sent as the home sends it: JSON bytes. */
const judged = (body) => judgeBody(new TextEncoder().encode(typeof body === 'string' ? body : JSON.stringify(body)), ctx);
/** An act asked as a home asks it: with the home's own id for the character, which its honest save carries too, and a
 *  paid act's own id. */
const act = (k, a, save) => judged({ id: ID, k, a: goldKind(k) ? { ...a, i: '0123456789abcdef' } : a, save });
/** An answer's set without the accounts a paid act answers. @param {any} set */
const unbanked = (set) => {
  const { bankAccounts: _b, ...rest } = set;
  return rest;
};

test('act judge: a boot answers every server field the save writes and nothing the page owns, and an older build\'s save comes back as this build writes it (mutants: the boot set unfiltered)', () => {
  const save = saveOf({ mastered: [LB, SB], gold: 5000 });
  const { status, body } = judged({ id: 'c1', k: BOOT_KIND, save });
  assert.equal(status, 200);
  assert.equal(body.ok, true);
  for (const key of Object.keys(body.set)) assert.ok(Object.hasOwn(SERVER_FIELDS, key) && ownerOf(key) === 'server', `${key} is a server field`);
  for (const key of ['characterId', 'career', 'masteredSkills', 'arcanePath', 'martialPath', 'pathPrompted', 'martialPrompted', 'loanAmnesty', 'walletGift'])
    assert.ok(Object.hasOwn(body.set, key), `the boot answers ${key}`);
  for (const key of ['goldPieces', 'items', 'skills', 'position', 'v']) assert.ok(!Object.hasOwn(body.set, key), `never ${key}`);
  assert.equal(body.set.characterId, ID);
  assert.deepEqual(body.set.masteredSkills, [LB, SB]);
  assert.deepEqual(body.set.career.primarySkills, [DES, ALT, LB]);

  // An older build dropped `martialPath`, a key it never knew: the career's mirror says the choice, already asked.
  const old = saveOf({ mastered: [LB, SB], martialPath: 'blademaster' });
  delete old.martialPath;
  delete old.martialPrompted;
  const back = judged({ id: 'c1', k: BOOT_KIND, save: old }).body.set;
  assert.equal(back.martialPath, 'blademaster');
  assert.equal(back.martialPrompted, true);
});

test("act judge: master - refused below 100, outside the class and past its group's slots; at 100 the masteries and the uses the rule drops are answered (mutants: the act's keys not picked)", () => {
  assert.deepEqual(act('master', { id: DES }, saveOf({ skills: { [DES]: 99 } })).body, {
    ok: false,
    why: 'A skill can be mastered once it reaches 100.',
  });
  assert.deepEqual(act('master', { id: Medical }, saveOf({ skills: { [Medical]: 100 } })).body, {
    ok: false,
    why: 'Only primary, major and minor skills can be mastered.',
  });
  assert.deepEqual(act('master', { id: THA }, saveOf({ skills: { [ILL]: 100, [THA]: 100 }, mastered: [ILL] })).body, {
    ok: false,
    why: 'All 1 minor masteries are chosen.',
  });
  const used = saveOf({ skills: { [DES]: 100 }, mastered: [LB] });
  used.skillUses[DES] = 500;
  used.skillUses[ALT] = 70;
  const done = act('master', { id: DES }, used);
  assert.equal(done.status, 200);
  assert.equal(done.body.ok, true);
  assert.deepEqual(done.body.set.masteredSkills, [LB, DES], 'online, so Master Skills is in force');
  assert.deepEqual(
    [done.body.set.skillUses[DES], done.body.set.skillUses[ALT]],
    [0, 70],
    'the plain uses at 100 dropped, as the rule drops them',
  );
  assert.deepEqual(Object.keys(done.body.set), [...ACT_KINDS.master.keys]);
});

test('act judge: arcanePath and martialPath - refused without both masteries or with a path held; with both, the path alone is answered', () => {
  assert.deepEqual(act('arcanePath', { id: 'battlemage' }, saveOf({ mastered: [DES] })).body, { ok: false, why: 'Master Alteration and Destruction first.' });
  assert.match(act('arcanePath', { id: 'battlemage' }, saveOf({ mastered: [DES, ALT], arcanePath: 'battlemage' })).body.why, /already chosen/);
  assert.deepEqual(act('arcanePath', { id: 'battlemage' }, saveOf({ mastered: [DES, ALT] })).body, { ok: true, set: { arcanePath: 'battlemage' } });
  assert.deepEqual(act('arcanePath', { id: 'nopath' }, saveOf({ mastered: [DES, ALT] })).body, { ok: false, why: 'No such specialization.' });

  assert.deepEqual(act('martialPath', { id: 'blademaster' }, saveOf({ mastered: [LB] })).body, { ok: false, why: 'Master Long Blade and Short Blade first.' });
  assert.deepEqual(act('martialPath', { id: 'blademaster' }, saveOf({ mastered: [LB, SB] })).body, { ok: true, set: { martialPath: 'blademaster' } });
  assert.match(act('martialPath', { id: 'blademaster' }, saveOf({ mastered: [LB, SB], martialPath: 'blademaster' })).body.why, /already chosen/);
});

test('act judge: specReset - refused with nothing held or without the gold; paid from the purse or online from the Empire\'s account, the family\'s path and its ask are answered', () => {
  assert.deepEqual(act('specReset', { family: 'arcane' }, saveOf({ gold: 200000 })).body, { ok: false, why: 'You have no specialization of this kind to reset.' });
  const poor = act('specReset', { family: 'arcane' }, saveOf({ mastered: [DES, ALT], arcanePath: 'battlemage', gold: 199999 }));
  assert.equal(poor.body.ok, false);
  assert.match(poor.body.why, /^Resetting costs 200,000 gold\. You have 199,999\.$/);
  const both = { mastered: [DES, ALT, LB, SB], arcanePath: 'battlemage', martialPath: 'blademaster' };
  const paid = act('specReset', { family: 'arcane' }, saveOf({ ...both, gold: 200000 }));
  assert.deepEqual(unbanked(paid.body.set), { arcanePath: null, martialPath: 'blademaster', pathPrompted: true, martialPrompted: false });
  assert.deepEqual(paid.body.own, { c: -200000 }, 'the purse paid: its coin is answered as the gold the act moved');
  assert.deepEqual(Object.keys(paid.body.set), [...ACT_KINDS.specReset.keys]);
  const banked = act('specReset', { family: 'martial' }, saveOf({ ...both, bank: 200000 }));
  assert.deepEqual(unbanked(banked.body.set), { arcanePath: 'battlemage', martialPath: null, pathPrompted: false, martialPrompted: true });
  assert.equal(banked.body.set.bankAccounts[REALM_EMPIRE_ACCOUNT].accountGold, 0, "the Empire's account pays online");
  assert.equal(banked.body.own, undefined, 'and no coin moved');
});

test('act judge: skillSwap - refused without the gold or for a mastered skill; paid, the career and the two sums the level stands on are answered', () => {
  assert.match(act('skillSwap', { out: LB, inn: Medical }, saveOf({ gold: 99999 })).body.why, /^Changing a class skill costs 100,000 gold\. You have 99,999\.$/);
  assert.deepEqual(act('skillSwap', { out: DES, inn: Medical }, saveOf({ mastered: [DES], gold: 100000 })).body, { ok: false, why: 'A mastered skill stays in your class.' });
  const paid = act('skillSwap', { out: LB, inn: Medical }, saveOf({ gold: 100000, extra: sums(230) }));
  assert.equal(paid.body.ok, true);
  assert.deepEqual(Object.keys(paid.body.set), [...ACT_KINDS.skillSwap.keys]);
  assert.deepEqual(paid.body.set.career.primarySkills, [DES, ALT, Medical]);
  assert.equal(paid.body.set.career.swapped, true);
  assert.deepEqual(paid.body.set.swappedFrom, [[[DES, ALT, LB], [SB, RES, AR], [ILL, THA, MYS, HH, AX, BL]]], 'the lists it gave up, kept');
  assert.deepEqual([paid.body.set.startingLevelUpSkillSum, paid.body.set.currentLevelUpSkillSum], [230, 240], 'the held sum, its skills\' 240, which the swap leaves');
  for (const skills of [[], 5, new Array(35).fill(null)]) {
    const broken = saveOf({ gold: 100000, extra: sums(230) });
    broken.skills = skills;
    assert.deepEqual(act('skillSwap', { out: LB, inn: Medical }, broken).body, { ok: false, why: 'Your skills cannot be read. Load your character again first.' }, `skills ${JSON.stringify(skills).slice(0, 20)}: no sum stored as nothing`);
  }
});

test('act judge: levelUp - refused when the sums owe no level, whatever the saved latch, and for points past the pool; owed, one level, its seeded health and the points (mutants: the owed check dropped)', () => {
  assert.deepEqual(act('levelUp', { s: FIVE, to: 2 }, saveOf({ extra: { ...sums(240), stats: { ...STATS }, readyToLevelUp: true, pendingLevel: 2 } })).body, { ok: false, why: 'No level is owed yet.' });
  const owed = saveOf({ extra: { ...sums(230), stats: { ...STATS }, maxHealth: 40, health: 40 } });
  assert.deepEqual(act('levelUp', { s: [3, 3, 0, 0, 0, 0, 0, 0], to: 2 }, owed).body, { ok: false, why: 'You have 5 points to spend.' });
  assert.deepEqual(act('levelUp', { s: [4, 0, 0, 0, 0, 0, 0, 0], to: 2 }, owed).body, { ok: false, why: 'Spend all your points first.' });
  assert.deepEqual(act('levelUp', { s: FIVE, to: 3 }, owed).body, { ok: false, why: 'Your next level is 2.' }, 'a level past the next');
  assert.deepEqual(act('levelUp', { s: FIVE }, owed), { status: 400, body: { ok: false, why: 'shape' }, k: 'levelUp', id: ID }, 'no level named: no act');
  const done = act('levelUp', { s: FIVE, to: 2 }, owed);
  assert.equal(done.status, 200);
  assert.equal(done.body.ok, true);
  assert.deepEqual(Object.keys(done.body.set).sort(), [...ACT_KINDS.levelUp.keys].sort());
  assert.deepEqual(done.body.set, {
    level: 2, maxHealth: 40 + levelHealthGain(owed), stats: { ...STATS, strength: STATS.strength + 5 }, currentLevelUpSkillSum: 240,
  }, 'the health the page showed before the confirm: dice seeded by the character and its next level');
  assert.equal(act('levelUp', { s: FIVE, to: 2 }, saveOf({ extra: { ...sums(230), stats: { ...STATS }, levelingSystem: LEVELING_VIRTUE } })).body.why, 'This character levels up another way.');
});

test('act judge: the health roll is seeded by the id the home sends, never by the id the page saved (mutants: the saved id seeding the roll)', () => {
  const owed = saveOf({ extra: { ...sums(230), stats: { ...STATS }, maxHealth: 40, health: 40 } });
  const home = { ...owed, characterId: 'c1' };
  assert.notEqual(levelHealthGain(owed), levelHealthGain(home), 'two ids, two rolls');
  const done = judged({ id: 'c1', k: 'levelUp', a: { s: FIVE, to: 2 }, save: owed });
  assert.equal(done.body.set.maxHealth, 40 + levelHealthGain(home), 'the home\'s id, though the save names another');
});

test('act judge: oghma - refused without the book in the save; read, the thirty points and the read counted are answered; a second read refused (mutants: the book not held, the second read taken)', () => {
  const book = { name: 'Oghma Infinium', enchantments: [{ type: 26, param: ARTIFACTS.OghmaInfinium }] };
  const THIRTY = [5, 5, 5, 5, 5, 5, 0, 0];
  assert.deepEqual(act('oghma', { s: THIRTY }, saveOf({ extra: { stats: { ...STATS } } })).body, { ok: false, why: 'You do not carry the Oghma Infinium.' });
  const read = act('oghma', { s: THIRTY }, saveOf({ extra: { stats: { ...STATS }, items: [book] } }));
  const stats = Object.fromEntries(Object.entries(STATS).map(([k, v]) => [k, ['speed', 'luck'].includes(k) ? v : v + 5]));
  assert.deepEqual(read.body, { ok: true, set: { stats, oghmaRead: 1 } });
  assert.deepEqual(act('oghma', { s: THIRTY }, saveOf({ extra: { stats: { ...STATS }, items: [book], oghmaRead: 1 } })).body, { ok: false, why: 'You have already read the Oghma Infinium.' }, 'a second book is not read');
});

test('act judge: a boot moves a record on the Oblivion rules onto the classic leveling at the level it has, and answers the eight level fields (mutants: the switch anchored on Daggerfall\'s law)', () => {
  const save = saveOf({ extra: { ...sums(230), stats: { ...STATS }, level: 3, maxHealth: 70, levelingSystem: LEVELING_VIRTUE, levelProgress: 40, levelRollUp: 2, readyToLevelUp: true } });
  const { set } = judged({ id: 'c1', k: BOOT_KIND, save }).body;
  for (const key of ['level', 'stats', 'maxHealth', 'startingLevelUpSkillSum', 'currentLevelUpSkillSum', 'levelingSystem', 'levelProgress', 'levelRollUp'])
    assert.ok(Object.hasOwn(set, key), `the boot answers ${key}`);
  assert.equal(set.levelingSystem, LEVELING_CLASSIC);
  assert.deepEqual([set.levelProgress, set.levelRollUp], [0, 0], 'the bar dropped');
  assert.equal(set.level, 3, 'the level it has, kept');
  assert.equal(set.currentLevelUpSkillSum, 240);
  assert.equal(onlineLevelFor(set.startingLevelUpSkillSum, set.currentLevelUpSkillSum), 3, 'the sums re-anchored at the start of the level it has');
  // a level no creation's start gives on these skills: Daggerfall's anchor set it under any start, and the conversion
  // lowered it to 7 and the health to 106
  const high = saveOf({ extra: { ...sums(230), stats: { ...STATS }, level: 12, maxHealth: 210, levelingSystem: LEVELING_VIRTUE, levelProgress: 40 } });
  const kept = judged({ id: 'c1', k: BOOT_KIND, save: high }).body.set;
  assert.deepEqual([kept.level, kept.maxHealth, kept.startingLevelUpSkillSum], [12, 210, 230], 'the level, the health and the start it has');
  assert.equal(onlineLevelFor(kept.startingLevelUpSkillSum, kept.currentLevelUpSkillSum), 12, 'the stored sum at the start of level 12');
  assert.ok(kept.currentLevelUpSkillSum > 240, 'which the skills make up before level 13');
  const classic = judged({ id: 'c1', k: BOOT_KIND, save: saveOf({ extra: { ...sums(230), stats: { ...STATS }, level: 5, maxHealth: 90 } }) }).body.set;
  assert.equal(classic.level, 2, 'a level past what its skills earned is read again from them');
});

test('act judge: a boot reads a record whose skills are not the 35 numbers from its stored sums: none is written as nothing, the level they earn is kept and one past it lowered (mutants: the boot left unconverted)', () => {
  for (const skills of [5, [], null, 'x', new Array(35).fill(null)]) {
    for (const [level, kept] of [[2, 2], [5, 2]]) {
      const save = saveOf({ extra: { startingLevelUpSkillSum: 230, currentLevelUpSkillSum: 240, stats: { ...STATS }, level } });
      save.skills = skills;
      const r = judged({ id: 'c1', k: BOOT_KIND, save });
      assert.equal(r.status, 200, JSON.stringify(skills));
      const { set } = r.body;
      assert.deepEqual([set.level, set.startingLevelUpSkillSum, set.currentLevelUpSkillSum], [kept, 230, 240], `skills ${JSON.stringify(skills)?.slice(0, 20)} at level ${level}`);
    }
  }
});

test('act judge: no shape of a field the page writes makes its save unreadable, nor the save\'s version, so the page can stop no boot and no act (mutants: a page list read unguarded)', () => {
  for (const shape of [null, 5, 'x', true, -1, {}, [], [null], [5], ['x'], [[1]], { a: null }, [{ a: null }]]) {
    const save = saveOf({ extra: { startingLevelUpSkillSum: 230, currentLevelUpSkillSum: 240, stats: { ...STATS }, level: 5 } });
    for (const key of [...PAGE_FIELDS, ...CLIENT_FIELDS]) save[key] = structuredClone(shape);
    const boot = judged({ id: ID, k: BOOT_KIND, save });
    assert.equal(boot.status, 200, `every field ${JSON.stringify(shape)}: ${JSON.stringify(boot.body)}`);
    assert.equal(boot.body.set.level, 2, 'the level read again from the stored sums');
    assert.equal(act('master', { id: DES }, save).status, 200, `an act on every field ${JSON.stringify(shape)}`);
  }
});

test('act judge: a body that is not an act is refused shape before any rule runs, and a save that does not restore is refused save (mutants: the shape unchecked)', () => {
  const save = saveOf({ skills: { [DES]: 100 } });
  const shape = { status: 400, body: { ok: false, why: 'shape' } };
  const of = (r) => ({ status: r.status, body: r.body });
  assert.deepEqual(of(act('nope', {}, save)), shape, 'no such act');
  assert.deepEqual(of(act('master', { id: 35 }, save)), shape, 'no such skill');
  assert.deepEqual(of(act('master', { id: '22' }, save)), shape, 'a skill is its slot, never its text');
  assert.deepEqual(of(act('arcanePath', { id: 'Battle Mage' }, save)), shape);
  assert.deepEqual(of(act('specReset', { family: 'both' }, save)), shape);
  assert.deepEqual(of(act('skillSwap', { out: LB, inn: LB }, save)), shape);
  assert.deepEqual(of(judged({ k: 'master', a: { id: DES } })), shape, 'no save');
  assert.deepEqual(of(judged({ k: 'master', a: { id: DES }, save: JSON.stringify(save) })), shape, 'a save is an object, never its text');
  assert.deepEqual(of(judged('not json')), shape);
  assert.deepEqual(of(judged([{ k: 'master', a: { id: DES }, save }])), shape);
  assert.deepEqual(of(judged({ k: BOOT_KIND, save: { v: -1 } })), { status: 400, body: { ok: false, why: 'save' } });
  assert.deepEqual(of(judged({ k: 'master', a: { id: DES }, save: { v: 1 } })), { status: 400, body: { ok: false, why: 'save' } }, 'a restore that throws');
});

/**
 * One exchange with the judge at `port`: `send(req)` writes the request; the answer's status and its JSON, or its
 * text. A judge that never answers fails the test within `wait` ms rather than holding it.
 */
function exchange(port, { method = 'POST', path = JUDGE_PATH, headers = {}, send, wait = 8000 }) {
  return new Promise((resolve, reject) => {
    const req = request({ host: '127.0.0.1', port, method, path, headers }, (res) => {
      const parts = [];
      res.on('data', (d) => parts.push(d));
      res.on('end', () => {
        const raw = Buffer.concat(parts).toString('utf8');
        let json = null;
        try {
          json = JSON.parse(raw);
        } catch {
          json = null;
        }
        req.destroy();
        resolve({ status: res.statusCode, raw, json });
      });
    });
    req.setTimeout(wait, () => req.destroy(new Error(`no answer within ${wait} ms`)));
    req.on('error', reject);
    send(req);
  });
}
/** A POST of `body` with the key `key`. */
const ask = (port, body, { key = KEY, method = 'POST', path = JUDGE_PATH } = {}) => {
  const text = typeof body === 'string' ? body : JSON.stringify(body);
  const headers = { 'content-type': 'application/json', 'content-length': Buffer.byteLength(text), ...(key == null ? {} : { [JUDGE_KEY_HEADER]: key }) };
  return exchange(port, { method, path, headers, send: (req) => req.end(text) });
};
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

test('act judge door: only a POST to its path with its key is heard, on 127.0.0.1, and a refusal says nothing (mutants: the key unchecked)', async () => {
  const lines = [];
  const judge = await createActJudge({ key: KEY, port: 0, workers: 1, worker: STUB, log: (l) => lines.push(l) });
  try {
    await judge.ready;
    assert.equal(judge.host, '127.0.0.1');
    assert.deepEqual((await ask(judge.port, { k: 'master' })).json, { ok: true, set: { heard: 'master' } });
    for (const [why, options] of [
      ['a wrong key', { key: '6f'.repeat(32) }],
      ['a key one character short', { key: KEY.slice(1) }],
      ['no key', { key: null }],
      ['a GET', { method: 'GET' }],
      ['another path', { path: `${JUDGE_PATH}/more` }],
    ]) {
      const r = await ask(judge.port, { k: 'master' }, options);
      assert.equal(r.status, 404, why);
      assert.equal(r.raw, '', `${why}: nothing useful`);
    }
    assert.deepEqual(lines, [], 'a request without the key is no act');
  } finally {
    await judge.close();
  }
  const check = keyCheck(KEY);
  assert.ok(check(KEY));
  assert.ok(!check(`${KEY}0`) && !check(KEY.toUpperCase()) && !check(undefined) && !check([KEY]));
  await assert.rejects(createActJudge({ key: 'x'.repeat(31), port: 0, worker: STUB }), /at least 32 characters/);
  await assert.rejects(createActJudge({ key: `${'x'.repeat(31)} y`, port: 0, worker: STUB }), /none of them a space/);
});

test('act judge door: a body past its bound is refused 413, by its length before it is read or by the bytes read (mutants: the bytes unbounded)', async () => {
  const lines = [];
  const judge = await createActJudge({ key: KEY, port: 0, workers: 1, worker: STUB, log: (l) => lines.push(l) });
  const small = await createActJudge({ key: KEY, port: 0, workers: 1, worker: STUB, bodyMax: 1024, log: (l) => lines.push(l) });
  try {
    await Promise.all([judge.ready, small.ready]);
    const said = await exchange(judge.port, { headers: { [JUDGE_KEY_HEADER]: KEY, 'content-length': JUDGE_BODY_MAX + 1 }, send: (req) => req.flushHeaders() });
    assert.deepEqual([said.status, said.json], [413, { ok: false, why: 'size' }], 'by its length');
    const streamed = await exchange(small.port, { headers: { [JUDGE_KEY_HEADER]: KEY, 'transfer-encoding': 'chunked' }, send: (req) => req.write('x'.repeat(2000)) });
    assert.deepEqual([streamed.status, streamed.json], [413, { ok: false, why: 'size' }], 'by the bytes read, with no length said');
    const head = '{"k":"master","pad":"';
    const full = `${head}${'p'.repeat(1024 - head.length - 2)}"}`;
    assert.equal(Buffer.byteLength(full), 1024);
    assert.equal((await ask(small.port, full)).status, 200, 'a body at the bound is heard');
    assert.deepEqual(lines, ['judge: ? for -: size', 'judge: ? for -: size']);
  } finally {
    await Promise.all([judge.close(), small.close()]);
  }
});

test('act judge door: past its queue an act is answered busy at once, and one that waited as long as a home waits is let go unrun (mutants: the queue unbounded)', async () => {
  const lines = [];
  const judge = await createActJudge({ key: KEY, port: 0, workers: 1, worker: STUB, queueMax: 1, staleMs: 600, log: (l) => lines.push(l) });
  try {
    await judge.ready;
    const first = ask(judge.port, { k: 'first', wait: 1000 });
    await sleep(150);
    const waited = ask(judge.port, { k: 'waited' });
    await sleep(100);
    const sent = Date.now();
    const turned = await ask(judge.port, { k: 'turned' });
    assert.deepEqual([turned.status, turned.json], [503, { ok: false, why: 'busy' }], 'the one place in the queue is taken');
    assert.ok(Date.now() - sent < 400, 'at once, not once it waited as long');
    const stale = await waited;
    assert.deepEqual([stale.status, stale.json], [503, { ok: false, why: 'busy' }], 'let go unrun once it waited too long');
    assert.deepEqual((await first).json, { ok: true, set: { heard: 'first' } });
    assert.deepEqual((await ask(judge.port, { k: 'after' })).json, { ok: true, set: { heard: 'after' } }, 'and the queue takes acts again');
    assert.deepEqual(lines, ['judge: ? for -: busy', 'judge: ? for -: busy']);
  } finally {
    await judge.close();
  }
});

test('act judge door: a thread past its time on an act is ended, the act answered error in one line, and a new thread takes the next act (mutants: the stuck thread kept)', async () => {
  const lines = [];
  const judge = await createActJudge({ key: KEY, port: 0, workers: 1, worker: STUB, runMs: 300, log: (l) => lines.push(l) });
  try {
    await judge.ready;
    const started = Date.now();
    const hung = await ask(judge.port, { k: 'hung', hang: true });
    assert.deepEqual([hung.status, hung.json], [500, { ok: false, why: 'error' }]);
    assert.ok(Date.now() - started < 2500, 'answered at its time, not the client\'s');
    assert.deepEqual((await ask(judge.port, { k: 'next' })).json, { ok: true, set: { heard: 'next' } });
    assert.deepEqual(lines, ['judge: ? for -: error (stuck)']);
  } finally {
    await judge.close();
  }
});

test('act judge from the environment: none without a key, and a key, port or count that is wrong stops the start; its own threads judge a boot and an act, and log a refusal without the save', async () => {
  assert.equal(await judgeFromEnv({}), null);
  assert.equal(await judgeFromEnv({ GS_JUDGE_KEY: '' }), null);
  await assert.rejects(judgeFromEnv({ GS_JUDGE_KEY: 'short' }), /GS_JUDGE_KEY must be at least 32 characters/);
  assert.equal(judgePortFromEnv(undefined), JUDGE_PORT);
  assert.equal(JUDGE_PORT, 8791);
  assert.equal(judgePortFromEnv('9001'), 9001);
  assert.throws(() => judgePortFromEnv('port'), /GS_JUDGE_PORT/);
  assert.throws(() => judgePortFromEnv('70000'), /GS_JUDGE_PORT/);
  assert.equal(judgeWorkersFromEnv(''), JUDGE_WORKERS);
  assert.equal(JUDGE_WORKERS, 2);
  assert.equal(judgeWorkersFromEnv('3'), 3);
  assert.throws(() => judgeWorkersFromEnv('0'), /GS_JUDGE_WORKERS/);
  assert.throws(() => judgeWorkersFromEnv('1.5'), /GS_JUDGE_WORKERS/);

  const lines = [];
  const judge = await judgeFromEnv({ GS_JUDGE_KEY: KEY, GS_JUDGE_PORT: '0', GS_JUDGE_WORKERS: '1' }, { log: (l) => lines.push(l) });
  try {
    await judge.ready;
    const boot = await ask(judge.port, { id: 'c1', k: BOOT_KIND, save: saveOf({ mastered: [LB] }) });
    assert.equal(boot.status, 200);
    assert.deepEqual(boot.json.set.masteredSkills, [LB]);
    assert.ok(Object.keys(boot.json.set).every((key) => Object.hasOwn(SERVER_FIELDS, key)));
    const refused = await ask(judge.port, { id: 'c1', k: 'master', a: { id: DES }, save: saveOf({ gold: 777 }) });
    assert.deepEqual(
      [refused.status, refused.json],
      [200, { ok: false, why: 'A skill can be mastered once it reaches 100.' }],
    );
    const done = await ask(judge.port, {
      id: 'c1',
      k: 'master',
      a: { id: DES },
      save: saveOf({ skills: { [DES]: 100 } }),
    });
    assert.deepEqual(
      [done.json.ok, done.json.set.masteredSkills, Object.keys(done.json.set)],
      [true, [DES], ['masteredSkills', 'skillUses']],
    );
    assert.deepEqual(lines, ['judge: master for c1: refused'], 'one line, the kind and id alone');
  } finally {
    await judge.close();
  }
});

test('act judge on the game files: a thread loads the magic files once and judges a save whose book holds stock spells', { skip }, async () => {
  const lines = [];
  const judge = await createActJudge({ key: KEY, port: 0, workers: 1, arena2: ARENA2, log: (l) => lines.push(l) });
  try {
    await judge.ready;
    const save = saveOf({ skills: { [DES]: 100 } });
    save.spells = [1, 2, 3];
    const done = await ask(judge.port, { id: 'c1', k: 'master', a: { id: DES }, save });
    assert.deepEqual([done.json.ok, done.json.set.masteredSkills, Object.keys(done.json.set)], [true, [DES], ['masteredSkills', 'skillUses']]);
    const boot = await ask(judge.port, { id: 'c1', k: BOOT_KIND, save });
    assert.equal(boot.json.set.characterId, ID);
    assert.deepEqual(lines, []);
  } finally {
    await judge.close();
  }
});

// The skill acts (src/systems/skillActs.js): each reads the save's own clock, and a session rolls on the home's seed.
const SEED = 'ab'.repeat(32);
const NOW = 10_000;
// a session is paid: the purse holds a hall's price unless a test says otherwise
const skillSave = (o = {}, extra = {}) => ({ ...saveOf({ ...o, extra: { chargenDone: true, ...sums(240), goldPieces: 100_000, ...extra } }), classicMinutes: NOW });

test('act judge: raise - DFU\'s pass on the save\'s clock with no six-hour wait online, refused on the virtue rules, and a level owed is never spent here (mutants: a raise held to a wait; the clock the pass reads; the headless arm)', async () => {
  const { SKILL_ADVANCEMENT_MULTIPLIER } = await import('../../src/systems/advancement.js');
  const uses = new Array(35).fill(0);
  uses[LB] = 20_000;
  const soon = act('raise', {}, skillSave({}, { skillUses: uses, lastSkillCheckTime: NOW - 1 })).body;
  assert.deepEqual([soon.ok, soon.set.skills[LB]], [true, 41], 'a minute after the last check');
  assert.equal(act('raise', {}, skillSave({}, { skillUses: uses, lastSkillCheckTime: 0, levelingSystem: LEVELING_VIRTUE })).body.ok, false);
  assert.equal(act('raise', {}, skillSave({}, { skillUses: uses, lastSkillCheckTime: 0, chargenDone: false })).body.ok, false);
  // a sum that owes a level: the pass asks the level-up's own act, and spends nothing
  const { body } = act('raise', {}, skillSave({}, { skillUses: uses, lastSkillCheckTime: 0, ...sums(230) }));
  assert.equal(body.ok, true);
  assert.deepEqual(Object.keys(body.set).sort(), [...ACT_KINDS.raise.keys].filter((k) => k in body.set).sort());
  for (const k of ['level', 'stats', 'maxHealth', 'levelProgress', 'levelRollUp']) assert.ok(!(k in body.set), `never ${k}`);
  assert.equal(body.set.skills[LB], 41);
  assert.equal(body.set.skillUses[LB], 0);
  assert.equal(body.set.lastSkillCheckTime, NOW, 'the save\'s clock, never one the act carries');
  assert.ok(SKILL_ADVANCEMENT_MULTIPLIER[LB] > 0);
});

test('act judge: raise - the uses a clock still owes pass first, and the pass then weighs those gained since (mutants: the owed pass; its stamp)', () => {
  // a career's own price, so a pass raises only a skill whose uses reach it (some 34 uses of Long Blade at 40)
  const priced = (/** @type {number[]} */ uses) => {
    const s = skillSave({}, { skillUses: uses, lastSkillCheckTime: 0 });
    s.career.advancementMultiplier = 1;
    return s;
  };
  const owed = new Array(35).fill(0);
  owed[LB] = 100;
  const now = [...owed];
  now[LB] = 200;
  now[AR] = 3;
  const save = priced(now);
  const plain = act('raise', {}, save).body;
  assert.equal(plain.set.skills[LB], 41, 'one point a pass');
  const { body } = act('raise', { o: owed }, save);
  assert.equal(body.ok, true);
  assert.equal(body.set.skills[LB], 42, 'the owed point, then the pass on the uses since');
  assert.equal(body.set.skillUses[LB], 0);
  assert.deepEqual(
    [body.set.skills[AR], body.set.skillUses[AR]],
    [plain.set.skills[AR], plain.set.skillUses[AR]],
    'a skill that owed nothing goes as the plain pass takes it',
  );
  assert.equal(body.set.lastSkillCheckTime, NOW);
  const fewer = new Array(35).fill(0);
  fewer[LB] = 30;
  assert.equal(
    act('raise', { o: owed }, priced(fewer)).body.set.skills[LB],
    40,
    'uses spent since owe nothing more than they hold',
  );
  assert.equal(act('raise', { o: [1, 2] }, save).body.ok, false, 'owed uses are the 35 counts the home writes');
});

test("act judge: a session and a lesson of a pupil the relay vouched for tally at the pupil's factor below 100 (mutants: the mentor unread)", async () => {
  const { MENTOR_PUPIL_TALLY } = await import('../../src/systems/mentorMode.js');
  const fresh = skillSave({}, { timeOfLastSkillTraining: 0 });
  const plain = act('train', { g: 'Akatosh', k: AR, r: SEED }, fresh).body.set.skillUses[AR] - fresh.skillUses[AR];
  const pupil =
    act('train', { g: 'Akatosh', k: AR, r: SEED, u: 20 }, fresh).body.set.skillUses[AR] - fresh.skillUses[AR];
  assert.equal(pupil, Math.floor(plain * MENTOR_PUPIL_TALLY + 1e-9));
  const lesson = act('lesson', { k: AR, r: SEED, u: 20 }, fresh).body.set.skillUses[AR] - fresh.skillUses[AR];
  const lessonPlain = act('lesson', { k: AR, r: SEED }, fresh).body.set.skillUses[AR] - fresh.skillUses[AR];
  assert.equal(lesson, Math.floor(lessonPlain * MENTOR_PUPIL_TALLY + 1e-9));
  assert.equal(
    act('lesson', { k: AR, r: SEED, u: 0 }, fresh).body.ok,
    false,
    "a mentor's level is one the home writes",
  );
});

test('act judge: train - a hall\'s skill on the home\'s seed: the temple trains anyone, a guild its members, never past 50 or inside twelve hours (mutants: the membership; the seed)', async () => {
  const { seededRolls } = await import('../../src/systems/seededRolls.js');
  const { SKILL_ADVANCEMENT_MULTIPLIER } = await import('../../src/systems/advancement.js');
  const { GUILDS } = await import('../../src/systems/guild/guilds.js');
  const roll = (r, prefix = 'train') => (10 + Math.floor(seededRolls(`${prefix}:${r}`)() * 11)) * SKILL_ADVANCEMENT_MULTIPLIER[AR];
  const fresh = skillSave({}, { timeOfLastSkillTraining: 0 });
  const { body } = act('train', { g: 'Akatosh', k: AR, r: SEED }, fresh);
  assert.equal(body.ok, true, 'a temple trains a stranger');
  assert.deepEqual(Object.keys(body.set).sort(), ['skillUses', 'skills', 'timeOfLastSkillTraining']);
  assert.equal(body.set.skillUses[AR], fresh.skillUses[AR] + roll(SEED));
  assert.equal(body.set.timeOfLastSkillTraining, NOW, 'stamped on the save\'s clock');
  const other = 'cd'.repeat(32);
  assert.equal(act('train', { g: 'Akatosh', k: AR, r: other }, fresh).body.set.skillUses[AR], fresh.skillUses[AR] + roll(other), 'another session, another roll');
  assert.equal(act('train', { g: 'Akatosh', k: AR }, fresh).body.ok, false, 'no seed of the home\'s, no session');
  assert.equal(act('train', { g: 'FightersGuild', k: AR, r: SEED }, fresh).body.ok, false, 'a guild trains no stranger');
  const book = { mortal: { [GUILDS.FightersGuild.guildGroup]: { guild: 'FightersGuild', rank: 0, lastRankChange: 0 } }, vampire: {} };
  assert.equal(act('train', { g: 'FightersGuild', k: AR, r: SEED }, skillSave({}, { guildMemberships: book })).body.ok, true, 'and trains its member');
  assert.equal(act('train', { g: 'FightersGuild', k: SKILLS.Destruction, r: SEED }, skillSave({}, { guildMemberships: book })).body.ok, false, 'a skill the hall does not train');
  assert.equal(act('train', { g: 'Akatosh', k: AR, r: SEED }, skillSave({ skills: { [AR]: 51 } })).body.ok, false, 'past 50');
  assert.equal(act('train', { g: 'Akatosh', k: AR, r: SEED }, skillSave({ skills: { [AR]: 50 } })).body.ok, true, 'on 50 still');
  assert.equal(act('train', { g: 'Akatosh', k: AR, r: SEED }, skillSave({}, { timeOfLastSkillTraining: NOW - 719 })).body.ok, false, 'inside twelve hours');
  assert.equal(act('train', { g: 'Nobody', k: AR, r: SEED }, fresh).body.ok, false);
  // a quest's lesson: a session's tally on its own seed, past 50 too, and no training mark
  const lesson = act('lesson', { k: AR, r: SEED }, skillSave({ skills: { [AR]: 80 } }, { timeOfLastSkillTraining: NOW - 10 }));
  assert.equal(lesson.body.ok, true, 'no cap and no gate of the save\'s');
  assert.deepEqual(Object.keys(lesson.body.set), ['skillUses']);
  assert.equal(lesson.body.set.skillUses[AR], fresh.skillUses[AR] + roll(SEED, 'lesson'));
  assert.equal(act('lesson', { k: AR }, fresh).body.ok, false, 'no seed of the home\'s, no lesson');
});

test("act judge: train is paid - the hall's price on the band, Refined Training's, an intensive session's four points below 46 and none at 46, and the purse short refused (mutants: the price; the intensive cap; the intensive points)", async () => {
  const { trainPrice } = await import('../../src/systems/skillActs.js');
  const { asOnlinePage } = await import('../../game-server/src/lootRolls.js');
  const { rrIntensiveCost, rrTrainingCost } = await import('../../src/systems/roleplayRealism/rrRealism.js');
  const fresh = skillSave({ skills: { [AR]: 30 } }, { timeOfLastSkillTraining: 0 });
  const price = (a, save = fresh) => asOnlinePage(() => trainPrice({ ...save, skills: { ...save.skills } }, a));
  const plain = price({ g: 'Akatosh', k: AR, f: 1 });
  assert.equal(plain, rrTrainingCost(400 * fresh.level, 30, 50, true), "online, Refined Training's price for a stranger");
  const once = act('train', { g: 'Akatosh', k: AR, r: SEED, f: 1 }, fresh).body;
  assert.equal(once.ok, true);
  assert.deepEqual(once.own, { c: -plain }, 'the gold the record keeps is the price');
  assert.equal(once.set.skills[AR], 30, 'a session raises no skill of its own');
  const banded = act('train', { g: 'Akatosh', k: AR, r: SEED, f: 1.25 }, fresh).body;
  assert.deepEqual(banded.own, { c: -price({ g: 'Akatosh', k: AR, f: 1.25 }) }, "the hall's band on the price");
  assert.ok(price({ g: 'Akatosh', k: AR, f: 1.25 }) > plain);
  const hard = act('train', { g: 'Akatosh', k: AR, r: SEED, f: 1, x: 1 }, fresh).body;
  assert.equal(hard.ok, true, 'an intensive session at 30');
  assert.deepEqual(hard.own, { c: -rrIntensiveCost(plain, fresh.level) });
  assert.equal(hard.set.skills[AR], 34, 'four points, then the session');
  const at45 = skillSave({ skills: { [AR]: 45 } }, { timeOfLastSkillTraining: 0 });
  const at46 = skillSave({ skills: { [AR]: 46 } }, { timeOfLastSkillTraining: 0 });
  assert.equal(act('train', { g: 'Akatosh', k: AR, r: SEED, f: 1, x: 1 }, at45).body.set.skills[AR], 49, 'at 45 still');
  assert.equal(act('train', { g: 'Akatosh', k: AR, r: SEED, f: 1, x: 1 }, at46).body.ok, false, 'refused at 46');
  assert.equal(act('train', { g: 'Akatosh', k: AR, r: SEED, f: 1 }, at46).body.ok, true, 'a plain session at 46');
  const poor = act('train', { g: 'Akatosh', k: AR, r: SEED, f: 1 }, skillSave({}, { timeOfLastSkillTraining: 0, goldPieces: plain - 1 })).body;
  assert.deepEqual([poor.ok, poor.why], [false, 'You cannot afford the training.']);
});

test("act judge: a session is asked in its hall: the seat's building is the hall's, a temple any divine's, and the band its chapter's (mutants: the hall's seat; the band unchecked)", async () => {
  const { setActPlaces } = await import('../../src/systems/actPlace.js');
  const { setChapterSheet, chapterSheetWire } = await import('../../src/systems/chapterAct.js');
  const { GUILDS } = await import('../../src/systems/guild/guilds.js');
  const { DIVINES } = await import('../../src/systems/guild/guildVariants.js');
  const FG = GUILDS.FightersGuild.factionId;
  const MG = GUILDS.MagesGuild.factionId;
  const places = {
    'interior:m1.1': { regionIndex: 17, building: { type: 11, quality: 10, factionId: FG } },
    'interior:m1.2': { regionIndex: 64, building: { type: 14, quality: 10, factionId: 999 } },
    'interior:m1.3': { regionIndex: 17, building: { type: 11, quality: 12, factionId: MG } },
    'interior:m1.4': { regionIndex: 17, building: { type: 15, quality: 10, factionId: 77 } },
    'interior:m1.5': { regionIndex: 17, building: null },
    // a classic block's hall and tavern: the type read, the guild and quality not
    'interior:m1.6': { regionIndex: 17, building: { type: 11, quality: null, factionId: null } },
    'interior:m1.7': { regionIndex: 17, building: { type: 15, quality: null, factionId: null } },
  };
  setActPlaces((room) => (Object.hasOwn(places, room) ? { room, kind: 'interior', mapPixel: null, mapId: 1, ...places[room] } : null));
  setChapterSheet(chapterSheetWire({ week: 1, chapters: [{ f: FG, region: 17, strength: 80, band: 'thriving', seats: [] }, { f: DIVINES.Akatosh, region: 64, strength: 50, band: 'steady', seats: [] }] }, 1));
  try {
    const book = { mortal: { [GUILDS.FightersGuild.guildGroup]: { guild: 'FightersGuild', rank: 0, lastRankChange: 0 } }, vampire: {} };
    const member = skillSave({}, { guildMemberships: book, timeOfLastSkillTraining: 0 });
    const fresh = skillSave({}, { timeOfLastSkillTraining: 0 });
    const train = (at, f, g = 'FightersGuild', save = member) => act('train', { g, k: AR, r: SEED, f, at }, save).body;
    assert.equal(train('interior:m1.1', 1).ok, false, "the page's band where the chapter's is Thriving");
    const thriving = train('interior:m1.1', 0.9);
    assert.equal(thriving.ok, true, "the chapter's band");
    assert.equal(train('interior:m1.3', 0.9).ok, false, "another guild's hall");
    assert.equal(train('interior:m1.4', 1).ok, false, 'a tavern is no hall');
    assert.equal(train('nowhere', 1).ok, false, 'a seat no reader places');
    assert.equal(train('interior:m1.2', 1, 'Akatosh', fresh).ok, true, "a temple takes a divine's key: its building names a child faction");
    assert.equal(train('interior:m1.5', 1).ok, false, 'a building the files give no type: no hall');
    assert.equal(train('interior:m1.5', 0.9).ok, false, 'not even at its chapter\'s band');
    assert.equal(train('interior:m1.6', 0.9).ok, true, "a hall whose guild the files do not name: the hall's word, its chapter's band");
    assert.equal(train('interior:m1.6', 1).ok, false);
    assert.equal(train('interior:m1.7', 0.9).ok, false, 'an unread tavern is still no hall');
  } finally {
    setActPlaces(null);
    setChapterSheet(null);
  }
});

test('act judge: a session answers the hours it spent beside its answer, for the rooms - a lesson and a hall’s three, none on a refusal or another act (mutants: the gift unsaid)', async () => {
  const fresh = skillSave({}, { timeOfLastSkillTraining: 0 });
  // each named by the session's seed, so an ask again is the same gift (giftCarry.js)
  assert.deepEqual(act('lesson', { k: AR, r: SEED }, fresh).gift, { minutes: 180, id: giftIdOf({ r: SEED }) }, 'TrainPc’s three hours');
  assert.deepEqual(act('train', { g: 'Akatosh', k: AR, r: SEED }, fresh).gift, { minutes: 180, id: giftIdOf({ r: SEED }) }, 'a hall’s session');
  assert.equal(act('lesson', { k: AR }, fresh).gift, undefined, 'a lesson refused spends none');
  assert.equal(act('train', { g: 'Akatosh', k: AR, r: SEED }, skillSave({}, { timeOfLastSkillTraining: NOW - 10 })).gift, undefined, 'nor a session too soon');
  assert.equal(act('raise', {}, fresh).gift, undefined);
  assert.equal(JSON.stringify(act('lesson', { k: AR, r: SEED }, fresh).body).includes('minutes'), false, 'the home’s answer carries no hours: the rooms hear them');
});

test('act judge: the door hands a session’s hours to the rooms for the character it names, and nothing for a refusal (mutants: the gift unheard)', async () => {
  const gifts = [];
  const judge = await createActJudge({ key: KEY, port: 0, workers: 1, worker: STUB, log: () => {}, onGift: (ci, gift) => gifts.push([ci, gift]) });
  try {
    const post = (body) =>
      new Promise((resolve, reject) => {
        const data = JSON.stringify(body);
        const req = request({ host: judge.host, port: judge.port, method: 'POST', path: JUDGE_PATH, headers: { 'content-type': 'application/json', [JUDGE_KEY_HEADER]: KEY, 'content-length': Buffer.byteLength(data) } }, (res) => {
          res.resume();
          res.on('end', resolve);
        });
        req.on('error', reject);
        req.end(data);
      });
    await post({ k: 'lesson', gift: { id: 'r1', minutes: 180 } });
    await post({ k: 'lesson', no: 1, gift: { id: 'r2', minutes: 180 } });
    await post({ k: 'repair' });
    assert.deepEqual(gifts, [['r1', { minutes: 180 }]]);
  } finally {
    await judge.close();
  }
});
