# Desktop App

The desktop app is the same game outside the browser: an Electron shell (`app/`) that loads the same `dist/` the
website deploys, with no fork of the game code. It adds saves as real files, ARENA2 read straight from the player's
folder, a launcher, and updates that fetch only the files that changed. Players download it from the landing page's
installer links. It opens the game, and the launcher only on the first run or when asked (The launcher, below).

## How it works

### The shell

- **Storage.** `src/systems/appStorage.js` `appStorage` answers the shell's file store in the app, localStorage in a
  browser. `app/lib/fileStorage.cjs` keeps localStorage's words over files under userData:
  `Saves/SAVE<n>/SaveData.txt`, `SaveInfo.txt` and `Screenshot.jpg` for a slot, `Prefs/<key>` for the rest. Writes go
  to a temp file, then rename.
- **The sandbox.** The game window, like the launcher, runs in Chromium's sandbox, so its preload (`app/preload.cjs`)
  can require `electron` alone. The store runs in the main process (`app/lib/storageHost.cjs`) and answers the game's
  own window over one channel. A failed write throws in the page, as localStorage's does.
- **Reads that never wait.** The main process is busy while a world loads, so a read that waits on it can hold a frame
  for tens of milliseconds. The preload takes every setting (`Prefs/`) in one request at the first read and answers
  from memory. At most once a second, behind the reads, it asks which files changed (`prefsSince`) without waiting, so
  a file edited by hand shows about a second later. An answer asked for before a write of the page's own is dropped. A
  page that read nothing for 10 s waits for a check. A save slot's text is asked for by its key and stands 1 s, the list
  of keys 2 s; a fresh list checks every setting too.
- **userData** is `<appData>/Daggerfall JavaScript` whatever the product is called, so a rename never strands saves,
  prefs or `config.json` (`DAGGER_USER_DATA` moves it). The loader and the shell read one rule for it
  (`app/lib/userDataFolder.cjs`). Updates never move it.
- **The protocol.** `app/main.cjs` `handleDagger` serves `dagger://game` from `dist/` (inside `app.asar` when
  packaged) and answers `./arena2/*` from the player's folder, case-insensitively, with the `BOOKS/` fallback. With no
  folder the requests fail and the game's own in-page picker takes over. `dagger://launcher` is a separate origin.
  The scheme has `codeCache: true`, so V8 keeps compiled scripts between launches.
- **Fences.** One instance runs per userData. Navigation stays on `dagger://`; http(s) opens in the system browser.
- **Permissions.** `app/lib/pagePermissions.cjs` answers both of Chromium's questions, a request and a check, the
  same way. The game page gets what the game uses: the pointer lock, fullscreen, MIDI out, copy and paste, and the
  Save As dialog. Electron asks a MIDI request as `midiSysex`, so that name is granted too. The launcher and every
  other page or frame get nothing.
- **Leaving.** Electron draws no "Leave site?" box, so when the player closes, quits or reloads while the game's
  unload guard holds, the shell asks **Leave / Stay** itself, Stay the default (`app/lib/shellDialogs.cjs`).
- **The File menu** has Open Saves Folder, Locate ARENA2 Folder, Private Server, the update checks and Restart to
  Update. A folder pick clears the game's stored in-page ARENA2 at the next boot (`arena2IngestClear`), so it never
  shadows the folder.

Music packs, texture packs and Morrowind data stay in IndexedDB, which Chromium keeps under userData.

### Running and packaging

```
npm run build          # at the repo root - the shell loads dist/
cd app && npm install
npm start              # the app
npm run dist           # installers into app/release/
```

`DAGGER_DEV_URL` points the shell at a Vite server; `DAGGER_SKIP_ARENA2_PROMPT` and `DAGGER_NO_UPDATE_CHECK` serve
headless runs. `tools/appShellProbe.mjs` drives the real shell under xvfb; `DAGGER_SHELL_EXE` points it at a packaged
build.

**The Windows installer** is electron-builder's assisted NSIS installer. It asks where to install, then shows its own
page with a **Create a desktop shortcut** box, ticked at first (`app/installer/desktopShortcut.nsh`). electron-builder
makes the shortcut and keeps the player's choice across silent updates. The page only asks, and on a fresh install
the player said no on, it takes the new shortcut away. An update and a silent install never show the page. The
portable exe and the test realm's installer have no such page.

### Releases

`.github/workflows/release-desktop.yml` cuts a release for a merge to main once `deploy.yml` has passed on it, or for
a dispatch on main with `release_tag`. A pushed `app-v*` tag starts nothing: anyone with write access can push one,
and `publish` runs in the `production` environment, which serves main alone (`CI-Box.md`). Only an
admin may move or delete an `app-v*` tag (the "Release tags" ruleset). A merge is released only when the client moved since the
newest release on main's line, whose tag this repository keeps (`infra/realm/deployParts.mjs`). A dispatch with no tag builds artifacts only, with
`publish: null` and no update metadata.

1. `version` resolves one number for every job: on main `app-v<MAJOR.MINOR>.<commits>`, MAJOR.MINOR from
   `app/package.json` and the patch from `git rev-list --count HEAD`. It also derives the update number, the shell id
   and the fixed part's id (`fixed`), and names the commit every job builds and tags: for a main release, the one the
   deploy verified and published. When the client moved, it writes the game's patch notes file once
   (`10-UI/Changelog-Window.md`).
2. `gate` runs `.github/workflows/verify.yml` on the commit of a dispatch. A main release skips it, because
   the deploy's run verified that commit already.
3. `build` runs on Ubuntu, Windows and macOS with a 4 GB Node heap. Each stamps the version, puts the patch notes file
   beside the game's page, indexes the bundled game (`scripts/desktopRelease.mjs seed`), writes the code seed
   (`codeseed`) and runs electron-builder. The Ubuntu leg packs the game (`pack`).
4. `sign` runs when every leg passed. It builds the code pack from the commit and signs it, and adds the signed key
   list when the tree has one. Then it lists each file's size, sha256 and sha512 and signs the list with
   `RELEASE_SIGNING_KEY` (`sign`), and reads it back with the shell's own keys. It is the only job in the
   `release-signing` environment and holds no other secret (Signed releases, below).
5. `publish` runs only when every leg passed and `sign` did. It adds each download under its two older names
   (`alias`), checks the set is whole (`check`), and checks the signed statement against every file's bytes, and
   the code pack and key list against the shell's keys (`verify`). `delta` fails it when the game update would
   re-download over half the game. It writes
   the notes (`notes`), refuses an already published tag, and stages a draft at the built commit. One PATCH publishes
   it. `shouldMarkLatest` keeps a re-cut of an older build from taking `latest`.

The downloads keep fixed names (`app/lib/downloads.cjs` `DOWNLOAD_FILES`): `Daggerfall-Online-win-x64-setup.exe`,
`Daggerfall-Online-win-x64-portable.exe`, `Daggerfall-Online-mac-arm64.dmg`, `Daggerfall-Online-linux-x86_64.AppImage`. So
`releases/latest/download/<name>` always serves the newest, and the landing page links them directly. Each release
also carries every download under the names it had before (`OLD_DOWNLOAD_FILES`, one set per earlier product
name), so older copies and shared links still reach it. The game channel's own files keep their names
(`DFO-Online-game.json.gz`, `DFO-Online-game.pack`): every installed launcher asks for exactly those. The signed
statement is `Daggerfall-Online-release.json`, the code pack `Daggerfall-Online-code.json`, and the key list, when
there is one, `Daggerfall-Online-keys.json`. The installers carry no operating system's code signature; the macOS
app is signed ad hoc (`app/afterPack.cjs`).

**Update numbers.** The player sees `Update MAJOR.MINOR.PATCH`, not the installer's version.
`scripts/updateLine.mjs` `UPDATE_LINE` holds the line. `scripts/updateNumber.mjs` makes each first-parent commit on
main since that line changed the next update. The release is named `Update <n>`; its tag keeps the installer's number,
which the updater compares. `scripts/buildTag.mjs` stamps it into `src/buildTag.js` `UPDATE`.

**Notes.** A pull request carries its player notes in its description under `## Patch notes: <title>`
(`.github/pull_request_template.md`). `notes` reads each pull request merged since the previous `app-v` tag, opened
by the owner, a member or a collaborator (`NOTES_AUTHORS`). A read that fails publishes nothing.
`.github/workflows/release-notes.yml` runs when a merged pull request's description is edited, finds the first
release whose tag holds the merge, and rewrites that release's notes (`renotes`). GitHub's generated list stays below.
No patch-notes file may be committed (`PATCH_NOTES_PATH_RE`). Each deploy of main also posts the notes it brings in
Discord (Hosting.md, The Release Notes post).

**The release host.** Installed copies read their releases from this repository, `JaeTheBoo/daggerfall-online`, by
name (`app/main.cjs` `RELEASES_LATEST_API`, `app/lib/downloads.cjs` `RELEASES_URL`, and `app/package.json`'s
`publish`, which the updater reads). The website's downloads link here too, so this repository must stay public.
`vars.RELEASE_REPO` is unset, so `publish` stages here with the workflow's own token and tags the built commit. Set to
another repository, `publish` stages there with `secrets.RELEASE_TOKEN`, a token for that repository alone, kept in the
`production` environment. That tag goes on the host's default branch, because the built commit is not there. The same
tag is cut here at the built commit, so `notes` and `renotes` still find it.

**The old hosts.** Copies installed before a move ask an older host for updates. `Lattymoy/daggerfall-js-source` sends
its copies on to `JaeTheBoo/dfo-online-releases`, and that host sends them here. Each old host's newest release is the
first one built to read the next host, so an old copy that updates moves across. No release is published on an old
host again, and that release stays its newest. The release host also carries the private servers' pinned release
(`app/lib/hostingPin.cjs`), because a copy fetches that release's game by its tag. That release has no signed
statement, so the pin also names its manifest's sha256, and a copy takes no other manifest under that tag.

**The public copy.** `.github/workflows/public-copy.yml` fills a new public repository by hand, and its Actions must
be off. `seed` pushes main's tree as one commit with no history and no tags. It leaves out the bible, every
`CLAUDE.md`, `.claude/` and all Markdown but `vendor/`, `SECURITY.md`, `SUPPORT.md` and `public/sfx/SOURCES.md`. Its
README is `.github/public-copy/README.md`. It goes on top of GitHub's creation commit (a licence, README or
`.gitignore`) if the repository has one, and on nothing else. A second seed is refused. `tags` copies releases whole,
and the newest takes `latest`.

## STE-NOTES

Patch notes are written in ASD-STE100 Simplified Technical English (the owner). Players read them twice, in the
release and in the launcher's news, and many read English as a second language.

- **Words.** STE's approved words in their approved meanings and parts of speech. The game's own names are technical
  names: write a control or an item as the game shows it, in **bold**. One thing has one name.
- **Verbs.** The simple present, simple past and future. A past participle only as an adjective. No -ing verb forms
  outside a technical name. No helping verb that makes a complex verb ("has been", "have fixed"). The active voice.
- **Sentences.** One topic. 25 words at most. An instruction is 20 words at most, in the imperative, its condition
  first. An article or "this" before a noun where it fits. No noun cluster past three words.
- **Paragraphs.** One topic, six sentences at most. A list for steps or choices, after a colon.
- **Punctuation.** No semicolons. No contractions.

`scripts/steNotes.mjs` checks what a machine can: sentence and paragraph length, semicolons, -ing forms,
contractions and complex verbs. It reads the notes as the release does (`patchNotesOf`). A hyphenated word, a number
with its unit, and a name in bold, code or quotes count as one word. A lowercase word ending in -ing counts as a verb
unless it is on `NOT_A_VERB`. `.github/workflows/ste-notes.yml` runs it when a pull request opens, its description
changes, or it gets a push. A description with no notes passes. Run `node scripts/steNotes.mjs <file>` on a draft
first. A clean run is not proof: the dictionary, the topics, the articles and the voice are the writer's.

### Updating a copy

Every check runs inside two gates: the Check for Updates Automatically switch (`updateCheck` in `config.json`) and
`DAGGER_NO_UPDATE_CHECK`. Every start checks, the game's as it opens and the launcher's before Play, and a running
copy checks again every `RECHECK_MS` (`app/lib/launcherState.cjs`).

- **The game's files** come first, on every platform (`app/main.cjs` `askGame`). A release carries the game as
  `DFO-Online-game.pack` (each file of `dist/` compressed on its own, in path order) and `DFO-Online-game.json.gz`
  (each file's path, size, sha256 and place in the pack, plus the version and the shell id). `app/lib/gameChannel.cjs`
  `planUpdate` keeps what the copy holds and fetches the rest by HTTP Range, one range a request, four at a time.
  The manifest is held to the signed statement before it is read, and every file is hashed against the manifest
  before it is written. `gameFetch` reaches only this repository's release downloads.
- **On disk** (`app/lib/gameStore.cjs`), a version lives in `<userData>/Game/v<version>/`: its index and only the files
  that differ from the installer's seed. It is staged, made whole when `index.json` lands, then put on trial. The
  game's first boot proves it, and the version before it is deleted. A boot that fails rolls back.
- **On its own shell.** Each version's index names the shell it was built for, and a version plays only on that shell:
  the installed copy's, or the code pack's that runs. A version readied for another shell is dropped. A version in use
  that was built for another gives way to the one before it, or to the install's own, whichever was built for this
  shell. A version on trial whose code pack is on trial too gets the pack's starts before it rolls back. A private
  server's pinned game is the one exception (Private servers, below).
- **When it plays.** With the launcher open it plays at once. With the game running it plays at the next start.
- **The shell's code.** When a release changes only the main process's scripts (`main.cjs` and `lib/`), its fixed
  part is the installed copy's, and its code pack carries the change (`routeFor` answers `code`). The copy fetches the
  pack and holds it to the signed statement and the code store's checks (`app/lib/codeChannel.cjs`). Then it stages
  the game built for that pack, and keeps the pack only once that game is whole. Both play from the next start.
  With the launcher waiting, the app starts again before play. With a game running, the player is told, and the
  Update button, File > Restart to Update or the update screen starts the app again.
- **The shell itself** updates only by its installer, when a release changes the fixed part or the channel fails.
  `app/lib/autoUpdate.cjs` `updateTransport`: an installed NSIS copy and a running AppImage use electron-updater, which
  installs at quit (no prerelease, no downgrade). It never downloads on its own: `askUpdater` holds `latest.yml`'s
  files to the signed statement, then starts the download. Every other copy uses the notice.
- **Self-swap.** On the notice transport the macOS app and the portable exe download their own file, check the size
  and sha256 the signed statement lists, and swap it in after quit (`app/lib/selfSwap.cjs` `swapPlan`). From a disk
  image, a translocated copy or a folder it cannot write, the notice's Download remains.
- **A Mac too old for a release.** The signed statement names the lowest macOS the release's app opens on
  (`minimumMacOS`, from `app/package.json` `build.mac.minimumSystemVersion`, which electron-builder also writes into
  the app's Info.plist). On an older Mac that release is not offered: no swap, no Download, and the launcher shows no
  update (`app/lib/updateCheck.cjs` `needsNewerMacOS`). File > Check for Updates says which macOS it needs. The game's
  channel does not carry it either, since it changes the shell id, so the copy stays on the version it has.
- **In the game.** `src/systems/shellUpdates.js` says a ready update on the HUD. The news carries a `kind` (`readyKind`),
  and while it stands the menu's Update button shows. A press saves the game, then asks the shell to apply it
  (`applyUpdate`): a game version reloads the page, and the shell's code, a swap or an installer restarts the app (no
  box: the page saved). With the player's auto-update switch on (`autoUpdates` in `src/systems/uiPrefs.js`, off by
  default), `src/ui/updateScreen.js` warns for a minute, saves, and the shell restarts onto the update
  (`restartForUpdate`). File > Restart to Update applies it on request (`restartToUpdate`): a game version on the
  page's next load, a shell update by its installer or swap.

#### Signed releases

Anyone who can write the release host could otherwise send code to every copy. So each release carries
`Daggerfall-Online-release.json` (`app/lib/releaseSignature.cjs`): its tag, its commit, the lowest macOS its app opens
on, and each built file's size, sha256 and sha512, signed with an Ed25519 key. The shell trusts the public keys in `app/lib/releaseKeys.json` and reads a
release's statement before it takes anything from that release (`createSignedReleases`). It fails closed. A statement
that is missing, signed by another key, about another tag or silent on a file means nothing is downloaded, swapped in
or offered. File > Check for Updates says it could not verify the update and keeps the version in use. The older
download names are copies made after signing, which no updater reads, so the statement does not list them.

**The keys.** `node tools/releaseKey.mjs <name> <file>` makes one. It writes the private half to a file outside the
repository, never over another, and adds the public half to `releaseKeys.json`. The shell trusts two keys. `main` is
the `sign` job's `RELEASE_SIGNING_KEY`, in the `release-signing` environment. `backup` is kept offline. The `sign`
job reads its statement back with the shell's own keys, so a key the shell does not trust signs nothing.

**Replacing `main`.** If `main` is lost or leaked, make its successor, take the old key out of `releaseKeys.json`, and
run `node tools/signKeyList.mjs <backup-key-file>`. It signs the trusted keys with `backup` into
`signedKeyList.json` in `tools`, each list one serial past the last. Every release carries that file while it is in the
tree. A copy takes it before it reads the release's statement, so a release signed with the new key reaches it
(The loader and code packs, below). The same release ships the new `releaseKeys.json` to new installs.

The test realm's copy updates from its own feed (A test realm's copy, below), which carries no signed statement.

#### The loader and code packs

The app starts at `app/loader.cjs`, which only an installer changes. It sets the userData folder, takes the
single-copy lock and chooses the code to run (`app/lib/shellStart.cjs` `startShell`). A second copy quits before it
reads anything. A code pack is the main process's scripts, `main.cjs` and `lib/`, in one signed file
(`app/lib/codePack.cjs`). It never carries `INSTALLED_ONLY`: the loader, `package.json`, `releaseKeys.json`, and the
ARENA2 probe, which a utility process starts from its file on disk.

A release's pack arrives with the update check (The shell's code, above). Packs wait in `<userData>/Shell/` as
`code-v<version>.json` (`app/lib/codeStore.cjs`). At every start the loader checks
each pack again, newest first, and runs the first that passes. It must be signed by a trusted key, newer than the
installed copy, not below the floor, not failed here, and built for the installed copy's fixed part. The fixed part's
id is in `code-seed.json`, which the release writes into the app. A pack that does not pass is deleted.

The pack runs from the bytes checked, never from a file (`app/lib/memoryModules.cjs` `runFromMemory`). Its scripts
stand in the installed folder, so `__dirname`, the preloads, the launcher page, the game and the packages are the
installed copy's. A relative require is answered from the pack alone, or from the installed copy for `INSTALLED_ONLY`.

- **Trial.** A newer pack runs on trial. The launcher's first word or the game's `dagger:game-up` proves it
  (`codeUp`): it becomes the floor, and older packs are deleted. A pack that does not come up in `TRIAL_STARTS`
  starts has failed, and the one before it runs. A pack that throws while it loads fails at once, and the app starts
  again with `--installed-shell`.
- **Doubt runs the installed copy:** an unpackaged run, a realm's copy, `--installed-shell`, no code seed, a state or
  key list that does not read, or no pack that passes. `state.json` holds only the floor, the trial and the failed
  versions, so no unsigned file names the code to run.
- **Key lists.** `<userData>/Shell/keys.json` replaces the keys that packs and release statements are checked with.
  Only an installed key marked `signsKeyLists`, the offline `backup`, signs one, and its `serial` never goes back. A
  leaked `backup` needs an installer.
- **`loader.log`** in the same folder has a line for each start.

### The launcher

`app/launcher/` is the app's window for the choices made before the game boots, drawn from
`app/lib/launcherState.cjs`. It is sandboxed
behind a small bridge (`app/launcherPreload.cjs`), with a CSP that allows nothing remote or inline. Every word,
GitHub's notes included, reaches the page as text.

- **Patch notes** on the left: the latest releases' notes (at most `NEWS_MAX`), kept in `news.json`. Releases since the
  player last pressed Play (`lastPlayed`) are marked NEW, one on its way UPDATE.
- **The side column:** Game files (Change folder), Saves (Open saves folder), Updates (the check switch, Reinstall),
  and on Windows Graphics (Use Vulkan).
- **The status bar and Play.** Play waits only while something is decided for the player: an update check (at most
  `CHECK_TIMEOUT_MS`), a download or install, or no game files. An installer update installs before play and reopens
  the app; **Play without updating** skips it. A download that stalls for `DOWNLOAD_STALL_MS`, or an install that
  never starts within `INSTALL_GIVEUP_MS`, frees Play.
- **When it opens** (`launcherState.cjs` `directPlay`). The app opens the game (`runDirect`). The launcher opens
  instead with no game files chosen (the first run), for a saved folder that is not whole, or when the start asks:
  `--launcher` opens its front page, `--private-server` its Private server screen. A realm's copy opens its launcher
  unless it is started with `--play`. A restart into the game passes `--play` alone (`argsForFirstWindow`), as game
  managers may. A code update with the launcher waiting starts the window the launcher had (`relaunchOntoUpdate`).
- **A restart** goes through `app/lib/relaunch.cjs` `relaunchApp`, in the shell and the loader alike. On Linux
  it starts the AppImage file (`APPIMAGE`), not the binary inside it: the folder the AppImage mounted or unpacked goes
  when the app quits. Electron's relaunch is not used there. Its helper runs with no-new-privileges, which stops the
  AppImage's setuid mount helper. A `/bin/sh` started from Node waits on a pipe that closes when this copy ends, then
  starts the AppImage. A run that was unpacked (`--appimage-extract-and-run`) is unpacked again, once the AppImage
  that unpacked it has deleted its folder.
- **A controller** drives it: `app/launcher/pad.js` runs the game's own `src/ui/menu/menuPad.js` over the page.

### Private servers

From the launcher's Private server screen a player hosts a game for 2 to 10 friends on their own PC, or joins a
friend's. File > Private Server reaches it from the game: the game window closes, through the unload guard's Leave or
Stay, and the app starts again with `--private-server`, because the server is chosen before the game boots. `app/lib/privateHost.mjs` runs the game's own relay, bundled by `scripts/privateRelay.mjs`, in Cloudflare's
local runtime, and keeps the world under userData. While a private server is on, `dagger://` serves the release that
`app/lib/hostingPin.cjs` names, so every player runs the same game.

- **The pinned game** plays on whatever shell runs: the pin names its manifest's sha256, which vouches for the shell
  that manifest names. The first Host or Join fetches it into `<userData>/Hosting game/`, a `pinned` game store. It
  stays there between starts, though the install's own game is newer. A new install fetches it again, because the
  files it shares with the install were the old install's.
- **The front** listens on port 7777 on every address. It mints sign-in tokens with the host's own key
  (`/private/token`), answers `/private/info`, and pipes each WebSocket to the relay. It counts a player per address
  and refuses a new one past the cap.
- **The join code** is new each time a server starts: eight letters, with no 0, O, 1 or I. The front answers nothing
  without it. A loopback caller is held to it too, because a tunnel's agent reaches the front from 127.0.0.1. The
  host's launcher shows the code beside the host's addresses.
- **The bridge.** Every game, the host's own included, reaches the front through a bridge on 127.0.0.1
  (`startBridge`). It adds the join code to each request and socket. It answers the game page's origin alone
  (`dagger://game`, or the dev server's), so a website the player has open cannot use it.
- **Joining.** The player types the address and the code. The shell starts a bridge and asks `/private/info` through
  it. No answer, a wrong code and a full server each get their own message.

### Game files

Every folder, saved or picked, must hold `REQUIRED_ARENA2` (`app/lib/arena2Detect.cjs`), the same seven files
`src/scenes/dataSource.js` needs. On a first run the launcher searches where Daggerfall is installed: Daggerfall
Unity's settings.ini, every Steam library holding app 1812390, GOG Galaxy and GOG's default folders, and folders where
`DaggerfallGameFiles.zip` is unpacked. It offers what it finds and never takes it silently. With nothing found it says
where to get the game and keeps the in-page picker one click away. Every look at the disk runs in a utility process
(`app/lib/arena2Probe.cjs`) under a deadline, killed when done.

### Saves between the website and the app

`src/systems/save/saveTransfer.js` moves saves between the browser's store and the app's files. Export writes every
slot as one zip in the app's own `Saves/SAVE<n>/` layout. Import takes that zip or a picked folder. A slot never
overwrites another, and a save the store already holds is skipped. The doors are the enhanced menu's Load pane
("Move saves").

### Graphics and performance

All Chromium switches go on before the app is ready.

- **VSync.** With the saved `Video/VSync` off, `app/lib/frameRate.cjs` adds `disable-gpu-vsync` and
  `disable-frame-rate-limit`, and the page paces its own frames (`src/systems/frameCap.js`). The setting takes effect
  at the next start.
- **GPU.** `force_high_performance_gpu` picks the discrete GPU. `js-flags --max-semi-space-size=32` widens V8's young
  generation.
- **Shader cache.** `gpu-disk-cache-size-kb` raises Chromium's program cache to 128 MiB (`GPU_CACHE_KB`).
  `app/lib/gpuCacheTurn.cjs` deletes the GPU caches before Chromium opens them when together they pass 64 MiB
  (`GPU_CACHE_TURN_BYTES`, half the cap), never for an update alone: most updates change no shader, and a launch on
  kept programs waits about half as long as one on none (`test/tooling/shaderease_cacheturn.test.js`).
- **Vulkan** (Windows, opt-in): `graphicsBackend` on the `dagger.ui.v1` shelf, set in Settings or the launcher.
  `app/lib/graphicsBackend.cjs` `backendLaunch` adds `use-gl=angle`, `use-angle=vulkan` and `disable-gpu-sandbox`;
  `holdsVSync` keeps VSync on. `watchBackend` fails the launch on a software renderer, a page with no WebGL2 on
  Vulkan, no page report in `PAGE_REPORT_TIMEOUT_MS`, or the GPU process lost in the first minute. The failure is
  recorded by GPU and driver, and the app relaunches on the default.
- **Blank windows.** On a Vulkan launch the player is asked whether they can see the launcher and then the game, in a
  box Windows draws. Go back counts as a failure. No answer in `CONFIRM_TIMEOUT_MS` holds that launch on the default.
  A Keep over the game is recorded for that GPU, driver and Chromium.
- **Backdrop blur** is off when the page's renderer names Vulkan (`src/ui/vulkanBackdrop.js` `guardBackdrops`).
- **A hidden boot.** In the app, a hidden page's build yields an event-loop turn, not a frame
  (`src/systems/buildBreather.js` `breathFrame`), so the boot runs behind another window.
- **Crash trail.** `src/render/gpuTrail.js` samples the game context's live GPU objects and frame stats every 30 s.
  `app/lib/rendererGone.cjs` writes the last 20 into `crash.log` when the page or the GPU process stops.

### A test realm's copy

A build of the same shell packed for one test realm (`app/lib/realm.cjs`, `app/ptr.builder.json`). The Public Test
Realm is the only one. It has its own name, app id and userData folder, so it installs beside the main app and shares
no save, setting or session with it. It carries no game and asks the release host nothing.

**Its own updates.** The game is the realm host's and is always the newest. The app itself is an installer alone,
with a version of its own (`app/ptr.builder.json` `extraMetadata.version`). It updates from the folder the beta's
page server hands out beside the page, `https://beta.daggerfalljs.dev/client` (`infra/realm/realm-page.sh`), never
the main app's releases. `app/lib/realmUpdate.cjs` asks that feed as the app starts and every half hour. It
downloads a newer version behind the game, asks once to restart into it, and installs it when the app closes either
way. A new version is published by putting the installer, its block map and `latest.yml` in that folder.

The Public Test Realm is played through the shell, in three parts.

- **The game** comes from the realm's own host (`app/lib/realmGame.cjs`). The shell asks the host for each file the
  page asks for and keeps it under `<userData>/Realm`. A page is asked for at every load, a file with a hashed name
  once, and any other file once a build, named by the page's build tag. So the copy plays the build the realm's
  servers seat. With the host away, what is kept is served.
- **The launcher** is the website's entrance (`app/launcher/ptr.html`): the realm's name over one Discord button.
  `app/lib/realmSignIn.cjs` begins the sign-in and opens Discord in the player's browser, which comes back to the
  launcher with a one-time pass (below). The session is kept in the shell's file store, where the game reads it. Play
  is not heard before the sign-in.
- **Addresses.** The shell writes the realm's account service where the game keeps it, and loads the play page told
  the realm's relay and game server.
- **Packing.** `npm run dist:ptr` in `app/`, with no game built first. It runs `node scripts/ptrShell.mjs`, which
  stages the shell into `app/stage-ptr/` with each script and style sheet minified and each page's comments out,
  and then `electron-builder --config ptr.builder.json`, which packs that copy and never the source. A packed
  app's files can be read by anyone who holds the installer, so they carry no comments. `DAGGER_REALM=ptr` runs an
  unpacked shell as the realm's copy.

**The way back from Discord.** The account service sends the browser back to a loopback address the app listens on
(`app/lib/discordBack.cjs`, RFC 8252), with a one-time pass the launcher collects the session with. The game's own
sign-in card does the same through the shell (`daggerShell.discordBack`), since a page cannot listen on a port. A
loopback address names the computer that finished Discord's page, so a sign-in begun elsewhere sends its pass to
nobody who began it.

## Rules

- Every push to main cuts a release; the version is derived, never bumped by hand (Mac).
- A release is published whole, once, only when every leg passed, and is never re-cut in place.
- Patch notes live in the pull request's description, never in a file. Editing a merged description rewrites its
  release's notes (Mac).
- Every merge to main is a numbered update, starting from 0.0.1 (Mac).
- Patch notes are written in STE (the owner, STE-NOTES above).
- Patch notes never give the loot gate's numbers (LOOT-GATE, Dudey).
- Players never install each release by hand: the game updates by the per-file channel (Mac).
- The macOS app and the portable exe update themselves where they can (the owner).
- Forced updates are off by default; the player turns them on (the owner).
- The app opens the game. The launcher opens only on the first run, for a folder that is not whole, or when asked,
  and then waits for Play (the owner).
- The Windows installer asks where to install and whether to make a desktop shortcut (the owner).
- Saves move between the website and the app (Mac).
- VSync off lets the app run above the screen's refresh (Mac).
- DevTools stay in the installed app (Mac). `test/tooling/anticheat_devtools.test.js` holds this.
- The game page is granted only the permissions the game uses, and no other page anything (the owner).
- ARENA2 never enters the repo, the build or the installer. The shell reads the player's folder.
- The appId `dev.daggerfalljs.app` never changes, or installed copies stop seeing updates.
- The repository named `JaeTheBoo/daggerfall-online` stays public, keeps that name and is never archived. Installed
  copies ask it for every update, and accept downloads from it alone (the owner).
- `Lattymoy/daggerfall-js-source` and `JaeTheBoo/dfo-online-releases` stay public. Each keeps the release that moves
  old copies to the next host as its newest.
- The main app takes no update its release's signed statement does not vouch for. A release key's private half never
  enters the repository, and only the `sign` job holds `main` (the owner).
- The app starts at a loader only an installer changes. It runs newer signed code only when every check passes, and
  any doubt runs the installed copy (the owner).
- Only the offline `backup` key signs a key list, and `main` never changes it. A leaked `backup` needs an installer
  (the owner).
- A release that changes only the shell's code reaches every copy built with the same fixed part as a code pack,
  with no installer. Electron, the packages, the loader and the rest of the fixed part still go by the installer
  (the owner).
- A code pack on trial gets two starts to come up before it fails, and `--installed-shell` starts the installed code
  whatever packs there are (the owner).
- A private server answers nothing without its join code, and a bridge answers the game page alone (the owner).

## Daggerfall Unity

- **Saves.** DFU's `SaveLoadManager` writes `Saves/SAVE<n>/` under `Application.persistentDataPath`. The app keeps the
  same layout under userData, so a save folder reads the same in both.
- **Game files.** The launcher reads DFU's own `settings.ini` (`[Daggerfall] MyDaggerfallPath`) as one place to look.
- **VSync.** DFU's `StartGameBehaviour.cs` waits for the screen with VSync on and lets `targetFrameRate` hold frames
  with it off. The app follows that, but Chromium takes the switch only at launch, so a change applies at the next
  start.
- DFU has no launcher or updater. Both are ours.

## Code and tests

- `app/main.cjs` - the shell: protocol, windows, menus, update wiring; `app/preload.cjs`, `app/launcherPreload.cjs` -
  the bridges; `app/lib/` - one pure module per concern, named above
- `scripts/desktopRelease.mjs`, `scripts/steNotes.mjs`, `scripts/updateNumber.mjs` - release, notes, update number
- `app/lib/releaseSignature.cjs`, `app/lib/releaseKeys.json`, `app/lib/signingKeys.cjs`, `tools/releaseKey.mjs`,
  `test/tooling/releasesigning.test.js` - signed releases
- `app/loader.cjs`, `app/lib/shellStart.cjs`, `app/lib/codePack.cjs`, `app/lib/codeStore.cjs`,
  `app/lib/memoryModules.cjs`, `app/lib/userDataFolder.cjs`, `test/tooling/codepack.test.js`,
  `test/tooling/codestore.test.js`, `test/tooling/shellloader.test.js`, `tools/mutants/shellcode.json` - the loader
  and code packs
- `app/lib/codeChannel.cjs`, `tools/signKeyList.mjs`, `test/tooling/shellchannel.test.js`,
  `tools/mutants/shellrelease.json` - code packs and key lists through releases
- `test/systems/save/filestorage.test.js`, `test/systems/save/savetransfer.test.js` - the stores
- `app/lib/storageHost.cjs`, `test/tooling/sandboxpreload.test.js` - the sandboxed game page's store, its preload run
  in a vm that, like the sandbox, gives out `electron` alone
- `test/tooling/rel4_release.test.js`, `test/tooling/rel7_renotes.test.js`, `test/tooling/rel8_updates.test.js`,
  `test/tooling/ste_notes.test.js`, `test/tooling/audit_install2.test.js` - releases and notes
- `.github/workflows/public-copy.yml`, `test/tooling/releasehost.test.js` - the release host and the public copy
- `test/tooling/updatecheck.test.js`, `test/tooling/autoupdate.test.js`, `test/tooling/selfswap.test.js`,
  `test/tooling/da13_gamechannel.test.js` - updating
- `test/tooling/da10_launcher.test.js`, `test/tooling/da12_directplay.test.js`, `test/tooling/da9_arena2detect.test.js`
  - the launcher, the first window, detection
- `app/installer/desktopShortcut.nsh`, `test/tooling/installer_desktopshortcut.test.js` - the Windows installer's page
- `app/lib/pagePermissions.cjs`, `test/tooling/pagepermissions.test.js` - page permissions
- `app/lib/privateHost.mjs`, `test/net/private_host.test.js`, `tools/mutants/joincode.json`,
  `tools/privateHostProbe.mjs` - private servers
- `test/tooling/gpubackend.test.js`, `test/tooling/shaderease_cacheturn.test.js`, `test/tooling/boot_hidden.test.js`,
  `test/render/gputrail.test.js` - graphics and boot
- `app/lib/realm.cjs`, `app/lib/realmGame.cjs`, `app/lib/realmSignIn.cjs`, `app/launcher/ptr.html`,
  `test/tooling/ptr_realm.test.js` - a test realm's copy
- `app/lib/realmSite.cjs`, `app/lib/realmUpdate.cjs`, `test/tooling/ptr_site.test.js` - a realm entered through a
  website (below), and a realm's own updates

## Open

- No release has carried a code pack yet. The first release with the loader goes out by the installer, since it
  changes the fixed part. The loader is checked on a packaged Windows copy with test keys, not on a player's PC.
- No key list is signed yet, so every copy checks with its installed keys.
- Not seen on real hardware: a silent NSIS install and reopen on Windows, an AppImage swap, the macOS app, and the
  Windows installer's desktop shortcut page.
- Vulkan: the blank-window box over a truly blank window and the backdrop flip are not checked on a Windows GPU.
- `LEGACY_DOWNLOAD_FILES` copies go once no copy older than the rename is left to ask for them.
- The test realm's copy: a whole sign-in through its launcher and a session of play in it are not seen yet. Windows
  is built; the macOS and Linux builds are not.
- A realm entered through a website (`realmSite.cjs`): a realm that names an `entrance` gets one window on the site,
  with every permission its pages ask for. No realm names one. A website's window cannot collect Discord's one-time
  pass, since Discord's way back opens in the player's browser. The module and its tests stay until it is cut.
