// The nr group's talk and HUD rules (crates/dfo-sysb/src/nr): the NPC session's factions, greetings and questor pool,
// the notebook, the notice door, the curse's quests and the nearby scan.
import { NPCSession, portraitIndexFromStaticNPCBillboard } from '../../../src/systems/npcSession.js';
import { srand } from '../../../src/formats/dfRandom.js';
import { PlayerNotebook, breakableNote, wrapLinesIntoNote, headerData, renderHeader } from '../../../src/systems/notebook.js';
import * as notify from '../../../src/systems/notify.js';
import * as racial from '../../../src/systems/racialQuests.js';
import * as near from '../../../src/systems/nearbyObjects.js';
import { sysbCases } from './cases.mjs';

const c = sysbCases();
const clone = (v) => JSON.parse(JSON.stringify(v ?? null));
const mulberry32 = (a) => () => {
  a = (a + 0x6d2b79f5) | 0;
  let t = Math.imul(a ^ (a >>> 15), 1 | a);
  t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
};

// ── the NPC session ──
// a small faction table: two provinces past the Bay and on it, groups, guilds that ally and feud
const F = (id, parent, type, o = {}) => ({ id, parent, type, rep: 0, sgroup: 0, ggroup: 0, name: `F${id}`,
  ally1: 0, ally2: 0, ally3: 0, enemy1: 0, enemy2: 0, enemy3: 0, ...o });
const table = [
  F(1, 0, 7, { name: 'Daggerfall' }), F(2, 1, 14, { name: 'Court', sgroup: 3, rep: 40 }), F(3, 1, 15, { name: 'People', sgroup: 0, rep: 3 }),
  F(60, 0, 7, { name: 'Morrowind' }), F(61, 60, 15, { name: 'Dunmer', sgroup: 1, rep: 12 }),
  F(10, 0, 2, { name: 'Mages', sgroup: 7, ally1: 20, enemy1: 30 }), F(11, 10, 3, { name: 'Mages Sub', rep: 35, sgroup: 1, enemy2: 40 }),
  F(20, 0, 2, { name: 'Temple', type: 9, ally1: 10, enemy1: 40, rep: 8, sgroup: 2 }), F(30, 0, 2, { name: 'Thieves', sgroup: 4, ally1: 40, enemy1: 10, rep: -30 }),
  F(40, 0, 2, { name: 'Dark', sgroup: 6, ally2: 30, enemy3: 20 }), F(41, 40, 4, { name: 'Lone', face: 75, flat1: 900, flat2: 1000 }),
  F(42, 0, 4, { name: 'Lone2', face: 12 }), F(50, 99, 3, { name: 'Orphan', sgroup: 1, rep: 31 }),
  F(242, 0, 12, { name: 'RandomNoble' }), F(70, 10, 2, { name: 'Kin', ally1: 20, enemy2: 30, ally3: 10, sgroup: 0, rep: 20 }),
];
const fac = (id) => table.find((f) => f.id === id) ?? null;
const deps = (o = {}) => ({
  factionData: fac, factionName: (id) => fac(id)?.name ?? '', courtOfCurrentRegion: () => o.court ?? 2,
  peopleOfCurrentRegion: () => o.people ?? 3, guildMemberships: () => (o.guilds ?? []).map((factionId) => ({ factionId })),
  sgroupReputation: (g) => (o.sgRep ?? 0) + g, isLastNPCClickedAnActiveQuestor: () => !!o.activeQuestor,
  isPlayerInsideCastle: () => !!o.castle, currentLocationIndex: () => o.loc ?? 5, nameBankOfCurrentRegion: () => o.bank ?? 2,
  rolls: o.rolls, reactionToPlayer: (f) => (o.reaction ?? 0) + (f?.rep ?? 0), expandRandomTextRecord: (r) => `rec:${r}`,
  randomTokens: (r) => r, suppressTalk: () => o.suppress ?? null, buildingType: () => o.building ?? null,
});
for (const [fid, bt] of [[0, 'Palace'], [0, 16], [0, 'Tavern'], [0, null], [242, null], [852, 'Palace'], [853, 3], [11, 'Palace'], [99, null]])
  for (const o of [{}, { court: 61, people: 60 }]) {
    const s = new NPCSession(deps(o));
    c.add('staticFaction', [fid, bt, o], s.getStaticNPCFactionData(fid, bt)?.id ?? null);
  }
for (const id of [0, 2, 3, 11, 41, 50, 61, 70, 99]) c.add('parentGroup', [id], new NPCSession(deps()).getParentGroupFaction(fac(id)).id);
const guildSets = [[], [10], [11], [20], [30], [40], [10, 20, 30], [30, 40], [70], [99], [41], [20, 70, 11]];
for (const guilds of guildSets) for (const npc of [0, 10, 11, 20, 30, 40, 41, 50, 61, 70]) {
  const s = new NPCSession(deps({ guilds }));
  const r = s.getGreetingIndex(7, fac(npc));
  const n = s.npcData;
  c.add('greetingIndex', [guilds, npc], [r.greetingIndex, r.reputation, n.npcFactionName, n.pcFactionName, n.allyFactionName, n.enemyFactionName]);
}
for (const guilds of [[], [10], [30], [20, 70]]) for (const npc of [null, 2, 3, 11, 20, 30, 41, 50, 61, 70]) for (const sgRep of [0, -40])
  for (const reaction of [-25, 0, 15, 35]) for (const seed of [1, 99, 12345]) {
    const s = new NPCSession(deps({ guilds, sgRep }));
    s.npcData.factionData = fac(npc);
    s.reactionToPlayer = reaction;
    srand(seed);
    c.add('greetingRecord', [guilds, npc, sgRep, reaction, seed], [s.getNPCGreetingRecord(), s.alreadyRejectedOnce]);
  }
// a talk: the doors before the window, a mobile and a static NPC clicked twice
const talks = [
  { o: { reaction: 0 }, steps: [['mobile', 'm1', 'Ann', 'breton'], ['mobile', 'm1', 'Ann', 'breton'], ['mobile', 'm2', 'Bo', 'nord']] },
  { o: { reaction: -30 }, steps: [['mobile', 'm1', 'Ann', 'breton'], ['static', 's1', 'Cy', { factionID: 11, nameSeed: 5, race: 'dunmer' }, false, true, false]] },
  { o: { suppress: 'You are wanted.' }, steps: [['static', 's1', 'Cy', { factionID: 11, nameSeed: 5 }, false, true, false]] },
  { o: { guilds: [30], reaction: 10, building: 'Palace' }, steps: [['static', 's1', 'Cy', { factionID: 0, nameSeed: 5 }, false, false, true],
    ['static', 's1', 'Cy', { factionID: 0, nameSeed: 5 }, false, true, true], ['static', 's2', 'Di', { factionID: 70, nameSeed: 6 }, true, true, false]] },
  { o: { castle: true, reaction: 10 }, steps: [['static', 's3', 'Ed', { factionID: 41, nameSeed: 8 }, false, true, false],
    ['static', 's3', 'Ed', { factionID: 41, nameSeed: 8 }, false, true, false], ['static', 's4', 'Fy', { factionID: 41, nameSeed: 9 }, true, true, false]] },
];
for (const t of talks) for (const seed of [3, 4, 777]) {
  const o = { ...t.o, rolls: mulberry32(seed) };
  const s = new NPCSession(deps(o));
  const objs = {};
  const out = [];
  srand(seed);
  for (const st of t.steps) {
    const target = (objs[st[1]] ??= st[0] === 'mobile' ? { nameNPC: st[2], race: st[3] } : { displayName: st[2], data: st[3], isChildNPC: st[4] });
    const r = st[0] === 'mobile' ? s.talkToMobileNPC(target) : s.talkToStaticNPC(target, { menu: st[5], isSpyMaster: st[6] });
    out.push({ r: clone(r), type: s.currentNPCType, react: s.reactionToPlayer, same: s.sameTalkTargetAsBefore, rejected: s.alreadyRejectedOnce,
      sg: s.npcData.socialGroup, gg: s.npcData.guildGroup, guild: s.npcData.allowGuildResponse, spy: s.npcData.isSpyMaster, fid: s.npcData.factionData?.id ?? null });
  }
  c.add('talk', [t.o, t.steps, seed], out);
}
// the questor pool: built, a draw, a questor spent, saved and restored
const people = (seed0, n, fids, child = []) => Array.from({ length: n }, (_, i) => ({ nameSeed: seed0 + i, factionID: fids[i % fids.length], gender: i % 2, isChild: child.includes(i) }));
const towns = [
  [{ buildingType: 16, buildingKey: 7, buildingName: 'Castle Sentinel', isNamedBuilding: true, npcs: people(100, 6, [0, 242, 11]) },
    { buildingType: 'Tavern', buildingKey: 9, buildingName: 'The Rat', isNamedBuilding: true, npcs: people(200, 8, [0, 3, 61, 40], [2]) },
    { buildingType: 3, buildingKey: 11, buildingName: 'House', isNamedBuilding: false, npcs: people(300, 5, [0]) }],
  [{ buildingType: 'Palace', buildingKey: 1, buildingName: 'Vivec Palace', isNamedBuilding: true, npcs: people(400, 12, [0, 2, 50, 70]) }],
  [],
];
for (const [ti, town] of towns.entries()) for (const seed of [1, 2, 3, 4]) for (const o of [{}, { court: 61, people: 60, bank: 7 }]) {
  const r = mulberry32(seed);
  const s = new NPCSession(deps({ ...o, rolls: r, loc: 3000 + ti }));
  const built = s.buildQuestorPool(town);
  const again = s.buildQuestorPool(town);
  const save1 = clone(s.getSaveData());
  const sel1 = s.selectedNpcWorkKey;
  s.setRandomQuestor();
  const sel2 = s.selectedNpcWorkKey;
  s.removeNpcQuestor(sel2);
  const sel3 = s.selectedNpcWorkKey;
  const offering = [100, 101, 203, 400, 402, sel1].map((k) => s.isNpcOfferingQuest(k));
  c.add('questorPool', [ti, seed, o], { built, again, save1, sel1, sel2, sel3, offering, gender: s.getQuestorGender(), place: s.getQuestorLocation(), work: s.workAvailable });
}
{
  const s = new NPCSession(deps({ castle: true, rolls: mulberry32(9) }));
  const log = [];
  for (const k of [1, 2, 1, 3, 4, 5, 6, 2]) log.push(s.isCastleNpcOfferingQuest(k));
  s.onEnterDungeonInterior();
  log.push(s.isCastleNpcOfferingQuest(1));
  const s2 = new NPCSession(deps({ castle: true, activeQuestor: true, rolls: mulberry32(9) }));
  log.push(s2.isCastleNpcOfferingQuest(1), clone(s2.getSaveData()));
  c.add('castleOffers', [9], { log, save: clone(s.getSaveData()) });
}
for (const data of [{}, { npcsWithWork: [[5, { npc: { nameSeed: 5 }, socialGroup: 1, buildingName: 'A' }], [8, { npc: { nameSeed: 8 }, socialGroup: 0, buildingName: 'B' }]] },
  { castleNPCsSpokenTo: [[3, true], [4, true]] }, { npcsWithWork: [] }]) {
  const s = new NPCSession(deps({ rolls: mulberry32(2) }));
  s.buildQuestorPool(towns[0]);
  const sel = s.selectedNpcWorkKey;
  s.restoreSaveData(clone(data));
  c.add('restoreSave', [data], { sel, after: s.selectedNpcWorkKey, save: clone(s.getSaveData()) });
}
for (const fid of [null, 41, 42, 2, 61]) for (const gender of [0, 1]) for (const bb of [[0, 0], [175, 3], [334, 9]]) {
  const lookup = (a, r) => (a === 7 && r === 4 ? 21 : a === 334 ? r * 2 : a === 1000 >> 7 && r === (1000 & 0x7f) ? 33 : -1);
  c.add('portrait', [fid, gender, bb], portraitIndexFromStaticNPCBillboard({ gender, billboardArchiveIndex: bb[0], billboardRecordIndex: bb[1] },
    { factionData: fac(fid), flatFaceIndex: lookup }));
}

// ── the notebook ──
const long = 'The quick brown fox jumps over the lazy dog near the river bank at dawn while the bells ring out';
for (const s of ['', 'short', 'x'.repeat(70), 'x'.repeat(71), `${'y'.repeat(150)} end`, `a  ${'z'.repeat(80)}   b`, `${'é'.repeat(75)}`, `${'😀'.repeat(40)}`, long, '   ', null])
  c.add('breakableNote', [s], breakableNote(s));
for (const s of [long, 'x'.repeat(70), 'x'.repeat(71), `${'w'.repeat(70)} tail`, `${'q '.repeat(60)}`, '', `${'😀'.repeat(36)} x`]) {
  const note = [];
  let threw = false;
  try { wrapLinesIntoNote(note, s, 'question'); } catch { threw = true; }
  c.add('wrapLinesIntoNote', [s], threw ? 'throw' : note.map((t) => [t.formatting, t.text]));
}
for (const h of [null, 5, { kind: 'note', at: 5, place: {} }, { kind: 'note', at: 5 }, { kind: 'quest', at: NaN }, { kind: 'quest', at: 1 }, { kind: 'x', at: 1 }])
  c.add('headerData', [h], headerData(h));
const ndeps = { dateTimeString: () => 'Morndas, 4 Morning Star', cityName: () => 'Sentinel', nowMinutes: () => 5000,
  place: () => ({ mapId: 77, name: 'Sentinel' }), midDateTimeString: () => '4 Morning Star' };
const tok = (f, t) => ({ formatting: f, text: t });
const msgs = (n, q) => Array.from({ length: n }, (_, i) => ({ parentQuest: q, getTextTokens: () => [tok('text', ` line ${i}`), tok('nothing', '')] }));
const books = [
  [['addNote', 'First note.'], ['addNote', long, 0], ['addNote', ''], ['addNote', 'x'.repeat(75)], ['moveNote', 0, 2], ['removeNote', 0]],
  [['addNoteTokens', [tok('question', 'Where is the inn?'), tok('answer', ''), tok('answer', long)]], ['addNoteTokens', []],
    ['addNoteTokens', Array.from({ length: 30 }, (_, i) => tok('answer', `answer ${i}`))]],
  [['hide', '7'], ['hide', 7], ['hide', 'q9'], ['unhide', 'nope'], ['prune', ['7', 'other']], ['hide', 'q1'],
    ['finished', { uid: 'q1', displayName: 'The Rat', questName: 'A0C00Y00', questSuccess: true }, 2], ['outcome', '  won  '],
    ['finished', { uid: 'x', displayName: '', ownDisplayName: 'Own', questName: 'B', questSuccess: false }, 25], ['outcome', 'lost'],
    ['finished', { displayName: 'Q3', ownDisplayName: '', questSuccess: 0 }, 1], ['outcome', '   '], ['finishedTokens', [tok('text', 'raw')]],
    ['finishedTokens', []], ['moveFinished', 0, 3], ['removeFinished', 1]],
  [['message', 'one'], ...Array.from({ length: 53 }, (_, i) => ['message', `m${i}`]), ['message', ''], ['clear'], ['addNote', 'after'], ['clearFinished']],
  [['restore', { notebookEntries: [['D:Old header', 'text line', '', 'Q:ask', 'A:ans']], finishedQuestEntries: [['D:Done', 'x'], ['plain']],
    noteHeaders: [{ kind: 'note', at: 1440 * 400 + 600, place: { mapId: 77, name: 'Sentinel' } }],
    finishedQuestHeaders: [{ kind: 'quest', quest: null, name: 'Named', success: true, at: 1440 * 9 }, { kind: 'quest', at: 2 }],
    finishedQuestOutcomes: [' kept ', 'dropped'], hiddenQuestIds: ['a', 3, 'a', null, NaN, {}] }]],
  [['restore', { notebookEntries: [['D:H']], noteHeaders: 'no', finishedQuestOutcomes: [7] }], ['finished', { uid: null, displayName: 'Z' }, 0]],
];
for (const [bi, ops] of books.entries()) for (const withDeps of [true, false]) {
  const nb = new PlayerNotebook(withDeps ? ndeps : {});
  const rendered = [];
  const out = [];
  for (const op of ops) {
    let got = null;
    switch (op[0]) {
      case 'addNote': try { nb.addNote(op[1], op[2]); } catch { got = 'throw'; } break;
      case 'addNoteTokens': try { nb.addNoteTokens(op[1]); } catch { got = 'throw'; } break;
      case 'moveNote': nb.moveNote(op[1], op[2]); break;
      case 'removeNote': nb.removeNote(op[1]); break;
      case 'hide': got = nb.hideQuest(op[1]); break;
      case 'unhide': got = nb.unhideQuest(op[1]); break;
      case 'prune': got = nb.pruneHiddenQuests(op[1]); break;
      case 'finished': nb.addFinishedQuest(msgs(op[2], op[1])); break;
      case 'outcome': got = nb.fileFinishedOutcome(op[1]); break;
      case 'finishedTokens': nb.addFinishedQuestTokens(op[1]); break;
      case 'moveFinished': nb.moveFinishedQuest(op[1], op[2]); break;
      case 'removeFinished': nb.removeFinishedQuest(op[1]); break;
      case 'message': nb.addMessage(op[1]); break;
      case 'clear': nb.clear(); break;
      case 'clearFinished': nb.clearFinishedQuests(); break;
      case 'restore':
        for (const h of [...(Array.isArray(op[1].noteHeaders) ? op[1].noteHeaders : []), ...(op[1].finishedQuestHeaders ?? [])])
          if (headerData(h)) rendered.push([h, renderHeader(h)]);
        nb.restoreSaveData(clone(op[1]));
        break;
    }
    out.push({ got, save: clone(nb.getSaveData()), notes: clone(nb.getNotes()), finished: clone(nb.getFinishedQuests()),
      messages: nb.getMessages().map((m) => m[1].text), hidden: nb.getHiddenQuests() });
  }
  c.add('notebook', [bi, withDeps, ops, rendered], out);
}

// ── the notice door: presenters asked by priority, then the latest ──
const scripts = [
  [['hudShown', 'boot line'], ['hud', 'lost line'], ['reg', { id: 'a', priority: 0, hud: true }], ['hud', 'two'], ['prio'],
    ['reg', { id: 'b', priority: 5, hud: false, mount: true, holds: false }], ['hud', 'three'], ['mount', 'w1'], ['held', 'w1'],
    ['reg', { id: 'c', priority: 5, mount: false, holds: true }], ['mount', 'w2'], ['held', 'w2'], ['prio'], ['unreg', 'b'], ['mount', 'w3'],
    ['box', ['row one', { text: 'row two' }, { cells: [{ text: 'a' }, { text: 'b' }, null] }, null]], ['set', 'c', 'active', false], ['prio'], ['held', 'w4']],
  [['reg', { id: 'a', priority: 1, hud: false }], ['hudShown', 'w1'], ['hudShown', 'w2'], ['hud', 'x'], ['set', 'a', 'hud', true],
    ['hud', 'y'], ['reg', { id: 'b', priority: 2 }], ['held', 'z'], ['box', 'line one\nline two'], ['box', []], ['box', null]],
  [['reg', { id: 'a', priority: -1, hud: false }], ['hudShown', 'q1'], ['reg', { id: 'b', priority: -2, hud: true }], ['hudShown', 'q2'], ['prio']],
];
for (const s of scripts) {
  notify._resetNotifyForTests();
  const ps = {};
  const unreg = {};
  const log = [];
  for (const st of s) {
    const before = log.length;
    let got = null;
    switch (st[0]) {
      case 'reg': {
        const spec = { ...st[1] };
        ps[spec.id] = spec;
        const p = { priority: spec.priority, active: () => spec.active !== false };
        if ('hud' in spec) p.hudText = (t) => { log.push([spec.id, 'hud', t]); return spec.hud; };
        if ('mount' in spec) p.mount = (w) => { log.push([spec.id, 'mount', typeof w === 'string' ? w : 'box']); return spec.mount; };
        if ('holds' in spec) p.holds = (w) => spec.holds && typeof w === 'string';
        unreg[spec.id] = notify.registerPresenter(p);
        break;
      }
      case 'unreg': unreg[st[1]](); break;
      case 'set': ps[st[1]][st[2]] = st[3]; break;
      case 'hud': got = notify.hudText(st[1]); break;
      case 'hudShown': notify.hudTextWhenShown(st[1]); break;
      case 'mount': got = notify.mountWindow(st[1]); break;
      case 'held': got = notify.windowHeld(st[1]); break;
      case 'prio': got = notify.notifyPresenters(); break;
      case 'box': got = notify.messageBox(st[1]).mounted; break;
    }
    st.push({ got, said: log.slice(before) });
  }
  c.add('notify', [s.map((st) => st.slice(0, -1))], s.map((st) => st[st.length - 1]));
}
for (const t of ['a', 'a\nb', '', 5, null, [], ['x', { text: 'y' }]]) c.add('toRows', [t], notify.toRows(t));

// ── the curse's quests ──
const overrides = [null, { racial: 'lycanthropy' }, { racial: 'lycanthropy', ended: true }, { racial: 'vampirism' },
  { racial: 'vampirism', hasStartedInitialVampireQuest: true, clan: 150 }, { racial: 'vampirism', hasStartedInitialVampireQuest: true }, { racial: 'other' }];
for (const o of overrides) for (const cure of [true, false]) for (const found of [0, 1]) for (const clan of ['P0B00L01', null, 'noname'])
  for (const seed of [1, 2, 3, 4, 5, 6, 8, 13]) {
    const started = [];
    racial.setRacialQuestHost({
      findQuests: () => Array(found).fill({}), startQuest: (n) => started.push(n),
      getVampireClanQuest: (f, lv) => (clan === null ? null : clan === 'noname' ? { f, lv } : { questName: clan, f, lv }),
      startQuestObject: (q) => started.push(['clan', q.f, q.lv]),
    });
    const entity = { level: 7, racialOverride: o ? { ...o } : null };
    const r = mulberry32(seed);
    const got = racial.startRacialOverrideQuest(entity, cure, { rolls: r });
    c.add('racialQuest', [o, cure, found, clan, seed], { got, started, initial: !!entity.racialOverride?.hasStartedInitialVampireQuest, next: r() });
  }
{
  racial.setRacialQuestHost(null);
  c.add('racialQuestNoHost', [], racial.startRacialOverrideQuest({ racialOverride: { racial: 'vampirism' } }, false, { rolls: () => 0 }));
}
for (const live of [null, [], ['$CUREWER'], ['P0A01L00'], ['$CUREVAM', 'X'], ['A0C00Y00', 'P0B00L02'], [5]]) for (const cure of [true, false]) {
  racial.setRacialQuestHost(live === null ? {} : { activeQuestNames: () => live });
  c.add('racialArmIdle', [live, cure], racial.racialArmIdle(cure));
}
racial.setRacialQuestHost(null);

// ── the nearby scan ──
for (const t of [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 13, -1]) for (const [mr, mo, ir, ins] of [[false, false, false, false], [true, false, false, false], [true, true, true, false], [true, true, true, true], [false, true, false, true]])
  c.add('isPlayerInTown', [t, mr, mo, ir, ins], near.isPlayerInTown(t, { mustBeInLocationRect: mr, mustBeOutside: mo, inLocationRect: ir, inside: ins }));
for (const m of [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43,
  128, 129, 135, 143, 145, 146, 147, 255, -1, 1.5])
  c.add('enemyGroupOf', [m], near.enemyGroupOf(m));
const ents = [
  { pos: [1, 0, 1], mobileType: 0, effectCount: 0 }, { pos: [3, 1, 4], mobileType: 128, effectCount: 2 }, { pos: [10, 0, 10], mobileType: 15 },
  { pos: [0, 0, 13.99], mobileType: 7, civilian: true }, { pos: [0, 0, 14], mobileType: 22, active: false }, { pos: [-5, 2, 0], mobileType: 17, effectCount: 1 },
  { mobileType: 3 }, null,
];
const loot = [{ pos: [2, 0, 2], itemCount: 3 }, { pos: [1, 1, 1], itemCount: 0 }, { pos: [0, 0, 20], itemCount: 1 }, { pos: [4, 0, -4], itemCount: 2, active: false }];
for (const player of [[0, 0, 0], [3000.5, 12, -7000.25], [1, 0, 1]]) {
  const list = near.updateNearbyObjects(player, { entities: ents, loot });
  const shown = list.map((o) => ({ pos: o.pos, distance: o.distance, flags: o.flags, active: o.active }));
  c.add('updateNearby', [player, ents, loot], shown);
  for (const fl of [0, 1, 2, 4, 8, 16, 32, 64, 5, 33, 1 | 64])
    for (const [range, active] of [[14, true], [100, true], [1e9, false], [0, true]])
      c.add('getNearby', [player, fl, range, active], near.getNearbyObjects(list, fl, range, active)?.map((o) => list.indexOf(o)) ?? null);
  const effects = [[], [{ kind: 'detectEnemy' }], [{ kind: 'detectEnemy' }, { kind: 'detectMagic' }, { kind: 'detectTreasure', ended: true }],
    [{ kind: 'heal' }, { kind: 'detectTreasure' }], [{ kind: 'detectEnemy', ended: true }]];
  for (const e of effects) {
    c.add('detectedMarkers', [player, e], near.detectedMarkers({ activeEffects: e }, list));
    c.add('hasLiveDetector', [e], near.hasLiveDetector({ activeEffects: e }));
  }
}
{
  let n = 0;
  const scan = near.createNearbyScan(() => [{ n: ++n }]);
  const log = [];
  for (const dt of [0.1, 0.2, 0.03, 0.01, 1, 0.33, 0.0001, 'reset', 0.5]) {
    if (dt === 'reset') scan.reset();
    else scan.tick(dt);
    log.push(scan.list.length ? scan.list[0].n : 0);
  }
  c.add('nearbyScan', [], log);
}

c.write('nr_talk.json');
