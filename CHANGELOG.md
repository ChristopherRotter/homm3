# Changelog

What a release changes for who hosts a server or plays on one; the rules' own history is in
`docs/`. An entry gets its day, `## 0.1.0 (2026-12-31)`, in the pull request that releases it, and
becomes the release's page (`packaging/release/`).

Until 1.0 a new `0.x` ends the games in progress on the last one and its clients cannot play with
it; a new `0.x.y` does neither. The names `homm3` and `h3` are working names of an unofficial
project.

## 0.1.0 (not released yet)

The first release:

- **The client**, to play, for Windows 10 or later and Linux (x86_64). It holds no file of the game
  and needs your own installation of Heroes of Might and Magic III Complete, as GOG.com sells it,
  which it only reads. Its `README.txt` tells how to start.
- **The server**, to host, for Linux (x86_64 and aarch64, as an archive or an image) and Windows
  (x86_64).

**The client cannot play on a server yet**, and neither can any other program of this release: it
plays on one machine, against the computer or in turns (hot seat). Until it can, the server is
there to be tried, and to host players who build the viewers `h3-view` (battles) and `h3-map-view`
(whole games) from the source (`clients/README.md`).

What the server does:

- Battles between two players or against the server's bot, and whole games on the maps players
  bring, with the content of The Restoration of Erathia, Armageddon's Blade and The Shadow of Death.
- Accounts without an e-mail address (a login name and a password that never leaves the client),
  ranked ladders with their own bot, spectators, replays.
- The server's signed card, its peers and signed lists of servers, for players who look for one.
