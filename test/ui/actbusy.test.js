// An act waiting on the realm (systems/realmActs.js): the pressed button says it is asked, every act button stands down
// until the answer comes, and the answer is the window's line while the window stands, else the HUD's line. Driven
// over the fake document: the pause window's Master Skills page and the Growth tab's guide, and the classic sheet.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { playerEntity } from '../../src/characters/playerEntity.js';
import { createCharacter } from '../../src/systems/chargen.js';
import { SKILLS } from '../../src/systems/skills.js';
import { masterSkill } from '../../src/systems/masterSkills.js';
import { setActHome, doAct } from '../../src/systems/realmActs.js';
import { registerPresenter, _resetNotifyForTests } from '../../src/systems/notify.js';
import { CharSheet } from '../../src/ui/charsheet.js';

const { LongBlade: LB, ShortBlade: SB, Archery: AR, Axe: AX, Destruction: DES, Restoration: RES, Alteration: ALT, Mysticism: MYS, Illusion: ILL } = SKILLS;
const ASKING = 'Asking the realm...';
const flush = async () => { for (let i = 0; i < 5; i++) await new Promise((r) => setImmediate(r)); };

/** A spellsword online, every skill at 30, then `mastered` mastered and `raised` raised. */
function spellsword({ mastered = [], raised = {} } = {}) {
  const [primary, major, minor] = [[LB, AR, DES], [RES, ALT, AX], [MYS, ILL, SKILLS.Stealth]];
  const p = structuredClone(playerEntity);
  createCharacter(p, { name: 'Tester', hp: 12, primarySkills: primary, majorSkills: major, minorSkills: minor,
    stats: { strength: 50, intelligence: 50, willpower: 50, agility: 50, endurance: 50, personality: 50, speed: 50, luck: 50 } }, -1, { rolls: () => 0.5 });
  p.career = { ...p.career, primarySkills: primary, majorSkills: major, minorSkills: minor };
  p._online = true; p.level = 20;
  p.skills = p.skills.map(() => 30);
  for (const s of mastered) { p.skills[s] = 100; assert.equal(masterSkill(p, s).ok, true, `master ${s}`); }
  for (const [s, v] of Object.entries(raised)) p.skills[s] = v;
  return p;
}

/** A home that holds each act until `release()`, then answers it as the judge would. */
function heldHome(entity) {
  /** @type {Array<() => void>} */
  const held = [];
  const answer = (k, a) => (k === 'master' ? { ok: true, set: { masteredSkills: [...(entity().masteredSkills ?? []), a.id] } } : { ok: true, set: { [k]: a.id } });
  return {
    lost: null,
    held,
    act: (k, a, settle) => new Promise((resolve) => { held.push(() => resolve(settle(answer(k, a), false))); }),
    release: () => { for (const go of held.splice(0)) go(); },
  };
}

/** The HUD's line for one test: what it was told. */
function hud() {
  _resetNotifyForTests();
  /** @type {string[]} */
  const said = [];
  registerPresenter({ hudText: (line) => { said.push(line); return true; } });
  return said;
}

test('the busy button, driven: Master says it is asked and every act button stands down - another Master, the guide\'s Choose - and a press while one waits asks nothing; the answer is the page\'s note while the page stands (mutants: no busy state; a second act asked; the answer on the HUD while the page stands)', async () => {
  await import('../chargenDom.mjs');
  const { _resetForTests } = await import('../../src/systems/uiPrefs.js');
  _resetForTests();
  const { mountEnhancedMenu } = await import('../../src/ui/enhanced/enhancedMenu.js');
  const kept = { ...playerEntity };
  const restore = () => { for (const k of Object.keys(playerEntity)) if (!(k in kept)) delete playerEntity[k]; Object.assign(playerEntity, kept); };
  const said = hud();
  const home = heldHome(() => playerEntity);
  setActHome(home);
  const host = globalThis.document.createElement('div');
  globalThis.document.body.append(host);
  let menu = null;
  try {
    Object.assign(playerEntity, spellsword({ mastered: [LB, AR], raised: { [RES]: 100, [ALT]: 100 } }));
    menu = mountEnhancedMenu(host, { mode: 'pause', hooks: {}, onAction: () => {}, at: 'stats' });
    const buttons = () => host.querySelectorAll('button');
    const card = () => globalThis.document.body.querySelectorAll('div').find((d) => String(d.className).includes('px-master-ask')) ?? null;
    buttons().find((b) => b.textContent.startsWith('Master Skills')).onclick();
    const masters = () => buttons().filter((b) => b.textContent === 'Master' || b.textContent === ASKING);
    assert.equal(masters().length, 2, 'Restoration and Alteration can be mastered');
    masters()[0].onclick();
    card().querySelectorAll('button').find((b) => b.textContent === 'Yes').onclick();
    assert.deepEqual(masters().map((b) => [b.textContent, b.disabled]), [[ASKING, true], ['Master', true]], 'the pressed one asked, the other stands down');
    masters()[1].onclick();
    assert.equal(card(), null, 'a press while one waits asks nothing');
    assert.equal(home.held.length, 1);
    // the guide's Choose stands down too
    buttons().find((b) => b.textContent.startsWith('Specializations')).onclick();
    buttons().find((b) => String(b.className).includes('gr-pathbar') && b.textContent.startsWith('Ranger')).onclick();
    const choose = buttons().find((b) => b.textContent === 'Choose Ranger');
    assert.equal(choose.disabled, true, 'every act button stands down');
    assert.equal(buttons().find((b) => b.textContent.startsWith('Swap')).disabled, true, 'the swap too');
    choose.onclick();
    assert.equal(card(), null);
    buttons().find((b) => b.textContent.includes('Stats')).onclick();
    buttons().find((b) => b.textContent.startsWith('Master Skills'))?.onclick();   // the page keeps its last section
    home.release();
    await flush();
    assert.deepEqual(playerEntity.masteredSkills, [LB, AR, RES]);
    assert.ok(host.querySelectorAll('div').some((d) => String(d.className).includes('px-master-note') && /Restoration/.test(d.textContent)), 'the page says the answer');
    assert.deepEqual(said, [], 'the page stands: nothing on the HUD');
    assert.deepEqual(masters().map((b) => [b.textContent, b.disabled]), [['Master', false]], 'the other stands again');
  } finally { menu?.unmount(); host.remove(); setActHome(null); _resetNotifyForTests(); restore(); }
});

test('the guide\'s Choose, driven: it says it is asked; the window put away before the answer, the answer is said on the HUD\'s line and the path is chosen (mutants: the closed window\'s answer dropped)', async () => {
  await import('../chargenDom.mjs');
  const { _resetForTests } = await import('../../src/systems/uiPrefs.js');
  _resetForTests();
  const { mountEnhancedMenu } = await import('../../src/ui/enhanced/enhancedMenu.js');
  const kept = { ...playerEntity };
  const restore = () => { for (const k of Object.keys(playerEntity)) if (!(k in kept)) delete playerEntity[k]; Object.assign(playerEntity, kept); };
  const said = hud();
  const home = heldHome(() => playerEntity);
  setActHome(home);
  const host = globalThis.document.createElement('div');
  globalThis.document.body.append(host);
  let menu = null;
  try {
    Object.assign(playerEntity, spellsword({ mastered: [LB, AR] }));
    menu = mountEnhancedMenu(host, { mode: 'pause', hooks: {}, onAction: () => {}, at: 'specs:martial' });
    const buttons = () => host.querySelectorAll('button');
    buttons().find((b) => String(b.className).includes('gr-pathbar') && b.textContent.startsWith('Ranger')).onclick();
    buttons().find((b) => b.textContent === 'Choose Ranger').onclick();
    globalThis.document.body.querySelectorAll('div').find((d) => String(d.className).includes('px-master-ask')).querySelectorAll('button').find((b) => b.textContent === 'Yes').onclick();
    const asking = buttons().find((b) => b.textContent === ASKING);
    assert.equal(asking?.disabled, true, 'the pressed button says it is asked');
    assert.equal(playerEntity.martialPath ?? null, null, 'nothing chosen before the answer');
    menu.unmount(); menu = null;
    host.remove();
    home.release();
    await flush();
    assert.equal(playerEntity.martialPath, 'ranger');
    assert.equal(said.length, 1, 'the window is gone: the answer on the HUD');
    assert.match(said[0], /Ranger/);
  } finally { menu?.unmount(); host.remove(); setActHome(null); _resetNotifyForTests(); restore(); }
});

test('the classic sheet\'s boxes: the sheet\'s line says the act is asked, then its answer; once the sheet has closed the answer is said on the HUD\'s line (mutants: no asking line; the closed sheet\'s answer dropped)', async () => {
  const said = hud();
  const e = spellsword({ raised: { [RES]: 100, [ALT]: 100 } });
  const home = heldHome(() => e);
  setActHome(home);
  try {
    const sheet = new CharSheet(e, {});
    sheet._act(e, 'master', { id: RES });
    assert.deepEqual([sheet.notice, sheet.noticeOk], [ASKING, true]);
    home.release();
    await flush();
    assert.match(sheet.notice, /Restoration/);
    assert.deepEqual(said, [], 'the sheet stands: its own line');
    sheet._act(e, 'master', { id: ALT });
    sheet.done = true;
    home.release();
    await flush();
    assert.equal(said.length, 1, 'the sheet closed: the HUD');
    assert.match(said[0], /Alteration/);
    assert.deepEqual(e.masteredSkills, [RES, ALT]);
  } finally { setActHome(null); _resetNotifyForTests(); }
});

test("the guide's Reset stands down while an act waits on the realm, a press asks nothing, and it stands again once the answer comes (mutants: Reset open while an act waits)", async () => {
  await import('../chargenDom.mjs');
  const { _resetForTests } = await import('../../src/systems/uiPrefs.js');
  _resetForTests();
  const { mountEnhancedMenu } = await import('../../src/ui/enhanced/enhancedMenu.js');
  const kept = { ...playerEntity };
  const restore = () => { for (const k of Object.keys(playerEntity)) if (!(k in kept)) delete playerEntity[k]; Object.assign(playerEntity, kept); };
  const home = heldHome(() => playerEntity);
  setActHome(home);
  const host = globalThis.document.createElement('div');
  globalThis.document.body.append(host);
  let menu = null;
  const reset = () => host.querySelectorAll('button').find((b) => b.textContent.startsWith('Reset'));
  /** The guide on the held path's card, where its Reset stands. */
  const open = () => {
    menu?.unmount();
    menu = mountEnhancedMenu(host, { mode: 'pause', hooks: {}, onAction: () => {}, at: 'specs:martial' });
    if (!reset()) host.querySelectorAll('button').find((b) => String(b.className).includes('gr-pathbar') && b.textContent.includes('Ranger')).onclick();
  };
  const card = () => globalThis.document.body.querySelectorAll('div').find((d) => String(d.className).includes('px-master-ask')) ?? null;
  try {
    Object.assign(playerEntity, spellsword({ mastered: [LB, AR], raised: { [RES]: 100 } }), { martialPath: 'ranger', goldPieces: 300000 });
    open();
    assert.equal(reset()?.disabled, false, 'with the gold, the reset stands open');
    const asked = doAct(playerEntity, 'master', { id: RES });
    open();
    assert.equal(reset().disabled, true, 'an act waits: the reset stands down');
    reset().onclick();
    assert.equal(card(), null, 'a press asks nothing');
    home.release();
    assert.equal((await asked).ok, true);
    open();
    assert.equal(reset().disabled, false, 'answered: it stands again');
    assert.deepEqual([home.held.length, playerEntity.martialPath], [0, 'ranger']);
  } finally { menu?.unmount(); host.remove(); setActHome(null); restore(); }
});
