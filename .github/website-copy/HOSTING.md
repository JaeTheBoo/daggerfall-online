# Hosting

How the website is served, and what it leans on.

## The parts

| Part | Where it runs | Where its source is |
| --- | --- | --- |
| The website: these pages | Vercel, built from this repository | here |
| The game at `/play/`, its Terms and Privacy pages, the Staff Panel | the game's own static host | the game's repository |
| The account service and the relay | Cloudflare Workers | the game's repository |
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
   back from Discord, and `PASSKEY_RP_ID` with `PASSKEY_ORIGINS` for passkeys.
3. Turn on what the pages should offer. Each part of the Account area shows only where the service has it on
   (`/v1/site/config`), and the news, status and halls answer only while the service's feeds are on.

## What is not here

The account service and its database, the relay, the Staff Panel and the game. A change to any of them is made in
the game's repository.
