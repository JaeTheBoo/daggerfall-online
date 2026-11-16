// The Painter on ARENA2: its table is the freeware's measure, and no painted picture is its classic picture - each
// shares under a tenth of its solid texels' colours, place for place (a picture of a few flat colours aside).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, readFileSync } from 'node:fs';
import { join } from 'node:path';

const ARENA2 = process.env.ARENA2_PATH;
const needsData = !ARENA2 || !existsSync(ARENA2) ? { skip: 'ARENA2_PATH not set or the path does not exist' } : {};

test('the Painter on ARENA2: the table measured again is the table; no painted picture keeps a tenth of its classic texels', needsData, async () => {
  const { measurePaintTable } = await import('../../../tools/paintMeasure.mjs');
  const { PAINT_TABLE } = await import('../../../src/world/paint/paintTable.js');
  const { paintPicture } = await import('../../../src/world/paint/painter.js');
  const { TextureFile } = await import('../../../src/formats/textureFile.js');
  const { DFPalette } = await import('../../../src/formats/dfPalette.js');
  const { classicRecordRgba } = await import('../../../src/formats/derivedTexture.js');
  assert.deepEqual(measurePaintTable(ARENA2), JSON.parse(JSON.stringify(PAINT_TABLE)), 'tools/paintMeasure.mjs: the table, measured again');
  const palette = new DFPalette();
  palette.load(new Uint8Array(readFileSync(join(ARENA2, 'ART_PAL.COL'))));
  const files = new Map();
  for (const key of Object.keys(PAINT_TABLE)) {
    const [archive, record] = key.split('.').map(Number);
    if (!files.has(archive)) {
      const name = `TEXTURE.${String(archive).padStart(3, '0')}`;
      const file = new TextureFile();
      file.load(new Uint8Array(readFileSync(join(ARENA2, name))), name, palette);
      files.set(archive, file);
    }
    const classic = classicRecordRgba(files.get(archive).getDFBitmap(record, 0), palette);
    const ours = paintPicture(archive, record, 0);
    // Texels solid in both, place for place; a picture of a few flat colours (eight or fewer) has nothing to copy.
    let same = 0,
      both = 0;
    const colours = new Set();
    for (let i = 0; i < ours.data.length; i += 4) {
      if (!ours.data[i + 3] || !classic.data[i + 3]) continue;
      both++;
      colours.add(`${classic.data[i]},${classic.data[i + 1]},${classic.data[i + 2]}`);
      if (ours.data[i] === classic.data[i] && ours.data[i + 1] === classic.data[i + 1] && ours.data[i + 2] === classic.data[i + 2]) same++;
    }
    if (colours.size > 8) assert.ok(same < both / 10, `${key}: ${same} of ${both} texels the classic's`);
  }
});
