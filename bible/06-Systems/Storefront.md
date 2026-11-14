# Storefront

The in-game shop: cosmetic wares bought with Aurum (`06-Systems/Aurum.md`) - kill effects, portal skins, mount looks,
name visuals (titles and glyphs), profile icons, auras, the Aura Armory's Eternal set and bundles - with a rotating
carousel of featured wares. Money buys only Aurum packs. The player opens it from the pause screen's gem; wares are
worn from the profile's slots. The season pass (the Folios) is the shop's first section and has its own page
(`06-Systems/Battle-Pass.md`). DFU has no accounts, shop or cosmetic effects.

## How it works

**The catalogue** (`src/net/shopLaw.js` `SHOP_WARES`). Sections in order: Folios, Daily Deals, Kill Effects, Portal
Skins, Mounts, Name Visuals, Profile Icons, Auras, Aura Armory, Bundles, Aurum. Each ware has a tier (Standard, Premium,
Exclusive) shown on its panel; the pre-alpha wares keep a Pre-alpha mark. Prices in Aurum:

| Ware | Standard | Premium | Exclusive |
| --- | --- | --- | --- |
| Kill effect | Ashen Shatter 500 | Voidrend 1,000 | Daedric Pyre 1,500 |
| Portal skin | Runic Stone 800 | Daedric Stone 1,300 | Aetheric Stone 2,000 |
| Mount look | Spectral Steed 1,000 | Dawnfire Charger 1,500 | Daedric Warhorse 2,500 |
| Title | Dawnbringer 400 | Voidwalker 700 | Eternal Champion 1,000 |

| Bundle | Price | Gives |
| --- | --- | --- |
| Daedric Champion | 2,800 | Daedric Dominion aura, Daedric Pyre, Eternal Champion, Oblivion Sigil |
| Portal Master | 2,000 | Daedric Stone, Daedric Dominion aura, Gate Sigil |
| Lord of Oblivion | 3,000 | Daedric Warhorse, Daedric Stone, Daedric Dominion aura, Daedric Pyre |

The Daedric Dominion aura, the Oblivion Sigil and the Gate Sigil are sold only inside a bundle (`alone: false`).

**Held wares.** The first nine wares are bits on `players.shop_wares`; every later one is held by id in
`players.shop_held` (`shopHeldIds` reads both). A bundle or the Eternal Set holds everything it gives. A ware is not
sold again once it, or everything it gives, is held. A giver costs its price times the share of its worth not yet held,
never under 50 Aurum.

**Payments taken back.** An order made for money keeps its credit (`shopCreditOf`). A refund or dispute takes off what
that order alone covered, marking it `-<id>` in `shop_held` (`shopLostOf`). A Stripe page left open at a price that
moved, or for a ware now held, is refunded in full by the service (`server-account/src/shop.js` `refundPost`); the
order stays `refund_owed` until Stripe takes it.

**Featured and limited.** `SHOP_ON_SALE` (`server-account/wrangler.toml`) names what sells. `SHOP_FEATURED` names what
the carousel shows and when: `<ware> <from> <to>` in UTC, with `limited` for a ware sold only inside its window. A
window only features; only `limited` holds a sale back (`shopSellable`), and the deploy marks none limited. A limited
ware before its first window is not on the card (`shopDropped`). Dates read strictly; a line that does not read whole
shuts that ware's sale.

**Kill effects** (`src/render/killFx.js`). Where a foe the player's own blow killed falls, the body burns away in the
effect's colour while the effect bursts; the corpse and loot stay. Each host's magic engine (`src/scenes/hostMagic.js`)
steps and draws it. Each look has its own sound.

**Portal skins** (`src/scenes/portalFx.js`, art `src/scenes/portalSkins.js`). Every portal of the player's: companions'
arrivals and leavings, a spared revenant's rise, the Portal Stone's gate and an Elite Breach call. A peer's portals
wear the peer's skin, from its token.

**Mount looks.** Worn by the horse the player rides as a fifth part of its look (`src/systems/horse/horseCoats.js`): the
Spectral Steed, the Dawnfire Charger, the Daedric Warhorse and the Brass Automaton. On the Courser - the 3D horse, the
forged ride and the forge's horse under a rider - each is a material of its own with its own pieces and glow
(`06-Systems/Horse-Coats.md`, "The shop's mount looks"). Daggerfall's own pictures (the riding picture, the class
riders, the standing horse) are painted by the horse's own shading (`src/systems/horse/mountPaint.js`), the riders
masked so only the horse is painted. The coat returns when the look is removed. A look
rides no wire of its own: each screen lays a rider's look from its token (`src/systems/horse/mountLook.js`); its ambient
bursts use the kill effects' engine (`src/systems/horse/mountFx.js`). A look is laid on the game's own horse, never on
a picture the player replaced (`10-UI/Replacements.md`).

**Name visuals.** Three titles on animated plates (`src/ui/titleFlame.js`), and the bundle glyphs.

**The window** (`src/ui/enhanced/enhancedShop.js`). The proceeds' disclaimer, then the carousel: a featured ware large
and live, turning every `CAROUSEL_TURN_MS` (8 s), never while pointed at, focused, paused, out of sight or under reduced
motion. Then each section's panels with live stages: the player's own figure wearing the ware
(`src/render/effectStage.js`; a mount look on the forge's horse from the side, or Horse Cart and Cargo's with the DFO
Online art switch off, `src/ui/mountPreview.js`), or a bundle's
pieces as emblems (`src/ui/wareArt.js`). A panel shows tier, featured window and the price this account pays, with the
list price struck where it is less. Every surface carries its Enhanced Plus kit role, so themes and the Grimoire dress
it. The account is read again at every open (`shopReread`), and only the card's wares are listed (`shopListed`); with no
card the Folios stand alone.

**The Courier's Cabinet** (`src/net/discordShopLaw.js` `SEAL_WARES`) is a second shop. It is in Discord, not in this
window. It sells for Seals, which players earn by playing the games in Discord. Seals cannot be bought with money or
traded, and they never become Aurum, gold or items. The Cabinet alone sells these wares: the Courier of the Veil
title, the Eltheric Tide and Veilwake auras, the Courier's Seal glyph, The Courier and Tide Compass icons, and the
Aura Armory's Tidebound pieces, one at a time or as a set. A ware belongs to the account as soon as it is bought. The
service keeps it in `players.discord_wares` (migration 0219), and `server-account/src/titles.js` `cabinetKeys` counts
it as held. The game then draws, signs and lists it like any other ware. The Collections page names the Cabinet as
its source. The Cabinet in Discord shows each ware drawn by these same painters (`src/journalKit/cabinetPreview.js`,
`Journal-Activity.md`).

**The Cabinet's looks.** Each aura has a look of its own, not shared with any aura made for one player
(`src/render/auraRing.js`). Eltheric Tide: rings of sea-green light spread slowly out from the feet, and a few motes of
foam rise (`tideRingAt`). Veilwake: a pale blue mist covers the ground at the feet and wraps the legs, and wisps drift
round the body. The wisps trail behind a player who moves (`veilTrailOf`). The title sits on a plate of sea-green
light. The glyph is a red wax seal with a quill pressed into it. The Tidebound pieces have shapes of their own, not the
Eternal set's (`Aura-Armory.md`): sea-glass beads with spray, a nautilus shell, coiling water, surf and a rippling
Edge.

**The profile** has Kill effect, Portals and Mount slots. A ware not held can be tried on; one held is worn.

**Others' effects** (Features: all, near, none) chooses whose kill effects and mount looks are drawn
(`src/net/peer/peerEffects.js` `othersEffectShown`).

## Rules

- Nothing costs more than $30 (the owner): `SHOP_PRICE_CAP`, and `SHOP_AURUM_CAP` at `SHOP_AURUM_PER_DOLLAR` (100).
- Nothing costs money but Aurum packs (the owner).
- Every item is cosmetic and gives no power in the game; renown is power, so nothing sells it.
- Portal skins apply to both companion and Portal Stone portals; kill effects are worn from the profile (the owner).
- A setting hides the shop, off by default (the owner): `port:shopHidden` in `src/systems/uiPrefs.js`. On, the pause
  screen draws no gem. Aurum, items and the Folios are untouched.
- Admins hold every shop item, always (the owner): `server-account/src/titles.js` `holdsAll`. Nothing held is sold to
  an Admin; Aurum packs still sell. Admins hold the Courier's Cabinet's wares too.
- Seals are earned by play in Discord alone, never bought with money and never traded (the owner).
- Every ware is timed by the owner through `SHOP_FEATURED`; open all: a window never holds a sale back (the owner).
- Online, the token carries `fx`, the effects kit: kill, portal and mount, `0` for none (`src/net/effectLaw.js`), so
  nobody can show an effect they do not own. The pose carries the kill count, place and body height (`xk`, `xp`, `xh`).
  A kill is told within `KFX_FAR_M` (45 m) and a peer's plays only within `KILL_FX_PEER_M` of its drawn feet.
- Reduced motion dims the flashes and stops the try-on loop.

## Code and tests

- `src/net/shopLaw.js` - wares, prices, holding, sale and featuring
- `server-account/src/shop.js` - checkout, grants, refunds
- `src/ui/enhanced/enhancedShop.js` - the window and carousel
- `src/render/killFx.js`, `src/scenes/portalFx.js`, `src/scenes/portalSkins.js` - effects and skins
- `src/systems/horse/mountPaint.js`, `src/systems/horse/mountLook.js`, `src/systems/horse/mountFx.js` - mount looks
- `src/systems/horse/horseTexelDye.js`, `src/systems/horse/horsePortrait.js` - the looks on the Courser, the preview
- `src/net/effectLaw.js`, `src/net/peer/peerEffects.js`, `src/net/peer/peerFx.js` - the effects on the wire
- `test/server/shop_service.test.js` - every ware under the cap; checkout and holding
- `test/server/storefront_service.test.js` - featured windows, open all, the demand
- `test/net/storefront_wireaudit.test.js` - kills and kits on the wire
- `test/render/killfx.test.js`, `test/scenes/portalskins.test.js`, `test/ui/storefront_badges.test.js` - rendering
- `test/ui/shop_hide.test.js`, `test/ui/shop_untold.test.js` - hiding, re-reading, only the card's wares
- `test/server/admin_all_storefront.test.js` - Admins hold it all
- `src/net/discordShopLaw.js`, `test/net/courierscabinet.test.js` - the Courier's Cabinet's wares, held and drawn

## Open

- Not built: housing furniture, textures, themes and decorations (they need new art and an entitlement the decor
  service does not check, and a home's look is free by design); Name Change (an open question for the owner); consumable
  bundles (every consumable is power).
- The relay floor: a relay older than the one that reads the current tokens' glyph and effect claims refuses some
  tokens; roll the account service back first and wait for its tokens to lapse.
