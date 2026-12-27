// A foe's blow at this player while the game server runs the dungeon's foes: the dungeon rolls none of its own, and
// the server's `harm` frame lands once through the same consequences as a puppet's blow. Mounted, not matched: the
// player arm and the API's door are sliced out of the context's source and run on a stub scope. The served roll is
// also run through the player's real door, as a foe's blow from the formula reaches it.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import * as acorn from 'acorn';
import { GS_FOE_OWNER, readGsHarm } from '../../src/net/gsWire.js';
import { servedRoll } from '../../src/scenes/gsFoesHost.js';
import { foeMeleeReaches } from '../../src/scenes/hostCombat.js';
import { blowScaled } from '../../src/ai/foeBlows.js';
import { limitedBlow } from '../../src/combat/foeBlowLimit.js';
import '../../src/systems/sigil/sigilSetPowers.js';
import { registerPlayerStruckListener, setAttackOnPlayerHook } from '../../src/combat/formulas.js';
import { playerEntity, hurtPlayer } from '../../src/characters/playerEntity.js';
import { ENEMY_BASICS } from '../../src/characters/enemy/enemyBasics.js';
import { makeEnemyEntity } from '../../src/characters/enemy/enemyEntity.js';
import { challengeTier } from '../../src/systems/skillSoftcap.js';

const D = readFileSync(new URL('../../src/scenes/dungeonContext.js', import.meta.url), 'utf8');
const AST = acorn.parse(D, { ecmaVersion: 'latest', sourceType: 'module' });

function find(pred) {
  let hit = null;
  (function walk(n) {
    if (!n || typeof n.type !== 'string' || hit) return;
    if (pred(n)) {
      hit = n;
      return;
    }
    for (const k of Object.keys(n)) {
      const v = n[k];
      if (Array.isArray(v)) v.forEach(walk);
      else if (v && typeof v.type === 'string') walk(v);
    }
  })(AST);
  return hit;
}
const srcOf = (node, what) => {
  assert.ok(node, `src has ${what}`);
  return D.slice(node.start, node.end);
};
const fnSrc = (name) => srcOf(find((x) => x.type === 'FunctionDeclaration' && x.id?.name === name), `function ${name}`);
const methodSrc = (name) => srcOf(find((x) => x.type === 'Property' && x.method && x.key?.name === name), `method ${name}`);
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

/** A foe in reach of my feet, in sight, a puppet of the stream. */
const foe = (over = {}) => ({ ai: { feet: [0, 0, 0], yaw: 0, _dist: 0.2, inSight: true, target: null }, entity: { weapon: null }, mobileType: 1, _ownFrom: null, dead: false, ...over });

/** The player arm and the door on a stub scope streamed by `from`: what it rolled, dealt and set off. */
function dungeon(from, { layout = [foe()], surplus = new Map(), shared = new Map() } = {}) {
  const seen = { rolls: 0, hurt: [], riders: [], voices: 0, misses: 0, dodges: 0 };
  const me = { health: 100 };
  const state = {
    _foesFrom: from,
    _layoutFoes: layout.length,
    foes: layout,
    _surplus: surplus,
    _sharedById: shared,
    lastPlayerFeet: [0, 0, 0],
    GS_FOE_OWNER,
    servedRoll,
    foeMeleeReaches,
    blowScaled,
    limitedBlow,
    playerEntity: me,
    foeDeps: {
      playerEntity: me,
      chooseEnemyWeapon: () => null,
      calculateAttackDamage: (attacker, target, opts) => {
        seen.rolls++;
        opts.onMonsterHit?.(attacker, target, 5);
        return 9;
      },
    },
    _weighHit: (f, dmg) => dmg * 2,
    resolveFoeMeleeVsFoe: () => false,
    foeAttackVoice: () => seen.voices++,
    ENEMY_BASICS: {},
    audio: { play3d: () => seen.misses++, playOneShot() {} },
    enemyMissSound: () => 0,
    hitSoundFor: () => 0,
    PLAYER_HIT_VOLUME: 1,
    tallySkill: () => seen.dodges++,
    SKILLS: { Dodging: 0 },
    onMonsterHit: (att, tgt, hit) => seen.riders.push(['hit', hit]),
    inflictPoison: (entity, pt) => seen.riders.push(['dose', pt]),
    classicMinutesRef: { value: 0 },
    MINUTES_PER_DAY: 1440,
    playerSinks: null,
    dfLocation: null,
    spellsByIndex: null,
    castEnemySpell() {},
    hudText: { add() {} },
    hurtPlayer: (dmg) => {
      seen.hurt.push(dmg);
      me.health -= dmg;
    },
    landBlowEffect() {},
    flashPlayerDamage() {},
    playPlayerVoice() {},
    playerPainVoice: () => null,
  };
  const d = mount(`${fnSrc('resolveFoeMelee')}\nconst api = { ${methodSrc('servedFoeBlow')} };\nreturn { resolveFoeMelee, servedFoeBlow: api.servedFoeBlow };`, state);
  return { ...d, seen, state, playerEntity: me };
}
const harm = (frame) => readGsHarm({ t: 'harm', ...frame });

test('served blow: while the server streams the foes, a puppet\'s blow at me rolls nothing here; the server\'s frame lands once, unweighed, its riders set off', () => {
  const d = dungeon(GS_FOE_OWNER);
  const f = d.state.foes[0];
  d.resolveFoeMelee(f, [0, 0, 0], { vsPlayer: true });
  assert.deepEqual([d.seen.rolls, d.seen.hurt, d.seen.voices, d.seen.dodges], [0, [], 0, 0], 'the damage frame is not mine to roll');
  assert.equal(d.servedFoeBlow(harm({ i: 0, dmg: 6, mh: [4], pt: 130 })), true);
  assert.equal(d.seen.rolls, 0, 'no local roll');
  assert.deepEqual(d.seen.hurt, [6], 'the server\'s number, once, not weighed again');
  assert.equal(d.playerEntity.health, 94);
  assert.deepEqual(d.seen.riders, [['hit', 4], ['dose', 130]], 'the server\'s hits and dose set off the riders');
  assert.deepEqual([d.seen.voices, d.seen.dodges], [1, 1], 'the swing\'s voice and the Dodging tally, once');
  assert.equal(d.servedFoeBlow(harm({ i: 0, dmg: 0, far: 1 })), true);
  assert.deepEqual(d.seen.hurt, [6], 'a miss frame deals nothing');
  assert.deepEqual([d.seen.misses, d.seen.voices, d.seen.dodges], [1, 2, 1], 'it rings the miss and tallies no Dodging');
  f.ai.inSight = false;
  d.servedFoeBlow(harm({ i: 0, dmg: 3 }));
  assert.deepEqual(d.seen.hurt, [6, 3], 'the server judged the reach: my copy\'s sight is not asked');
});

test('served blow: a frame for a foe this dungeon does not hold, or holds dead, lands nowhere; a surplus puppet\'s lands', () => {
  const extra = foe();
  const d = dungeon(GS_FOE_OWNER, { layout: [foe(), foe({ dead: true })], surplus: new Map([[7, extra]]) });
  assert.equal(d.servedFoeBlow(harm({ i: 1, dmg: 5 })), false, 'a dead foe');
  assert.equal(d.servedFoeBlow(harm({ i: 4, dmg: 5 })), false, 'an index past my layout and my surplus');
  assert.deepEqual(d.seen.hurt, []);
  assert.equal(d.servedFoeBlow(harm({ i: 7, dmg: 5 })), true, 'a host foe past my layout, stood as a surplus puppet');
  assert.deepEqual(d.seen.hurt, [5]);
});

test('served blow: a rest encounter\'s frame (`xs`) lands on the room\'s encounter by its number, never on the layout foe at that index', () => {
  const enc = foe();
  const d = dungeon(GS_FOE_OWNER, { layout: [foe(), foe({ dead: true })], shared: new Map([[1, enc]]) });
  assert.equal(d.servedFoeBlow(harm({ i: 1, xs: 1, dmg: 5 })), true, 'the encounter numbered 1 stands, though the layout foe at 1 is dead');
  assert.deepEqual(d.seen.hurt, [5]);
  assert.equal(d.servedFoeBlow(harm({ i: 2, xs: 1, dmg: 5 })), false, 'no encounter by that number');
  enc.dead = true;
  assert.equal(d.servedFoeBlow(harm({ i: 1, xs: 1, dmg: 5 })), false, 'nor a dead one');
  assert.deepEqual(d.seen.hurt, [5]);
});

test('served blow: with no game server, a puppet\'s blow at me rolls here as before and a stray frame lands nowhere', () => {
  for (const from of ['relay0002', null]) {
    const d = dungeon(from);
    const f = d.state.foes[0];
    d.resolveFoeMelee(f, [0, 0, 0], { vsPlayer: true });
    assert.equal(d.seen.rolls, 1, `${from}: my roll`);
    assert.deepEqual(d.seen.hurt, [18], 'weighed here');
    assert.deepEqual(d.seen.riders, [['hit', 5]]);
    assert.equal(d.servedFoeBlow(harm({ i: 0, dmg: 6 })), false, 'not the server\'s stream');
    assert.deepEqual(d.seen.hurt, [18]);
  }
});

test('a blow I roll here is held to the most a dungeon\'s foe takes, after its weight', () => {
  const d = dungeon(null, { layout: [foe({ entity: { weapon: null, blowsLimited: true } })] });
  Object.assign(d.playerEntity, { level: 30, maxHealth: 40 });
  d.resolveFoeMelee(d.state.foes[0], [0, 0, 0], { vsPlayer: true });
  assert.deepEqual(d.seen.hurt, [16], 'weighed to 18, and held to 40% of 40');
});

test('served blow: a foe the server does not stream - a shared quest\'s, on the own lane - still rolls here', () => {
  const d = dungeon(GS_FOE_OWNER, { layout: [foe({ _ownFrom: 'relay0003' })] });
  d.resolveFoeMelee(d.state.foes[0], [0, 0, 0], { vsPlayer: true });
  assert.equal(d.seen.rolls, 1);
  assert.deepEqual(d.seen.hurt, [18]);
});

test('served blow: the foe\'s own scale on this client (an elite\'s, a place\'s, a hero\'s threat) is put on the server\'s number once', () => {
  const d = dungeon(GS_FOE_OWNER, { layout: [foe({ entity: { weapon: null, damageScale: 2.5 } })] });
  d.servedFoeBlow(harm({ i: 0, dmg: 6 }));
  assert.deepEqual(d.seen.hurt, [15], 'six at two and a half');
  d.servedFoeBlow(harm({ i: 0, dmg: 0 }));
  assert.deepEqual(d.seen.hurt, [15, 0], 'a blow that hurt nothing stays nothing');
  assert.equal(d.seen.rolls, 0);
});

test('served blow: a frame that comes while I am dead lands nowhere', () => {
  const d = dungeon(GS_FOE_OWNER);
  d.playerEntity.health = 0;
  assert.equal(d.servedFoeBlow(harm({ i: 0, dmg: 6, mh: [4], pt: 130 })), false);
  assert.deepEqual([d.seen.hurt, d.seen.riders, d.seen.voices, d.seen.dodges, d.seen.misses], [[], [], 0, 0, 0], 'no wound, rider, cry, tally or sound');
  d.playerEntity.health = 1;
  assert.equal(d.servedFoeBlow(harm({ i: 0, dmg: 6 })), true, 'alive again, it lands');
});

test('served blow: through the player\'s door, a lethal served blow from full health leaves 1, told once to what listens for a foe\'s blow', () => {
  const struck = makeEnemyEntity(0, ENEMY_BASICS[0], null, 5, () => 0.5);
  const told = [];
  const shield = [];
  registerPlayerStruckListener('gsserved', (attacker, target, damage) => told.push([attacker, target, damage]));
  setAttackOnPlayerHook((attacker, target, damage, part) => shield.push([damage, part]));
  const was = { health: playerEntity.health, maxHealth: playerEntity.maxHealth };
  try {
    playerEntity.maxHealth = 100;
    playerEntity.health = 100;
    hurtPlayer(playerEntity, servedRoll(harm({ i: 0, dmg: 500, bp: 3 })).calculateAttackDamage(struck, playerEntity, {}));
    assert.equal(playerEntity.health, 1, 'a foe\'s one blow never kills from full health');
    assert.deepEqual(told, [[struck, playerEntity, 500]], 'the struck listeners told once');
    assert.deepEqual(shield, [[500, 3]], 'and the shield\'s hook, with the part the server\'s blow found');
    hurtPlayer(playerEntity, servedRoll(harm({ i: 0, dmg: 0, bp: 5 })).calculateAttackDamage(struck, playerEntity, {}));
    assert.equal(told.length, 1, 'a blow that hurt nothing is no struck blow');
    assert.deepEqual(shield.at(-1), [0, 5], 'yet the shield\'s hook hears it');
    hurtPlayer(playerEntity, servedRoll(harm({ i: 0, dmg: 500 })).calculateAttackDamage(struck, playerEntity, {}));
    assert.equal(playerEntity.health, 0, 'the next blow at 1 kills, as a local one does');
  } finally {
    registerPlayerStruckListener('gsserved', null);
    setAttackOnPlayerHook(null);
    Object.assign(playerEntity, was);
  }
});

test("served blow: the player notes the foe it traded the blow with, as the formula notes it, so Dodging past 100 weighs that foe; a peer's copy notes none", () => {
  const struck = makeEnemyEntity(0, ENEMY_BASICS[0], null, 5, () => 0.5);
  struck.challengeLevel = 30;
  const me = { isPlayer: true, health: 100, maxHealth: 100 };
  servedRoll(harm({ i: 0, dmg: 0 })).calculateAttackDamage(struck, me, {});
  assert.equal(me._skillChallenge?.tier, challengeTier(struck), "its copy's scaled tier");
  const peer = { isPlayer: true, peer: true, health: 100, maxHealth: 100 };
  servedRoll(harm({ i: 0, dmg: 0 })).calculateAttackDamage(struck, peer, {});
  assert.equal(peer._skillChallenge, undefined);
});
