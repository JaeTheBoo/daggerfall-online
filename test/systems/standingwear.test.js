// A camp kit and a torch played through the real doors: the page's own camp pool (scenes/camps.js), its dropped-light
// pool (scenes/droppedTorches.js) and its pack watch (systems/packWatch.js), against the real home, vault and account
// service (homeHarness.mjs). The kit pitched and the light set down stay the same piece, wear where they stand, are
// saved with what they have left when the player logs out, and come back with it at the next login.
import { test, afterEach } from 'node:test';
import assert from 'node:assert/strict';
import { WEAPONS } from '../../src/characters/weapons.js';
import { stacks, placePieces } from '../../src/net/realm/pieceBook.js';
import { HOME_LAW_V } from '../../src/net/realm/charHome.js';
import { Character } from '../../server/src/characterHome.js';
import { setPackHome, packRead, packTold } from '../../src/systems/packWatch.js';
import { standingPieces } from '../../src/systems/standingPieces.js';
import { createCamps } from '../../src/scenes/camps.js';
import { createDroppedTorches } from '../../src/scenes/droppedTorches.js';
import { CAMP_TEXT, CAMP_KIND } from '../../src/systems/survival/camp.js';
import { createSurvivalItem, isCampingEquipment, isCampfireKit } from '../../src/systems/survival/items.js';
import { TEMPLATE } from '../../src/systems/survival/food.js';
import { TEMPLATES } from '../../src/systems/useItem.js';
import { SECONDS_PER_CONDITION } from '../../src/systems/handheldTorches.js';
import { setWorldMinutes, setSharedClock } from '../../src/systems/worldTick.js';
import { standHome, fakeState, fakeSocket, skew } from '../homeHarness.mjs';
import { recordOf } from '../realmSeat.mjs';

afterEach(() => {
  setPackHome(null);
  setSharedClock(null);
  setWorldMinutes(0);
});

const sword = () => ({ group: 'Weapons', templateIndex: WEAPONS.Longsword, material: 6, currentCondition: 100, maxCondition: 100, stackCount: 1 });
const torch = (left = 30) => ({ group: 'UselessItems2', templateIndex: TEMPLATES.Torch, currentCondition: left, maxCondition: 30 });
const singles = (/** @type {any} */ list) => list.filter((it) => !stacks(it) && it.group !== 'Currency');
const GROUND = Object.freeze({ surfaceHit: () => ({ dist: 0.5 }) });

/** A page over a home: the entity holds the save the home handed, the watch asks through the home's socket. */
function pageOf(H, home = H.home, ws = H.ws) {
  const save = JSON.parse(home.held.save);
  const entity = { items: structuredClone(save.items), wagonItems: [], bagItems: [], goldPieces: save.goldPieces };
  const page = { sent: 0, q: 0, n: 0 };
  const session = {
    pack: async (asks) => {
      const q = ++page.q;
      page.sent += 1;
      await H.send({ t: 'pack', q, n: page.n, ...asks }, ws, home);
      const f = ws.frames.find((g) => g.t === 'packed' && g.q === q);
      return f?.ok ? { ok: true, rs: f.rs ?? [], us: f.us ?? [], ws: f.ws ?? [] } : { ok: false, why: f?.why ?? 'timeout' };
    },
  };
  setPackHome(session, entity, { later: () => {} });
  /** The page's save sent as a checkpoint, the home's changes placed as the page places them. */
  const checkpoint = async (world) => {
    const before = ws.frames.length;
    page.n += 1;
    await H.send({ t: 'ck', n: page.n, ca: home.held.owned.tn, i: 0, of: 1, d: JSON.stringify({ ...JSON.parse(home.held.save), items: entity.items, wagonItems: entity.wagonItems, world }) }, ws, home);
    assert.equal(ws.frames.filter((f) => f.t === 'ckd' || f.t === 'no').at(-1).t, 'ckd');
    for (const f of ws.frames.slice(before)) if (f.t === 'own' && (f.x || f.b) && placePieces(entity, f)) packTold();
    return JSON.parse(home.held.save);
  };
  const reads = async (n = 5) => {
    for (let i = 0; i < n; i++) await packRead();
  };
  return { save, entity, page, checkpoint, reads };
}

/** The page's own camp pool, on flat ground. */
function campsOf(entity) {
  const st = { feet: [0, 1, 0] };
  const said = [], menus = [];
  const pool = createCamps({
    entity, camera: () => ({ feet: st.feet, yaw: 0 }), collider: () => GROUND, place: () => ({}),
    say: (l) => said.push(l), showOverlay: (w) => menus.push(w), selfId: () => null, onChanged: () => {},
  });
  return { pool, st, said, menus };
}

/** The page's own dropped-light pool, its renderer and sound faked. */
function lightsOf(entity, picked = []) {
  const renderer = {
    uploadTexture: () => {}, uploadEmissionTexture: () => {},
    createBillboardBatch: (archive, record, size, centers) => ({ archive, record, size: { ...size }, centers, frame: 0 }),
    destroyBillboardBatch: () => {},
  };
  const audio = { loop3d: () => ({ move() {}, stop() {} }), play3d: () => {} };
  return createDroppedTorches({
    renderer, audio, collider: () => null, entity, camera: () => ({ pos: [0, 1.7, 0], feet: [0, 0, 0], yaw: 0, pitch: 0, forward: [0, 0, 1], right: [1, 0, 0], up: [0, 1, 0] }),
    inside: () => true, rolls: () => 0.5, loadTexture: async () => null, onPickedUp: (item) => picked.push(item),
  });
}

/** The player closes the page: the home commits and gives the character back. */
async function logout(H, home = H.home, ws = H.ws) {
  await home.webSocketMessage(ws, JSON.stringify({ t: 'bye' }));
  await home.alarm();
  assert.equal(home.held, null, 'the character is given back');
  return recordOf(H.S.env, H.a.character);
}
/** The next login: a fresh home checks the character out of the vault. */
async function login(H) {
  const state = fakeState();
  const home = new Character(state, H.env);
  H.homes.set(H.a.character, home);
  const ws = fakeSocket(state, H.a.character);
  skew.ms += 1000;
  await home.webSocketMessage(ws, JSON.stringify({ t: 'hello', hv: HOME_LAW_V, tok: await H.mint() }));
  assert.ok(home.held, JSON.stringify(ws.frames.at(-1)));
  return { home, ws };
}

for (const claims of ['on', 'log']) {
  test(`played (${claims}): a tent pitched, slept in twice, and left standing at logout is saved with the uses it has left; packed after the next login it is the same piece`, async () => {
    setWorldMinutes(1000);
    const H = await standHome(claims, { items: [sword(), createSurvivalItem(TEMPLATE.CampingEquipment, { condition: 12 })] });
    const P = pageOf(H);
    const kit = P.entity.items.find(isCampingEquipment);
    const uid = kit.uid;
    assert.match(uid, /^[0-9a-f]{16}$/, 'the home gave it its id');
    const C = campsOf(P.entity);
    C.st.feet = [10, 1, 0];
    assert.equal(C.pool.placeItem(kit, P.entity.items), true, C.said.join(' | '));
    assert.deepEqual([P.entity.items.includes(kit), C.pool.own()[0].gear === kit, standingPieces().includes(kit)], [false, true, true], 'out of the pack, on its camp, the same piece');
    await P.checkpoint({ camps: C.pool.snapshot() });
    assert.equal(H.home.held.flags ?? null, null, 'pitching it speaks to no rule');
    // two nights slept by it
    assert.ok(C.pool.spendNightNear([10, 1, 0]) !== false);
    C.pool.spendNightNear([10, 1, 0]);
    assert.deepEqual([C.pool.own()[0].wear, kit.currentCondition], [10, 10], 'the camp wears, and the piece with it');
    await P.reads();
    assert.equal(P.page.sent, 1, 'told in one word');
    // the player logs out with the tent standing, no save taken since the nights
    const stored = await logout(H);
    assert.deepEqual([stored.world.camps[0].gear.uid, stored.world.camps[0].gear.currentCondition], [uid, 10], 'the vault holds the kit with what it has left');
    C.pool.destroyAll();
    // the next login: the save's camp stands again with the wear the home held, and packs to the same piece
    const again = await login(H);
    const P2 = pageOf(H, again.home, again.ws);
    const C2 = campsOf(P2.entity);
    C2.pool.restore(P2.save.world.camps);
    const rec = C2.pool.own()[0];
    assert.deepEqual([rec.kind, rec.wear, rec.gear.uid], [CAMP_KIND.Tent, 10, uid]);
    C2.st.feet = [rec.pos[0], 1, rec.pos[2]];
    C2.pool.activate(`camp:${rec.id}`, 'grab');
    const menu = C2.menus.at(-1);
    menu.onPick(menu.items.indexOf(CAMP_TEXT.menuPack));
    const back = P2.entity.items.find(isCampingEquipment);
    assert.deepEqual([back?.uid, back?.currentCondition, C2.pool.own().length], [uid, 10, 0], 'the same piece, with its wear');
    await P2.reads();
    const kept = await P2.checkpoint({ camps: C2.pool.snapshot() });
    assert.deepEqual([singles(kept.items).map((it) => it.uid).includes(uid), again.home.held.flags ?? null], [true, null], 'and no rule speaks');
    C2.pool.destroyAll();
  });

  test(`played (${claims}): a campfire fed with firewood rises where it stands - counted where the home only watches, set back where it holds the rules`, async () => {
    setWorldMinutes(1000);
    const H = await standHome(claims, { items: [sword(), createSurvivalItem(TEMPLATE.Campfire, { condition: 3 })] });
    const P = pageOf(H);
    const kit = P.entity.items.find(isCampfireKit);
    const C = campsOf(P.entity);
    assert.equal(C.pool.placeItem(kit, P.entity.items), true, C.said.join(' | '));
    await P.checkpoint({ camps: C.pool.snapshot() });
    await P.reads();
    // the page raises the fuel with no word of why (firewood is no judged act yet)
    C.pool.own()[0].wear = 6;
    kit.currentCondition = 6;
    await P.reads();
    if (claims === 'on') assert.deepEqual([kit.currentCondition, H.home.held.flags], [3, { 'item-wear': 1 }], 'the home holds 3, and says so');
    else assert.deepEqual([kit.currentCondition, H.home.held.flags], [6, { 'log-item-wear': 1 }], 'taken, and counted');
    C.pool.destroyAll();
  });

  test(`played (${claims}): a torch set down burns where it lies, is saved with what it has left at logout, and is the same piece when picked up`, async () => {
    setWorldMinutes(5000);
    const H = await standHome(claims, { items: [sword(), torch(30)] });
    const P = pageOf(H);
    const light = P.entity.items.find((it) => it.templateIndex === TEMPLATES.Torch);
    const uid = light.uid;
    const picked = [];
    const L = lightsOf(P.entity, picked);
    L.tick(0.016);
    // set down as the hand does it: the light at the point with the item's burn, the item out of the pack
    const d = L.spawnLightSource(light.templateIndex, [1, 0, 2], light.currentCondition * SECONDS_PER_CONDITION, light);
    P.entity.items.splice(P.entity.items.indexOf(light), 1);
    assert.ok(d && standingPieces().includes(light));
    await P.checkpoint({ droppedTorches: L.snapshot() });
    assert.equal(H.home.held.flags ?? null, null, 'setting it down speaks to no rule');
    // forty world minutes: two hundred seconds of burn, ten of its thirty
    setWorldMinutes(5040);
    L.tick(0.016);
    assert.equal(light.currentCondition, 20, 'the piece burns as its light does');
    await P.reads();
    assert.equal(P.page.sent, 1);
    const stored = await logout(H);
    assert.deepEqual([stored.world.droppedTorches[0].piece.uid, stored.world.droppedTorches[0].piece.currentCondition], [uid, 20], 'the vault holds the torch with what it has left');
    L.destroyAll();
    // the next login: the light lies where it was, and picked up it is the same piece
    const again = await login(H);
    const P2 = pageOf(H, again.home, again.ws);
    const L2 = lightsOf(P2.entity, picked);
    L2.restore(P2.save.world.droppedTorches);
    const lying = L2.dropped[0];
    assert.deepEqual([lying.piece.uid, lying.piece.currentCondition], [uid, 20]);
    assert.equal(L2.activate(`droppedTorch:${lying.id}`, 'grab'), true);
    const back = picked.at(-1) ?? null;
    if (back) P2.entity.items.push(back);
    assert.deepEqual([back?.uid, L2.dropped.length], [uid, 0], 'the same piece comes to the hand');
    assert.ok(back.currentCondition <= 20 && back.currentCondition > 0);
    await P2.reads();
    const kept = await P2.checkpoint({ droppedTorches: L2.snapshot() });
    assert.deepEqual([singles(kept.items).map((it) => it.uid).includes(uid), again.home.held.flags ?? null], [true, null], 'and no rule speaks');
    L2.destroyAll();
  });
}
