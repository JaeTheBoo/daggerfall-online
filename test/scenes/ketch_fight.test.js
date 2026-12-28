// AUDIT KETCH L5-9 (2026-10-24; bible/11-Multiplayer/Sky-Ketch.md sections 5-8): THE SHIP'S FIGHTS ON THIS SCREEN, pinned -
// the arc page called every finding pinned, and scenes/ketch/ketchFight.js had no test and no mutant. Every blow judged once
// on my own feet at its landing, on its own storey (KT_STOREY_M); a jumped one (the Tonal Wave) only while I stand on the
// ground; a landing seen too late neither judged nor heard (KT_LATE_MS); the whole bridge's owed list judged on the bridge
// alone, the Keel-Song skipped once its forks were broken; each construct's act as its mobile plays it.
// tools/mutants/ketch_fight.json.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { createKetchFight, ktBodyAct, ktFloorOf, KT_FALL_MS, KT_LATE_MS, KT_STOREY_M } from '../../src/scenes/ketch/ketchFight.js';
import { deckToDungeon, KT_GALLERY, KT_HOLD, KT_BRIDGE, hazardsBetween } from '../../src/net/ketch/ketchDeck.js';
import { egInBlow } from '../../src/net/eliteGates/egShape.js';
import { KW_BLOWS, KW_FORK, KW_FORKS_CLOSE_MS, KW_ID } from '../../src/net/ketch/ketchWarden.js';
import { createKetchDeck } from '../../src/scenes/ketch/ketchDeckHost.js';
import { createStandInSpell } from '../../src/scenes/gate/standInSpell.js';
import { buildKetchParts } from '../../src/world/ketch/ketchModel.js';
import { KT_STAGE } from '../../src/net/ketch/ketchLaw.js';
import { shareCounted } from '../../src/net/ketch/ketchJudge.js';
import { armouredBlow, strikeDamage } from '../../src/net/gate/gateStrike.js';
import { mountHitNumbers, unmountHitNumbers } from '../../src/ui/hitNumbers.js';
import { playerBody, inSuit, DAEDRIC } from '../armouredBody.mjs';
import { hitNumberDocument } from '../hitNumberDocument.mjs';
import { HIT_KINDS } from '../../src/net/gate/gateBrain.js';
import { BOSS_CUES } from '../../src/world/gate/gateBoss.js';

/** A fight on a fake link: my feet at a deck point, my body, every blow landed on me counted. */
function fightAt(foot, { grounded = true, broken = new Set(), player = { health: 100, maxHealth: 100 }, saved = 0 } = {}) {
  const state = { n: 1, sg: 0, bodies: [], blows: [], ws: null }, owed = [];
  const S = { t: 10_000, foot, ground: grounded, struck: [], state, owed };
  const link = { state: () => state, owed: () => owed.filter((b) => !b.paid), paid: (i) => { for (const b of owed) if (b.i === i) b.paid = true; }, songBroken: (i) => broken.has(i) };
  S.fight = createKetchFight({ link, now: () => S.t, feet: () => (S.foot ? deckToDungeon(...S.foot) : null), grounded: () => S.ground, player: () => player, save: () => saved, strike: (dmg) => S.struck.push(dmg) });
  S.run = (ms, step = 50) => { for (let k = 0; k < ms; k += step) { S.fight.frame(); S.t += step; } };
  return S;
}
const disc = (x, z, r = 3) => ['d', x, z, r];
const blowOf = (i, at, x, z, y, o = {}) => ({ i, o: 1000, at, wu: 1200, sp: 0, s: [disc(x, z)], p: 0.2, b: 5, el: null, y, ...o });

test('KETCH A BLOW LANDS ONCE ON MY STOREY: a blow on my feet at its landing strikes me once, however many frames see it; the same blow a deck below never does (AUDIT KETCH L5-9; mutants: the storey not read; a blow judged again)', () => {
  const S = fightAt([0, 0, 30]);
  S.state.blows.push(blowOf(1, S.t + 500, 0, 30, 0));
  S.run(3000);
  assert.equal(S.struck.length, 1, 'once');
  const G = fightAt([0, KT_GALLERY.y, 30]);
  G.state.blows.push(blowOf(1, G.t + 500, 0, 30, 0));
  G.run(3000);
  assert.equal(G.struck.length, 0, `a storey below (${-KT_GALLERY.y} m, the band ${KT_STOREY_M})`);
  const M = fightAt([10, 0, 30]);
  M.state.blows.push(blowOf(1, M.t + 500, 0, 30, 0));
  M.run(3000);
  assert.equal(M.struck.length, 0, 'off its shape');
});

test('KETCH A HAMMER LANDS ONCE A SLAM: standing under a gallery hammer, each of its landings strikes me once - the hazards are judged every frame, so the judged list is all that keeps one slam from landing a frame at a time (AUDIT KETCH L5-9; mutants: a blow judged again)', () => {
  const S = fightAt([0, KT_GALLERY.y, 80]);
  const t0 = S.t;
  S.run(7000);
  const slams = hazardsBetween(t0 / 1000, S.t / 1000, { gallery: true, hold: false }).filter((h) => h.k === 'hammer' && h.at < S.t - 50 && egInBlow(h, 0, 80));
  assert.ok(slams.length >= 2, `slams over me (${slams.length})`);
  assert.equal(S.struck.length, slams.length, 'one strike a slam');
});

test('KETCH THE TONAL WAVE IS JUMPED: a jumped blow lands only on a body standing on the ground at its landing - in the air it passes under (AUDIT KETCH L5-9; mutants: the jump not read)', () => {
  for (const [ground, n] of [[true, 1], [false, 0]]) {
    const S = fightAt([KT_BRIDGE.x, KT_BRIDGE.y, KT_BRIDGE.z - 10], { grounded: ground });
    S.state.blows.push(blowOf(7, S.t + 300, KT_BRIDGE.x, KT_BRIDGE.z - 10, KT_BRIDGE.y, { jp: 1 }));
    S.run(2000);
    assert.equal(S.struck.length, n, ground ? 'on the ground: struck' : 'in the air: passed under');
  }
});

test('KETCH A LANDING SEEN TOO LATE IS NEVER JUDGED: a blow first seen past its landing by more than KT_LATE_MS strikes no one - a stale word is no blow (AUDIT KETCH L5-9; mutants: the late landing judged)', () => {
  const S = fightAt([0, 0, 30]);
  S.state.blows.push(blowOf(3, S.t - KT_LATE_MS - 200, 0, 30, 0));
  S.run(1000);
  assert.equal(S.struck.length, 0);
  const N = fightAt([0, 0, 30]);
  N.state.blows.push(blowOf(3, N.t - KT_LATE_MS + 200, 0, 30, 0));
  N.run(1000);
  assert.equal(N.struck.length, 1, 'just in time: judged');
});

test('KETCH THE WHOLE BRIDGE\'S BLOWS ARE THE BRIDGE\'S: an owed blow strikes a body on the bridge however late, never one off it, once; the Keel-Song never once its forks were broken (AUDIT KETCH L5-9; mutants: an owed blow off the bridge; the broken song landed)', () => {
  const on = fightAt([KT_BRIDGE.x, KT_BRIDGE.y, KT_BRIDGE.z]);
  on.owed.push({ ...blowOf(4, on.t - 5000, 0, 0, KT_BRIDGE.y), s: [['a']], a: KW_BLOWS.discord.a });
  on.run(1000);
  assert.equal(on.struck.length, 1, 'on the bridge, late as it is');
  const off = fightAt([0, 0, 30]);
  off.owed.push({ ...blowOf(4, off.t - 100, 0, 0, KT_BRIDGE.y), s: [['a']], a: KW_BLOWS.discord.a });
  off.run(1000);
  assert.equal(off.struck.length, 0, 'off it');
  const song = fightAt([KT_BRIDGE.x, KT_BRIDGE.y, KT_BRIDGE.z], { broken: new Set([5]) });
  song.owed.push({ ...blowOf(5, song.t - 100, 0, 0, KT_BRIDGE.y), s: [['a']], a: KW_BLOWS.song.a });
  song.run(1000);
  assert.equal(song.struck.length, 0, 'the song, its forks broken');
});

/** A fighter of 1,000 health in a whole suit of `material`, or in nothing. */
const fighter = (material = null) => Object.assign(material == null ? playerBody(50) : inSuit(playerBody(50), material), { health: 1000, maxHealth: 1000 });
/** What a blow of `share` and no base takes from `player` on the deck, `mark` over the blow's own fields. */
function deckBlowTakes(player, mark = {}, share = 0.4) {
  const S = fightAt([0, 0, 30], { player, saved: 50 });
  S.state.blows.push(blowOf(1, S.t + 500, 0, 30, 0, { p: share, b: 0, ...mark }));
  S.run(3000);
  return S.struck[0];
}

test('armour takes its part off a plain blow of the Warden or a machine, and nothing off an element', () => {
  assert.equal(deckBlowTakes(fighter()), 400, 'no armour, the whole blow');
  assert.equal(deckBlowTakes(fighter(DAEDRIC)), armouredBlow(400, 34), 'a machine');
  assert.equal(deckBlowTakes(fighter(DAEDRIC), { o: KW_ID }), 268, 'the Warden');
  assert.equal(deckBlowTakes(fighter(DAEDRIC), { o: KW_ID, jp: 1 }), 268, 'its Tonal Wave');
  assert.equal(deckBlowTakes(fighter(DAEDRIC), { o: KW_ID, el: 'fire' }), 200, 'the saving throw alone');
});

test('armour takes nothing off the ship\'s hazards or a blow on the whole bridge', () => {
  const hammerRow = [0, KT_GALLERY.y, 80];
  const underHammer = (player) => {
    const S = fightAt(hammerRow, { player });
    S.run(7000);
    return S.struck[0];
  };
  assert.ok(underHammer(fighter()) > 0);
  assert.equal(underHammer(fighter(DAEDRIC)), underHammer(fighter()), 'a hammer');
  const S = fightAt([KT_BRIDGE.x, KT_BRIDGE.y, KT_BRIDGE.z], { player: fighter(DAEDRIC) });
  S.owed.push({ ...blowOf(4, S.t - 100, 0, 0, KT_BRIDGE.y), o: 0, s: [['a']], a: KW_BLOWS.discord.a, p: KW_BLOWS.discord.p, b: 0 });
  S.run(1000);
  assert.deepEqual(S.struck, [KW_BLOWS.discord.p * 1000], 'The Discord');
});

test('the relay never counts more of a blow aboard than any armour lets land', () => {
  for (const blow of [KW_BLOWS.keel, KW_BLOWS.ring, KW_BLOWS.ring.wave])
    for (let kept = 0; kept <= 100; kept += 5)
      assert.ok(armouredBlow(strikeDamage(blow.p, 1000), kept) >= shareCounted({ o: KW_ID }, blow.p) * 1000 - 0.5, `${blow.name} behind ${kept}`);
  assert.equal(shareCounted({ o: 0 }, KW_BLOWS.song.p), KW_BLOWS.song.p, 'the Keel-Song is counted whole');
});

test('the screen says what armour stopped of a blow aboard, and nothing of an element', () => {
  const dom = hitNumberDocument();
  try {
    mountHitNumbers();
    deckBlowTakes(fighter(DAEDRIC), { el: 'shock' });
    assert.deepEqual(dom.words(), []);
    const landed = deckBlowTakes(fighter(DAEDRIC));
    assert.deepEqual(dom.words(), [['hitnum hitnum-armour', `Armor stopped ${400 - landed}`]]);
  } finally {
    unmountHitNumbers();
    delete globalThis.document;
  }
});

test('KETCH A BLOW\'S FLOOR AND A BODY\'S ACT: each blow drawn on the storey it lands on; a construct falls then is gone, rises out of the deck (a sphere from the rigging), sleeps, winds up, strikes, idles (AUDIT KETCH L5-9; mutants: a fall never gone)', () => {
  assert.equal(ktFloorOf(0, 30), 'waist');
  assert.equal(ktFloorOf(KT_GALLERY.y, 90), 'gallery');
  assert.equal(ktFloorOf(KT_HOLD.y, 90), 'hold');
  assert.equal(ktFloorOf(KT_BRIDGE.y, 200), 'bridge');
  const mob = 289, B = { h: 10, up: 0, wake: 1, x: 0, z: 0, mv: null, hurtAt: -Infinity };
  assert.equal(ktBodyAct({ ...B, h: 0, down: 1000 }, 1000 + KT_FALL_MS / 2, mob, null).act, 'fall');
  assert.equal(ktBodyAct({ ...B, h: 0, down: 1000 }, 1000 + KT_FALL_MS + 1, mob, null).act, 'gone');
  const rise = ktBodyAct({ ...B, up: 2000 }, 1500, mob, null, { drop: true });
  assert.equal(rise.act, 'rise'); assert.ok(rise.lift > 0, 'a sphere drops from the rigging');
  assert.ok(ktBodyAct({ ...B, up: 2000 }, 1500, mob, null, { drop: false }).lift < 0, 'the rest climb out of the deck');
  assert.equal(ktBodyAct({ ...B, wake: 0 }, 5000, mob, null).act, 'asleep');
  const bl = { at: 6000, wu: 1000 };
  assert.equal(ktBodyAct(B, 5600, mob, bl).act, 'windup');
  assert.equal(ktBodyAct(B, 6100, mob, bl).act, 'strike');
  assert.equal(ktBodyAct(B, 9000, mob, null).act, 'idle');
});

test('KETCH-LOOK KL2 THE WARDEN DYED DWARVEN: the Iron Atronach\'s frame takes DFU\'s ChangeDye with the Dwarven table over its 0x70 metal band and the Ketch\'s table over its darkest greys - every other index its own, the frame it came in untouched; the look washes nothing (mutants: the dye the Iron table\'s; the darks left iron)', async () => {
  const { ktWardenDye, KT_WARDEN_LOOK, KT_WARDEN_DARKS } = await import('../../src/scenes/ketch/ketchFight.js');
  const { METAL_TABLES } = await import('../../src/characters/dyes.js');
  const data = Uint8Array.from({ length: 256 }, (_, i) => i), bmp = { width: 16, height: 16, data };
  const out = ktWardenDye(bmp);
  assert.notEqual(out.data, data, 'a fresh frame');
  for (let i = 0; i < 256; i++) assert.equal(data[i], i, 'the frame it came in untouched');
  for (let k = 0; k < 16; k++) assert.equal(out.data[0x70 + k], METAL_TABLES.Dwarven[k], `0x70+${k} Dwarven`);
  for (const [from, to] of Object.entries(KT_WARDEN_DARKS)) assert.equal(out.data[Number(from)], to, `${from} olive`);
  for (let i = 0; i < 256; i++) if ((i < 0x70 || i > 0x7f) && !(i in KT_WARDEN_DARKS)) assert.equal(out.data[i], i, `${i} its own`);
  assert.equal(KT_WARDEN_LOOK.tint, null, 'no multiply wash');
  assert.equal(typeof KT_WARDEN_LOOK.dye, 'function');
  const src = readFileSync(new URL('../../src/scenes/ketch/ketchFight.js', import.meta.url), 'utf8');
  assert.match(src, /renderer\.uploadTexture\?\.\(T\.archive, rkey, T\.tex\.getColor32\(look\.dye\(T\.tex\.getDFBitmap\(fr\.record, fr\.frame\)\), 0\)\)/, 'dyed at upload, through the player\'s palette, under its own key');
});

test('KETCH-LOOK KL3 THE FIGHT\'S LATE PASS DRAWS THE DECK\'S HALOS: what the deck hands it this frame, in one draw at the classic set\'s gain, whether or not a telegraph stands; none handed, none drawn; off the ship, forgotten (mutants: the halos never drawn; the halos kept past the ship)', () => {
  // a context whose every compile is done at once, counting its draws (test/render/firstuse.test.js's stand-in)
  const draws = [], base = { VERTEX_SHADER: 1, FRAGMENT_SHADER: 2, COMPILE_STATUS: 3, LINK_STATUS: 4 };
  let id = 0;
  const gl = new Proxy(base, { get(t, k) {
    if (typeof k !== 'string') return undefined;
    if (k in t) return t[k];
    if (/^[A-Z0-9_]+$/.test(k)) return k;
    if (k === 'getExtension') return (n) => (n === 'KHR_parallel_shader_compile' ? { COMPLETION_STATUS_KHR: 9 } : null);
    if (k === 'getProgramParameter' || k === 'getShaderParameter') return () => true;
    if (k === 'getUniformLocation') return (p, n) => n;
    if (k === 'isContextLost') return () => false;
    if (k === 'drawArrays') return (...a) => draws.push(a);
    return () => ({ id: id++ });
  } });
  const link = { state: () => null, owed: () => [], paid: () => {}, songBroken: () => false, joined: () => true };
  const fight = createKetchFight({ gl, link, now: () => 0 });
  const I = new Float32Array(16);
  assert.equal(fight.drawPass(I, I, [0, 0, 0], 0, null), false, 'none handed, none drawn');
  fight.halos([{ at: [1, 2, 3], size: 0.5, color: [0.3, 0.24, 0.15] }, { at: [4, 5, 6], size: 1, color: [0.2, 0.4, 0.45] }]);
  let drew = false;
  for (let k = 0; k < 4 && !drew; k++) drew = fight.drawPass(I, I, [0, 0, 0], 0, null);   // its pass stands a few frames late, once compiled
  assert.equal(drew, true, 'drawn with no telegraph standing');
  assert.equal(draws.at(-1)[2], 2 * 6, 'both halos, one draw');
  fight.leave();
  const n = draws.length;
  assert.equal(fight.drawPass(I, I, [0, 0, 0], 0, null), false, 'forgotten off the ship');
  assert.equal(draws.length, n);
});

test('KETCH ONE SWING ONE SEQUENCE: the bodies a blow of mine meets in a frame share its number (the gate\'s blowQ) - the relay\'s hand spent once a swing, never once a body; a body met again, or the next frame, a new one (AUDIT SHIP 4; mutants: a number a body)', () => {
  const sent = [], ws = { fk: { c: [[0, 0, 5], [0, 0, 5], [0, 0, 5]] } };
  const state = { n: 1, sg: 0, bodies: [], blows: [], ws };
  const link = { state: () => state, owed: () => [], paid: () => {}, songBroken: () => false, joined: () => true };
  const fight = createKetchFight({ link, now: () => 0, sendHit: (m) => (sent.push(m.q), true) });
  for (const c of [0, 1, 2]) fight.forkHit({ c, d: 10, r: 'Shaft' });
  fight.forkHit({ c: 0, d: 10, r: 'Shaft' });
  state.ws = null; fight.frame(); state.ws = ws;
  fight.forkHit({ c: 1, d: 10, r: 'Shaft' });
  assert.equal(sent.length, 5);
  assert.equal(new Set(sent.slice(0, 3)).size, 1, 'one swing, three forks: one number');
  assert.notEqual(sent[3], sent[0], 'a fork met again: a new one');
  assert.notEqual(sent[4], sent[3], 'the next frame: a new one');
});

test('A FORK MY BLOW MEETS RINGS AND FLARES AT ONCE: the crystal\'s ring at its tines and a flare there that fades with the hit flash, even when the blow broke it and the song went with it; a blow that goes nowhere neither rings nor flares (mutants: a blow rings nothing; no flare)', () => {
  const played = [], sent = [];
  const ws = { fk: { i: 3, at: 60_000, m: 40, c: [[2, 195, 40], [-3, 205, 40]] } };
  const state = { n: 1, sg: 0, bodies: [], blows: [], ws };
  const clock = { t: 10_000 };
  let joined = true;
  const link = { state: () => state, owed: () => [], paid: () => {}, songBroken: () => false, joined: () => joined };
  const audio = { play3d: (clip, at, volume, o) => played.push({ clip, at, pitch: o.pitch }) };
  const fight = createKetchFight({ link, audio, now: () => clock.t, sendHit: (m) => (sent.push(m), true) });
  assert.equal(fight.forkHit({ c: 1, d: 12, r: HIT_KINDS.Melee }), true);
  assert.equal(sent.length, 1, 'the number goes out');
  const tines = deckToDungeon(-3, KT_BRIDGE.y + KW_FORK.h, 205);
  assert.deepEqual(played, [{ clip: BOSS_CUES.crystalHit.clip, at: tines, pitch: BOSS_CUES.crystalHit.pitch }], 'the ring, at its tines');
  state.ws = null;
  fight.frame();
  const flare = fight.lights().find((l) => l.x === tines[0] && l.y === tines[1] && l.z === tines[2]);
  assert.ok(flare && flare.color[2] > 1, 'a flare at its tines, the song gone');
  clock.t += 1000;
  fight.frame();
  assert.equal(fight.lights().length, 0, 'gone with the flash');
  state.ws = ws;
  joined = false;
  assert.equal(fight.forkHit({ c: 0, d: 12, r: HIT_KINDS.Melee }), false);
  state.ws = null;
  fight.frame();
  assert.deepEqual([played.length, fight.lights().length], [1, 0], 'a blow that goes nowhere: no ring, no flare');
});

/** The Last Note's fight as the link holds it, its song landing at `landsAt` over forks at `forks` ([x, z, health]). */
const songFight = (landsAt, forks) => ({ fi: 1, op: 0, ou: 0, ph: 3, h: 900, m: 1000, wd: { x: 0, z: 210, yw: 0, mv: null }, bl: [], rs: [1, 1, 1, 1], fk: { i: 3, at: landsAt, m: 40, c: forks } });
/** A ship at the bridge whose fight is `ws`, and the page's fight on it at `clock.t`. */
function fightOnBridge(ws, clock) {
  const state = { n: 1, sg: KT_STAGE.bridge, bodies: [], blows: [], ws };
  const link = { state: () => state, owed: () => [], paid: () => {}, songBroken: () => false, joined: () => true };
  return { state, fight: createKetchFight({ link, now: () => clock.t, sendHit: () => true }) };
}

test('A FORK IS DRAWN EXACTLY WHILE A BLOW CAN MEET IT: the deck draws the forks the fight offers, the song\'s whole life through - none from the moment the relay takes no more blows, nor after an unbroken song lands, though the page still holds it until the next whole state (a shaft flew through a fork still drawn and into the Warden; mutants: a fork drawn past its song; a fork offered past its song)', () => {
  const landsAt = 60_000, clock = { t: 0 };
  const { state, fight } = fightOnBridge(songFight(landsAt, [[2, 195, 40], [-3, 205, 0], [7, 203, 12]]), clock);
  const deck = createKetchDeck({ renderer: { createMesh: (model) => ({ model }) } }), draws = [];
  deck.stand({ dynamicDraws: draws, collider: null });
  const forkShape = buildKetchParts().fork.model.positions;
  const forkDraws = draws.filter((d) => d.gpu.model.positions.length === forkShape.length && d.gpu.model.positions.every((v, i) => v === forkShape[i]));
  assert.equal(forkDraws.length, 7, 'the most forks a song raises');
  const closes = landsAt - KW_FORKS_CLOSE_MS;
  for (const [at, standing] of [[landsAt - 7900, 2], [closes - 1, 2], [closes, 0], [landsAt - 1, 0], [landsAt, 0], [landsAt + 4900, 0]]) {
    clock.t = at;
    fight.frame();
    deck.pose(state, at / 1000, at, null);
    const drawnAt = forkDraws.filter((d) => !d.hidden).map((d) => [...d.object.matrix.slice(12, 15)].map(Math.fround));
    const struckAt = fight.forkTargets().map((fork) => fork.feet.map(Math.fround));
    assert.deepEqual(drawnAt, struckAt, `${at - landsAt} ms from the landing: drawn where it is struck`);
    assert.equal(struckAt.length, standing, `${at - landsAt} ms from the landing`);
  }
});

test('A STRIKE SPELL ON A FORK IS THAT FORK\'S: a Cast When Strikes spell lands on the fork the blow met, each by its own number, and never on the Warden across the bridge (mutants: a fork with no number)', () => {
  const { fight } = fightOnBridge(songFight(60_000, [[2, 195, 40], [-3, 205, 40]]), { t: 55_000 });
  fight.frame();
  const forks = fight.forkTargets().map((fork) => ({ crystal: fork.c, entity: fork.entity }));
  const warden = { entity: fight.bossTarget().entity };
  const landed = [];
  const door = createStandInSpell({
    player: { level: 30, health: 100, spells: [], stats: {} }, say: () => {}, rolls: () => 0.5,
    boss: () => warden, crystals: () => forks, host: () => [], rival: () => null,
    landOnBoss: () => (landed.push('the Warden'), true), landOnCrystal: (body) => (landed.push(body.crystal), true), landOnHost: () => true, landOnRival: () => true,
    nextArenaQ: () => {}, trapNow: () => null, onTrap: () => false,
  });
  const fire = { element: 0, rangeType: 2, effects: [{ type: 4, subType: 0, durationBase: 0, durationMod: 0, durationPerLevel: 1, chanceBase: 0, chanceMod: 0, chancePerLevel: 1, magnitudeBaseLow: 40, magnitudeBaseHigh: 40, magnitudeLevelBase: 0, magnitudeLevelHigh: 0, magnitudePerLevel: 1 }] };
  for (const fork of [forks[1], forks[0]]) door.spellOnStandIn(fire, fork.entity);
  door.spellOnStandIn(fire, warden.entity);
  assert.deepEqual(landed, [1, 0, 'the Warden']);
});
