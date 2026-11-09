// The level-up box's three choices through a home (scenes/shared.js raisePlayerSkills): a mastery, the arcane path and
// the martial path. A choice is marked asked once it is decided. A Yes the realm did not keep leaves it unmarked: its
// line ends where the No's line does, and a later pass offers it again. A Yes the realm kept marks it, in the rule's
// own words.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { playerEntity } from '../../src/characters/playerEntity.js';
import { createCharacter } from '../../src/systems/chargen.js';
import { buildCustomCareer } from '../../src/systems/customClass.js';
import { masterSkill } from '../../src/systems/masterSkills.js';
import { SKILLS } from '../../src/systems/skills.js';
import { setActHome } from '../../src/systems/realmActs.js';
import { runActRule } from '../../src/systems/realmActRules.js';
import { raisePlayerSkills } from '../../src/scenes/shared.js';

const { Destruction: DES, Restoration: RES, Illusion: ILL, Alteration: ALT, Thaumaturgy: THA, Mysticism: MYS } = SKILLS;
const { LongBlade: LB, ShortBlade: SB, Axe: AX, BluntWeapon: BL, Archery: AR, HandToHand: HH } = SKILLS;
const STATS = { strength: 60, intelligence: 60, willpower: 50, agility: 60, endurance: 50, personality: 50, speed: 50, luck: 50 };
const MAGE = buildCustomCareer({ name: 'Mage', hp: 8, stats: STATS,
  skills: [DES, RES, ALT, MYS, ILL, THA, SB, AR, SKILLS.Medical, SKILLS.Etiquette, SKILLS.Streetwise, SKILLS.Lockpicking] });
const FIGHTER = buildCustomCareer({ name: 'Fighter', hp: 12, stats: STATS,
  skills: [LB, SB, AX, BL, AR, HH, SKILLS.Dodging, SKILLS.CriticalStrike, SKILLS.Running, SKILLS.Jumping, SKILLS.Climbing, SKILLS.Swimming] });
const AWAY = 'The realm did not answer. Try again in a moment.';
const flush = () => new Promise((r) => setImmediate(r));

/** A chargen'd character, online, `mastered` mastered and the Master Skills box already read. */
function hero(career, mastered) {
  const p = structuredClone(playerEntity);
  createCharacter(p, career, -1, { rolls: () => 0.5 });
  p._online = true; p.level = 20; p.activeEffects = [];
  for (const s of mastered) { p.skills[s] = 100; assert.equal(masterSkill(p, s).ok, true, `master ${s}`); }
  p.masterSkillsInfoSeen = true;
  return p;
}

/** A home whose answer `answer(k, a)` reaches the page's half after the press, as the session's frames do. */
const homeOf = (answer) => ({ lost: null, act: async (k, a, settle) => { await null; return settle(answer(k, a), false); } });

/** One pass of the box, its asks and its lines kept. The raise is an act of its own (raiseAct.js): the pass here is
 *  the page's, and the home, when one is given, hears the choices. */
function pass(e, asks, said, home = null) {
  setActHome(null);
  raisePlayerSkills(e, {
    ask: (rows, onYes, onNo) => {
      asks.push({ rows, onYes, onNo });
    },
    say: (m) => said.push(m),
    rolls: () => 0.99,
  });
  setActHome(home);
}

const CHOICES = [
  { name: 'mastery', make: () => { const e = hero(MAGE, []); e.skills[ALT] = 100; return e; }, k: 'master',
    marked: (e) => (e.masteryPrompted ?? []).includes(ALT), set: (e) => ({ masteredSkills: [...(e.masteredSkills ?? []), ALT] }) },
  { name: 'arcane path', make: () => hero(MAGE, [RES, MYS]), k: 'arcanePath',
    marked: (e) => e.pathPrompted === true, set: () => ({ arcanePath: 'necromancer' }) },
  { name: 'martial path', make: () => hero(FIGHTER, [LB, AR]), k: 'martialPath',
    marked: (e) => e.martialPrompted === true, set: () => ({ martialPath: 'ranger' }) },
];

for (const c of CHOICES) {
  test(`the level-up box's ${c.name}: a Yes the realm did not keep stays unmarked, its line ends where to choose it, and the next pass offers it again; a kept Yes marks it and says the rule's line (mutants: marked before the answer; the failure line without where; the kept line not the rule's)`, async () => {
    try {
      const twin = c.make();
      /** @type {any[]} */
      const noAsks = [];
      /** @type {string[]} */
      const noSaid = [];
      pass(twin, noAsks, noSaid);
      assert.equal(noAsks.length, 1);
      noAsks[0].onNo();
      assert.equal(c.marked(twin), true, 'a No is a decision');
      const where = noSaid.at(-1);
      assert.ok(where, 'the No says where to choose it');

      const e = c.make();
      /** @type {any} */
      let answer = { ok: false, why: 'busy' };
      /** @type {string[]} */
      const sent = [];
      /** @type {any[]} */
      const args = [];
      const home = homeOf((k, a) => {
        sent.push(k);
        args.push(a);
        return answer;
      });
      /** @type {any[]} */
      const asks = [];
      /** @type {string[]} */
      const said = [];
      pass(e, asks, said, home);
      assert.equal(asks.length, 1);
      assert.equal(c.marked(e), false, 'asked, not yet answered');
      asks[0].onYes();
      await flush();
      assert.deepEqual(sent, [c.k]);
      assert.equal(said.at(-1), `${AWAY} ${where}`);
      assert.equal(c.marked(e), false, 'the realm did not keep it');
      pass(e, asks, said, home);
      assert.equal(asks.length, 2, 'offered again');
      assert.deepEqual(asks[1].rows, asks[0].rows);
      answer = { ok: true, set: c.set(e) };
      const kept = runActRule(structuredClone(e), c.k, args[0]);
      assert.equal(kept.ok, true, kept.text);
      asks[1].onYes();
      await flush();
      assert.equal(c.marked(e), true, 'kept, and marked');
      assert.equal(said.at(-1), kept.text, "the rule's own line");
      pass(e, asks, said, home);
      assert.equal(asks.length, 2, 'asked no more');
    } finally { setActHome(null); }
  });
}
