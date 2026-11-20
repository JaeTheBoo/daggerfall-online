// Shared by the portb-scene parts: FNV-1a over raw bytes, a model's hashes, a canvas call recorder and the writer.
import { mkdirSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';

export function fnv(data) {
  const b = data instanceof Uint8Array ? data : new Uint8Array(data.buffer, data.byteOffset, data.byteLength);
  let h = 0x811c9dc5;
  for (let i = 0; i < b.length; i++) h = Math.imul(h ^ b[i], 0x01000193) >>> 0;
  return h.toString(16).padStart(8, '0');
}
const f32 = (a) => fnv(new Float32Array(a));
const u32 = (a) => fnv(new Uint32Array(a));
/** A model's arrays as hashes, its vertex count and its sub-meshes' [archive, record, start, primitives]. */
export const model = (m) => ({
  positions: f32(m.positions),
  normals: f32(m.normals),
  uvs: f32(m.uvs),
  indices: u32(m.indices),
  vertices: m.positions.length / 3,
  subMeshes: m.subMeshes.map((s) => [s.textureArchive, s.textureRecord, s.startIndex, s.primitiveCount]),
});
/** A 2D context that records each call as [name, ...args] and each set as ["=name", value]. */
export function recorder(extra = {}) {
  const calls = [];
  const ctx = new Proxy(
    {},
    {
      get: (_, k) => (k in extra ? extra[k] : (...a) => (calls.push([k, ...a]), undefined)),
      set: (_, k, v) => (calls.push([`=${String(k)}`, v]), true),
    },
  );
  return { ctx, calls };
}
export function write(name, value) {
  const out = join(dirname(fileURLToPath(import.meta.url)), '..', 'fixtures', 'portb-scene');
  mkdirSync(out, { recursive: true });
  writeFileSync(join(out, `${name}.json`), JSON.stringify(value));
}
