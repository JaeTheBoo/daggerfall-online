// Every ARENA2/BOOKS/BOK#####.TXT through src/formats/bookFile.js: header fields, the header price and the classic
// price with its seed, and each page's
// tokens as one canonical hash.
import { readFileSync, readdirSync } from 'node:fs';
import { join } from 'node:path';
import { BookFile, messageToBookFilename } from '../../../src/formats/bookFile.js';
import { canonHash } from './_canon.mjs';

export default function (arena2) {
  const dir = readdirSync(arena2).find((n) => n.toUpperCase() === 'BOOKS');
  const out = {};
  for (const name of readdirSync(join(arena2, dir)).filter((n) => /\.TXT$/i.test(n)).sort()) {
    const b = readFileSync(join(arena2, dir, name));
    const f = new BookFile();
    try {
      f.load(new Uint8Array(b.buffer, b.byteOffset, b.byteLength), name.toUpperCase());
    } catch {
      out[name.toUpperCase()] = { error: true };
      continue;
    }
    const pages = [];
    for (let i = 0; i < f.pageCount; i++) pages.push(canonHash(f.getPageTokens(i)));
    const { title, author, isNaughty, price, pageCount, pageOffsets } = f;
    const v = new DataView(b.buffer, b.byteOffset, b.byteLength);
    const headerPrice = v.getUint32(224, true);
    const seed = v.getUint32(0, true);
    out[name.toUpperCase()] = { title, author, isNaughty, price, headerPrice, seed, pageCount, pageOffsets, pages };
  }
  return { books: out, filenames: [0, 7, 0x1ff, 111].map(messageToBookFilename) };
}
