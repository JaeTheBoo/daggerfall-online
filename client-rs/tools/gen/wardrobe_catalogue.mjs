const m = await import(process.argv[2]);
const out = {};
for (const kind of m.WARDROBE_KINDS) {
  out[kind] = m.wardrobeEntries(kind).map((e) => ({
    key: e.key, name: m.wardrobeName(kind, e.key), src: e.src, avail: e.avail, how: e.how(),
    look: e.look ? e.look() : null, note: e.note ? e.note() : null, with: e.with ?? [], via: e.via ?? null,
    scope: e.scope ?? null, season: e.season ?? null,
  }));
}
const ql = {};
for (const kind of ['title']) for (const e of out[kind]) { const l = m.questlineOf(e.key); if (l) ql[e.key] = l.id; }
console.log(JSON.stringify({ out, sources: m.WARDROBE_SOURCES.map(([id, w]) => [id, w()]), ql }));
