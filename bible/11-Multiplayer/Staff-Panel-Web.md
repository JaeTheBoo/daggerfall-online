# The Staff Panel on the web

The Staff Panel as a page of its own (`staff/index.html`): staff moderate from a browser, with no extension and no
game open. It speaks the same staff routes of the account service, and signs in the same way. It is English only
and is not linked from the site. DFU has no staff tools.

## How it works

**Signing in** (`staff/app/panelSignIn.js`, `staff/app/panelKey.js`). A staff handle, its password, and a key that
lives on the device. The browser makes the key as one that cannot be exported and keeps it in its own database. A
browser is enrolled once with an owner's invite; after that the key signs each sign-in. A browser whose key an
owner has forgotten enrols again with a new invite, which replaces its key. The session is the tab's own and rides
the `x-staff-session` header (`staff/app/panelApi.js`). The panel asks one service, the one it was built for: no
address kept on the device moves it, and the page's own policy lets it connect to that address alone.

**The views** (`staff/app/panelMain.js` `viewFor`). Home, Reports and a case (`staff/app/panelReports.js`), Players
and a player's card (`staff/app/panelPlayers.js`), Appeals (`staff/app/panelAppeals.js`), Map, Eyes and Tools. Every
view has an address (`staff/app/panelRouter.js`), so a case or a player can be linked.

**Every route is a tool** (`staff/app/panelCatalogue.js`, `staff/app/panelTools.js`). The catalogue names each staff
route once: its title, the least role, its fields and what to know before pressing. A tool is a form made from the
fields and its answer drawn as facts and tables (`staff/app/panelRender.js`). An act that sanctions, removes or
gives asks for a second press, and the second press of a double-click is not one.

**One press, one act** (`staff/app/panelDom.js` `clickId`). The panel makes each act's one-time id itself, when the
form or the case is drawn, and makes a new one once an act is answered. Nobody types one. A press while the
service is being asked is not sent. A press the service had already answered is said as nothing done.

**The map** (`staff/app/panelMap.js`). The game's own region map (`src/net/staffMap.js`) run by the panel: the
travellers of one region as dots, on a link that says hello only with a hidden token of the staff member's game
account. No game is open.

**The eyes** (`staff/app/panelEyes.js`, `staff/app/panelBridge.js`, `src/net/staffBridge.js`). The game runs in a
frame of the panel or a tab the panel opened, with a bridge on, which carries its staff hook's words to the panel.
The two speak window to window: the game's page only with the window that framed or opened it, the panel only with
pages it framed or opened. Any other page, of this site or not, hears nothing and is not read. The panel answers
the words a staff session must: a follow token for a room, Hide me, and the tags. Eyes speaks to its own game
pages alone. A game page starts the bridge only when its address asks and a window asked for the page.

## Rules

- The catalogue lists every staff route of the service, and the role it names is the role the service asks. A pin
  holds both.
- Every word from the service is set as text.
- The panel holds the staff session. The game page never does.
- The panel's page allows scripts from itself alone.
- The panel does not start inside another page's frame.

## Code and tests

- `staff/app/` - the panel; `staff/panel.css` - its look; `staff/tsconfig.json` - its type check
- `scripts/siteHtml.mjs` - `STAFF_PANEL_INPUT`, the panel as a build input
- `test/staff/panel_logic.test.js` - the key, enrolling and signing in over the real service, the bridge
- `test/staff/panel_catalogue.test.js` - the catalogue against the service's routes and roles
- `test/staff/panel_views.test.js` - the views over the real service
- `test/panelRig.mjs`, `test/staffRig.mjs` - the stand-ins

## Open

- The panel and the game share an address. A script running in the panel's own page could use its session while
  the tab is open; the page's policy allows no script but its own. A separate address would add a second wall,
  and would also cut the bridge and the map's link.
- A game tab the staff member opened by hand is not bridged. Open the game from the panel to use its staff tools.
- The host that serves the site should also send `Content-Security-Policy: frame-ancestors 'self'`. A page cannot
  set that for itself.
