# DFO Online: the website

The website of DFO Online: its pages, its Account area, its pictures, and how it is hosted. Released under the MIT
License (`LICENSE`).

DFO Online is an independent, unofficial project. It is not affiliated with or endorsed by Bethesda Softworks or
ZeniMax Media. The Elder Scrolls and Daggerfall are trademarks of ZeniMax Media Inc.

## Run it

Node 20.19 or newer.

- `npm ci`
- `npm run dev`: the development server. Open `http://localhost:5173/home/`.
- `npm test`: the site's tests
- `npm run build`: a production build in `dist/`

## What is here

| Path | What it holds |
| --- | --- |
| `home/`, `game/`, `guide/` and the rest | One folder a page. Each `index.html` holds the page's layout. |
| `src/site/` | The pages' code, their words in English, the stylesheet and the Account area. |
| `scripts/` | The build: it fills each page's words, links and menus, and draws every picture. |
| `locales/` | The site's words in 13 languages. |
| `src/assets/branding/` | The two logos. They are the only picture files. |
| `test/` | The tests. |
| `vercel.json`, `HOSTING.md` | How the site is hosted. |

### The parts that come from the game

These files are cut from the game's source and hold only what the site uses: the world's clock, the shape of a
sign-in, the map's heights and borders, the service's paths and refusals, the look, and the Discord bot's panel.

- everything under `src/net/`, `src/systems/`, `src/ui/` and `src/world/`
- everything under `src/panel/` and `src/bot/`: the Discord bot's panel, its sheet, and the law it shares with the bot
- `scripts/siteSkin.mjs`
- the `account.refusal.*` rows of each file in `locales/`

A tool in the game's repository writes them. Do not edit them here: the next refresh replaces them. If one is wrong,
open an issue.

## How a page is made

A page never spells a sentence, an address or a colour. It names them, and the build fills them in.

- `data-t="home.title"` takes the words `title` of the page `home` (`src/site/words/`).
- `data-t-alt`, `data-t-aria-label` and the like fill an attribute the same way.
- `data-to="guide"` links to a page or a named address (`src/site/siteMap.js`).
- `data-art="hero-back"` shows a picture the build draws (`scripts/siteArtScenes.mjs`).
- `data-glyph="sword"` sets a small glyph before the words (`src/site/siteGlyphs.js`).
- `<!--site:top-->` and `<!--site:foot-->` are the bar and the foot.

## Rules the tests hold

- A page links by name, never by a typed address, and every key it names is filled.
- Every word a page defines is read by some page.
- A string is at most 40 words, and a sentence at most 25.
- No picture is a file but the logos. Code draws the rest at build time, the same at every build.
- A page stays light: under 96 KB before its script, and each picture under 64 KB.
- A page runs one script, its own entry. Nothing is loaded from another site but the two fonts.

## Words and languages

Every sentence is written as `t('site.page.key', 'English')` in `src/site/words/`, so it can be translated. A new
sentence needs only its English. A language that has no row for it yet shows the English.

A language's rows are in `locales/<code>/Port_Strings.csv`. A row fills in the same names as its English
(`{name}`), and a row for a sentence the site no longer says is taken out.

## The account service and the bot

The Account area, the news, the status and the halls ask the game's account service. Its address is
`ACCOUNT_SERVICE` in `src/site/siteApi.js`. The service is not in this repository. A page served from `localhost`
may be pointed at another address for testing (`SITE_SERVICE_KEY` in the same file).

The Discord bot's page (`/panel/`) asks the bot instead. `HOSTING.md` names everything it reaches.

## Contributing

Open a pull request. The `verify` workflow runs the tests and a build on it. Once the repository is connected to its
host, a pull request also gets a preview address.

Report a security problem privately, not in an issue:
https://github.com/Lattymoy/daggerfall-js-source/security
