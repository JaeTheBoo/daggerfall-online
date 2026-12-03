// The courtroom where the server holds the legal standing (scenes/courtHeld.js): the arrest flow asks the home's
// arrest and plea, rolls nothing of its own, and shows the home's record, fine, days and standing. A refused arrest
// ends the trial with nothing done. Where the page holds the standing its own court runs as before.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createTownTalk } from '../../src/scenes/townTalk.js';
import { createArrestFlow, RELEASE_MINUTES } from '../../src/scenes/arrestFlow.js';
import { PrisonScreenWindow } from '../../src/ui/prisonScreen.js';
import { CRIMES } from '../../src/systems/court.js';
import { holdGroups } from '../../src/net/realm/heldGroups.js';
import { setActHome } from '../../src/systems/realmActs.js';
import { placeChange } from '../../src/net/realm/homeChange.js';
import { heldSentenceTold } from '../../src/scenes/courtHeld.js';
import { standingOf } from '../../src/systems/standing.js';
import { setPracticeHome, setPracticeRoom } from '../../src/systems/practiceDoor.js';

const talkHost = () => createTownTalk({
  renderer: { uploadTexture: () => ({}) }, canvas: { width: 640, height: 400 },
  fetchBytes: async () => { throw new Error('this pin loads no ARENA2'); },
  playerEntity: { name: 'T', stats: { personality: 50 }, skills: 30, skillUses: [] },
  regionIndex: 0,
});
const convict = () => ({
  name: 'Mack', health: 1, maxHealth: 40, fatigue: 0, maxFatigue: 100, magicka: 0, maxMagicka: 20,
  stats: { endurance: 50, strength: 50, willpower: 50, personality: 50 }, goldPieces: 500,
  crimeCommitted: CRIMES.Murder, legalRep: { 17: 0 }, items: [], skills: 30, skillUses: [],
  haveShownSurrenderDialogue: true, arrested: false,
});
const tick = async () => { for (let i = 0; i < 20; i++) await new Promise((r) => setImmediate(r)); };
const key = (townTalk, code) => townTalk.keydown({ code, key: code.slice(3).toLowerCase(), preventDefault() {} });

/** A home that answers each court act from `answers`, places its gold as a session does, and counts what it was asked. */
function homeOf(answers, entity) {
  const home = {
    lost: false, ca: 0, asked: /** @type {any[]} */ ([]),
    async act(k, a, settle) {
      home.asked.push({ k, a });
      const r = answers[k];
      if (r?.own) {
        placeChange(entity, r.own);
        home.ca = r.own.n;
      }
      return settle(r ?? { ok: false, why: 'refused' }, false);
    },
  };
  return home;
}

function heldFlow(answers) {
  const player = convict();
  const townTalk = talkHost();
  const log = { days: [], minutes: [], said: [] };
  const flow = createArrestFlow({
    townTalk, playerEntity: player, regionIndex: 17, guildRankOf: () => null,
    rolls: () => { throw new Error('the page rolled a court the home holds'); },
    advanceDays: (d) => log.days.push(d), advanceMinutes: (m) => log.minutes.push(m), say: (l) => log.said.push(l),
  });
  holdGroups(['law']);
  const home = homeOf(answers, player);
  setActHome(home, player);
  return { player, townTalk, log, flow, home };
}
const free = () => { holdGroups([]); setActHome(null); };

test('a held court shows the home\'s record and verdict: its standing, its fine from the purse, its days, a refill; the page rolls nothing (mutants: the page\'s court run; the sentence credited twice)', async (t) => {
  t.after(free);
  const X = heldFlow({
    arrest: { ok: true, set: { legalRep: { 17: -10 } }, cr: { c: CRIMES.Theft, y: 2, f: 200, d: 6 } },
    plea: { ok: true, set: { legalRep: { 17: -5 } }, own: { c: -100, n: 1 }, cr: { o: 'prison', f: 100, d: 3, m: 3 * 1440 + RELEASE_MINUTES } },
  });
  X.flow.startCourtFlow(true);
  assert.equal(X.player.arrested, true, 'the courtroom stands while the home answers');
  await tick();
  assert.deepEqual(X.home.asked[0], { k: 'arrest', a: { v: 1, i: X.home.asked[0].a.i } }, 'the yield is said, nothing else');
  assert.equal(X.player.legalRep[17], -10, 'the home\'s charge');
  assert.equal(X.player.crimeCommitted, CRIMES.Theft, 'the crime the home tried');
  key(X.townTalk, 'KeyG');
  await tick();
  assert.deepEqual(X.home.asked.map((q) => [q.k, q.a.p]), [['arrest', undefined], ['plea', 0]]);
  assert.equal(X.player.goldPieces, 400, 'the home\'s fine, once');
  assert.equal(X.player.legalRep[17], -5, 'the home\'s standing, not credited again here');
  const prison = X.townTalk.overlay;
  assert.ok(prison instanceof PrisonScreenWindow, 'the home\'s days are served');
  prison.onEndPrisonTime();
  assert.deepEqual(X.log.days, [3]);
  assert.equal(X.player.health, 40, 'the sentence served refills');
  assert.equal(X.player.legalRep[17], -5, 'the days served mend nothing the home did not');
  X.townTalk.closeOverlay();
  assert.deepEqual(X.log.minutes, [RELEASE_MINUTES]);
  assert.equal(X.player.arrested, false);
});

test("on a town's street the courtroom names the page's map pixel with the arrest and the plea, as the street is the road's cell; elsewhere nothing (mutants: the pixel unsaid)", async (t) => {
  t.after(() => {
    free();
    setPracticeHome(false);
    setPracticeRoom(null);
  });
  const answers = {
    arrest: { ok: true, set: {}, cr: { c: CRIMES.Theft, y: 2, f: 200, d: 6 } },
    plea: { ok: true, set: {}, cr: { o: 'released', f: 100, d: 0, m: RELEASE_MINUTES } },
  };
  setPracticeHome(true);
  setPracticeRoom(() => ({ wherePixel: () => [182, 160] }));
  const street = heldFlow(answers);
  street.flow.startCourtFlow(true);
  await tick();
  assert.deepEqual(street.home.asked[0].a, { v: 1, o: [182, 160], i: street.home.asked[0].a.i });
  key(street.townTalk, 'KeyG');
  await tick();
  assert.deepEqual(street.home.asked[1].a, { p: 0, o: [182, 160], i: street.home.asked[1].a.i });
  setPracticeRoom(() => ({ wherePixel: () => null }));
  const indoors = heldFlow(answers);
  indoors.flow.startCourtFlow(true);
  await tick();
  assert.deepEqual(indoors.home.asked[0].a, { v: 1, i: indoors.home.asked[0].a.i }, 'in a building the seat is the building');
});

test('a held arrest refused ends the trial with nothing done: no clock, no refill, and the page\'s crime gone (mutants: the page\'s court run on a refusal)', async (t) => {
  t.after(free);
  const X = heldFlow({});
  X.flow.startCourtFlow();
  await tick();
  assert.equal(X.home.asked.length, 1);
  assert.equal(X.player.arrested, false);
  assert.equal(X.player.crimeCommitted, 0);
  assert.equal(X.player.health, 1);
  assert.deepEqual([X.log.days, X.log.minutes], [[], []]);
  assert.ok(X.log.said.at(-1), 'the realm\'s words');
});

test('a held acquittal and a held rescue refill and release on the home\'s word', async (t) => {
  t.after(free);
  const A = heldFlow({
    arrest: { ok: true, set: {}, cr: { c: CRIMES.Theft, y: 2, f: 200, d: 6 } },
    plea: { ok: true, set: { legalRep: { 17: 0 } }, cr: { o: 'free', f: 200, d: 0, m: RELEASE_MINUTES } },
  });
  A.flow.startCourtFlow();
  await tick();
  key(A.townTalk, 'KeyN');
  key(A.townTalk, 'KeyD');
  await tick();
  assert.deepEqual(A.home.asked.map((q) => q.a.p), [undefined, 1]);
  assert.equal(A.player.health, 40);
  assert.equal(A.player.arrested, false);
  assert.deepEqual(A.log.minutes, [RELEASE_MINUTES]);
  free();
  const R = heldFlow({ arrest: { ok: true, set: {}, cr: { o: 'rescued', c: CRIMES.Theft, y: 2, f: 200, d: 6, x: 8051, m: RELEASE_MINUTES } } });
  R.flow.startCourtFlow();
  await tick();
  assert.equal(R.home.asked.length, 1, 'a rescued member never pleads');
  assert.equal(R.player.health, 40);
  assert.equal(R.player.arrested, false);
});

test('where the page holds the standing its own court runs, and no act is asked (the setting\'s default)', () => {
  const player = convict();
  const townTalk = talkHost();
  let rolled = 0;
  const flow = createArrestFlow({ townTalk, playerEntity: player, regionIndex: 17, guildRankOf: () => null, rolls: () => (rolled++, 0.5), advanceDays: () => {}, advanceMinutes: () => {} });
  const home = homeOf({}, player);
  setActHome(home, player);
  try {
    flow.startCourtFlow();
    assert.ok(rolled > 0);
    assert.equal(home.asked.length, 0);
  } finally {
    setActHome(null);
  }
});

test('a sentence the home passed while the page was away: the court\'s exit on the page\'s stores, the refill, the grace and its words; a banishment keeps the home\'s term; a record the page cannot read does nothing (mutants: the exit not given)', () => {
  const said = [];
  const p = convict();
  p.regionConditions = { 17: { severePunishmentFlags: 0, banishedUntil: null } };
  p.legalRep = { 17: -10 };
  assert.equal(heldSentenceTold(p, { cr: { o: 'prison', f: 40, d: 3, m: 4560, rg: 17, c: CRIMES.Theft, fr: 0 } }, (l) => said.push(l)), true);
  assert.ok(p.legalRep[17] > -10, 'the sentence credits the charge on the page as the court\'s exit does');
  assert.equal(p.health, 40, 'refilled');
  assert.ok(standingOf(p).graceUntil[17] > 0, 'the grace an answered law gives');
  assert.match(said[0], /40 gold and 3 days/);
  const b = convict();
  b.regionConditions = { 17: { severePunishmentFlags: 0, banishedUntil: null } };
  assert.equal(heldSentenceTold(b, { cr: { o: 'banished', f: 0, d: 0, m: 240, rg: 17, bu: 99_999, c: CRIMES.Murder, fr: 0 } }, (l) => said.push(l)), true);
  assert.equal(b.regionConditions[17].banishedUntil, 99_999, 'the home\'s term');
  assert.match(said[1], /banished/);
  const n = convict();
  assert.equal(heldSentenceTold(n, { cr: { o: 'prison', f: 40, d: 3 } }, (l) => said.push(l)), false, 'no region, no record');
  assert.equal(n.health, 1);
  assert.equal(said.length, 2);
});
