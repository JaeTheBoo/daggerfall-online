// The law outside the court on the page where the server holds the legal standing (systems/lawHeld.js): the watch's
// fine, a temple's penance and pardon and the watch's warning are asked of the home, and the page shows its answer. It
// takes no coin and moves no legal standing of its own; the People's half, its own store, follows the points the home
// mended; its counts and its banishment follow the home's. Driven through the real watch, temple and arrest flow.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createStandingWatch, STANDING_LOOK_MS } from '../../src/scenes/standingHost.js';
import { buildDonationFlow } from '../../src/ui/guildServiceWindows.js';
import { createArrestFlow } from '../../src/scenes/arrestFlow.js';
import { createTownTalk } from '../../src/scenes/townTalk.js';
import { courtHeld } from '../../src/scenes/courtHeld.js';
import { createRegionConditions } from '../../src/systems/region/regionConditions.js';
import { banish, isBanished, standingOf } from '../../src/systems/standing.js';
import { lowerRepForCrime, CRIMES } from '../../src/systems/court.js';
import { FACTION_TYPES, SOCIAL_GROUPS, GUILD_GROUPS } from '../../src/formats/factionFile.js';
import { createFactionRep, getReputation } from '../../src/systems/faction/factionRep.js';
import { holdGroups } from '../../src/net/realm/heldGroups.js';
import { setActHome } from '../../src/systems/realmActs.js';
import { placeChange } from '../../src/net/realm/homeChange.js';

const REGION = 3;
const PEOPLE = 518;
const FIELDS = ['id', 'parent', 'type', 'name', 'rep', 'summon', 'region', 'power', 'flags', 'ruler', 'ally1', 'ally2', 'ally3',
  'enemy1', 'enemy2', 'enemy3', 'face', 'race', 'flat1', 'flat2', 'sgroup', 'ggroup', 'minf', 'maxf', 'vam', 'rank',
  'rulerNameSeed', 'rulerPowerBonus', 'children'];
const fac = (o) => { const b = {}; for (const k of FIELDS) b[k] = k === 'name' ? `f${o.id}` : k === 'children' ? null : 0; return Object.assign(b, o); };
const tree = () => createFactionRep(new Map([
  [201, fac({ id: 201, parent: 0, type: FACTION_TYPES.Province, region: REGION, children: [PEOPLE] })],
  [PEOPLE, fac({ id: PEOPLE, parent: 201, type: FACTION_TYPES.People, sgroup: SOCIAL_GROUPS.Commoners, ggroup: GUILD_GROUPS.GeneralPopulace, region: REGION })],
]));
/** A character charged a Murder in the region: the law -20, the People -10. */
const charged = (gold = 10_000) => {
  const p = { name: 'M', legalRep: {}, goldPieces: gold, items: [], health: 50, regionConditions: createRegionConditions(), factionRep: tree() };
  lowerRepForCrime(p, REGION, CRIMES.Murder);
  return p;
};
const tick = async () => { for (let i = 0; i < 20; i++) await new Promise((r) => setImmediate(r)); };
const free = () => { holdGroups([]); setActHome(null); };

/** A home that answers each act from `answers` (an answer or a function of the act's arguments), its gold placed as
 *  a session places it, and counts what it was asked. */
function hold(entity, answers) {
  const home = {
    lost: false, ca: 0, asked: /** @type {any[]} */ ([]),
    async act(k, a, settle) {
      home.asked.push({ k, a });
      const r = typeof answers[k] === 'function' ? answers[k](a) : answers[k];
      if (r?.own) {
        placeChange(entity, r.own);
        home.ca = r.own.n;
      }
      return settle(r ?? { ok: false, why: 'refused', text: 'The realm refused this change. Try again later.' }, false);
    },
  };
  holdGroups(['law']);
  setActHome(home, entity);
  return home;
}

function watchOf(p) {
  const t = { ms: 0 };
  const shown = [], said = [];
  const watch = createStandingWatch({
    playerEntity: p, townTalk: { showOverlay: (w) => shown.push(w), say: (l) => said.push(l) },
    arrestFlow: { inCourt: () => false, surrenderToChallenge: () => true }, cityGuards: { guardSeesPlayer: () => ({ guard: true }) },
    guardPool: () => [], playerFeet: () => [0, 0, 0], regionIndex: () => REGION, regionName: () => 'Daggerfall',
    ownNow: () => 5000, worldNow: () => 5000, crimeResponse: () => {}, onStreet: () => true, blocked: () => false, clock: () => t.ms,
  });
  return { shown, said, look: () => { t.ms += STANDING_LOOK_MS; return watch.frame(); } };
}
const temple = (p) => buildDonationFlow(p, null, 29, { rows: () => [], onClose: () => {}, regionIndex: REGION, regionName: 'Daggerfall', ownNow: () => 9000, worldNow: () => 9000 });
const words = (win) => (win.top?.rows ?? []).map((r) => r.text).join(' ');

test('the watch\'s fine where the home holds the standing: the home\'s price from the home\'s purse, the People\'s half by its points, the grace; a refusal takes nothing (mutants: the page\'s fine taken; the People\'s half not given)', async (t) => {
  t.after(free);
  const p = charged();
  const home = hold(p, { lawFine: { ok: true, set: { legalRep: { [REGION]: -15 } }, own: { c: -444, n: 1 }, cr: { o: 'fined', f: 444, rg: REGION, x: 5 } } });
  assert.equal(courtHeld(), true);
  const w = watchOf(p);
  assert.equal(w.look(), true, 'a known face, stopped');
  w.shown[0].input('KeyP');
  await tick();
  assert.deepEqual(home.asked.map((q) => q.k), ['lawFine']);
  assert.deepEqual([p.goldPieces, p.legalRep[REGION]], [10_000 - 444, -15], 'the home\'s price and standing, nothing of the page\'s own');
  assert.equal(getReputation(p.factionRep, PEOPLE), -10 + 3, 'the People\'s half of what the law is owed less');
  assert.ok(w.said.includes('You pay the watch 444 gold.'));
  assert.ok(standingOf(p).graceUntil[REGION] > 5000, 'the grace an answered law gives');
  // a refusal: the realm's words, nothing taken
  const q = charged();
  hold(q, {});
  const v = watchOf(q);
  v.look();
  v.shown[0].input('KeyP');
  await tick();
  assert.deepEqual([q.goldPieces, q.legalRep[REGION]], [10_000, -20]);
  assert.ok(v.said.includes('The realm refused this change. Try again later.'));
});

test('a temple\'s penance and pardon where the home holds the standing: asked, the home\'s words and points shown, its counts kept for the next price; a pardon lifts the page\'s banishment (mutants: the page\'s penance done; the count not kept; the banishment not lifted)', async (t) => {
  t.after(free);
  const p = charged();
  const home = hold(p, { penance: { ok: true, set: { legalRep: { [REGION]: -15 } }, own: { c: -200, n: 1 }, cr: { o: 'penance', f: 200, rg: REGION, x: 5, n: 3 } } });
  const win = temple(p);
  assert.match(words(win), /For 200 gold the temple will do penance/);
  win.input('KeyY');
  await tick();
  assert.deepEqual(home.asked.map((q) => q.k), ['penance']);
  assert.match(words(win), /Your penance is accepted \(\+5\)\./);
  assert.deepEqual([p.goldPieces, p.legalRep[REGION], standingOf(p).penance[REGION]], [10_000 - 200, -15, 3]);
  assert.equal(getReputation(p.factionRep, PEOPLE), -10 + 3);
  assert.match(words(temple(p)), /For 800 gold/, 'the next price is the home\'s step');
  // the pardon
  const b = { ...charged(), legalRep: { [REGION]: 0 } };
  banish(b, REGION, 9000);
  hold(b, { pardon: { ok: true, own: { c: -2500, n: 1 }, cr: { o: 'pardoned', f: 2500, rg: REGION, n: 1 } } });
  const pw = temple(b);
  pw.input('KeyY');
  await tick();
  assert.match(words(pw), /You are pardoned\./);
  assert.deepEqual([isBanished(b, REGION, 9000), standingOf(b).pardons[REGION], b.goldPieces], [false, 1, 10_000 - 2500]);
  // refused: still banished, nothing taken
  const c = { ...charged(), legalRep: { [REGION]: 0 } };
  banish(c, REGION, 9000);
  hold(c, {});
  const cw = temple(c);
  cw.input('KeyY');
  await tick();
  assert.match(words(cw), /refused/);
  assert.deepEqual([isBanished(c, REGION, 9000), c.goldPieces], [true, 10_000]);
});

test("a temple's answer that comes after the ask timed out is still the home's: the window shows it, the points and counts land, a pardon lifts the page's banishment (mutants: the late answer not shown)", async (t) => {
  t.after(free);
  /** A home that times out first, then answers `r` late, as a session settles a slow home. */
  const slow = (/** @type {any} */ p, /** @type {string} */ k, /** @type {any} */ r) => {
    const home = { lost: false, ca: 0, asked: /** @type {any[]} */ ([]),
      async act(/** @type {string} */ kind, /** @type {any} */ a, /** @type {any} */ settle) {
        home.asked.push({ k: kind, a });
        setImmediate(() => {
          placeChange(p, r.own);
          home.ca = r.own.n;
          settle(r, true);
        });
        return settle({ ok: false, why: 'timeout', text: 'The realm is slow to answer.' }, false);
      } };
    holdGroups(['law']);
    setActHome(home, p);
    return home;
  };
  const p = charged();
  slow(p, 'penance', { ok: true, set: { legalRep: { [REGION]: -15 } }, own: { c: -200, n: 1 }, cr: { o: 'penance', f: 200, rg: REGION, x: 5, n: 3 } });
  const win = temple(p);
  win.input('KeyY');
  await tick();
  assert.match(words(win), /Your penance is accepted \(\+5\)\./, 'the late answer shown');
  assert.deepEqual([p.goldPieces, p.legalRep[REGION], standingOf(p).penance[REGION]], [10_000 - 200, -15, 3]);
  assert.equal(getReputation(p.factionRep, PEOPLE), -10 + 3);
  const b = { ...charged(), legalRep: { [REGION]: 0 } };
  banish(b, REGION, 9000);
  slow(b, 'pardon', { ok: true, own: { c: -2500, n: 1 }, cr: { o: 'pardoned', f: 2500, rg: REGION, n: 1 } });
  const pw = temple(b);
  pw.input('KeyY');
  await tick();
  assert.match(words(pw), /You are pardoned\./);
  assert.deepEqual([isBanished(b, REGION, 9000), standingOf(b).pardons[REGION], b.goldPieces], [false, 1, 10_000 - 2500]);
});

const talkHost = () => createTownTalk({
  renderer: { uploadTexture: () => ({}) }, canvas: { width: 640, height: 400 },
  fetchBytes: async () => { throw new Error('this pin loads no ARENA2'); },
  playerEntity: { name: 'T', stats: { personality: 50 }, skills: 30, skillUses: [] }, regionIndex: 0,
});
function pocketed() {
  const player = { name: 'P', health: 40, maxHealth: 40, fatigue: 0, maxFatigue: 100, magicka: 0, maxMagicka: 20,
    stats: { endurance: 50, strength: 50, willpower: 50, personality: 50 }, goldPieces: 500, crimeCommitted: CRIMES.Pickpocketing,
    legalRep: { 17: 0 }, items: [], skills: 30, skillUses: [], haveShownSurrenderDialogue: false, arrested: false, regionConditions: createRegionConditions() };
  const townTalk = talkHost();
  const flow = createArrestFlow({ townTalk, playerEntity: player, regionIndex: 17, guildRankOf: () => null, warnsFirst: () => true,
    rolls: () => { throw new Error('the page rolled a court the home holds'); }, advanceDays: () => {}, advanceMinutes: () => {}, say: () => {} });
  return { player, townTalk, flow };
}

test('the watch\'s warning where the home holds the standing: the home says whether it is the first; warned, the crime goes with the home\'s charge; not, the watch\'s box comes at the next blow, never asked twice (mutants: the page\'s own warning given; the warning asked again)', async (t) => {
  t.after(free);
  const X = pocketed();
  const home = hold(X.player, { arrest: (a) => (a.wa === 1 ? { ok: true, set: { legalRep: { 17: -1 } }, cr: { o: 'warned', c: CRIMES.Pickpocketing, rg: 17 } } : null) });
  let blows = 0;
  assert.equal(X.flow.onGuardHit(5, () => blows++), true, 'the blow withheld while the home is asked');
  assert.equal(X.flow.onGuardHit(5, () => blows++), true, 'and while it answers');
  await tick();
  assert.deepEqual(home.asked.map((q) => [q.k, q.a.wa]), [['arrest', 1]]);
  assert.deepEqual([X.player.crimeCommitted, X.player.legalRep[17]], [0, -1], 'let go, on the home\'s charge');
  assert.ok(X.townTalk.overlay.lines.join(' ').includes('This once, you have a warning.'));
  assert.ok(Number.isFinite(standingOf(X.player).warned[17]), 'the page notes it as the home did');
  // the page's clean record is no warning: the home says no, and the box comes
  const Y = pocketed();
  const no = hold(Y.player, { arrest: (a) => (a.wa === 1 ? { ok: false, why: 'refused', text: '' } : null) });
  Y.flow.onGuardHit(5, () => blows++);
  await tick();
  assert.equal(Y.player.crimeCommitted, CRIMES.Pickpocketing, 'not warned: the crime stands');
  Y.flow.onGuardHit(5, () => blows++);
  assert.match(Y.townTalk.overlay.lines.join(' '), /surrender/i, 'the watch\'s box');
  assert.deepEqual(no.asked.map((q) => q.k), ['arrest'], 'asked once');
  assert.equal(blows, 0);
});

test("a warning the home refused in one region is not the refusal of another's: the same crime done there is asked again (mutants: the refusal kept by its crime alone)", async (t) => {
  t.after(free);
  const X = pocketed();
  let at = 17;
  const player = X.player;
  const flow = createArrestFlow({ townTalk: X.townTalk, playerEntity: player, regionIndex: () => at, guildRankOf: () => null, warnsFirst: () => true,
    rolls: () => { throw new Error('the page rolled a court the home holds'); }, advanceDays: () => {}, advanceMinutes: () => {}, say: () => {} });
  const home = hold(player, { arrest: (a) => (a.wa === 1 ? { ok: false, why: 'refused', text: '' } : null) });
  flow.onGuardHit(5, () => {});
  await tick();
  at = 18;
  flow.onGuardHit(5, () => {});
  await tick();
  assert.deepEqual(home.asked.map((q) => [q.k, q.a.wa]), [['arrest', 1], ['arrest', 1]], 'asked again in the other region');
  assert.equal(player.haveShownSurrenderDialogue, false, 'no box yet');
  flow.onGuardHit(5, () => {});
  assert.match(X.townTalk.overlay.lines.join(' '), /surrender/i, "the box, once the home refused this region's too");
});

test('a banishment the home\'s court passed runs to the home\'s end on the page, so the watch and the priest read the home\'s term (mutants: the page\'s own term kept)', async (t) => {
  t.after(free);
  const X = pocketed();
  Object.assign(X.player, { crimeCommitted: CRIMES.Murder, haveShownSurrenderDialogue: true, health: 1 });
  hold(X.player, {
    arrest: { ok: true, set: { legalRep: { 17: -20 } }, cr: { c: CRIMES.Murder, y: 0, f: 0, d: 0 } },
    plea: { ok: true, cr: { o: 'banished', f: 0, d: 0, m: 240, rg: 17, bu: 2_000_000 } },
  });
  X.flow.startCourtFlow(true);
  await tick();
  X.townTalk.keydown({ code: 'KeyG', key: 'g', preventDefault() {} });
  await tick();
  assert.equal(X.player.regionConditions[17].banishedUntil, 2_000_000);
  assert.equal(isBanished(X.player, 17, 1_999_999), true);
});
