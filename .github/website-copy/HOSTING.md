# Hosting

How the website is served, and what it leans on.

## The parts

| Part | Where it runs | Where its source is |
| --- | --- | --- |
| The website: these pages | Vercel, built from this repository | here |
| The game at `/play/`, its Terms and Privacy pages, the Staff Panel | the game's own static host | the game's repository |
| The account service and the relay | Cloudflare Workers | the game's repository |
| The Discord bot: its Worker, its database and its pictures | Cloudflare Workers, D1 and R2 | the game's repository |
| The two fonts | Google Fonts | |

The site is plain files. It has no server of its own, no database and no secret.

## This repository on Vercel

1. In Vercel choose Add New, then Project, and import this repository.
2. Change no setting. `vercel.json` names the build (`npm run build`), the output (`dist`) and that there is no
   framework.
3. Every push to `main` is deployed. A pull request gets a preview address of its own.

The build needs no environment variable.

## What `vercel.json` does

**The front door.** `/` goes to `/home/`.

**Folders.** An address of a folder ends with a slash (`trailingSlash`). The pages link each other as `../name/`,
which only works from a folder's own address.

**One address for the site and the game.** Any path this build does not have is passed to the game's host: the last
entry of `rewrites`. So `/play/`, `/terms/`, `/privacy/` and the game's own files answer under the site's address.
A file of this build always wins, because the host looks for a file before it follows a rewrite.

This matters for sign-in. A browser keeps a session for one address, so the site and the game share a sign-in only
while they share an address. The Play link is `../play/` for the same reason.

The game's files pass through this host, so their traffic counts on its plan.

**Headers.**

| Header | On | Why |
| --- | --- | --- |
| `Content-Security-Policy: frame-ancestors 'self'` | every path | No other site may show a page inside a frame, where it could steer a press. |
| `X-Content-Type-Options: nosniff` | every path | A file is read as the type it is served as. |
| `Referrer-Policy: strict-origin-when-cross-origin` | every path | Another site learns the site's name, never the page's address. |
| `Cross-Origin-Opener-Policy: same-origin-allow-popups` | `/staff/` | Another site that opened the panel cannot reach its window. The panel can still open the game. |
| `Cache-Control: public, max-age=31536000, immutable` | `/assets/`, `/site-art/` | These addresses change when their bytes do, so a browser may keep them. |

Each page also carries its own content policy in its markup (`SITE_CONTENT_POLICY` in `scripts/siteHtml.mjs`): its
own scripts only, and nothing from another site but the fonts.

## The Discord bot's page

`/panel/` is the bot's panel in the site's frame. Its code is the game's (`src/panel/`, `src/bot/`), written here by
`node tools/siteRepo.mjs --game <this checkout>` in the game's repository. The page talks to the bot and to Discord, and
the bot reaches the rest. Beside these the page loads only the fonts and the pictures a server's messages link.

| What | Where | What for |
| --- | --- | --- |
| The bot | the Worker `daggerfall-bot`, at the address `DEFAULT_BOT_SERVICE` names (`src/panel/panelApi.js`) | Sign-in (`/v1/auth/`), the panel's calls (`/v1/panel/`), the public leaderboard (`/v1/public/levels/`), uploaded pictures (`/v1/media/`) and welcome cards (`/v1/card/welcome.png`) |
| The bot's database | D1 `daggerfall-bot`, reached only by the bot | Each server's settings and its channels, roles and emoji; panel sessions and sign-ins; the audit log; what each module keeps (cases, levels, giveaways, tickets, birthdays and the rest); the uploaded pictures' records |
| The bot's pictures | R2 `daggerfall-bot-media`, reached only by the bot | Pictures servers upload, served by the bot at `/v1/media/` |
| The account service | `daggerfall-accounts`, reached only by the bot, through its `ACCOUNTS` binding | A linked member's character and rank, and linking an account |
| Discord | `discord.com` for sign-in; `cdn.discordapp.com` for pictures | The person's sign-in, and avatars, server icons and emoji in the preview |

The page never holds a key. Sign-in leaves Discord for the bot's own `/v1/auth/discord/callback`, the address
Discord is told for the panel, and the bot sends the person back to this page with a one-use ticket in the hash. The
page trades it for a session token it keeps in the browser (`dagger.bot.panel`) and sends with each call.

**What the bot must be told.** Its settings are in the game's `server-bot/wrangler.toml`:

- `PANEL_ORIGINS` names every address the panel runs on. Only these may call the bot, and a sign-in comes back only
  to them. It names `https://daggerfallonline.com` and its `www` name. Add any other domain the site is served on.
- `PANEL_URL` is where the bot's `/panel` command and the leaderboard's link send people. It names the game's site
  until this site goes live.

A preview address (`*.vercel.app`) is not named, and nor is `http://localhost:5173`, so either shows the page but
cannot sign in to the live bot. To sign in on `npm run dev`, run the bot on this machine with that origin named
(`npx wrangler dev --var PANEL_ORIGINS:http://localhost:5173` in the game's `server-bot`), and point the page at it.

**Its content policy.** The page shows pictures from any HTTPS address: Discord's, the bot's, and any picture a
server's message links (`sitePolicy` in `scripts/siteHtml.mjs`). Its scripts are still its own alone. The page tells
no picture's host where it was shown (`no-referrer`). On `npm run dev` the page may also reach a bot on this machine:
set `dagger.bot.service` in the browser's storage to its address, such as `http://localhost:8788`.

## Moving the game's host

The game's host is named once: the `destination` of the last `rewrites` entry in `vercel.json`. Change that line
when the game's files move. Nothing else in this repository names it.

To serve the site alone, with the game on another address, delete that entry. The Play, Terms and Privacy links
are made by `siteHref` in `src/site/siteMap.js`: point them at the game's full address there. The site and the game
then no longer share a sign-in.

## The domain

1. In the Vercel project open Settings, then Domains, and add the domain. Accept the `www` name it offers.
2. Vercel shows what to set where the domain was bought: either its nameservers, or the records it lists.
3. Wait until Vercel shows the domain as valid. It issues the certificate itself.

Keep an older address by adding it to the same project as a second domain. Players who saved their game in the
browser saved it under the address they used, so that address must keep answering.

## Going live

The site is built dark: every page asks search engines not to list it.

1. Set `SITE_LIVE` to `true` in `src/site/siteMap.js`. Pages then carry their share card and their own address,
   built on `SITE_ORIGIN` in the same file.
2. Tell the account service the site's address. Its settings are in the game's repository: `SITE_URL` for the way
   back from Discord, and `PASSKEY_RP_ID` with `PASSKEY_ORIGINS` for passkeys. `SITE_URL` must be `SITE_ORIGIN`, as
   the game and the launcher open the account page there; the game's tests say so if they differ.
3. Point the bot's `PANEL_URL` at `https://daggerfallonline.com/panel/` (the game's `server-bot/wrangler.toml`).
4. Turn on what the pages should offer. Each part of the Account area shows only where the service has it on
   (`/v1/site/config`), and the news, status and halls answer only while the service's feeds are on.

## What is not here

The account service and its database, the relay, the Discord bot with its database and pictures, the Staff Panel
and the game. A change to any of them is made in the game's repository.
