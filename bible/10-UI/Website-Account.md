# The website's account area

The Account page: sign in, make an account, get back in, and the account's own desk. It is one page of the site
(`account/index.html`, `src/site/pages/accountPage.js`) over the account service's own routes, and it keeps its
session where the game keeps it, so signing in on one is signing in on the other. Everything past the password is
offered only where the service has it on. DFU has no accounts.

## How it works

**The views** (`ACCOUNT_VIEWS`, `accountViewFor`). Sign in, create, recover, the recovery codes, a ban and its appeal, and
the desk. A signed-out device is at the door its address's hash names; a signed-in one is at its desk. The codes are
shown only by the flow that made them, and nothing but their own Done takes the page off them: they are shown this
once. While they show, the language picker is held and the browser asks before the page is left, and Copy and Save
each say what came of them. `src/site/account/accountFlows.js` holds each flow, and
`src/site/account/accountApi.js` each call: a credential rides the Authorization header and nowhere else. A call
whose answer carries codes waits far longer than any other (`CODES_ASK_MS`).

**Moving between views** (`refresh`, `turnTo`). A view that takes another's place takes the focus: its heading, or
the desk's first tab. An address that names no view, tab or device code moves nothing, so the skip link leaves the
page where it is.

**The page's window** (`src/site/account/accountWindow.js`). A return from Discord is taken out of the address
before the page waits for anything (`takeDiscordReturn`). A file is handed over by a link that stays in the page
through its press (`fileSaver`). Leaving while the codes show asks first (`guardCodes`).

**The door's picture.** Beside the three signed-out views stand what a registered account gives, in the Guide's own
words, and a picture. They leave with the last signed-out view.

**The session** (`src/site/account/siteSession.js`). The shape and the key are the game's
(`src/net/accountClient.js` `SESSION_KEY`), read through the game's one door to storage. A guest already on the
device is the account that is named when its player creates one here, so what it has played is kept. The page asks
the service's own address. Only a page served from a developer's machine reads another address kept on the device
(`src/site/siteApi.js` `DEV_HOSTS`). A browser that will not keep a session is told so (`not-kept`), and no guest is
made for it.

**A secret that was replaced** (`forgetSiteSession`). A registration gives its session a new secret, here or in the
game. A call sent just before it is refused for the old one. That refusal signs nobody out: the session is
forgotten only when the refused secret is the one the device still holds, and the desk is read again.

**Signing out** (`signOut`). This device is signed out whatever the service answers, and the page says when the
service was not told. Signing out everywhere is the service's act: where it was not reached nobody is signed out,
the session stays and the refusal is said.

**The desk's tabs** (`DESK_TABS`, `tabFor`). Overview: the profile, the online characters, linked services, the
store, character pages and cloud saves. Security: the password, recovery codes, passkeys, devices and signing a
device in by its code. Privacy: the standing, an appeal, notifications, a copy of the data and deletion.

**Drawing the desk** (`drawDesk`, `clearDesk`, `turnTo`). The desk is emptied whenever the page leaves it or
another session takes it: its rows, its lines, what was typed in its fields and what it offered that account. A
read that failed is said and draws nothing: no part says "none" for an answer that never came. An older draw's late
answers are dropped. The address turning to another tab asks the service nothing and keeps what was typed. Every
press runs once at a time, a row's button too (`press`, `heldPress`), and a button is given back when its act was
refused. A banned account's desk goes by the kind its session holds, so it can still ask to be deleted.

**What the service has on** (`readSiteConfig`, `GET /v1/site/config`). The page asks once and shows a part only where
its feature is on and the browser can use it (`data-feature`). Until the answer comes, nothing optional is offered.
The Privacy tab is offered only while one of its parts is on.

**Passkeys** (`src/site/account/passkeyBrowser.js`). The browser is asked for a passkey that lives on the device,
with no attestation, and for the authenticator to check who holds it. The account proves its password before one
is added. Signing in names no account first.

**A device's code** (`src/site/account/deskSecurity.js`). A link may carry the code (`#device=`), which fills the
form, and the code stays in the address through a sign-in. The owner checks the code, reads what device it is for,
types the account's password and approves it. A wrong password approves nothing and leaves the code waiting.

**A guest registers first.** A guest has no password to prove itself with, so it is offered no passkey, no
Discord link and no device to approve: each of those is a new way in to the account.

**The standing and the appeal** (`src/site/account/deskPrivacy.js`). The desk shows what stands against the account
and its record, without the name of who acted. It asks for the standing only where the service keeps one to
answer: its appeals or its deletions are on. The copy of the data is offered only where the service has it on. A banned account signing in is shown its ban and may appeal there:
its username and password are held in memory for that, and forgotten when it goes back to the door.

**The store, gift codes and character pages** (`src/site/account/deskStore.js`). Aurum packs come from the account
read's own card, and a Buy leads only to the service's own page. A gift code is redeemed in a form. A character has
a page only after its owner turns it on.

**Notifications** (`src/site/account/pushBrowser.js`, `account/push-sw.js`). One button subscribes this browser and
unsubscribes it. Signing out unsubscribes it too, and a browser nobody is signed in on holds no subscription. The
worker belongs to the Account page alone, caches nothing, and shows the reader's own words, which the page hands it
when it subscribes. A press on a notice opens the address it carries when that is this site's own, read against
the worker's own page, and the Account page otherwise.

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
- A new way in to an account is added only after its password is proved.
- What one account's desk showed is never left on the page for the next.

## Code and tests

- `src/site/pages/accountPage.js` - the views, the tabs and the wiring
- `src/site/account/` - the session, the calls, the flows, the desk's drawers, the browser glue
- `src/net/sitePaths.js` - every path the site adds to the service
- `test/site/site_account.test.js` - the session, the forms and each flow over the real service
- `test/site/site_account_proof.test.js` - each guard by the case it is for: a late answer, a held press, the codes,
  a ban, the window, one account's desk after another's, a replaced secret
- `test/site/site_security_page.test.js`, `test/site/site_privacy_page.test.js` - the two tabs
- `test/site/site_discord_page.test.js`, `test/site/site_beyond_page.test.js` - Discord, the store, gifts, pages, push

## Open

- Passkeys belong to one domain. They stay off until the site's domain is settled and the service is told it.
- The notification's words are English until the page that subscribed has handed the worker its own.
