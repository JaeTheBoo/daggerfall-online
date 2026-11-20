// The UnityFS bundle reader (dfo_assets::unity_bundle) against src/formats/unity/unityBundle.js, over bundles built by
// test/unityFixture.mjs's writer (no mod's bytes): stored, LZ4 and multi-block containers, every raw and block format
// the reader decodes, a mip chain read at a capped size, a texture streamed from a .resS, and corrupt cuts. The bundles
// ride in the fixture as base64. Matched by crates/dfo-assets/tests/unitybundle.rs.
import { W, serializedFile, textAssetBody, unityFs, lz4Literals, RGBA_2x2, DXT5_4x4 } from '../../../test/unityFixture.mjs';
import { readUnityBundle, mipLevelFor, mipSpan, TEXTURE_FORMAT as F } from '../../../src/formats/unity/unityBundle.js';
import { fnv } from './_util.mjs';

/** unityFixture.mjs texture2dBody with a mip count, filter, wrap and an optional stream. */
function body(name, width, height, format, data, { mips = 1, filter = 0, wrap = 1, stream = null } = {}) {
  const le = true;
  const w = new W();
  w.str(name, le).i32(0, le).u8(0).align(4).i32(width, le).i32(height, le).i32(data.length, le).i32(format, le).i32(mips, le)
    .u8(0).u8(0).u8(0).u8(0).align(4).i32(0, le).align(4).i32(1, le).i32(2, le)
    .i32(filter, le).i32(1, le).f32(0, le).i32(wrap, le).i32(1, le).i32(1, le)
    .i32(0, le).i32(1, le);
  if (stream) w.i32(0, le).u32(stream.offset, le).u32(stream.size, le).str(stream.path, le);
  else w.i32(data.length, le).push(data).align(4).u32(0, le).u32(0, le).str('', le);
  return w.bytes();
}

const seq = (n, k = 7) => Uint8Array.from({ length: n }, (_, i) => (i * k + 3) & 255);
const DXT1_8x8 = seq(4 * 8, 29);
const BC7_4x4 = Uint8Array.from([0x40, 0xc0, 0xff, 0x03, 0xe0, 0x1f, 0x00, 0xfc, 0x07, 0xc0, 0x3f, 0x00, 0x00, 0x00, 0x00, 0x00]);

/** A container of a CAB and one .resS beside it (two nodes), stored. */
function withResS(cab, ress) {
  const data = new Uint8Array(cab.length + ress.length);
  data.set(cab);
  data.set(ress, cab.length);
  const info = new W();
  info.push(new Uint8Array(16)).i32(1, false).u32(data.length, false).u32(data.length, false).u16(0, false);
  info.i32(2, false).i64(0n, false).i64(BigInt(cab.length), false).u32(4, false).cstr('CAB-r');
  info.i64(BigInt(cab.length), false).i64(BigInt(ress.length), false).u32(0, false).cstr('CAB-r.resS');
  const ib = info.bytes();
  const h = new W();
  h.cstr('UnityFS').u32(7, false).cstr('5.x.x').cstr('2019.4.40f1').i64(0n, false).u32(ib.length, false).u32(ib.length, false).u32(0x40, false).align(16);
  h.push(ib).push(data);
  return h.bytes();
}

function bundles() {
  const mipped = new Uint8Array([...seq(8 * 8 * 4, 5), ...seq(4 * 4 * 4, 11), ...seq(2 * 2 * 4, 13), ...seq(4, 17)]);
  const objects = [
    { typeIndex: 0, body: body('rgba', 2, 2, F.RGBA32, RGBA_2x2, { filter: 1, wrap: 0 }) },
    { typeIndex: 0, body: body('argb', 3, 2, F.ARGB32, seq(24)) },
    { typeIndex: 0, body: body('rgb', 3, 3, F.RGB24, seq(27)) },
    { typeIndex: 0, body: body('alpha', 5, 1, F.Alpha8, seq(5)) },
    { typeIndex: 0, body: body('dxt1', 8, 8, F.DXT1, DXT1_8x8) },
    { typeIndex: 0, body: body('dxt5', 4, 4, F.DXT5, DXT5_4x4) },
    { typeIndex: 0, body: body('bc7', 4, 4, F.BC7, BC7_4x4) },
    { typeIndex: 0, body: body('mipped', 8, 8, F.RGBA32, mipped, { mips: 4 }) },
    { typeIndex: 1, body: textAssetBody('mod.dfmod', JSON.stringify({ ModTitle: 'Made', Files: ['a.png'] })) },
    { typeIndex: 1, body: textAssetBody('notes', 'plain text, two words') },
  ];
  const cab = serializedFile(objects);
  const ress = seq(64, 3);
  const streamed = serializedFile([{ typeIndex: 0, body: body('streamed', 4, 4, F.RGBA32, new Uint8Array(0), { stream: { offset: 0, size: 64, path: 'archive:/CAB-r/CAB-r.resS' } }) }]);
  const out = {
    stored: unityFs(cab),
    lz4: unityFs(cab, { lz4: true }),
    blocks: unityFs(cab, { lz4: true, blockSize: 37 }),
    ress: withResS(streamed, ress),
  };
  out.cut = out.lz4.subarray(0, out.lz4.length - 40);
  out.notunity = new TextEncoder().encode('UnityWeb\0 something else');
  return out;
}

function summary(bytes, maxTextureSize) {
  let b;
  try {
    b = readUnityBundle(bytes, { maxTextureSize });
  } catch (e) {
    return { error: String(e.message) };
  }
  const tex = b.textures.map((t) => {
    let img = null, error = null;
    try { img = t.rgba(); } catch (e) { error = String(e.message); }
    return { name: t.name, width: t.width, height: t.height, format: t.format, mipCount: t.mipCount, filterMode: t.filterMode, wrapU: t.wrapU,
      img: img && { width: img.width, height: img.height, data: fnv(img.data) }, error };
  });
  return {
    version: b.version, unityVersion: b.unityVersion, unityRevision: b.unityRevision, flags: b.flags,
    files: b.files.map((f) => [f.path, f.flags, f.size]),
    assets: b.assets.map((a) => ({ name: a.name, version: a.version, unityVersion: a.unityVersion, targetPlatform: a.targetPlatform, littleEndian: a.littleEndian,
      dataOffset: a.dataOffset, types: a.types.map((t) => t.classId), objects: a.objects.map((o) => [String(o.pathId), o.classId, o.byteStart, o.byteSize]), externals: a.externals })),
    textures: tex,
    textAssets: b.textAssets.map((t) => [t.name, fnv(t.bytes), t.text]),
  };
}

export default async function () {
  const all = bundles();
  const out = {};
  for (const [k, bytes] of Object.entries(all)) out[k] = { bytes: Buffer.from(bytes).toString('base64'), full: summary(bytes, Infinity), capped: summary(bytes, 3) };
  const mips = [];
  for (const [w, h, f, count] of [[8, 8, F.DXT1, 4], [64, 16, F.BC7, 7], [5, 3, F.RGB24, 3], [7, 7, F.Alpha8, 1], [9, 9, F.DXT5Crunched, 4]])
    for (const max of [Infinity, 32, 8, 4, 1]) {
      const tex = { m_Width: w, m_Height: h, m_TextureFormat: f, m_MipCount: count };
      const level = mipLevelFor(tex, max);
      mips.push([w, h, f, count, max === Infinity ? null : max, level, mipSpan(tex, level)]);
    }
  out.mips = mips;
  out.lz4lit = Buffer.from(lz4Literals(seq(300))).toString('base64');
  return out;
}
