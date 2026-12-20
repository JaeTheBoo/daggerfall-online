// The Mastery Scroll on the Master Skills page (src/ui/scrolls/masteryScrollPanel.js): a press on a mastered skill
// while the pack holds a scroll and a home holds the character; the read under the row with the points to give back,
// one attribute a row, its value lowered by a minus within its floor and the pool; and the read asked first, then sent as the
// craft act. The home is a fake that runs the real rule on its own copy and answers the act's fields and pieces.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';

import { createCharacter } from '../../src/systems/chargen.js';
import { SKILLS } from '../../src/systems/skills.js';
import { levelOwed, levelUpAct } from '../../src/systems/levelUpAct.js';
import { isMasteredSkill, masterSkill } from '../../src/systems/masterSkills.js';
import { setActHome } from '../../src/systems/realmActs.js';
import { runActRule } from '../../src/systems/realmActRules.js';
import { ACT_KINDS } from '../../src/net/realm/actKinds.js';
import { craftMoved, craftRead } from '../../src/net/realm/craftBook.js';
import { scrollsHeld } from '../../src/net/scrollLaw.js';
import { giveScroll } from '../../src/systems/scrolls/scrolls.js';
import { masteryReadPlan, masteryReadText, pointsAbove } from '../../src/systems/scrolls/masteryScroll.js';
import { STAT_KEYS_ORDER } from '../../src/systems/statMods.js';
import {
  MASTERY_SCROLL_CSS,
  drawMasteryScrollPress,
  drawMasteryScrollRead,
  ensureMasteryScrollStyle,
  resetMasteryScroll,
} from '../../src/ui/scrolls/masteryScrollPanel.js';

const { LongBlade: LB, Axe: AX } = SKILLS;
const career = {
  name: 'W', hitPointsPerLevel: 12, advancementMultiplier: 1.0,
  strength: 60, intelligence: 40, willpower: 45, agility: 55,
  endurance: 60, personality: 40, speed: 50, luck: 50,
  primarySkills: [LB, AX, SKILLS.CriticalStrike],
  majorSkills: [SKILLS.BluntWeapon, SKILLS.Dodging, SKILLS.Jumping],
  minorSkills: [SKILLS.ShortBlade, SKILLS.Archery, SKILLS.Running, SKILLS.Swimming, SKILLS.Climbing, SKILLS.Medical],
};
const seq = (...v) => { let i = 0; return () => v[Math.min(i++, v.length - 1)]; };
const ticks = async (n = 20) => {
  for (let i = 0; i < n; i++) await new Promise((r) => setImmediate(r));
};

/** A character with Long Blade mastered and climbed to 170, the levels taken with their points on Strength. */
function climber({ scrolls = 1 } = {}) {
  const p = { isPlayer: true, reflexes: 2, items: [] };
  createCharacter(p, career, 16, { rolls: seq(0) });
  Object.assign(p, { _online: true, characterId: 'r-mastery-page' });
  p.skills[LB] = 100;
  assert.equal(masterSkill(p, LB).ok, true);
  p.skills[LB] = 170;
  while (levelOwed(p)) assert.equal(levelUpAct(p, { s: [5, 0, 0, 0, 0, 0, 0, 0], to: p.level + 1 }).ok, true);
  for (let n = 0; n < scrolls; n++) giveScroll(p.items, 'mastery');
  return p;
}

/** A home with its own copy of `page`: it runs the act's rule there and answers the act's fields and moved pieces. */
function homeOf(page) {
  const own = structuredClone(page);
  const home = {
    lost: null,
    ca: 0,
    own,
    /** @type {[string, any][]} */ asked: [],
    act(/** @type {string} */ k, /** @type {any} */ a, settle = (/** @type {any} */ r) => r) {
      home.asked.push([k, a]);
      const before = craftRead(own);
      const ruled = runActRule(own, k, a);
      if (!ruled.ok) return Promise.resolve(settle({ ok: false, why: ruled.text }, false));
      const pc = craftMoved(before, own);
      const set = Object.fromEntries(ACT_KINDS[k].keys.map((key) => [key, structuredClone(own[key])]));
      return Promise.resolve(settle({ ok: true, set, pc }, false));
    },
  };
  return home;
}

/** A fake of the page kit's element maker: each element its tag, its class, its words and its children. */
function fakeEl(/** @type {string} */ tag, /** @type {string | null} */ className = null, /** @type {string} */ text = '') {
  /** @type {any} */
  const node = { tag, className, textContent: text, children: [], disabled: false, append: (/** @type {any[]} */ ...kids) => node.children.push(...kids) };
  return node;
}
/** Every node under `node` that `match` holds for. @param {any} node @param {(n: any) => boolean} match @returns {any[]} */
const findAll = (node, match) => [...(match(node) ? [node] : []), ...(node.children ?? []).flatMap((kid) => findAll(kid, match))];
const button = (/** @type {any} */ node, /** @type {string} */ text) => findAll(node, (n) => n.tag === 'button' && n.textContent === text)[0];

/** The page, its home and its kit; `draw` lays the press and the read for `id` as the Master Skills page does. */
function stand({ scrolls = 1, home = true } = {}) {
  resetMasteryScroll();
  const page = climber({ scrolls });
  const realm = home ? homeOf(page) : null;
  setActHome(realm, page);
  /** @type {string[]} */
  const said = [];
  /** @type {string[][]} */
  const asks = [];
  const kit = {
    el: fakeEl,
    askCard: (/** @type {string[]} */ rows, /** @type {() => void} */ onYes) => {
      asks.push(rows);
      onYes();
    },
    render: () => {},
    entity: page,
    say: (/** @type {string} */ text) => said.push(text),
  };
  const draw = (id = LB) => {
    const side = fakeEl('div');
    const card = fakeEl('section');
    drawMasteryScrollPress(side, id, kit);
    drawMasteryScrollRead(card, id, kit);
    return { press: side.children[0], read: card.children[0] };
  };
  return { page, realm, kit, said, asks, draw };
}

test('mastery scroll page: a press only on a mastered skill, with a scroll in the pack and a home holding the character (mutants: a press offline; a press with no scroll)', () => {
  assert.equal(stand({ home: false }).draw().press, undefined, 'offline');
  assert.equal(stand({ scrolls: 0 }).draw().press, undefined, 'no scroll');
  const { draw } = stand();
  assert.equal(draw(AX).press, undefined, 'a skill not mastered');
  const { press, read } = draw();
  assert.equal(press.textContent, 'Read scroll');
  assert.equal(read, undefined, 'the read opens only on the press');
  setActHome(null);
});

test('mastery scroll page: the read gives back the pool point by point within each floor, asks first, and lands the home\'s answer (mutants: read with points unchosen; a minus past the floor)', async () => {
  const { page, realm, said, asks, draw } = stand();
  const plan = /** @type {any} */ (masteryReadPlan(page, LB));
  assert.ok(plan.lost > 0 && plan.pool > 0, 'the climb earned levels (guard)');
  draw().press.onclick();
  let { read } = draw();
  assert.ok(read, 'open under the row');
  assert.equal(findAll(read, (n) => n.className === 'mscroll-attr').length, 8);
  assert.equal(button(read, 'Read the scroll').disabled, true, 'not until every point is chosen');
  const rowOf = (/** @type {any} */ box, /** @type {number} */ index) => findAll(box, (n) => n.className === 'mscroll-attr')[index];
  const [name, lower, value, raise] = rowOf(read, 0).children;
  assert.deepEqual([name.className, lower.textContent, value.className, raise.textContent], ['k', '\u2212', 'mscroll-value', '+']);
  assert.equal(value.textContent, String(page.stats.strength), 'the box shows the attribute as it stands');
  const flat = STAT_KEYS_ORDER.findIndex((_, index) => pointsAbove(page.stats, plan.floors, index) === 0);
  assert.ok(flat > 0, 'an attribute at its class\'s base (guard)');
  assert.equal(rowOf(read, flat).children[1].disabled, true, 'nothing above the class\'s base to give');
  for (let n = 0; n < plan.pool; n++) rowOf(draw().read, 0).children[1].onclick();
  ({ read } = draw());
  assert.equal(rowOf(read, 0).children[1].disabled, true, 'the pool spent');
  assert.equal(rowOf(read, 0).children[2].textContent, String(page.stats.strength - plan.pool), 'the box shows it lowered');
  const go = button(read, 'Read the scroll');
  assert.equal(go.disabled, false);
  const strength = page.stats.strength;
  go.onclick();
  await ticks();
  assert.equal(asks.length, 1, 'asked first');
  assert.deepEqual(realm?.asked.map(([k, a]) => [k, a.id, a.n, a.s]), [['masteryScroll', LB, plan.lost, [plan.pool, 0, 0, 0, 0, 0, 0, 0]]]);
  assert.equal(isMasteredSkill(page, LB), false);
  assert.equal(page.level, plan.level);
  assert.equal(page.stats.strength, strength - plan.pool);
  assert.equal(scrollsHeld(page.items, 'mastery'), 0, 'the home\'s pieces laid on the pack');
  assert.deepEqual(said, [masteryReadText(plan)]);
  assert.equal(draw().read, undefined, 'the read closes');
  setActHome(null);
});

test('mastery scroll page: a refusal is said and the read stays open; a plus never raises past the value held', async () => {
  const { page, realm, said, draw } = stand();
  const plan = /** @type {any} */ (masteryReadPlan(page, LB));
  draw().press.onclick();
  const raise = findAll(draw().read, (n) => n.className === 'mscroll-attr')[0].children[3];
  assert.equal(raise.disabled, true);
  for (let n = 0; n < plan.pool; n++) findAll(draw().read, (n2) => n2.className === 'mscroll-attr')[0].children[1].onclick();
  /** @type {any} */ (realm).own.level += 1;   // the home's copy moved on while the page stood
  button(draw().read, 'Read the scroll').onclick();
  await ticks();
  assert.equal(said.length, 1);
  assert.match(said[0], /levels changed/);
  assert.equal(isMasteredSkill(page, LB), true);
  assert.ok(draw().read, 'still open');
  setActHome(null);
});

test('mastery scroll page: its dress is laid once a document', () => {
  /** @type {any[]} */
  const head = [];
  const doc = {
    getElementById: (/** @type {string} */ id) => head.find((n) => n.id === id) ?? null,
    createElement: () => ({ id: '', textContent: '' }),
    head: { append: (/** @type {any} */ n) => head.push(n) },
  };
  ensureMasteryScrollStyle(doc);
  ensureMasteryScrollStyle(doc);
  assert.equal(head.length, 1);
  assert.equal(head[0].textContent, MASTERY_SCROLL_CSS);
});
