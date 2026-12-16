// The game a private server plays: one release, pinned. Host and Join load that release's game and its relay, whatever
// version the app itself plays offline, so every player on a private server runs the same frozen copy. Null: private
// servers play the game the app plays. Moving the pin is the one way hosting gets a newer game - a change of its own.
// The pin carries its manifest's sha256: the shell is trusted code, so a hash it carries vouches for the manifest as a
// release's signature does, and the pinned release needs no statement of its own.
module.exports = {
  HOSTING_PIN: 'app-v0.1.14487',
  HOSTING_MANIFEST_SHA256: '185645f98605d1b75c7caeeea731094b3d5695835f05a57b2a715e5659461af4',
};
