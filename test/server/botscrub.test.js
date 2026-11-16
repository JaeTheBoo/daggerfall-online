// A picture's metadata taken out before anyone can fetch it: a JPEG's EXIF (GPS and all, its orientation kept), XMP,
// IPTC and comments; a PNG's text and EXIF chunks; a WebP's EXIF and XMP, its header set to match. Pixels untouched.
import { test } from 'node:test';
import assert from 'node:assert/strict';

import { exifOrientation, scrubPicture } from '../../server-bot/src/botScrub.js';

const segment = (marker, body) => Buffer.concat([Buffer.from([0xff, marker, (body.length + 2) >> 8, (body.length + 2) & 255]), Buffer.from(body)]);
/** A little-endian EXIF block: IFD0 holding an orientation and a GPS pointer, and the GPS words after it. */
const exifBody = (orientation) => {
  const tiff = Buffer.alloc(8 + 2 + 2 * 12 + 4 + 16);
  tiff.write('II', 0, 'ascii');
  tiff.writeUInt16LE(42, 2);
  tiff.writeUInt32LE(8, 4);
  tiff.writeUInt16LE(2, 8);
  tiff.writeUInt16LE(0x0112, 10);
  tiff.writeUInt16LE(3, 12);
  tiff.writeUInt32LE(1, 14);
  tiff.writeUInt16LE(orientation, 18);
  tiff.writeUInt16LE(0x8825, 22);
  tiff.writeUInt16LE(4, 24);
  tiff.writeUInt32LE(1, 26);
  tiff.writeUInt32LE(38, 30);
  tiff.write('GPS 51.5N 0.1W!!', 38, 'ascii');
  return Buffer.concat([Buffer.from('Exif\0\0', 'binary'), tiff]);
};
const SCAN = Buffer.from([0x11, 0x22, 0x33, 0xff, 0x00, 0x44, 0xff, 0xd9]);
const jpeg = (orientation) =>
  Buffer.concat([
    Buffer.from([0xff, 0xd8]),
    segment(0xe0, Buffer.from('JFIF\0\x01\x01\0\0\x01\0\x01\0\0', 'binary')),
    segment(0xe1, exifBody(orientation)),
    segment(0xe1, Buffer.from('http://ns.adobe.com/xap/1.0/\0<x:xmpmeta>Home</x:xmpmeta>', 'binary')),
    segment(0xed, Buffer.from('Photoshop 3.0\0IPTC city', 'binary')),
    segment(0xfe, Buffer.from('taken at home', 'ascii')),
    segment(0xdb, Buffer.alloc(65, 1)),
    segment(0xda, Buffer.from([1, 1, 0, 0, 63, 0])),
    SCAN,
  ]);

test('scrub: a JPEG loses its EXIF, XMP, IPTC and comment, keeps its orientation beside JFIF, and its scan untouched', () => {
  const out = Buffer.from(scrubPicture(new Uint8Array(jpeg(6)), 'image/jpeg'));
  for (const gone of ['GPS', 'xmpmeta', 'IPTC', 'taken at home', 'Home']) assert.equal(out.includes(gone), false, gone);
  assert.ok(out.subarray(-SCAN.length).equals(SCAN), 'the picture itself is unchanged');
  assert.ok(out.subarray(2, 4).equals(Buffer.from([0xff, 0xe0])), 'JFIF first');
  const app1 = out.indexOf(Buffer.from([0xff, 0xe1]));
  assert.ok(app1 > 4, 'the orientation after JFIF');
  assert.equal(exifOrientation(out.subarray(app1 + 10)), 6, 'a phone photo still stands upright');
  const upright = Buffer.from(scrubPicture(new Uint8Array(jpeg(1)), 'image/jpeg'));
  assert.equal(upright.includes(Buffer.from([0xff, 0xe1])), false, 'an upright photo needs no EXIF at all');
  assert.equal(scrubPicture(new Uint8Array([0xff, 0xd8, 0x00, 0x01, 0x02, 0x03]), 'image/jpeg'), null, 'a file that cannot be followed is refused');
});

test('scrub: a PNG loses its text, time and EXIF chunks; a WebP its EXIF and XMP, with its flags and size set to match', () => {
  const chunk = (kind, body) => {
    const out = Buffer.alloc(12 + body.length);
    out.writeUInt32BE(body.length, 0);
    out.write(kind, 4, 'ascii');
    Buffer.from(body).copy(out, 8);
    return out;
  };
  const png = Buffer.concat([Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]), chunk('IHDR', Buffer.alloc(13)), chunk('tEXt', Buffer.from('Author\0Ann')), chunk('eXIf', Buffer.from('GPS')), chunk('tIME', Buffer.alloc(7)), chunk('IDAT', Buffer.from([1, 2, 3])), chunk('IEND', Buffer.alloc(0))]);
  const cleanPng = Buffer.from(scrubPicture(new Uint8Array(png), 'image/png'));
  for (const gone of ['tEXt', 'eXIf', 'tIME', 'Author']) assert.equal(cleanPng.includes(gone), false, gone);
  assert.ok(cleanPng.includes('IDAT') && cleanPng.includes('IEND'));
  const riff = (kind, body) => {
    const head = Buffer.alloc(8);
    head.write(kind, 0, 'ascii');
    head.writeUInt32LE(body.length, 4);
    return Buffer.concat([head, Buffer.from(body), body.length % 2 ? Buffer.alloc(1) : Buffer.alloc(0)]);
  };
  const vp8x = Buffer.alloc(10);
  vp8x[0] = 0x0c | 0x10;
  const chunks = Buffer.concat([riff('VP8X', vp8x), riff('VP8 ', Buffer.from([9, 9, 9])), riff('EXIF', Buffer.from('GPS here')), riff('XMP ', Buffer.from('<xmp/>'))]);
  const head = Buffer.alloc(12);
  head.write('RIFF', 0, 'ascii');
  head.writeUInt32LE(chunks.length + 4, 4);
  head.write('WEBP', 8, 'ascii');
  const cleanWebp = Buffer.from(scrubPicture(new Uint8Array(Buffer.concat([head, chunks])), 'image/webp'));
  assert.equal(cleanWebp.includes('GPS'), false);
  assert.equal(cleanWebp.includes('XMP '), false);
  assert.equal(cleanWebp.readUInt32LE(4), cleanWebp.length - 8, 'the container\'s size matches what is left');
  assert.equal(cleanWebp[20] & 0x0c, 0, 'the header no longer claims EXIF or XMP');
  assert.equal(cleanWebp[20] & 0x10, 0x10, 'other flags are kept');
});
