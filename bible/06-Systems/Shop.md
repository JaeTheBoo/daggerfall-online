# Shop

The pause screen's shop: a violet gem at the end of the pause screen's row of marks opens a window of wares for the
account: cosmetics, and two scrolls that undo a character's choice (`06-Systems/Respec-Scrolls.md`). Every ware is bought with Aurum, and nothing is sold for money: Aurum is earned, not bought. This page
covers the shop's window, its first nine pre-alpha wares and how an order paid before the money sales ended lands. The full catalogue (tiers, bundles, the
featured carousel) is on `06-Systems/Storefront.md`, and Aurum on `06-Systems/Aurum.md`. Daggerfall Unity has no
accounts and no shop.

## How it works

**The window** (`src/ui/enhanced/enhancedShop.js`). Top to bottom: the title; the note, before any ware, in a gold frame
(the service's `SHOP_COSMETIC`; while a scroll is listed, a line that names the scrolls); a tab a category; a panel a ware; the account's line; and the foot (the Terms of Service). A panel shows the ware live: a title on its plate over the player's name, a glyph
moving, an aura on a stand-in figure drawn by the game's own aura pass (`src/render/auraPreview.js`). The press is Buy,
Owned with Wear or Take off, or why not (sign in, needs a username, not on sale, no longer sold).

**The pre-alpha nine** (`src/net/shopLaw.js` `SHOP_WARES`), each with a fixed bit on `players.shop_wares`:

| Ware | Kind | Aurum | Look |
|---|---|---|---|
| Genesis | title | 500 | the name on a plate of blue-violet fire (`src/ui/titleFlame.js`) |
| Origin | glyph | 200 | an ouroboros dragon biting its tail, a spark at its heart |
| Eternal | aura | 2,000 | a cape of blue-violet fire flowing on the back (`src/render/auraRing.js`) |
| The Eternal Set | armory | 2,000 | all five Eternal pieces below |
| Eternal halo, sigil, armlets, greaves, edge | armory | 600 each | the Aura Armory's Eternal line (`04-Characters/Aura-Armory.md`) |

A ware's bit is never renumbered: a stored bit is a sale that happened. What is on sale is the service's config,
`SHOP_ON_SALE` in `server-account/wrangler.toml`; taking an id off ends its sale, and buyers keep it.

**No money sales** (`src/net/shopLaw.js` `shopSellable`). The Aurum packs were the last wares sold for money. A pack is
never sold or shown, whatever `SHOP_ON_SALE` names, and the window has no Aurum section and no Get Aurum press. A Buy
link a player still holds opens the "Not on sale" page, and its press opens no checkout. The packs stay in `SHOP_WARES`
so their old orders still read.

**Orders paid before** (`server-account/src/shop.js`). Stripe's signed webhook (`/v1/shop/webhook`) still answers for
them: a paid checkout moves its order from open to paid and writes the receipt to the mailbox, in one guarded batch, so
a webhook told twice grants once. The amount must be the order's. A full refund or a dispute takes the grant back with a
letter; a dispute won gives it back. The webhook answers only while the account Worker holds `STRIPE_SECRET_KEY` and
`STRIPE_WEBHOOK_SECRET`.

## Rules

- **A shop panel beside the timer and mailbox, organised in categories, with a note that every item is cosmetic**
  (the owner). No line in the window, the service's pages or the receipt says where money goes.
- **Nothing is sold for real money, Aurum included** (the owner): every ware is priced in Aurum at $1 = 100 Aurum
  (`SHOP_AURUM_PER_DOLLAR`), and Aurum is earned.
- **The most expensive anything is $30 worth** (the owner): `SHOP_PRICE_CAP`, and its Aurum equal.
- **The Eternal Set at $20 worth, each piece at $6 worth** (the owner).
- **Every ware but the two respec scrolls is cosmetic**; what is held is read off the account's row at every ask, never the client's word.
- An order paid in money before the money sales ended is still granted, refunded and taken back as above.

## Code and tests

- `src/net/shopLaw.js` - the wares, prices, categories, caps
- `server-account/src/shop.js` - the refusing Buy pages, the webhook, grants and refunds
- `src/ui/enhanced/enhancedShop.js` - the window
- `src/ui/titleFlame.js`, `src/render/auraPreview.js`, `src/render/auraRing.js` - the faces
- `test/server/shop_service.test.js`, `test/ui/shop_window.test.js`, `test/server/shoplocal.test.js`
- `tools/pauseShopProbe.mjs` - the window in a browser

## Open

- The Terms of Service and Privacy Policy do not name the shop; their words are the owner's.
- Stripe Tax, a refund policy and emailed receipts are the owner's Stripe settings.
- iDEAL's scheme asks a seller outside the Netherlands to show its business registration on its site.
- The shop's words are English in every language until the translation pipeline drafts them.
