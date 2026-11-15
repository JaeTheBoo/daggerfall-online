# The Staff Panel on the web

The Staff Panel as a page of its own (`staff/index.html`): staff moderate from a browser, with no extension and no
game open. It speaks the same staff routes of the account service, and signs in the same way. It is English only
and is not linked from the site. DFU has no staff tools.

## How it works

**Signing in** (`staff/app/panelSignIn.js`, `staff/app/panelKey.js`). A staff handle, its password, and a key that
lives on the device. The browser makes the key as one that cannot be exported and keeps it in its own database. A
browser is enrolled once with an owner's invite; after that the key signs each sign-in. The session is the tab's own
and rides the `x-staff-session` header (`staff/app/panelApi.js`).

**The views** (`staff/app/panelMain.js` `viewFor`). Home, Reports and a case (`staff/app/panelReports.js`), Players
and a player's card (`staff/app/panelPlayers.js`), Appeals (`staff/app/panelAppeals.js`), Map, Eyes and Tools. Every
view has an address (`staff/app/panelRouter.js`), so a case or a player can be linked.

**Every route is a tool** (`staff/app/panelCatalogue.js`, `staff/app/panelTools.js`). The catalogue names each staff
route once: its title, the least role, its fields and what to know before pressing. A tool is a form made from the
fields and its answer drawn as facts and tables (`staff/app/panelRender.js`). An act that sanctions, removes or
gives asks for a second press.

**The map** (`staff/app/panelMap.js`). The game's own region map (`src/net/staffMap.js`) run by the panel: the
travellers of one region as dots, on a link that says hello only with a hidden token of the staff member's game
account. No game is open.

**The eyes** (`staff/app/panelEyes.js`, `staff/app/panelBridge.js`, `src/net/staffBridge.js`). The game runs in a
frame or a tab with a bridge on, which carries its staff hook's words to the panel on a channel only this site's
pages can open. The panel answers the ones a staff session must: a follow token for a room, Hide me, and the tags.
A game page starts the bridge only when its address asks or the panel is signed in on the device.

## Rules

- The catalogue lists every staff route of the service, and the role it names is the role the service asks. A pin
  holds both.
- Every word from the service is set as text.
- The panel holds the staff session. The game page never does.
- The panel's page allows scripts from itself alone.

## Code and tests

- `staff/app/` - the panel; `staff/panel.css` - its look; `staff/tsconfig.json` - its type check
- `scripts/siteHtml.mjs` - `STAFF_PANEL_INPUT`, the panel as a build input
- `test/staff/panel_logic.test.js` - the key, enrolling and signing in over the real service, the bridge
- `test/staff/panel_catalogue.test.js` - the catalogue against the service's routes and roles
- `test/staff/panel_views.test.js` - the views over the real service
- `test/panelRig.mjs`, `test/staffRig.mjs` - the stand-ins

## Open

- The panel and the game share an address, so a script on that address could use a staff session while the tab is
  open. A separate address would stop that, and would also cut the bridge and the map's link.
