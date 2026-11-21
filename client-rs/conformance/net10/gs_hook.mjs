// A module resolve hook (node:module register) for net10.fixture.mjs: the six feature hosts gsShadowHost.js imports are
// swapped for gs_stubs.mjs's recorders, so the fixture sees which host each frame reaches. Other importers keep theirs.
const HOSTS = ['./gsFoesHost.js', './gsMagicHost.js', './gsLootHost.js', './gsVitalsHost.js', './gsLedHost.js', './gsWearHost.js'];
export async function resolve(specifier, context, next) {
  if (HOSTS.includes(specifier) && context.parentURL?.endsWith('/src/scenes/gsShadowHost.js')) {
    return { url: new URL('./gs_stubs.mjs', import.meta.url).href, shortCircuit: true };
  }
  return next(specifier, context);
}
