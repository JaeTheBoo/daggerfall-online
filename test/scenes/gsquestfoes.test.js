// A quest's foes in a dungeon the game server runs. The server runs the layout's foes and the rest encounters; a
// quest's foe is its owner's, as in a room a client hosts. The owner's client stands it past the layout, steps it,
// lands its own blows on it and rolls its blows at the owner, and the room's own lane carries it to the owner's party,
// who stand it as a puppet and strike it through the owner. Its kill and injury credit the owner's quest. Mounted, not
// matched: the doors are sliced out of the context's source and run with the authority off and the server's stream on.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import * as acorn from 'acorn';
import { GS_FOE_OWNER } from '../../src/net/gsWire.js';
import { grantKindOf } from '../../src/net/grantLaw.js';
import { validFoeRecord, FOE_HEALTH_MAX, FOE_LEVEL_MAX, CELL_FRAME_RECORDS_MAX, CELL_LOOSE_PUPPETS, FOES_FRAME_MAX } from '../../src/net/wire.js';
import { validQuestTags, questMarkerYields, QUEST_PUPPETS_MAX, validLooseSeqs, companionNames } from '../../src/scenes/exteriorFoes.js';
import { summonedWord, summonedRecord, markSummoned } from '../../src/systems/foeLootCap.js';
import { foeSeed, applyWireLook } from '../../src/characters/foeBodies.js';
import { strikeTraits, traitWire, traitWireKey, readTraitWire, traitsAuthority, traitsFrame } from '../../src/scenes/foeTraitsHost.js';
import { bossClockS } from '../../src/systems/bossTraits.js';
import { partyOnlyQuestShare, mintQuestFoeWave, bindQuestFoeHost, questPrivateTag } from '../../src/scenes/quest/questFoeHost.js';
import { isClassEnemyId, enemyEntityType } from '../../src/characters/enemy/enemyBasics.js';
import { createGsFoesHost } from '../../src/scenes/gsFoesHost.js';
import { EnemyAI } from '../../src/characters/enemy/enemyMotor.js';
import { sensesContext } from '../../src/scenes/shared.js';
import { SKILLS } from '../../src/systems/skills.js';
import { setPracticeHome, setPracticeServed } from '../../src/systems/practiceDoor.js';
import { GENDERS } from '../../src/characters/nameHelper.js';

const D = readFileSync(new URL('../../src/scenes/dungeonContext.js', import.meta.url), 'utf8');
const AST = acorn.parse(D, { ecmaVersion: 'latest', sourceType: 'module' });

/** The first node `pred` takes, and the nodes it stands in. */
function findWithPath(pred) {
  let hit = null;
  (function walk(n, path) {
    if (!n || typeof n.type !== 'string' || hit) return;
    if (pred(n)) {
      hit = { node: n, path };
      return;
    }
    for (const k of Object.keys(n)) {
      const v = n[k];
      if (Array.isArray(v)) v.forEach((c) => walk(c, [...path, n]));
      else if (v && typeof v.type === 'string') walk(v, [...path, n]);
    }
  })(AST, []);
  return hit;
}
const find = (pred) => findWithPath(pred)?.node ?? null;
const fnSrc = (name) => {
  const node = find((x) => x.type === 'FunctionDeclaration' && x.id?.name === name);
  assert.ok(node, `src has function ${name}`);
  return D.slice(node.start, node.end);
};
const declSrc = (name) => {
  const node = find((x) => x.type === 'VariableDeclaration' && x.declarations.some((d) => d.id?.name === name));
  assert.ok(node, `src declares ${name}`);
  return D.slice(node.start, node.end);
};
const scoped = (state) =>
  new Proxy(state, {
    has: (t, k) => k !== '__s',
    get: (t, k) => (k === Symbol.unscopables ? undefined : k in t ? t[k] : globalThis[k]),
    set: (t, k, v) => {
      t[k] = v;
      return true;
    },
  });
const mount = (body, state) => new Function('__s', `with (__s) { ${body} }`)(scoped(state));
const tick = () => new Promise((resolve) => setTimeout(resolve, 0));

const QUEST = 'M0B00Y16';
const PARTY = new Set(['aaa-0001', 'mmm-0002']);
/** A dungeon foe as the pool holds it, as far as these doors read it. */
const foe = (over = {}) => ({
  mobileType: 5,
  gender: 'male',
  dead: false,
  corpse: false,
  batch: { b: 1 },
  ai: { feet: [0, 0, 0], yaw: 0, moving: false, target: null, height: 1.8, isHostile: true, resumeLive() {} },
  entity: { health: 30, maxHealth: 30, items: [], level: 4 },
  ...over,
});

/** The quest's Foe resource, as the machine holds it. */
const foeResource = () => ({
  isFoe: true,
  isHidden: false,
  isRestrained: false,
  injuredTrigger: false,
  kills: 0,
  spellQueue: null,
  itemQueueCount: 0,
  parentQuest: { uid: 42 },
  symbol: { name: '_vampire_' },
  gender: GENDERS.Male,
  foeType: 5,
  spawnCount: 1,
  setInjured() {
    this.injuredTrigger = true;
  },
  incrementKills() {
    this.kills++;
  },
});

/**
 * One player's dungeon while the game server runs its foes: the authority off, the server's stream the foes', and
 * the layout's run the server's puppets. The quest's doors and the own lane's over stubs.
 */
function gsSide(self, { layout = [foe()], machine = null, partied = true } = {}) {
  const foes = [...layout];
  const built = [], landed = [], credit = { hurt: [], died: [] };
  const share = {
    tagOf: (f) => (partied && f.questBehaviour?.targetSymbol?.name ? { q: QUEST, s: f.questBehaviour.targetSymbol.name } : questPrivateTag(machine, f)),
    accepts: (from) => PARTY.has(self) && PARTY.has(from),
    partyPeer: (id) => PARTY.has(self) && PARTY.has(id),
    peerMayHit: (peerId) => PARTY.has(peerId),
    onPuppetHurt: (tag) => credit.hurt.push(tag.s),
    onPuppetDied: (tag) => credit.died.push(tag.s),
    behaviourFor: (tag) => ({ questUID: 7, targetSymbol: { name: tag.s } }),
    adoptsOrphan: () => false,
  };
  const questPoolOps = { removeFoe: (f) => (f.dead = true), zeroFoeHealth: (f) => ((f.entity.health = 0), (f.dead = true)), spellsByIndex: () => new Map(), foeSinks: () => ({}), rolls: Math.random };
  const state = {
    foeSeed,
    applyWireLook,
    strikeTraits, traitWire, traitWireKey, readTraitWire, traitsAuthority, traitsFrame, bossClockS,
    partyOnlyQuestShare,
    opts: { selfId: () => self, questShare: () => share },
    _layoutFoes: layout.length,
    foes,
    _authority: false,
    _foesFrom: GS_FOE_OWNER,
    _encId: undefined,
    _ctxDead: false,
    _locationKey: 'dungeon:7',
    _ownSeq: 0, _ownFrameSeq: 0, _ownGen: 0,
    _ownPups: new Map(), _ownPending: new Map(), _ownOwners: new Map(), _ownPendLoose: new Set(), _ownAdopted: new Map(), _ownKept: new Map(),
    FOE_HEALTH_MAX, FOE_LEVEL_MAX, CELL_FRAME_RECORDS_MAX, QUEST_PUPPETS_MAX, CELL_LOOSE_PUPPETS, LOOSE_PUPPETS_MAX: 24, HIT_DMG_MAX: 10000, FOES_FRAME_MAX,
    isClassEnemyId, enemyEntityType, validFoeRecord, validQuestTags, validLooseSeqs, companionNames, questMarkerYields, summonedWord, summonedRecord, markSummoned,
    GENDER_BIT: ['male', 'female'],
    _sharedFoe: () => false, fightN: () => 1, canStandFoe: () => true,
    applyFoeRecord: (f, r) => {
      if (r.f) f.ai.feet = [...r.f];
      if (Number.isFinite(r.h)) f.entity.health = r.h;
      if (r.d === 1) f.dead = true;
      f._pup = { feet: [...(r.f ?? f.ai.feet)], yaw: r.y ?? 0 };
    },
    buildFoeAt: async (e) => {
      const f = foe({ mobileType: e.mobileType, gender: e.gender, src: e, ai: { feet: [e.x, e.y, e.z], yaw: 0, isHostile: true, resumeLive() {} } });
      built.push(f);
      foes.push(f);
      return f;
    },
    grants: () => null,
    grantKindOf,
    bindQuestFoeHost,
    questPoolOps,
    renderer: { destroyBillboardBatch: () => {} },
    freeCorpse: (f) => (f.corpse = false),
    dropCandidate: () => {},
    landPeerBlow: (f, id, data, dmg) => {
      landed.push([f, id, dmg]);
      return true;
    },
    console: { info() {}, warn() {}, error: (...a) => assert.fail(a.join(' ')) },
  };
  const api = mount(
    `
    const q2 = (v) => Math.round(v * 100) / 100;
    const q3 = (v) => Math.round(v * 1000) / 1000;
    ${['isRoomFoe', 'isPuppetFoe', 'ownPupKey', 'ownShare', 'ownQuestTag', 'ownLoose', 'ownRides', 'questTouched', 'ownHeirIsMe', 'ownHeirElse', 'FOES_FRAME_SLACK', 'FOE_MAX_PER_FRAME', '_maxLeft', 'foeMaxOf', 'ownPeerMayHit'].map(declSrc).join('\n')}
    ${['fitMaxima', 'roomRecord', 'ownFrame', 'applyOwnFrame', 'ownPuppetsOf', 'standOwnPuppet', 'keepOwnRecord', 'applyOwnRecord', 'dropOwnPuppet', 'clearOwnPuppets', 'pruneOwnOwners', 'adoptOwn', 'standDownMarkerCopies', 'applyOwnHit', 'spawnLooseFoe', 'spawnQuestFoe', '_runsFoe'].map(fnSrc).join('\n')}
    return { ownFrame, applyOwnFrame, applyOwnHit, spawnQuestFoe, _runsFoe, isPuppetFoe, isRoomFoe };
  `,
    state,
  );
  return { ...api, state, foes, built, landed, credit };
}

/** A quest whose Foe the machine holds, and one wave of it minted. */
function questWave() {
  const resource = foeResource();
  const quest = { uid: 42, questName: QUEST, getResource: (s) => (s === resource.symbol ? resource : null) };
  const machine = { getQuest: (uid) => (uid === 42 ? quest : null) };
  const [handle] = mintQuestFoeWave(machine, resource, 1);
  return { resource, machine, handle };
}

test('gs quest foes: with the server running the room\'s foes, the owner\'s quest foe stands past the layout, is the owner\'s own to step and strike, and credits the quest its injury and its kill', async () => {
  const { resource, machine, handle } = questWave();
  const me = gsSide('aaa-0001', { machine, partied: false });
  const f = await me.spawnQuestFoe({ mobileType: 5, gender: 'male', position: [4, 0, 6], behaviour: handle.behaviour });
  assert.ok(f && me.foes.includes(f), 'it stands, as in a room a client hosts');
  assert.deepEqual([me.foes.indexOf(f), f._loose, f.questBehaviour === handle.behaviour], [1, false, true], 'past the layout, bound to its quest');
  assert.equal(handle.behaviour.targetResource, resource, 'its behaviour started at the stand');
  assert.deepEqual([me.isRoomFoe(f), me.isPuppetFoe(f), me._runsFoe(f)], [false, false, true], 'no room foe and no puppet: this client steps it and its blows land here');
  const layout = me.foes[0];
  assert.deepEqual([me.isPuppetFoe(layout), me._runsFoe(layout)], [true, false], 'the layout\'s foe beside it is the server\'s');
  f.entity.health = 12;
  handle.behaviour.update();
  assert.deepEqual([resource.injuredTrigger, resource.kills], [true, 0], 'its injury, credited');
  f.entity.health = 0;
  f.dead = true;
  handle.behaviour.update();
  handle.behaviour.update();
  assert.equal(resource.kills, 1, 'its kill, credited once');
});

test('gs quest foes: the owner\'s own lane carries a quest foe to the room - a private quest\'s tagged `pv` - and a party member stands it as a puppet while the server runs the layout', async () => {
  const { machine, handle } = questWave();
  const solo = gsSide('aaa-0001', { machine, partied: false });
  const alone = await solo.spawnQuestFoe({ mobileType: 5, gender: 'male', position: [1, 0, 1], behaviour: handle.behaviour });
  const own = solo.ownFrame(true);
  assert.deepEqual(own.f.map((r) => r.i), [alone._ownSeq], 'the quest foe alone, never the server\'s layout foe');
  assert.deepEqual(own.qf, [[alone._ownSeq, QUEST, '_vampire_', 4]], 'named to its quest, a private one\'s flag 4');
  const party = questWave();
  const owner = gsSide('aaa-0001', { machine: party.machine });
  const vamp = await owner.spawnQuestFoe({ mobileType: 5, gender: 'male', position: [4, 0, 6], behaviour: party.handle.behaviour });
  const amy = gsSide('mmm-0002');
  assert.equal(amy.applyOwnFrame('aaa-0001', owner.ownFrame(true)), true, 'the member takes the owner\'s frame');
  await tick();
  const pup = amy.state._ownPups.get(`aaa-0001:${vamp._ownSeq}`);
  assert.ok(pup && amy.foes.includes(pup), 'and stands the quest foe');
  assert.deepEqual([pup._ownFrom, amy.isPuppetFoe(pup), amy._runsFoe(pup)], ['aaa-0001', true, false], 'as the owner\'s puppet');
  vamp.entity.health = 10;
  amy.applyOwnFrame('aaa-0001', owner.ownFrame(false));
  assert.deepEqual(amy.credit.hurt, ['_vampire_'], 'the member\'s copy of the quest counts the injury it sees');
  assert.equal(owner.applyOwnHit('mmm-0002', { own: 1, to: 'aaa-0001', k: 'dungeon:7', i: vamp._ownSeq, dmg: 7, kind: 'melee' }), true);
  assert.deepEqual(owner.landed.map(([f, id, dmg]) => [f === vamp, id, dmg]), [[true, 'mmm-0002', 7]], 'the member\'s blow lands on the owner\'s foe');
  vamp.dead = true;
  vamp.corpse = true;
  vamp.entity.health = 0;
  amy.applyOwnFrame('aaa-0001', owner.ownFrame(false));
  assert.deepEqual(amy.credit.died, ['_vampire_'], 'and the kill');
});

test('gs quest foes: a member\'s blow on the owner\'s quest foe goes to the owner through the relay, not to the server; a blow on the server\'s layout foe goes to the server', () => {
  const relay = [];
  const session = { sendHit: (d) => relay.push(d) > 0, sendAct: () => true };
  const modes = { mode: 'dungeon', dungeonCtx: { foes: [] }, setDungeonAuthority: () => {}, applyDungeonFoes: () => true };
  const sent = [];
  const host = createGsFoesHost(() => session, modes, { send: (frame) => sent.push(frame) > 0, log: () => {} });
  host.route(session);
  host.welcome(true);
  const owned = { own: 1, to: 'relay0001', k: 'dungeon:7', i: 3, dmg: 7, kind: 'melee', p: [1, 0, 1] };
  const shaft = { ...owned, dmg: 4, kind: 'arrow', ar: 1 };
  session.sendHit(owned);
  session.sendHit(shaft);
  assert.deepEqual(relay, [owned, shaft], 'to its owner, a shaft\'s number too: the owner lands it');
  session.sendHit({ i: 3, dmg: 7, kind: 'melee' });
  assert.deepEqual(sent, [{ t: 'hit', i: 3, kind: 'melee' }], 'the layout\'s foe is the server\'s');
});

test("gs quest foes: the owner's quest foe that checks its Stealth sends a `sneak` up, once a game minute across its foes, and the page counts none; with no server the page counts its own", () => {
  const modes = { mode: 'dungeon', dungeonCtx: { foes: [] }, setDungeonAuthority: () => {}, applyDungeonFoes: () => true };
  const sent = [];
  const host = createGsFoesHost(() => null, modes, { send: (frame) => sent.push(frame) > 0, log: () => {} });
  host.welcome(true);
  setPracticeHome(true);
  try {
    const player = { skills: new Array(35).fill(30), skillUses: new Array(35).fill(0), masteredSkills: [] };
    const check = (minute) => {
      const ai = Object.create(EnemyAI.prototype);
      Object.assign(ai, { isHostile: true, wouldBeSpawned: true, _dist: 10, _lastStealthMinute: null, _armedTargeting: false, hasEncounteredPlayer: false, detected: false });
      return ai._stealthCheck({ ...sensesContext(player, minute, { movingLessThanHalfSpeed: false }), rolls: () => 0.5 });
    };
    check(100);
    check(100);
    assert.deepEqual(sent, [{ t: 'sneak' }], 'two foes, one minute: one frame');
    check(101);
    assert.equal(sent.length, 2, 'the next minute');
    assert.equal(player.skillUses[SKILLS.Stealth], 0, 'the server counts it');
    host.welcome(false);
    check(102);
    assert.equal(sent.length, 2, 'no server, no frame');
    assert.ok(player.skillUses[SKILLS.Stealth] > 0, 'and the page counts its own');
  } finally {
    setPracticeServed(null);
    setPracticeHome(false);
  }
});

test('gs quest foes by source: the quest\'s doors and the frame\'s credit read no authority, and the server\'s gate drops only a blow from a foe it streams', () => {
  for (const name of ['spawnLooseFoe', 'spawnQuestFoe', '_runsFoe']) assert.doesNotMatch(fnSrc(name), /_foesFrom|GS_FOE_OWNER/, `${name} asks nothing of the server`);
  assert.doesNotMatch(fnSrc('spawnQuestFoe'), /_authority/, 'a quest foe stands whoever runs the room');
  const update = findWithPath((n) => n.type === 'ForOfStatement' && D.slice(n.start, n.end).includes('f.questBehaviour?.update()'));
  assert.ok(update, 'the frame updates each quest foe\'s behaviour');
  const gated = update.path.filter((n) => n.type === 'IfStatement' && /_authority|_foesFrom/.test(D.slice(n.test.start, n.test.end)));
  assert.deepEqual(gated, [], 'and no authority gates it: the kill and the injury credit on any room');
  assert.match(fnSrc('resolveFoeMelee'), /if \(vsPlayer && !served && f\._ownFrom == null && _foesFrom === GS_FOE_OWNER\) return;/, 'the server\'s gate is a puppet\'s blow at me alone: my own quest foe\'s blow is not vsPlayer');
  assert.match(D, /resolveFoeMelee\(f, _pf, \{ vsPlayer: !!f\._pupMine \}\)/, 'a foe I step strikes through the local arm');
  const save = fnSrc('collectWorld');
  assert.match(save, /foes\.filter\(\(f\) => f\._ownFrom == null && f\.companion == null\)/, 'the save keeps my own quest foe as a client host\'s save does');
  assert.doesNotMatch(save.slice(0, save.indexOf('piles')), /_authority|_foesFrom/, 'whoever runs the room');
});

test('gs quest foes: a server record past the page\'s own layout run names no foe of the page: the quest foe in that slot keeps its fate and its mark', () => {
  const laid = { entity: { unquiet: true }, yielded: 'spared' };
  const quest = { entity: { unquiet: true }, yielded: 'spared', leaving: 1 };
  // the server lays three foes where this page laid one: its second record's slot here is the quest's foe
  const ctx = { foes: [laid, quest], _layoutFoes: 1 };
  const modes = { mode: 'dungeon', dungeonCtx: ctx, setDungeonAuthority() {}, applyDungeonFoes: () => true };
  const host = createGsFoesHost(() => null, modes, { send: () => true, log: () => {} });
  try {
    host.welcome(true);
    host.apply({ k: 'dungeon:m1', lc: 3, f: [{ i: 0, t: 0 }, { i: 1, t: 0 }] });
    assert.deepEqual([laid.entity.unquiet, laid.yielded], [false, null], 'the layout foe is the server\'s');
    assert.deepEqual([quest.entity.unquiet, quest.yielded, quest.leaving], [true, 'spared', 1], 'the quest foe is the page\'s own');
  } finally {
    host.stop();
  }
});
