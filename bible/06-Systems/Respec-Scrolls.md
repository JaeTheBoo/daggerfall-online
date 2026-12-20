# Respec Scrolls

Two scrolls, bought with Aurum, let a character undo a choice. The **Profession Scroll** (green) takes back one craft
the character specializes in: back to rank 50, its place freed for another craft. The **Mastery Scroll** (red) undoes
one mastered skill: the skill goes back to 100, and the levels it earned past 100 are taken back. Each is an item a
character reads from the pack. DFU has neither: it has no crafts past 50, no masteries and no account currency.

## How it works

**The shop** (`src/net/shopLaw.js`). Each scroll is a ware of kind `scroll` in the **Scrolls** section, the last tab:
the Profession Scroll at 1,000 Aurum and the Mastery Scroll at 1,500. A scroll is bought again and again and never
held (`shopConsumable`), so `shopOwns` never says owned and an Admin buys one as anyone does. Its panel shows the
scroll's picture and the tag "Sent to your mailbox, for one character". A scroll off sale is not on the card at all
(`server-account/src/shop.js`), and the shop's note names the scrolls only while one is listed.

**The buy** (`server-account/src/aurum.js` `buyScroll`). The page names each buy with a 16-hex id
(`src/ui/accountFlow.js`). One batch writes the ledger line (kind `scroll`, ref `<ware>:<buy id>`) only while the
balance covers the price, and posts a letter from The Developers holding the scroll (`server_post`, batch
`scroll-<kind>-<buy id>`). A buy asked again under its id is answered with nothing spent. The page keeps the id until
the service answers, so a lost answer is never a second charge. After a buy the shop asks the mailbox to read again.

**The item** (`src/net/scrollLaw.js`, `src/systems/scrolls/scrolls.js`). Templates 2100 and 2101, group
`UselessItems2`. Each is bound and pack-only: never sold, traded, dropped, stored or lost to a death. It weighs
nothing, sells for nothing and stacks with its own kind. The item law reads both rows headless, on the relay
too (`src/systems/item/lawLeafRows.js`). A claim from the mailbox puts the scroll in the pack of the character played.

**The pictures** (`src/world/scrollArt.js`). Both are a rolled scroll from Ravenmore's Fantasy Icon Pack, its cord
green on the Profession Scroll and red on the Mastery Scroll (`vendor/ravenmore-icons`). `tools/ravenmoreScrolls.mjs`
makes them from the pack's icon: turned to lie flat, shrunk to Daggerfall's scroll icon size with hard edges, and the
cord painted. The game fetches each when first asked and snaps it to the player's ART_PAL.COL with no added grain.
They stand under pseudo-archive 38371, records 0 and 1. The About screen credits the pack.

**A Profession Scroll read** (`src/scenes/profScrollHost.js`, `src/ui/professions/profScrollPress.js`). On the
Professions page, a craft that holds a place past rank 50 shows a press while the pack holds a scroll, a home holds the
character, and the account service reads scroll vouchers (its state says `scrolls`). The first press says what a read
does; the second reads. The home takes one scroll (`profScroll`, a craft act the judge runs) and answers a voucher for
that read alone (`src/net/scrollVoucher.js`). The page then asks `POST /v1/prof/scroll` with the voucher.

**The reset** (`server-account/src/profScroll.js`). One batch writes the read's row (`prof_scroll_reads`), sets a track
past rank 50 to rank 50's XP on its own curve, removes the craft's place (`prof_places`), and clears its rank-100 choice, that choice's
trial and free change, and a change waiting at 100. Rank 50's choice stays. If the lower Craft points no longer pay for
the character's Firmament, the same batch clears it at no cost (`firmamentKeptWithin`). A read asked again answers as
made.

**A refused read.** A craft that holds no place, or a gathering track, is refused. The read's row is written unmade, so
its voucher pays for nothing later, and the answer carries the service's signed refusal (`rs`). On it the home gives the
scroll back once (`profScrollBack`). The home keeps the 16 newest reads it took a scroll for (`held.ps`).

**A read is never lost.** The page keeps each read on the device until it ends, with its own act id and read id. A
lost or late answer, or a reload, asks again under the same ids. The home answers a read it kept from what it kept,
even after its list of money acts let the id go, so a read never takes a second scroll. A read the service cannot
answer is asked on each press, up to eight times.

**A Mastery Scroll read** (`src/ui/scrolls/masteryScrollPanel.js`). On the Master Skills page, a mastered skill shows a
**Read scroll** press while the pack holds a scroll and a home holds the character. The press opens the read under the
skill's row. It says what the read undoes, the specialization it clears, and the level and maximum health the character
keeps or loses. Where levels go back, the player chooses the attribute points to give back: one attribute a row, its
value shown, a minus to lower it and a plus to raise it back. The read asks once more, then goes to the realm as
`masteryScroll`, a craft act the judge runs. Only the enhanced menu shows the press.

**The undo** (`src/systems/scrolls/masteryScroll.js`). The skill leaves the masteries and goes back to 100. Its
practice past 100 is cleared, and so is a specialization whose pair holds it. The stored level-up sum loses what the
skill's climb past 100 adds to it now. Each level above the one that sum earns is taken back, with the maximum health
that level's seeded roll added, at the Endurance held now (`levelRollsAt`). A level earned again rolls the same. The
freed slot takes a new mastery as any open slot does.

**The give-back.** Each level taken back gives back its five attribute points, and the player chooses them. No
attribute goes below its class's base (`attributeFloors`). Where the attributes hold fewer points above those floors,
the pool is that smaller count. The judge works out the plan again from the save. It refuses a read whose level count
(`n`) or points (`s`) differ, so a page left open over a raise gives back nothing wrong. The act takes 44 levels and
220 points at most.

**On sale.** Both wares are on `SHOP_ON_SALE` in `server-account/wrangler.toml`, which every realm's config is made
from. The Master Skills texts say that only a Mastery Scroll can undo a mastery: the page's lead and its description
(`MASTER_SKILLS_ABOUT`), and the mastery choice's box (`masteryChoiceRows`).

## Rules

- Aurum buys the two scrolls; no cash shop is tied to Aurum (the owner).
- The Profession Scroll costs 1,000 Aurum and the Mastery Scroll 1,500 (the owner).
- A level the Mastery Scroll takes back gives back its five attribute points, and the player chooses them (the owner).
- The scrolls are green for professions and red for masteries, Daggerfall's own art repainted, never drawn anew (the
  owner).

## Code and tests

- `src/net/scrollLaw.js`: the scrolls, their law rows, the buy id and the record the service posts.
- `src/systems/scrolls/scrolls.js`: the rows registered with names and pictures, and the card's lines.
- `src/world/scrollArt.js`: the two pictures; `tools/ravenmoreScrolls.mjs` makes them from the pack's icon.
- `server-account/src/aurum.js` `buyScroll` and its letter (`scrollLetter`); `server-account/src/staffShop.js` counts
  each buy under its ware.
- `test/systems/scrolls/scrolls.test.js`: the law, the shop wares, the item and the art.
- `test/server/scroll_buy.test.js`: the buy, a retry, the refusals, an Admin's buy, the staff count, the page's id
  and the letter.
- `src/net/scrollVoucher.js`: a read's voucher and the service's refusal, each signed for one read of one character.
- `src/systems/scrolls/scrollActs.js`, `server/src/scrollActs.js`: the read and the give-back, the judge's rules and
  the home's own part.
- `server-account/src/profScroll.js`, `server-account/src/firmament.js` `firmamentKeptWithin`: the reset and its
  Firmament.
- `src/scenes/profScrollHost.js`, `src/ui/professions/profScrollPress.js`: the page's read and its press.
- `test/systems/scrolls/scrollread.test.js`: the voucher, the rules, the kept reads and the press.
- `test/server/prof_scroll_service.test.js`: the reset, a repeat, the refusals and the Firmament.
- `test/server/charhome_scrolls.test.js`: the acts over the real vault, judge and service.
- `test/scenes/profscrollhost.test.js`: the page's read, a refused one, a lost, late or reloaded one.
- `src/systems/scrolls/masteryScroll.js`: the Mastery Scroll's plan, its give-back and its read, the judge's rule.
- `src/ui/scrolls/masteryScrollPanel.js`: the Master Skills page's press and read.
- `test/systems/scrolls/masteryscroll.test.js`: the plan, the read, a level earned again, the refusals and the act's
  bounds.
- `test/server/charhome_masteryscroll.test.js`: the read over the real home and judge.
- `test/ui/masteryscrollpanel.test.js`: the press, the give-back and the read on the page.
