# server-bot

The DFO bot: a Cloudflare Worker with its own D1, one Durable Object holding the Discord Gateway, and the API the
website's panel calls. How it works: `bible/11-Multiplayer/Discord-Bot.md`.

**Discord is code.** The bot's commands are `src/botCommands.js` (with the game's `/mod` from
`server-account/src/discordCommands.js`). A module's settings are declared once in `src/bot/botModules.js` at the repository
root; the bot validates saves and the panel draws forms from the same declaration. The deploy (`bot-deploy.yml`) creates
the database, deploys, puts the secrets and points Discord at the bot. Change the bot by changing these files and merging.

- Never ask for the bot's token, or for clicks the deploy can do. Two Developer Portal steps stay a person's: the
  OAuth2 client secret (`DISCORD_CLIENT_SECRET`) and the sign-in's redirect URL.
- New behaviour goes in its own module that `src/botWorker.js` or `src/botDispatch.js` wires. Keep `botWorker.js` a
  router.
- Every call the bot makes to Discord with its own token goes through `src/botRest.js`. The sign-in's OAuth calls
  (`src/botAuth.js`) are the person's, with their code and token, and go to Discord directly. Every bot answer pings no
  one unless a module's setting says so.
- The panel's level for a person comes from their Discord permissions (`src/bot/botAccessLaw.js`); never grant more.
- LOOT-GATE applies to every post: no levels, factors or chances from `src/systems/loot/lootLevelGate.js`.
- The panel is the website's Discord bot page (`panel/index.html`, `src/site/pages/panelPage.js`). The website's own
  repository carries it as parts: after a change to `src/panel/` or `src/bot/`, run
  `node tools/siteRepo.mjs --game <website checkout>` and merge that repository's change too.
- Tests: `test/server/bot*.test.js`, `test/bot/`, `test/panel/`; the rig is `test/botRig.mjs`.
