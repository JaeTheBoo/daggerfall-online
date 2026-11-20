// Prints the numbers crates/dfo-render pins its window light port to. Run from the repo root: node client-rs/conformance/render/window-light.pins.mjs
const W = await import(process.cwd() + '/src/render/windowLight.js');
const fnv = (b) => { let h = 0xcbf29ce484222325n; for (const x of b) { h ^= BigInt(x & 255); h = (h * 0x100000001b3n) & 0xffffffffffffffffn; } return '0x' + h.toString(16); };
const f32h = (a) => fnv(new Uint8Array(Float32Array.from(a).buffer));
const P = W.WindowLightPass.prototype;
const rec0 = () => ({ c: [0, 0, 0], U: [0, 0, 0], V: [0, 0, 0], nf: [0, 0, 0], uv: [0, 0, 0, 0], src: [0, 0, 0], gobo: [0, 0, 0], spill: [0, 0, 0], kind: 0, layer: 0, reach: 0, area: 0, halfDiag: 0, beam: false });
// an aperture: tile (3, 1), origin, u span 2 m along x, v span 2.5 m up, normal +z, full cover
const ap = Float32Array.from([3, 1, -6, 0.5, 4, 2, 0, 0, 0, 2.5, 0, 0, 0, 1, 0, 0, 1, 1]);
const m = Float32Array.from([0.8, 0, 0.6, 0, 0, 1, 0, 0, -0.6, 0, 0.8, 0, 10, 0, -5, 1]);
const box = [0.1, 0.2, 0.9, 0.85];
const nrm = [0.6, 0, 0.8];
const self = { _lt: rec0(), _whole: rec0(), keepNear: false, _aperture: P._aperture };
const c = { ap, k: 0, s: { m }, mask: { box, layer: 5 }, t: { curtains: [[0.3, 0.7]], nrm, cent: [1, 2, 3] }, j: 0 };
const l = P._lampLight.call(self, c, [1, 0.8, 0.5], 0.75);
const out = new Float32Array(28);
W.writeWindowLight(out, 0, l);
const bx = new Float32Array(12);
W.windowLightBox(l, true, bx, 0);
const maskAt = (u, v) => Math.min(1, Math.max(0, u * 0.5 + v * 0.25));
const atten = (d, r) => { const a = Math.min(1, Math.max(0, 1 - d / r)); return a * a; };
const pts = [[9, 1, -2], [12, 0.2, 2], [8, 0, 1], [10, 3, -8]].map((p) => W.windowLightAt(out, p, [0, 1, 0], maskAt, atten));
console.log(JSON.stringify({ rec: Array.from(out), box: Array.from(bx), pts }));
// sun light
const sl = P._sunLight.call(self, { ...c }, [-0.5, 0.6, -0.62], 0.9, 0.3, [1, 0.9, 0.7], [0.3, 0.4, 0.6], false, 1);
const so = new Float32Array(28);
W.writeWindowLight(so, 0, sl);
const sb = new Float32Array(12);
W.windowLightBox(sl, sl.beam, sb, 0);
console.log(JSON.stringify({ rec: f32h(so), box: Array.from(sb), at: W.windowLightAt(so, [5.1, 0, -2.94], [0, 1, 0], maskAt, atten) }));
// rows
const N = 6, aps = new Float32Array(N * 18);
for (let j = 0; j < N; j++) { const tx = j < 4 ? j : j + 3; aps.set([tx, 1, -6 + 2 * tx, 0.5, 4, 2, 0, 0, 0, 2.5, 0, 0, 0, 1, 0, 0, j === 5 ? 0.5 : 1, 1], j * 18); }
const t = { street: [true, false, true, true, true, true], curtains: [false, false, true, false, false, false], nrm: Array(N).fill([0, 0, 1]).flat(), cent: Array.from({ length: N * 3 }, (_, i) => i * 0.1) };
const rows = W.cellRows(aps, 0, t);
console.log(JSON.stringify(rows.map((r) => [r.js, r.states, r.lit])));
const row = rows.find((r) => r.js.length > 2);
const selfR = { _rt: rec0(), _v: [0, 0, 0] };
const cr = { row, s: { m }, sub: { ap: aps, cells: [0, 0, 0, 0, 0, N] }, ci: 0, t: { ...t, nrm: Array(N).fill([0.6, 0, 0.8]).flat() }, mask: { box } };
P._rowRecord.call(selfR, cr);
const rb = new Float32Array(12);
const eye = [14, 1.6, 6];
console.log(JSON.stringify({ rec: Array.from(row.rec), box: Array.from(row.box), ha: row.ha, pu: row.pu }));
const frame = [14, 1.6, 6, 3, 1.1, 0.9, 0.5, 40];
console.log(JSON.stringify([[9, 0, 2], [12, 0, 4], [7, 0.5, 1]].map((p) => W.windowRowAt(row.rec, frame, p, [0, 1, 0], maskAt, atten))));
// masks
const mw = 8, mh = 6, col = new Uint8ClampedArray(mw * mh * 4);
for (let y = 0; y < mh; y++) for (let x = 0; x < mw; x++) { const i = (y * mw + x) * 4; col[i] = x > 1 && x < 6 && y > 0 && y < 5 && x !== 4 ? 255 : 0; col[i + 3] = (x + y) % 3 ? 255 : 0; }
const mk = { colors: col, width: mw, height: mh };
console.log(JSON.stringify({ box: W.maskBoxOf(mk), layer: fnv(W.maskLayerOf(mk)), alpha: fnv(W.maskLayerOf(mk, true)), holes: fnv(W.holesOf(mk).colors) }));
console.log(JSON.stringify({ share: [0, 0.01, 0.05, 0.1, 0.2].map((y) => W.wlDayShare({ sunDir: [0, y, 0] })), glow: W.wlGlowGain(0.3), fade: [10, 57.6, 60, 72, 80].map((d) => W.wlFade(d, 72)), curtain: W.WL_ROW_CURTAIN, base: W.WL_ROW_BASE }));
{
  const gl = new Proxy({}, { get: (_, k) => (typeof k === 'string' && /^[A-Z_0-9]+$/.test(k) ? 1 : () => ({})) });
  const pass = new W.WindowLightPass(gl, { activeTexture() {} });
  pass.keepNear = false;
  const mm = { colors: col, width: mw, height: mh };
  pass.addMask('a', mm);
  pass.addMask('b', mm, true);
  const cands = [];
  for (let i = 0; i < 150; i++) {
    const a = Float32Array.from([i % 5, 1, -1 + (i % 7) * 0.5, 0.5 + (i % 3), -i * 0.6, 1.5, 0, 0, 0, 2, 0, 0, 0, 1, 0, 0, 1, 1]);
    const ang = i * 0.37, mtx = Float32Array.from([Math.cos(ang), 0, Math.sin(ang), 0, 0, 1, 0, 0, -Math.sin(ang), 0, Math.cos(ang), 0, i * 0.2, 0, -i * 0.3, 1]);
    cands.push({ d: 3 + i * 0.55, mask: pass.masks.get(i % 2 ? 'a' : 'b'), ap: a, k: 0, s: { m: mtx }, t: { curtains: [i % 4 === 0 ? [0.3, 0.6] : null], nrm: [Math.sin(ang), 0, Math.cos(ang)] }, j: 0 });
  }
  globalThis.__cands = cands;
  let take = 150; pass._buildPending = (kind, eye, cand) => { for (const c of cands.slice(0, take)) cand.push(c); return take; };
  const persp = (fov, asp, n, f) => { const t = 1 / Math.tan(fov / 2); return [-t / asp, 0, 0, 0, 0, t, 0, 0, 0, 0, (f + n) / (n - f), -1, 0, 0, (2 * f * n) / (n - f), 0]; };
  const proj = persp(1.2, 16 / 9, 0.05, 500), view = [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, -1.6, 0, 1];
  const res = [];
  for (const [now, tk] of [[1000, 150], [1100, 40], [1400, 150]]) {
    take = tk;
    const n = pass.frame({ kind: 'street', eye: [0, 1.6, 0], view, proj, now, lamp: [1, 0.8, 0.5], glass: () => 'window' });
    res.push({ n, count: pass.count, cut: pass._cuts.street, data: f32h(pass.data.subarray(0, pass.count * 28)), boxes: f32h(pass.boxes.subarray(0, pass.count * 12)), total: pass.space.total, grid: fnv(new Uint8Array(pass.space.grid.buffer)), far: Array.from(pass.farData.subarray(127 * 28, 127 * 28 + 8)), layers: Array.from(pass.masks.values()).map((k) => k.layer) });
  }
  pass.setOutside({ sunDir: [-0.4, 0.5, -0.77], sunColor: [1, 0.9, 0.8], sunScale: 0.8, moonDir: [0, 1, 0], moonColor: [0.5, 0.5, 0.7], moonScale: 0.2, sky: [0.3, 0.4, 0.6] });
  take = 90;
  const n = pass.frame({ kind: 'inside', eye: [0, 1.6, 0], view, proj, now: 2000, shadows: true, glass: () => 'glass', dayOnly: true });
  res.push({ n, count: pass.count, cut: pass._cuts.inside, data: f32h(pass.data.subarray(0, pass.count * 28)), boxes: f32h(pass.boxes.subarray(0, pass.count * 12)), total: pass.space.total, grid: fnv(new Uint8Array(pass.space.grid.buffer)) });
  console.log(JSON.stringify(res));
}
