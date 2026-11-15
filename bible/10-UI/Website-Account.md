# The website's account area

The Account page: sign in, make an account, get back in, and the account's own desk. It is one page of the site
(`account/index.html`, `src/site/pages/accountPage.js`) over the account service's own routes, and it keeps its
session where the game keeps it, so signing in on one is signing in on the other. Everything past the password is
offered only where the service has it on. DFU has no accounts.

## How it works

**The views** (`ACCOUNT_VIEWS`, `accountViewFor`). Sign in, create, recover, the recovery codes, a ban and its appeal, and
the desk. A signed-out device is at the door its address's hash names; a signed-in one is at its desk. The codes are
shown only by the flow that made them, and nothing but their own Done takes the page off them: they are shown this
once. `src/site/account/accountFlows.js` holds each flow, and `src/site/account/accountApi.js` each call: a
credential rides the Authorization header and nowhere else.

**The session** (`src/site/account/siteSession.js`). The shape and the key are the game's
(`src/net/accountClient.js` `SESSION_KEY`), read through the game's one door to storage. A guest already on the
device is the account that is named when its player creates one here, so what it has played is kept. The page asks
the service's own address. Only a page served from a developer's machine reads another address kept on the device
(`src/site/siteApi.js` `DEV_HOSTS`).

**The desk's tabs** (`DESK_TABS`, `tabFor`). Overview: the profile, the online characters, linked services, the
store, character pages and cloud saves. Security: the password, recovery codes, passkeys, devices and signing a
device in by its code. Privacy: the standing, an appeal, notifications, a copy of the data and deletion.

**What the service has on** (`readSiteConfig`, `GET /v1/site/config`). The page asks once and shows a part only where
its feature is on and the browser can use it (`data-feature`). Until the answer comes, nothing optional is offered.

**Passkeys** (`src/site/account/passkeyBrowser.js`). The browser is asked for a passkey that lives on the device,
with no attestation, and for the authenticator to check who holds it. An account with a password proves it before
one is added. Signing in names no account first.

**A device's code** (`src/site/account/deskSecurity.js`). A link may carry the code (`#device=`), which fills the
form. The owner checks the code, reads what device it is for, and approves it.

**The standing and the appeal** (`src/site/account/deskPrivacy.js`). The desk shows what stands against the account
and its record, without the name of who acted. A banned account signing in is shown its ban and may appeal there:
its username and password are held in memory for that, and forgotten when it goes back to the door.

**The store, gift codes and character pages** (`src/site/account/deskStore.js`). Aurum packs come from the account
read's own card, and a Buy leads only to the service's own page. A gift code is redeemed in a form. A character has
a page only after its owner turns it on.

**Notifications** (`src/site/account/pushBrowser.js`, `account/push-sw.js`). One button subscribes this browser and
unsubscribes it. Signing out unsubscribes it too, and a browser nobody is signed in on holds no subscription. The
worker belongs to the Account page alone, caches nothing, opens this site's own addresses only, and shows the
reader's own words, which the page hands it when it subscribes.

**Discord** (`drawDiscordLink`, `beginDiscordSignIn`, `discordReturn`). A row links and unlinks; linking asks for
the password first. Signing in with Discord asks for a device code and keeps its secret in the tab. The browser
comes back with a ticket in the address's fragment, which the page reads and takes out of the address before it
draws. The ticket ends the trip only with the tab's secret, or with the session of the account that began a link.

**Refusals** (`src/net/siteRefusals.js`, `src/site/account/refusalWords.js`). The service answers one word; the
site and the game say it with the same sentence.

## Rules

- A password, a recovery code and a session secret are never put in an address or kept past their use.
- Every name, label, reason and answer a person wrote is set as text, never as markup.
- A button leads off the site only to an address the page checks: Patreon's, Discord's, the service's Buy page.
- A part whose feature is off is not shown.
- The page does not start inside another page's frame.

## Code and tests

- `src/site/pages/accountPage.js` - the views, the tabs and the wiring
- `src/site/account/` - the session, the calls, the flows, the desk's drawers, the browser glue
- `src/net/sitePaths.js` - every path the site adds to the service
- `test/site/site_account.test.js` - the session, the forms and each flow over the real service
- `test/site/site_security_page.test.js`, `test/site/site_privacy_page.test.js` - the two tabs
- `test/site/site_discord_page.test.js`, `test/site/site_beyond_page.test.js` - Discord, the store, gifts, pages, push

## Open

- Passkeys belong to one domain. They stay off until the site's domain is settled and the service is told it.
- The notification's words are English until the page that subscribed has handed the worker its own.
