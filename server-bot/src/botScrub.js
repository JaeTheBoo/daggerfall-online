// @ts-check
// A picture with what it says about where and by whom it was taken taken out, before anyone can fetch it: a JPEG's
// EXIF, XMP, IPTC and comments (its orientation kept, so a phone photo still stands upright), a PNG's text and EXIF
// chunks, a WebP's EXIF and XMP. The pixels are never touched. A file whose structure cannot be followed is refused.

/** @param {Uint8Array[]} parts */
const joined = (parts) => {
  const out = new Uint8Array(parts.reduce((n, part) => n + part.length, 0));
  let at = 0;
  for (const part of parts) {
    out.set(part, at);
    at += part.length;
  }
  return out;
};

/**
 * The orientation an EXIF block names (1 to 8), or 0 for none: IFD0's tag 0x0112.
 * @param {Uint8Array} exif the APP1 segment's body after its "Exif\0\0"
 */
export function exifOrientation(exif) {
  if (exif.length < 8) return 0;
  const view = new DataView(exif.buffer, exif.byteOffset, exif.byteLength);
  const little = exif[0] === 0x49 && exif[1] === 0x49;
  if (!little && !(exif[0] === 0x4d && exif[1] === 0x4d)) return 0;
  const first = view.getUint32(4, little);
  if (first + 2 > exif.length) return 0;
  const entries = view.getUint16(first, little);
  for (let i = 0; i < entries; i++) {
    const at = first + 2 + i * 12;
    if (at + 12 > exif.length) return 0;
    if (view.getUint16(at, little) === 0x0112) {
      const value = view.getUint16(at + 8, little);
      return value >= 1 && value <= 8 ? value : 0;
    }
  }
  return 0;
}

/** A fresh APP1 segment holding only an orientation. @param {number} orientation */
function orientationSegment(orientation) {
  const tiff = [
    0x49, 0x49, 0x2a, 0x00, 0x08, 0x00, 0x00, 0x00, 0x01, 0x00, 0x12, 0x01, 0x03, 0x00, 0x01, 0x00, 0x00, 0x00,
  ];
  const body = [
    ...[0x45, 0x78, 0x69, 0x66, 0x00, 0x00],
    ...tiff,
    orientation,
    0x00,
    0x00,
    0x00,
    0x00,
    0x00,
    0x00,
    0x00,
  ];
  const size = body.length + 2;
  return new Uint8Array([0xff, 0xe1, size >> 8, size & 255, ...body]);
}

/** A JPEG without its metadata segments, or null for one whose segments cannot be followed. @param {Uint8Array} bytes */
function scrubJpeg(bytes) {
  const parts = [bytes.subarray(0, 2)];
  let orientation = 0;
  let at = 2;
  while (at + 4 <= bytes.length) {
    if (bytes[at] !== 0xff) return null;
    const marker = bytes[at + 1];
    if (marker === 0xff) {
      at++;
      continue;
    }
    if (marker === 0xd8 || marker === 0x01 || (marker >= 0xd0 && marker <= 0xd7)) {
      parts.push(bytes.subarray(at, at + 2));
      at += 2;
      continue;
    }
    const end = at + 2 + ((bytes[at + 2] << 8) | bytes[at + 3]);
    if (end > bytes.length) return null;
    const body = bytes.subarray(at + 4, end);
    if (marker === 0xe1) {
      // EXIF or XMP: only the orientation is kept, rewritten on its own
      const exif = String.fromCharCode(...body.subarray(0, 6)) === 'Exif\0\0';
      if (exif) orientation = exifOrientation(body.subarray(6)) || orientation;
    } else if (marker !== 0xed && marker !== 0xfe) parts.push(bytes.subarray(at, end));
    if (marker === 0xda) {
      // the scan's data runs to the end of the file
      parts.push(bytes.subarray(end));
      // after JFIF's own segment where there is one, where readers look for EXIF
      const place = parts[1]?.[0] === 0xff && parts[1]?.[1] === 0xe0 ? 2 : 1;
      if (orientation > 1) parts.splice(place, 0, orientationSegment(orientation));
      return joined(parts);
    }
    at = end;
  }
  return null;
}

/** The PNG chunks that carry words or EXIF about a picture rather than the picture. */
const PNG_NOTES = new Set(['eXIf', 'tEXt', 'zTXt', 'iTXt', 'tIME']);

/** A PNG without its text and EXIF chunks, or null. @param {Uint8Array} bytes */
function scrubPng(bytes) {
  const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  const parts = [bytes.subarray(0, 8)];
  let at = 8;
  while (at + 12 <= bytes.length) {
    const end = at + 12 + view.getUint32(at);
    if (end > bytes.length) return null;
    const kind = String.fromCharCode(...bytes.subarray(at + 4, at + 8));
    if (!PNG_NOTES.has(kind)) parts.push(bytes.subarray(at, end));
    if (kind === 'IEND') return joined(parts);
    at = end;
  }
  return null;
}

/** A WebP without its EXIF and XMP chunks, its header's flags and size set to match, or null. @param {Uint8Array} bytes */
function scrubWebp(bytes) {
  const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  const parts = [];
  let at = 12;
  while (at + 8 <= bytes.length) {
    const size = view.getUint32(at + 4, true);
    const end = at + 8 + size + (size % 2);
    if (end > bytes.length + (size % 2)) return null;
    const kind = String.fromCharCode(...bytes.subarray(at, at + 4));
    if (kind === 'VP8X') {
      const chunk = bytes.slice(at, Math.min(end, bytes.length));
      chunk[8] &= ~0x0c;
      parts.push(chunk);
    } else if (kind !== 'EXIF' && kind !== 'XMP ') parts.push(bytes.subarray(at, Math.min(end, bytes.length)));
    at = end;
  }
  const body = joined(parts);
  const head = new Uint8Array(12);
  head.set(bytes.subarray(0, 12));
  new DataView(head.buffer).setUint32(4, body.length + 4, true);
  return joined([head, body]);
}

/**
 * A picture's bytes with its metadata taken out, or null when its structure cannot be followed.
 * @param {Uint8Array} bytes @param {string} type one of the kinds the bot keeps
 */
export function scrubPicture(bytes, type) {
  if (type === 'image/jpeg') return scrubJpeg(bytes);
  if (type === 'image/png') return scrubPng(bytes);
  if (type === 'image/webp') return scrubWebp(bytes);
  return bytes;
}
