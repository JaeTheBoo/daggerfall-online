// @ts-check
// Discord's word on the player's role, gone stale in play where the account service could not renew it (the role
// gone, no token kept, Discord not answering): the sign-in card over the game, saying "Sign in with Discord again to
// keep playing." The game is left as it stands and the session stays stored until the card's sign-in replaces it;
// the page's next token mint then goes on with the new one. The account service decides; this only offers the way.
import { AccountFlow } from './accountFlow.js';
import { accountCard } from './enhanced/enhancedAccount.js';
import { injectEnhancedStyle } from './enhanced/enhancedStyle.js';
import { serviceBase } from '../net/accountClient.js';
import { appStorage } from '../systems/appStorage.js';

/** The overlay's element id: one at a time. */
export const DISCORD_AGAIN_ID = 'discord-again';
/** How long a card the player closed stays closed while the service keeps refusing, ms. */
export const DISCORD_AGAIN_QUIET_MS = 120_000;

/**
 * The prompt: `heard()` is the account service's `discord-again`, from any call (net/accountClient.js
 * onDiscordAgain). It opens the card unless one is up already: its own, or an account card the menu shows, which
 * offers Discord by itself. True when it opened one.
 * @param {{ doc?: any, storage?: any, flowOf?: (onChange: () => void) => any, card?: typeof accountCard, now?: () => number }} [opts]
 */
export function discordAgainPrompt({
  doc = globalThis.document,
  storage = appStorage(),
  flowOf = (onChange) => AccountFlow({ io: { fetch: (/** @type {any} */ u, /** @type {any} */ i) => globalThis.fetch(u, i), base: serviceBase(storage) }, storage, onChange }),
  card = accountCard,
  now = () => Date.now(),
} = {}) {
  /** @type {{ mount: any, flow: any, drawn: any } | null} */
  let shown = null;
  let quietUntil = -Infinity;
  const close = (/** @type {boolean} */ byPlayer = false) => {
    if (!shown) return;
    const { mount, drawn } = shown;
    shown = null;
    if (byPlayer) quietUntil = now() + DISCORD_AGAIN_QUIET_MS;
    try { drawn?.off?.(); } catch { /* the card's own listener; the overlay goes either way */ }
    mount.remove?.();
  };
  const heard = () => {
    if (shown || !doc?.body || now() < quietUntil) return false;
    if (doc.querySelector?.('.card.acct')) return false;
    const at = { mount: /** @type {any} */ (null), flow: /** @type {any} */ (null), drawn: /** @type {any} */ (null) };
    // the card's own sign-in lands it on `in`: the new session is stored, and the game goes on under it
    at.flow = flowOf(() => {
      if (shown !== at) return;
      if (at.flow?.stage === 'in') close();
      else at.drawn?.paint();
    });
    try { injectEnhancedStyle(doc); } catch { /* an unstyled card still signs in */ }
    at.mount = doc.createElement('div');
    at.mount.id = DISCORD_AGAIN_ID;
    // over the game's panes and its menus, under the asset picker (scenes/dataSource.js ASSET_PICKER_Z)
    if (at.mount.style) at.mount.style.cssText = 'position:fixed;inset:0;z-index:39;display:flex;align-items:center;justify-content:center;background:rgba(0,0,0,0.35)';
    shown = at;
    at.flow.discordAgain();
    at.drawn = card(doc, at.flow, { onClose: () => close(true) });
    if (at.drawn.root?.style) at.drawn.root.style.cssText = 'max-width:440px;width:calc(100% - 32px);margin:0';
    at.mount.append(at.drawn.root);
    doc.body.append(at.mount);
    try { doc.exitPointerLock?.(); } catch { /* the cursor is needed for the card's button */ }
    return true;
  };
  return {
    heard,
    close: () => close(true),
    /** The card's flow while it shows, else null. */
    get flow() { return shown?.flow ?? null; },
    get shown() { return !!shown; },
  };
}
