// Reduces Transbot9's All Tamriel Heightmap (Nexus Skyrim mod 52675) to a working master the lore bakes read.
//
//     node tools/loreTamriel/reduceHeightmap.mjs <TamrielBeta_10_2016_01.png> <outBase> [factor]
//
// The source is a 16-bit greyscale PNG of 20481 x 16385 pixels (671 MB), too large to hold decoded twice, so it is
// inflated as a stream and box-averaged row by row. The master is written outside the repository: `<outBase>.u16`
// (little-endian heights, row-major) and `<outBase>.json` (its size, the factor and the height percentiles). Nothing of
// the source enters git; only the bakes' derived data ships.
import { openSync, readSync, fstatSync, closeSync, readFileSync, writeFileSync } from 'node:fs';
import { createInflate } from 'node:zlib';
import { isMain } from '../lib/isMain.mjs';

/** The master's default box: four source pixels a side, 5120 x 4096 from the full map. */
export const DEFAULT_FACTOR = 4;
/** The height under which the map is sea: the coastal flats stand in a spike just above it. */
export const SEA_LEVEL = 28300;
/** Bytes a heightmap sample takes in the decoded rows (16-bit grey). */
const SAMPLE_BYTES = 2;

/**
 * Lists a PNG's chunks without reading their data.
 * @param {number} fd an open file
 * @returns {{ type: string, offset: number, length: number }[]} each chunk's type, data offset and data length
 */
export function listPngChunks(fd) {
  const size = fstatSync(fd).size;
  const chunks = [];
  const head = Buffer.alloc(8);
  for (let position = 8; position < size; ) {
    readSync(fd, head, 0, 8, position);
    const length = head.readUInt32BE(0);
    const type = head.toString('ascii', 4, 8);
    chunks.push({ type, offset: position + 8, length });
    position += 12 + length;
    if (type === 'IEND') break;
  }
  return chunks;
}

/**
 * Undoes one PNG row's filter in place of `row`, against the row above.
 * @param {number} filterType 0..4, the row's filter byte
 * @param {Uint8Array} filtered the row's bytes as stored
 * @param {Uint8Array} above the previous row, unfiltered (zeros for the first)
 * @param {Uint8Array} row receives the unfiltered bytes
 */
export function unfilterRow(filterType, filtered, above, row) {
  for (let i = 0; i < row.length; i++) {
    const left = i >= SAMPLE_BYTES ? row[i - SAMPLE_BYTES] : 0;
    const up = above[i];
    const upLeft = i >= SAMPLE_BYTES ? above[i - SAMPLE_BYTES] : 0;
    let predictor = 0;
    if (filterType === 1) predictor = left;
    else if (filterType === 2) predictor = up;
    else if (filterType === 3) predictor = (left + up) >> 1;
    else if (filterType === 4) {
      const estimate = left + up - upLeft;
      const toLeft = Math.abs(estimate - left);
      const toUp = Math.abs(estimate - up);
      const toUpLeft = Math.abs(estimate - upLeft);
      predictor = toLeft <= toUp && toLeft <= toUpLeft ? left : toUp <= toUpLeft ? up : upLeft;
    }
    row[i] = (filtered[i] + predictor) & 255;
  }
}

/**
 * Streams a 16-bit greyscale PNG and box-averages it by `factor` (the remainder rows and columns dropped).
 * @param {string} sourcePath the PNG
 * @param {number} factor source pixels a master pixel, each way
 * @returns {Promise<{ width: number, height: number, sourceWidth: number, sourceHeight: number, heights: Uint16Array,
 *   histogram: Float64Array }>} the master and the source's height histogram (65536 bins)
 */
export async function reduceHeightmap(sourcePath, factor = DEFAULT_FACTOR) {
  const fd = openSync(sourcePath, 'r');
  try {
    const chunks = listPngChunks(fd);
    const header = Buffer.alloc(13);
    readSync(fd, header, 0, 13, chunks[0].offset);
    const sourceWidth = header.readUInt32BE(0);
    const sourceHeight = header.readUInt32BE(4);
    if (header[8] !== 16 || header[9] !== 0 || header[12] !== 0) throw new Error('expects 16-bit grey, not interlaced');
    const width = Math.floor(sourceWidth / factor);
    const height = Math.floor(sourceHeight / factor);
    const heights = new Uint16Array(width * height);
    const histogram = new Float64Array(65536);
    const rowBytes = sourceWidth * SAMPLE_BYTES;
    const stride = rowBytes + 1;
    const sums = new Float64Array(width);
    let above = new Uint8Array(rowBytes);
    let row = new Uint8Array(rowBytes);
    let pending = Buffer.alloc(0);
    let rowIndex = 0;

    const takeRow = (stored) => {
      unfilterRow(stored[0], stored.subarray(1), above, row);
      if (rowIndex < height * factor) {
        for (let x = 0; x < width * factor; x++) {
          const value = (row[2 * x] << 8) | row[2 * x + 1];
          sums[(x / factor) | 0] += value;
          histogram[value]++;
        }
        if ((rowIndex + 1) % factor === 0) {
          const masterRow = (rowIndex + 1) / factor - 1;
          for (let x = 0; x < width; x++) heights[masterRow * width + x] = Math.round(sums[x] / (factor * factor));
          sums.fill(0);
        }
      }
      [above, row] = [row, above];
      rowIndex++;
    };

    const inflate = createInflate({ chunkSize: 1 << 20 });
    inflate.on('data', (data) => {
      pending = pending.length ? Buffer.concat([pending, data]) : data;
      let at = 0;
      for (; pending.length - at >= stride; at += stride) takeRow(pending.subarray(at, at + stride));
      pending = Buffer.from(pending.subarray(at));
    });
    const finished = new Promise((resolve, reject) => {
      inflate.on('end', resolve);
      inflate.on('error', reject);
    });
    const PIECE = 1 << 24;
    for (const chunk of chunks.filter((c) => c.type === 'IDAT')) {
      for (let done = 0; done < chunk.length; done += PIECE) {
        const piece = Buffer.alloc(Math.min(PIECE, chunk.length - done));
        readSync(fd, piece, 0, piece.length, chunk.offset + done);
        if (!inflate.write(piece)) await new Promise((resolve) => inflate.once('drain', resolve));
      }
    }
    inflate.end();
    await finished;
    if (rowIndex !== sourceHeight) throw new Error(`read ${rowIndex} rows of ${sourceHeight}`);
    return { width, height, sourceWidth, sourceHeight, heights, histogram };
  } finally {
    closeSync(fd);
  }
}

/**
 * The height at or under which a share of the histogram's samples lie.
 * @param {Float64Array} histogram 65536 bins
 * @param {number} share 0..1
 * @returns {number} the height
 */
export function heightPercentile(histogram, share) {
  const total = histogram.reduce((sum, count) => sum + count, 0);
  let seen = 0;
  for (let value = 0; value < histogram.length; value++) if ((seen += histogram[value]) >= share * total) return value;
  return histogram.length - 1;
}

/**
 * Reads a master written by this tool.
 * @param {string} outBase the path the tool wrote to, without extension
 * @returns {{ width: number, height: number, factor: number, heights: Uint16Array }} the master
 */
export function readMaster(outBase) {
  const meta = JSON.parse(readFileSync(`${outBase}.json`, 'utf8'));
  const bytes = readFileSync(`${outBase}.u16`);
  const heights = new Uint16Array(bytes.buffer, bytes.byteOffset, bytes.length / SAMPLE_BYTES);
  return { width: meta.width, height: meta.height, factor: meta.factor, heights };
}

if (isMain(import.meta.url)) {
  const [sourcePath, outBase, factorArgument] = process.argv.slice(2);
  if (!sourcePath || !outBase) {
    console.error('usage: node tools/loreTamriel/reduceHeightmap.mjs <source.png> <outBase> [factor]');
    process.exit(1);
  }
  const factor = Number(factorArgument ?? DEFAULT_FACTOR);
  const master = await reduceHeightmap(sourcePath, factor);
  writeFileSync(`${outBase}.u16`, Buffer.from(master.heights.buffer));
  const percentiles = Object.fromEntries(
    [0.1, 0.25, 0.5, 0.75, 0.9, 0.99, 0.999].map((share) => [share, heightPercentile(master.histogram, share)]),
  );
  const meta = { factor, width: master.width, height: master.height, sourceWidth: master.sourceWidth, sourceHeight: master.sourceHeight, percentiles };
  writeFileSync(`${outBase}.json`, JSON.stringify(meta, null, 2));
  console.log(JSON.stringify(meta));
}
