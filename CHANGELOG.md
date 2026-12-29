# Changelog

What a release changes for who hosts a server or plays on one; the rules' own history is in
`docs/`. An entry gets its day, `## 0.1.0 (2026-12-31)`, in the pull request that releases it, and
becomes the release's page (`packaging/release/`).

Until 1.0 a new `0.x` ends the games in progress on the last one and its clients cannot play with
it; a new `0.x.y` does neither.

HoMMage is an unofficial rules engine for Heroes III, not affiliated with or endorsed by Ubisoft or
any other owner of the game.

## 0.1.0 (not released yet)

The first release:

- **The client**, to play, for Windows 10 or later and Linux (x86_64). It holds no file of the game
  and needs your own installation of Heroes of Might and Magic III Complete, as GOG.com sells it,
  which it only reads. The first start asks where it is, whether to copy the files it needs into the
  program's own folder, and whether to update an older install. Settings and saves lie in the
  program's folder. Its `README.txt` tells how to start.
- **The server**, to host, for Linux (x86_64 and aarch64, as an archive or an image) and Windows
  (x86_64).

**To play together**, one of you runs the server, and everyone starts the client of the same release:
New Game, Multiplayer, TCP/IP. There one opens a game on a map of the own installation, the others
join it, and it is played to its end; a broken connection is taken up again. "Online", accounts and
ranked play are not there yet, nor a random map or a saved game with others. What the server has
beyond that, battles by themselves among it, is reached only by the test programs `h3-view` and
`h3-map-view`, built from the source (`clients/README.md`).

What the server does:

- Battles between two players or against the server's bot, and whole games on the maps players
  bring, with the content of The Restoration of Erathia, Armageddon's Blade and The Shadow of Death.
- Accounts without an e-mail address (a login name and a password that never leaves the client),
  ranked ladders with their own bot, spectators, replays.
- The server's signed card, its peers and signed lists of servers, for players who look for one.
