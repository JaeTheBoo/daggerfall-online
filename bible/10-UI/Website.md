# The website

The site in front of the game: what DFO Online is, how to start, the shared clock, the news and the servers' status.
It is a set of static pages built with the game, one folder a page, wearing the game's own look. A player meets it at
its Home page and reaches the game through Play. It is built unlinked: every page asks search engines not to list it
until the owner turns `SITE_LIVE` on, and the old landing page (`index.html`) stays the site's front until then. DFU
has no website.

## How it works

**The pages** (`src/site/siteMap.js` `SITE_PAGES`). Home, The Game, Guide, Download, World, News, Account, Support,
Server status, Credits, Halls, Character and Discord bot. Each is `<dir>/index.html`, one folder deep, so the way between two
pages is always up one and down one, and the build works under any address. The Account page has a page of its own
here (`10-UI/Website-Account.md`), and so have the Halls and a character's page (`10-UI/Website-Public.md`). `SITE_NAV` is the top bar's menu, `SITE_FOOT` the foot's four
columns, `SITE_LINKS` and `DOWNLOADS` every outside address. A page that is not in the list does not build.

**The Discord bot's page** (`panel/index.html`, `11-Multiplayer/Discord-Bot.md`). The bot's panel in the site's
frame. It alone shows pictures from any HTTPS address (`pictures` in its map entry, `sitePolicy`): Discord's, the
bot's and any a server's message links. Its scripts are still its own, and it sends no referrer. On a dev serve a page
may also reach a service on this machine. The panel's words are the game's, in English; the page's own are the site's.

**A page names; the build fills** (`scripts/siteHtml.mjs`). A page file holds its layout and no sentence, address or
colour of its own:

- `data-t="home.title"` on an empty element takes its words; `data-t-<attr>` sets an attribute (`SITE_WORD_ATTRS`).
- `data-to="guide#saves"` gives a link its address (`siteHref`); `data-dl="windows"` a download's.
- `data-art="hero-back"` gives a picture its file, its size and an empty `alt`; `data-glyph="sword"` puts a glyph
  before an element's words.
- `<!--site:top-->` and `<!--site:foot-->` take the bar and the foot (`siteTop`, `siteFoot`); `<!--site:chart-->`
  takes the chart of Tamriel.

`transformSitePage` fills them at serve and at build, adds the page's entry module, and lays the look. A key with no
words, a name that leads nowhere, a picture or a glyph that does not exist, or words on an element that is not empty
stops the build.

**A page's shape** (`src/site/site.css`). A page is bands across the whole width, each holding its words to one
width (`.sec`, `.band`, `.wrap`). Home opens on the hero; every other page on its mast, a picture with the page's
name over it. Under that come section heads with a glyph, cards with a glyph on a tile (`.card`, `.tile`), pictures in
frames beside the words they go with (`.feature`, `.with-art`), numbered steps, keys drawn as keys, questions that
open (`.faq`), and a closing call (`.call`). Windows of the kit hold what a script draws: the Account page and the
clock's rows.

**The look.** The skin's tokens (`src/ui/enhanced/enhancedStyle.js` `ENHANCED_TOKENS`) and its one fonts request, the
menu's night in CSS (`scripts/landingHtml.mjs` `groundCss`), and the stone-and-brass kit
(`src/ui/enhanced/enhancedFrame.js` `siteKitCss`) on the site's own selectors (`SITE_KIT_ROLES`: `.win`, `.panel`,
`.btn`, `.well`). `src/site/site.css` gives each box its edge and room and holds no palette but its own few named
tones. Headings are set in the skin's pixel blackletter, text in its pixel face. The site asks for those two faces
alone (`SITE_FONTS_URL`), not the skin's whole request.

**The pictures** (`scripts/siteArtCanvas.mjs`, `scripts/siteArtParts.mjs`, `scripts/siteArtScenes.mjs`). Every
picture but the logos is drawn by code at build time, cell by cell, and written as a PNG: a sheet of inks, the parts
a scene is made of (sky, moons, ranges, woods, water, a walled city, ships, figures), and each scene by name in
`SITE_ART`. A seed fixes every random choice, so a picture is the same at every build. The build emits each as
`site-art/<name>.png` (`SITE_ART_DIR`) and the dev server answers the same address; no picture is a file in the
tree. An address carries a mark of the picture's bytes, so a browser asks again only when it changed. Home's hero is
eight layers (`heroLayers`): the sky, two sheets of stars that twinkle, the far ranges, an airship that drifts, the
bay and its city, a glow that pulses, and the near ground.

**The logos** (`scripts/siteArtLogo.mjs`). Two pictures are the owner's own files (`LOGO_FILES`): the mark, a letter
in its ribbon, and the name written out. The build reads each, cuts its clear margin away, makes it smaller and
writes copies with few inks. The mark is the bar's and the two icons': the tab's, and a home screen's on the night's
colour (`logo-bar`, `icon-tab`, `icon-touch`). The name is Home's and the foot's (`logo-mark`, `logo-foot`), and it
is laid over the picture a link's preview shows (`share`). No page asks for a whole file.

**The glyphs** (`src/site/siteGlyphs.js`). A 12 by 12 glyph typed as rows, drawn in the text's own colour as a mask,
the way the game types its menu glyphs (`src/ui/menu/menuGlyphs.js`); where the game has the picture the site shows
the game's. A page carries only the glyphs its markup names and the few its scripts draw (`SCRIPT_GLYPHS`).

**What moves** (`src/site/siteMotion.js` `followRoll`). The bar takes its ground once the page has left its top, and
the hero's layers part as the page rolls, the far ones slower than the near. A reader who asked for less motion
gets the bar alone, and no layer twinkles, drifts or pulses.

**The words** (`src/site/words/`). One module a page; each word is a `t()` string keyed `site.<page>.<name>`, so the
site's English is in the game's catalog and is drafted in every complete language with the rest. `SITE_WORDS` maps a
page's name to its words. A page says its own words and the shell's. Where it also says another page's (Home lists
the Game page's features), it names that page in `reads` and its entry loads those words too, so they change with
the language like its own.

**The language** (`src/site/siteText.js`). A page arrives in English. `wantedLocale` picks the language: `?lang=`,
then the foot's picker (`SITE_LANG_KEY`), then the language chosen in the game (`GAME_PREFS_KEY`), then the browser's
first language the site offers, then English. `SITE_LOCALES` are the languages drafted whole. The build writes each
language's site strings as one small file (`site-locale/<code>.json`, `siteLocaleTable`, the keys under
`SITE_KEY_PREFIXES`); `loadSiteLocale` fetches it
and `applySiteWords` lays it over the page. A language that fails to load leaves English.

**The shell** (`src/site/siteShell.js` `startSite`). Every page's entry calls it: it sets the language and fills
the language picker. On a narrow screen the menu folds behind a tick box and its label, with no script, so the bar
keeps one height from the first paint. The folded menu holds the way to Account. The shell closes it when a link in
it is pressed and on Escape (`foldMenu`). Without its script a page still reads whole.

**The shared clock** (`src/site/siteClock.js`). The World page and Home's strip count to the next breach, the sea
serpent, the Sky-Ketch at each of her eight stations, the Reckoning and the Turning, and the two resets. Every row is
the game's own law asked the time now (`src/net/gate/gateLaw.js`, `src/net/serpent/serpentLaw.js`,
`src/net/ketch/ketchLaw.js`, `src/net/townSeatLaw.js`), so the site keeps no schedule of its own. `siteClockText` writes
a countdown as the game's Timers window does. `src/site/clockView.js` `runClock` reads the rows again each second.

**The chart** (`scripts/siteArtChart.mjs` `tamrielChartSheet`, `src/site/tamrielChart.js` `chartSvg`). The land is
the continent's relief, the heights the game ships for its own ground (`src/world/tamriel/tamrielReliefData.js`):
its coast and ranges, shaded from the north-west, each province under a faint earth of its own, the borders in
brass. The water round Vvardenfell is filled, as on the game's own map (`chartHeights`). Over that picture the SVG
sets the names of the provinces and seas, the capitals and the Bay's three crowns from the authored geography
(`src/world/tamriel/tamrielGeography.js`). No file of a player's game is read. The World page lights each city the
Sky-Ketch is on station over.

**The news** (`server-account/src/siteFeeds.js` `siteNews`, `GET /v1/site/news`). One post a release: its patch notes
as the release prints them. No route writes a post. `tools/siteNews.mjs` builds the statement from GitHub's answer for
a release, and the `site-news` workflow runs it after `release-desktop` or `release-notes` finishes, or by hand for
one tag. A release sent again replaces its own row. `src/site/newsText.js` reads notes into parts and draws them as
elements; nothing in a note becomes markup or a link.

**The status** (`siteStatus`, `GET /v1/site/status`). Whether the database answers and how fast, whether the relay
answers its health door, and each of the last `STATUS_DAYS` days as its good five-minute rows over the rows it could
hold. The site's firing writes one row every `STATUS_BUCKET_S` (`siteStatusMinute`) and sweeps rows past
`STATUS_KEEP_S` about once an hour, for each running copy of the service. The count of registered accounts at play is published only with `SITE_ONLINE` on.

**The service's side.** Both reads take no session, are GET alone, are bounded at `SITE_READS_MAX` a minute an
address, and are kept in the isolate (`SITE_NEWS_KEPT_S`, `SITE_STATUS_KEPT_S`), with the same time given to the
browser. `server-account/src/site.js` is the one module the Worker's entry and the clock wire: `siteOpenDoor` and
`siteTick`.

**The site's firing** (`server-account/src/cron.js` `CRON_SITE`, `SITE_JOBS`). The site's clock work runs on a
schedule of its own, every two minutes, in an invocation of its own. So it has its own statements and takes nothing
from the share of a minute's or an hour's job. `siteTick` runs each part in turn inside the firing's budget; a part
that throws stops no other. Off, it asks the database nothing.

**The website's own repository** (`tools/siteRepo.mjs`, `.github/website-copy/`). The site also stands in a public
repository of its own, `Lattymoy/website.df.source`, which its host builds. `node tools/siteRepo.mjs <folder>`
writes that tree: the site's files as they are here, each language's site rows, the repository's own files, and the
game's parts. A part is a module of the game cut to what the site reads from it, with no comment
(`siteRepoGameParts`). A game sheet a page links goes whole under the same line (`siteRepoGameSheets`: the panel's).
The skin goes as finished strings (`scripts/siteSkin.mjs`), with none of the code that makes them. The repository's own files are kept in `.github/website-copy/`: its README, its hosting file and notes, its
build config, its workflow and a test.

**Refreshing the game's parts** (`refreshSiteRepo`). After the first writing, the site's files there are that
repository's to change. `node tools/siteRepo.mjs --game <folder>` writes the game's parts again in a checkout of it:
the parts its own files read, the sheets its pages link, the skin, and the game's rows of each language. It takes out a part nothing reads any
more and touches nothing else.

## Rules

- The site is built dark: `SITE_LIVE` false marks every page `noindex`, and nothing outside the site links to it.
- A page never spells a sentence, an address or a colour; the build fills them from one list each.
- Every word goes through `t()`.
- The site shows no picture of the game's data (`01-Overview/Port-Doctrine.md`): the logo, pictures its own code
  draws, the shipped relief and authored geometry only. A site picture is never a file in the tree.
- A page stays light: its markup and every sheet laid into it stay under 96 KB, and each picture under 64 KB. The
  share picture, which a link's preview alone fetches, stays under 160 KB.
- Every link and button shows where the focus is.
- The site keeps no schedule: a time on it is a law's answer.
- `SITE_FEEDS` in `server-account/wrangler.toml` is `off` until the owner turns it on. Off, both reads answer 503
  `site-closed` and the clock writes nothing.
- LOOT-GATE holds for every page.
- Nothing of the game reaches the website's own repository but the parts `test/tooling/siterepo.test.js` names, and
  no comment of the game's goes with them.

## Code and tests

- `src/site/siteMap.js` - the pages, the menus, the addresses
- `scripts/siteHtml.mjs` - the build seam; `vite.config.js` takes `siteInputs()` and `siteHtml()`
- `src/site/siteShell.js`, `src/site/siteText.js`, `src/site/siteLocales.js` - the shell and the language
- `src/site/words/` - the words; `src/site/pages/` - each page's entry
- `src/site/siteClock.js`, `src/site/clockView.js`, `src/site/tamrielChart.js`, `src/site/worldChart.js` - the clock
  and the chart
- `scripts/siteArtCanvas.mjs`, `scripts/siteArtParts.mjs`, `scripts/siteArtScenes.mjs`, `scripts/siteArtChart.mjs`,
  `scripts/siteArtLogo.mjs` - the pictures; `src/site/siteGlyphs.js` - the glyphs; `src/site/siteMotion.js` - what moves
- `src/site/siteApi.js`, `src/site/newsText.js`, `src/site/newsView.js`, `src/site/statusView.js` - the feeds' views
- `server-account/src/site.js`, `server-account/src/siteFeeds.js`, `server-account/src/siteRoutes.js`,
  `server-account/migrations/0226_site_feeds.sql` - the service
- `tools/siteNews.mjs` - the operator's news tool
- `tools/siteRepo.mjs`, `scripts/siteSkin.mjs`, `.github/website-copy/` - the website's own repository
- `test/tooling/siterepo.test.js` - that tree: its files, the game's parts against the game, its own tests and build
- `test/site/site_pages.test.js` - the list, the seam, the links, the words
- `test/site/site_runtime.test.js` - the language, the clock against the game's Timers, the chart, the news, the status
- `test/site/site_art.test.js` - the sheet and its PNG, every picture's size and weight, the logo's copies, the
  glyphs, the relief chart, a page's weight, what moves, the folded menu and the focus rules
- `test/server/site_feeds.test.js` - the two reads and the clock's rows, over the real service
- `test/tooling/sitenews_send.test.js` - the tool's statement and the workflow
- `11-Multiplayer/Account-Security.md`, `11-Multiplayer/Account-Privacy.md`, `11-Multiplayer/Discord-Site.md`,
  `11-Multiplayer/Staff-Panel-Web.md` - the service's side of the account area, Discord and the Staff Panel

## Open

- The site's files stand in two repositories. A change made in the website's own is not yet brought back here.
- The site and the game share an address today; the language picker and the service override read the game's own
  storage. On another address each starts fresh.
- A breach's and a serpent's place are not shown: only the running world knows them.
- The clock counts on the reader's own device. A device whose clock is wrong shows every countdown wrong by as much.
- The status history starts at the first row written; a five minutes the service could not write counts as down.
