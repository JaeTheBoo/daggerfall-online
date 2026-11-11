// In a crowd every name is an element the browser styles and places each frame, so a frame names the nearest
// NAMES_SHOWN and, however far, those always named: my party and my foe (`near`), a friend, a player in a PvP fight
// (a skull or a bar) and the one I look at. These hold the choice (nearestNames), that the name mask says who is a
// friend, and that the name frame hands the label layer the chosen points alone.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { RemotePlayers, nearestNames, NAMES_SHOWN, NAME_LOOK_DEG, NAME_KEEP_EDGE } from '../../src/net/remotePlayers.js';
import { createPvpFlagHost } from '../../src/scenes/pvpFlagHost.js';
import { perspective, lookAt } from '../../src/world/mat4.js';

const point = (id, depth, o = {}) => ({ id, name: `P${id}`, depth, off: 30, ...o });
const ids = (list) => list.map((p) => p.id);

test('nearestNames: a frame of few names is left as it is; a crowd is the nearest, in the order they came', () => {
  const few = Array.from({ length: NAMES_SHOWN }, (_, i) => point(i, 60 - i));
  assert.equal(nearestNames(few), few, 'at the limit: the very list');
  // 100 points, the depth running against their order: the nearest are the last to come
  const crowd = Array.from({ length: 100 }, (_, i) => point(i, 100 - i));
  const named = nearestNames(crowd);
  assert.equal(named.length, NAMES_SHOWN);
  assert.deepEqual(ids(named), Array.from({ length: NAMES_SHOWN }, (_, i) => 60 + i), 'the forty nearest, as they came');
  assert.deepEqual(ids(nearestNames(crowd, 3)), [97, 98, 99], 'a limit of its own');
  const tie = [point('a', 5), point('b', 5), point('c', 5), point('d', 1)];
  assert.deepEqual(ids(nearestNames(tie, 2)), ['a', 'd'], 'at one depth, the first to come');
});

test('nearestNames: those always named are named however far - my party and foe, a friend, a skull, a bar, the one I look at', () => {
  const crowd = Array.from({ length: 80 }, (_, i) => point(i, 1 + i));   // 0 the nearest
  const far = (i, o) => { crowd[i] = { ...crowd[i], ...o }; };
  far(70, { near: true }); far(72, { friend: true }); far(74, { skull: 'red' }); far(76, { bar: { h: 50 } });
  far(78, { off: NAME_LOOK_DEG - 1 }); far(79, { off: NAME_LOOK_DEG - 0.5 });   // two inside the look: the one nearer the crosshair
  far(66, { off: NAME_LOOK_DEG + 1 });   // just outside it
  const named = ids(nearestNames(crowd));
  assert.deepEqual(named, [...Array.from({ length: NAMES_SHOWN }, (_, i) => i), 70, 72, 74, 76, 78], 'the forty nearest and the five always named');
  assert.ok(!named.includes(79) && !named.includes(66), 'one player is looked at: the nearest the crosshair, inside the look');
  // one always named who is among the nearest takes no other's place
  far(3, { friend: true });
  assert.equal(nearestNames(crowd).length, NAMES_SHOWN + 5);
});

test('nearestNames: a name shown the frame before holds its place against a newcomer a little nearer', () => {
  const crowd = Array.from({ length: 60 }, (_, i) => point(i, 10 + i));
  const first = nearestNames(crowd);
  assert.deepEqual(ids(first), Array.from({ length: NAMES_SHOWN }, (_, i) => i));
  const was = new Set(ids(first));
  // the 41st steps a little nearer than the 40th: not yet enough to take its name
  crowd[40] = point(40, crowd[39].depth * (NAME_KEEP_EDGE + 0.05));
  assert.ok(ids(nearestNames(crowd, NAMES_SHOWN, was)).includes(39), 'the one named keeps its name');
  assert.ok(!ids(nearestNames(crowd, NAMES_SHOWN, was)).includes(40));
  assert.ok(ids(nearestNames(crowd, NAMES_SHOWN, null)).includes(40), 'with no memory the nearer one is named');
  crowd[40] = point(40, crowd[39].depth * (NAME_KEEP_EDGE - 0.05));
  assert.ok(ids(nearestNames(crowd, NAMES_SHOWN, was)).includes(40), 'well nearer: it takes the name');
  assert.ok(NAME_KEEP_EDGE > 0.5 && NAME_KEEP_EDGE < 1 && NAME_LOOK_DEG > 0);
});

test('the name mask says who is a friend, and leaves every other point as it was', () => {
  const social = { isPartyPeer: (id) => id === 'mate', isFriendPeer: (id) => id === 'pal' };
  const f = createPvpFlagHost(() => ({ id: 'me', wildOk: true, setWildFlag: () => {} }), { level: 30 }, () => {}, { say: () => {} }, { doc: null, now: () => 0, zone: () => true });
  const mask = f.mask(null, social), plain = f.mask(null, null);
  const p = (id) => ({ id, name: id, depth: 5, off: 20 });
  assert.equal(mask(p('pal')).friend, true, 'a friend is marked');
  assert.equal(mask(p('pal')).name, 'pal');
  const other = p('stranger');
  assert.equal(mask(other), other, 'a stranger\'s point is the very point');
  assert.equal(mask(p('mate')).friend, undefined);
  assert.equal(mask(p('mate')).near, true, 'my party is near, as before');
  const pal = p('pal');
  assert.equal(plain(pal), pal, 'with no social picture nobody is a friend');
  // a mask before it that hides a player hides a friend too
  assert.equal(f.mask(() => null, social)(p('pal')), null);
});

test('the name frame hands the layer the nearest names and those always named, and remembers who it named', () => {
  const rp = new RemotePlayers({ renderer: null, deps: null });
  const eye = [0, 1.7, 0], proj = perspective(1.2, 16 / 9, 0.1, 500), view = lookAt(eye, [0, 1.7, -1], [0, 1, 0]);
  // sixty players in a fan ahead, 5 to 35 m out, each nearer than the next; the farthest is a friend
  rp._shown = Array.from({ length: 60 }, (_, i) => ({ peer: { id: `p${i}`, name: `P${i}`, shown: { x: (i % 2 ? 1 : -1) * 0.2 * (5 + i * 0.5), y: 0, z: -(5 + i * 0.5) } }, height: 1.8 }));   // each well off the crosshair
  let got = null;
  const layer = { render: (o) => { got = o.points; } };
  const mask = (p) => (p.id === 'p59' ? { ...p, friend: true } : p);
  rp.nameFrame({ proj, view, w: 1600, h: 900, eye, layer, mask });
  assert.equal(got.length, NAMES_SHOWN + 1, 'the nearest forty and the friend');
  assert.ok(got.some((p) => p.id === 'p59') && got.some((p) => p.id === 'p0') && !got.some((p) => p.id === 'p50'));
  assert.deepEqual([...rp._named].sort(), got.map((p) => p.id).sort(), 'who was named is kept for the next frame');
  // a small gathering is named whole
  rp._shown = rp._shown.slice(0, 12);
  rp.nameFrame({ proj, view, w: 1600, h: 900, eye, layer, mask });
  assert.equal(got.length, 12);
  assert.equal(rp._named.size, 12, 'and only they are remembered');
  // and a far player on the crosshair is named with the rest
  rp._shown = Array.from({ length: 60 }, (_, i) => ({ peer: { id: `q${i}`, name: `Q${i}`, shown: { x: i === 58 ? 0 : (i % 2 ? 1 : -1) * 0.2 * (5 + i * 0.5), y: 0, z: -(5 + i * 0.5) } }, height: 1.8 }));
  rp.nameFrame({ proj, view, w: 1600, h: 900, eye, layer });
  assert.equal(got.length, NAMES_SHOWN + 1, 'the nearest forty and the one looked at');
  assert.ok(got.some((p) => p.id === 'q58'));
});
