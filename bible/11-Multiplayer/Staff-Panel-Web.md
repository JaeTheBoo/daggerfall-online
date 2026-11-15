# The Staff Panel on the web

The Staff Panel as a page of its own (`staff/index.html`): staff moderate from a browser, with no extension and no
game open. It speaks the same staff routes of the account service, and signs in the same way. It is English only
and is not linked from the site. DFU has no staff tools.

## How it works

**Signing in** (`staff/app/panelSignIn.js`, `staff/app/panelKey.js`). A staff handle, its password, and a key that
lives on the device. The browser makes the key as one that cannot be exported and keeps it in its own database. A
browser is enrolled once with an owner's invite; after that the key signs each sign-in. The session is the tab's
own and rides the `x-staff-session` header (`staff/app/panelApi.js`). The panel asks one service, the one it was
built for: no address kept on the device moves it. The page's own policy lets it connect to that service and to
the game's relay, and nowhere else.

**A key the service may hold** (`staff/app/panelSignIn.js` `openSession`, `server-account/src/staff.js`
`staffEnroll`). An enrolment whose answer never came may have been made all the same. The service signs such a
key in when it is enrolled again and spends no invite; a key another account holds is refused `key-taken`. A key
an owner has forgotten is told so by its own word, `staff-key`, whatever the password, and only then does the
panel offer to enrol the browser again with a new invite. The new key is made beside the old one, and takes its
place only once the service has taken it. Each proof is signed on a second later than the last. A second signed while the device's clock ran far
ahead is not counted on from.

**Signing out** (`staff/app/panelMain.js`). The tab lets go of its session whatever the service answers. Where the
service was not reached, the panel says that the session ends by itself after 30 minutes without use.

**The views** (`staff/app/panelMain.js` `viewFor`). Home, Reports and a case (`staff/app/panelReports.js`), Players
and a player's card (`staff/app/panelPlayers.js`), Appeals (`staff/app/panelAppeals.js`), Map, Eyes and Tools. Every
view has an address (`staff/app/panelRouter.js`), so a case or a player can be linked. An address that cannot be
read draws the page that says there is no such page. The bar counts the high cases and the waiting appeals. It
asks once a minute for the counts alone (`tally: true`), marked a poll so it does not keep the session alive. A
tally carries nothing of any case or appeal, so it writes no read in the audit log; every answer that carries a
list does, whatever else the request says. A player's card asks for the profile only for a member who may read it.

**The address is not trusted** (`staff/app/panelMain.js` `startPanel`). Another page can set the panel's address.
So the panel notes, in memory alone, the address its own link or view is going to. Only that address makes a view
act by itself: a read tool asked at once, a player followed. Any other address shows the form, or the player, and
waits for a press. From an address a tool takes one field, `target`, and only an account id.

**Appeals** (`staff/app/panelAppeals.js`). The waiting appeals are listed oldest first, a page at a time. A card
says what the appeal was about and, apart from it, what stands against the account now. A grant lifts only the
sanction appealed: when a newer one stands, the panel says that nothing was lifted and keeps the card on the page.

**Every route is a tool** (`staff/app/panelCatalogue.js`, `staff/app/panelTools.js`). The catalogue names each staff
route once: its title, the least role, its fields and what to know before pressing. A tool is a form made from the
fields and its answer drawn as facts and tables (`staff/app/panelRender.js`). An act that sanctions, removes,
gives, or puts words in front of a player asks for a second press. The second press of a double-click is not one,
and a key held down is one press. A choice of numbers is sent as a number, and an optional switch is left out,
true or false. A list that names no next page is paged by its last row's id.

**One press, one act** (`staff/app/panelDom.js` `clickId`). The panel makes each act's one-time id itself, when the
form or the case is drawn, and makes a new one once an act is answered. Nobody types one. A press while the
service is being asked is not sent. A press the service had already answered is said as nothing done.

**The map** (`staff/app/panelMap.js`). The game's own region map (`src/net/staffMap.js`) run by the panel: the
travellers of one region as dots, on a link that says hello only with a hidden token of the staff member's game
account. No game is open. The map's code is the game's network code, so the panel loads it only when the map is
opened: the sign-in page loads the panel alone.

**The eyes** (`staff/app/panelEyes.js`, `staff/app/panelBridge.js`, `src/net/staffBridge.js`). The game runs in a
frame of the panel or a tab the panel opened, with a bridge on, which carries its staff hook's words to the panel.
The two speak window to window: the game's page only with the window that framed or opened it, the panel only with
pages it framed or opened. Any other page, of this site or not, hears nothing and is not read. The panel answers
the words a staff session must: a follow token for a room, Hide me, and the tags. Eyes speaks to its own game
pages alone. A game page starts the bridge only when its address asks and a window asked for the page.

**A game page that loads again** (`staff/app/panelEyes.js`). It is asked for its hook until it answers, and is
told whom to follow again. The game keeps the `staff` word on its address when it returns to its title menu
(`src/scenes/shared.js` `exitToTitleMenu`), so its bridge starts again there.

**The tags** (`staff/app/panelBridge.js` `staffTags`). The game draws a tag over every account with an open case,
read a page at a time, and over every account on the member's watchlist. The view settings ride with them: the
`nameplates` part of the member's settings, as `dist`, `esp` and `lines`.

## Rules

- The catalogue lists every staff route of the service, and the role it names is the role the service asks. A pin
  holds both.
- Every word from the service is set as text.
- The panel keeps the staff session in its tab's storage. A game page in a frame of the panel shares that storage
  and can reach the panel's page, so the panel trusts the game page's scripts.
- A game tab the panel opened starts with a copy of that storage. It drops the staff session from its copy as its
  bridge starts (`src/net/staffBridge.js` `dropCopiedSession`).
- An address fills a tool's `target` and nothing else, and only the panel's own link makes a view act by itself.
- The panel's page allows scripts from itself alone.
- The panel does not start inside another page's frame.

## Code and tests

- `staff/app/` - the panel; `staff/panel.css` - its look; `staff/tsconfig.json` - its type check
- `scripts/siteHtml.mjs` - `STAFF_PANEL_INPUT`, the panel as a build input
- `test/staff/panel_logic.test.js` - the key, enrolling and signing in over the real service, the bridge
- `test/staff/panel_catalogue.test.js` - the catalogue against the service's routes and roles
- `test/staff/panel_views.test.js` - the views over the real service
- `test/staff/panel_main.test.js` - the entry on its own page: what it loads, the address it trusts, the bar,
  signing out
- `test/panelRig.mjs`, `test/staffRig.mjs` - the stand-ins

## Open

- The panel and the game share an address. The panel's page allows no script but its own, and the game page has
  no script policy. A script that ran in a framed game page, or in a game tab the panel opened, could reach the
  panel's page and use its session while the tab is open. A script policy on the game page (`play/index.html`)
  would close that. So would a separate address for the panel, which would also cut the bridge and the map's link.
- The service says one word for a wrong password and for a key it has forgotten. So the panel offers to enrol
  again after either, and cannot offer it for the key alone.
- A game tab the staff member opened by hand is not bridged. Open the game from the panel to use its staff tools.
- The host that serves the site should also send `Content-Security-Policy: frame-ancestors 'self'`. A page cannot
  set that for itself.
- Beside it the host should send `Cross-Origin-Opener-Policy: same-origin`, so a page of another site that opened
  the panel's tab cannot move its address. The game page must then send the same header, or a game tab the panel
  opens loses its opener and its bridge.
