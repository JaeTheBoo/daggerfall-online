// dfo-net round 5, the dfo-ui-systems windows: the presses whose JS sends a request of its own, driven through the
// real JS and each request kept. The Collections page's Wear and Try again are the account flow's own presses
// (src/ui/collections/wardrobePart.js wearPress over src/ui/accountFlow.js): the flow is made over a fake fetch, its
// wardrobe set as the books say, and the press's function called. Writes systems/cases.json, read by
// crates/dfo-net/tests/net5_systems.rs; every other press of these windows stays on the client (the Rust table).
import { writeFileSync } from 'node:fs';
import { join } from 'node:path';

const BASE = 'https://acct.example';
const SESSION = { id: 'a1', name: 'Ada', kind: 'account', sessionId: 's1', secret: 'sec-1' };

export default async function systems(dir) {
  const ac = await import('../../../src/net/accountClient.js');
  const { AccountFlow } = await import('../../../src/ui/accountFlow.js');
  const { armoryKitPieces, armoryPieceOf, ARMORY_PIECES } = await import('../../../src/net/armoryLaw.js');

  const storage = () => {
    const m = new Map([[ac.SERVICE_KEY, BASE], [ac.SESSION_KEY, JSON.stringify(SESSION)]]);
    return { getItem: (k) => m.get(k) ?? null, setItem: (k, v) => { m.set(k, String(v)); }, removeItem: (k) => { m.delete(k); } };
  };
  const sent = [];
  const fetch = async (url, init = undefined) => {
    sent.push({ url, method: init?.method ?? 'GET', body: typeof init?.body === 'string' ? JSON.parse(init.body) : null });
    const h = { 'content-type': 'application/json' };
    return { ok: false, status: 503, headers: { get: (k) => h[k.toLowerCase()] ?? null }, json: async () => ({ error: 'server' }), text: async () => '{"error":"server"}' };
  };
  const asked = () => {
    const s = sent.splice(0);
    if (s.length !== 1) throw new Error(`one request expected, ${s.length} sent`);
    const { url, method, body } = s[0];
    if (!url.startsWith(BASE)) throw new Error(`off the service: ${url}`);
    return { kind: 'Account', method, path: url.slice(BASE.length), body };
  };

  const kit = 'b0000';   // the Eternal halo on the head (armoryLaw.js ARMORY_PIECES' codes)
  const worn = armoryKitPieces(kit);
  const wardrobe = { titles: ['lexicon', 'sprout'], title: 'lexicon', glyphs: ['staff', 'mod'], glyphsOff: ['staff'], aura: null, icon: 'lexicon', armory: kit };
  const books = {
    title: wardrobe.title, aura: wardrobe.aura, icon: wardrobe.icon, glyphs_off: wardrobe.glyphsOff,
    armory_slot: Object.fromEntries(ARMORY_PIECES.map((p) => [p.key, p.slot])),
    armory_worn: Object.fromEntries(Object.entries(worn).filter(([, k]) => k != null)),
  };
  const kinds = { title: ['Title', 'equip'], aura: ['Aura', 'wearAura'], armory: ['Armory', 'wearArmory'], icon: ['Icon', 'wearIcon'], glyph: ['Glyph', 'toggleGlyph'] };
  const wears = [['title', 'lexicon'], ['title', 'sprout'], ['aura', 'radiance'], ['icon', 'lexicon'], ['icon', 'witch'],
    ['glyph', 'staff'], ['glyph', 'mod'], ['armory', 'eternalhalo'], ['armory', 'burningcrown']];
  const cases = [];
  for (const [kind, key] of wears) {
    const flow = AccountFlow({ io: { fetch, base: BASE }, storage: storage() });
    flow.stage = 'in';
    flow.wardrobe = { ...wardrobe };
    const [rustKind, press] = kinds[kind];
    // wardrobePart.js wearPress: the armory's piece goes in its own slot
    await (kind === 'armory' ? flow[press](armoryPieceOf(key)?.slot, key) : flow[press](key));
    cases.push({ screen: 'collections', verb: 'Wear', args: [`kind=${rustKind}`, `key=${key}`], route: asked() });
  }
  const flow = AccountFlow({ io: { fetch, base: BASE }, storage: storage() });
  await flow.start();
  cases.push({ screen: 'collections', verb: 'Retry', args: [], route: asked() });

  writeFileSync(join(dir, 'cases.json'), JSON.stringify({ books, cases }, null, 1));
}
