# The website's public reads of players

What the site shows of players, each by a choice: the halls of champions, a character's page and its share card.
With them stand gift codes and web push, which the Account page uses. Each is behind a switch, off until the owner
turns it on.

## How it works

**The halls** (`server-account/src/siteHalls.js` `siteHalls`, `halls/index.html`). Each season's champion of the
Arena, of Iliac Hand and of the King's Gambit, and the Elite Breach's champions by bracket. The game names these
players in its titles. The read is kept in the isolate, so a busy page costs the database one read a window.

**A kept read** (`server-account/src/siteKept.js` `keptRead`). Callers that arrive together share one read. A read
still out after `KEPT_FLIGHT_S` seconds is given up on, and the next caller starts a new one. When a read fails,
the last good answer is served for `KEPT_STALE_S` seconds past its own time; after that the failure is answered,
and the page says the service could not be read.

**A character's page** (`publicCharacter`, `character/index.html`). It exists only where the character's owner
turned it on (`setPublicChar`). It says the character's name and level, its guild's name and tag, and its race
and class where those are the game's own (`PUBLIC_RACES`, `PUBLIC_CLASSES`). A class a player made carries a name
they typed, and the page shows none. A name the law for names read out to everyone refuses is on no page
(`wornNameRefusal`). Turned off, a page is gone within a minute (`CHAR_KEPT_S`). Its owner can always turn a page
off, a fallen character's too, and the owner's list names every page that is on. A banned account's pages are not
served while its ban stands, nor a frozen account's while staff hold it frozen. The account's own list and switch
answer only while the feeds are on (`SITE_FEEDS`).

**The share card** (`shareCardSvg`). A picture of words in a frame, drawn as SVG from the page's own facts. No
picture of the game is in it.

**Gift codes** (`server-account/src/giftCodes.js`). An owner makes a code in the panel: so much Aurum, so many uses,
so many days. The code is shown once and kept as its hash. An account redeems a code once; the redemption is its own
line in the Aurum ledger.

**Web push** (`server-account/src/webPush.js`). An account's browsers are told when its appeal is answered. The
message is encrypted for the one browser that subscribed and sent only to the push services browsers use. A
subscription its push service says is gone is deleted. So is one that failed `PUSH_FAILS_MAX` sends in a row by
the browser's own fault (`pushFailCounts`): a push service that is busy, down or refusing the service's key counts
against no browser. An account holds a few subscriptions at most; past that the service keeps none and says so
(`push-full`), and the page lets the browser's own subscription go. A recovery and a sign-out everywhere forget
them all. The page is offered push only while the service's two key halves are a pair.

## Rules

- No page shows a player who did not choose it, apart from the champions the game already names.
- No account id is shown on a public page.
- A public page says nothing a player typed that no filter has read.
- The service posts a push to a push service's address and to no other.
- The site shows no picture of the game's data (`01-Overview/Port-Doctrine.md`).

## Code and tests

- `server-account/migrations/0230_site_beyond.sql` - gift codes, public characters, push subscriptions
- `src/site/hallsView.js`, `src/site/pages/hallsPage.js`, `src/site/pages/characterPage.js` - the pages
- `test/server/site_beyond.test.js` - each read and act, and the push encryption against the standard's example
- `test/site/site_beyond_page.test.js` - the pages and the Account page's parts

## Open

- A market board is not built: it needs the game's own names for goods and a read across the whole market.
- Guild pages are not built: what a guild shows of itself is the guild's to decide.
