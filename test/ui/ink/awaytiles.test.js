// The held map's kept tiles with a painter off the page's thread: the page draws what has landed, asks again for what
// moved on the way, and paints itself only a tile the painter could not.
import '../../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createTamrielTiles, BASE_SCALE } from '../../../src/ui/tamrielTiles.js';

const VIEW = { ox: 0, oy: 0, scale: 1 };
const FOUR_TILES = { paperW: 512, paperH: 512, key: 'mid' };

/** A context that counts its pictures. */
function sheet() {
  const drawn = [];
  const ignore = () => {};
  const names = ['setTransform', 'clearRect', 'save', 'restore', 'beginPath', 'rect', 'clip'];
  return { drawn, drawImage: (picture) => drawn.push(picture), ...Object.fromEntries(names.map((name) => [name, ignore])) };
}
/** A picture off a worker, which says whether it was let go. */
const picture = (name) => ({ name, isClosed: false, close() { this.isClosed = true; } });

/** Tiles over a painter off the page that takes `room` tiles at once and lands them when told. */
function awayTiles({ room = Infinity, isOpen = true, stamp = () => 'w', kept } = {}) {
  const out = [];
  const paintedHere = [];
  const painter = {
    isOpen,
    room,
    paint(view, dpr, opts) {
      if (out.length >= painter.room) return null;
      return new Promise((resolve) => out.push({ view, dpr, opts, resolve }));
    },
  };
  const tiles = createTamrielTiles({
    paint: (_ctx, view) => void paintedHere.push(view),
    stamp,
    make: () => ({ width: 0, height: 0, getContext: sheet }),
    now: () => 0,
    away: painter,
    ...(kept ? { kept } : {}),
  });
  /** Every tile that is out landed as `answerOf` says, and the page told. */
  const land = async (answerOf = (ask) => picture(`${ask.view.ox},${ask.view.oy}`)) => {
    const landed = out.splice(0).map((ask) => {
      const answer = answerOf(ask);
      ask.resolve(answer);
      return answer;
    });
    await new Promise((resolve) => setImmediate(resolve));
    return landed;
  };
  return { tiles, out, painter, paintedHere, land };
}

test('the page asks for every tile a view wants, once, and draws them as they land', async () => {
  const { tiles, out, paintedHere, land } = awayTiles();
  const owed = tiles.draw(sheet(), VIEW, FOUR_TILES);
  assert.deepEqual([owed, out.length, tiles.stats().holes], [true, 4, 4]);
  tiles.draw(sheet(), VIEW, FOUR_TILES);
  assert.equal(out.length, 4, 'none asked for twice');
  assert.equal(tiles.takePending(), false, 'no frame asked for while they are out');

  const pictures = await land();
  assert.equal(tiles.takePending(), true, 'a frame asked for as they land');
  const page = sheet();
  assert.equal(tiles.draw(page, VIEW, FOUR_TILES), false);
  assert.deepEqual(new Set(page.drawn), new Set(pictures));
  assert.deepEqual([out.length, paintedHere.length], [0, 0], 'and nothing painted on the page');
});

test('a busy painter leaves a tile owed, asked for as another lands', async () => {
  const { tiles, out, painter, land } = awayTiles({ room: 1 });
  tiles.draw(sheet(), VIEW, FOUR_TILES);
  assert.deepEqual([out.length, tiles.takePending()], [1, false]);
  for (let landed = 1; landed <= 4; landed++) {
    await land();
    assert.equal(tiles.takePending(), true);
    assert.equal(tiles.draw(sheet(), VIEW, FOUR_TILES), landed < 4);
  }
  painter.room = 0;
  tiles.draw(sheet(), { ...VIEW, ox: 2048 }, FOUR_TILES);
  assert.equal(tiles.takePending(), true, 'with none of ours out, the next frame asks');
});

test('a tile its painter cannot make is painted on the page, the rest off it still', async () => {
  const { tiles, out, paintedHere, land } = awayTiles();
  tiles.draw(sheet(), VIEW, FOUR_TILES);
  await land(({ view }) => (view.ox === 0 && view.oy === 0 ? null : picture('landed')));
  for (let frame = 0; frame < 2; frame++) tiles.draw(sheet(), VIEW, FOUR_TILES);
  assert.deepEqual([out.length, paintedHere], [0, [{ ox: 0, oy: 0, scale: 1 }]]);
  assert.equal(tiles.stats().owed, false);
});

test('land that moves while a tile is out leaves it stale: shown, and asked for again; its word is read again only as the version moves', async () => {
  let word = 'before',
    read = 0;
  const { tiles, out, land } = awayTiles({ stamp: () => (read++, word) });
  tiles.draw(sheet(), VIEW, { ...FOUR_TILES, version: 'v1' });
  word = 'after';
  const stale = await land();
  const page = sheet();
  tiles.draw(page, VIEW, { ...FOUR_TILES, version: 'v2' });
  assert.deepEqual([new Set(page.drawn), out.length], [new Set(stale), 4], 'the last paint shown meanwhile');
  await land();
  assert.ok(stale.every(({ isClosed }) => isClosed), 'and let go as the new one lands');
  const readBefore = read;
  assert.equal(tiles.draw(sheet(), VIEW, { ...FOUR_TILES, version: 'v2' }), false);
  assert.equal(read, readBefore);
  tiles.draw(sheet(), VIEW, { ...FOUR_TILES, version: 'v3' });
  assert.equal(read, readBefore + 4);
});

test('a tile let go lets its picture go, whether it had landed or was still out; a map that shuts lets all of them go', async () => {
  const { tiles, land } = awayTiles({ kept: 4 });
  tiles.draw(sheet(), VIEW, FOUR_TILES);
  const first = await land();
  tiles.draw(sheet(), { ...VIEW, ox: 1024 }, FOUR_TILES);
  assert.ok(first.every(({ isClosed }) => isClosed), 'the oldest let go for the new');
  tiles.draw(sheet(), { ...VIEW, ox: 2048 }, FOUR_TILES);
  const second = await land();
  assert.deepEqual(second.map(({ isClosed }) => isClosed), [true, true, true, true, false, false, false, false], 'the ones still out too');

  tiles.draw(sheet(), { ...VIEW, ox: 4096 }, FOUR_TILES);
  tiles.clear();
  const late = await land();
  assert.ok([...second, ...late].every(({ isClosed }) => isClosed));
  assert.deepEqual([tiles.kept(), tiles.takePending()], [0, false], 'and a late one asks no frame of a map that has shut');
});

test("a map open on the Bay has the continent's stand-ins before the first view of it", async () => {
  const { tiles, out, land, painter } = awayTiles({ room: 1 });
  const base = { key: 'far', paint: {}, frame: { x0: 0, y0: 0, w: 2048, h: 1024 }, version: 'v' };
  tiles.prepare(base);
  assert.deepEqual([out.length, out[0].view.scale], [1, BASE_SCALE]);
  await land();
  assert.equal(out.length, 1, 'the next asked for as one lands');
  await land();
  assert.deepEqual(tiles.baseKept(), { tiles: 2, whole: 2 });
  assert.equal(tiles.takePending(), false, 'and no frame asked for: nothing shows them yet');

  painter.room = 0;
  tiles.draw(sheet(), VIEW, { ...FOUR_TILES, base });
  assert.deepEqual([tiles.stats().stood, tiles.stats().holes], [4, 0]);

  const onPage = awayTiles({ isOpen: false });
  onPage.tiles.prepare(base);
  assert.deepEqual([onPage.out.length, onPage.paintedHere.length], [0, 0], 'the page paints none ahead');
});
