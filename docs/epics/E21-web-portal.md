# E21 — The web portal

Status: **M0 (the design) started** (2026-12-21); M1 refined, M2 to M5 sketched (WEB-Q1,
WEB-Q2). Lane: a new one, **web** (decision 7), with server work in the server lane and one step in
the client lane. Builds on E16 (done: lobby, accounts, ladders, discovery). Neighbours: E28 (ranked
play in the native client), E22 (packaging and hosting).

## Goal

A modern web surface for a server, in a look of its own and not the original's: what the server is,
its ladders, leaderboards, games and replays, the servers it knows; a ladder match found and
accepted there, then the native client started straight into it; the rules explained (a wiki made
from the catalog and the packs) and the news; the players' records; and the operator's tools.

## Decisions

Settled before (binding):

1. **Static files over the existing protocol** (the user, 2026-10-13; ADR-0018 points 2 and 4: no
   HTTP in the server; one JSON message per text frame, 64-bit values as strings, which a browser
   speaks as it is).
2. **No central registry** (ADR-0021 points 3 and 6): a server shows the servers it relays, each
   with who vouches for it; another server is contacted only when the player picks it.
3. **The link into the client carries no secret** (the user, 2026-10-13; the server lane's inbox):
   the server's address, its key, the game. The client logs in with its own key and joins by
   account; a match's seat is its account's (ADR-0019 point 5).

The user, 2026-12-21 (WEB-Q1; 8 is a default):

4. **No password on the web.** The browser makes a key of its own; the native client, logged in,
   allows it for this account on this server, for a time and for the queue only. A page's code comes
   from whoever serves it, so that server's operator could read a password typed there, and the same
   login name and password are the same key on every server (ADR-0019 points 1 and 3). It also
   answers the user's concern: the web has no login to guess at. Not chosen: the browser deriving
   the key from the password (the server lane's proposal); no web login at all.
5. **The operator's page is not public**: separate files the operator opens on their own machine,
   talking to a second listener of the server, on loopback by default and reached through an SSH
   tunnel or a VPN; each request signed with an operator key. The public address knows no operator
   message. Not chosen: the public site behind a list of networks, or from anywhere.
6. **TypeScript for the pages, one small WebAssembly module for the protocol's checks**, built from
   `h3-protocol` itself, so no signature check is written twice; **Playwright for the test
   automation** (the user's addition). No large UI framework. Node and Playwright are tools of the
   build and CI, never of a server, and nothing of theirs ships. Not chosen: a Rust web framework;
   plain JavaScript without a build.
7. **A lane of its own, `web`** (code `WEB`): a folder `web/` beside `clients/`, with its own
   workspace, checks and CI job. The core's verify never needs Node.
8. **One portal per server, of the server's version** (a default). Before 1.0 a server greets only
   its own protocol version, which moves often, so the files are built from the server's commit.

The user, 2026-12-21 (WEB-Q2; the user's design brief of 2026-10-23 joined to this epic):

9. **The wiki and the news ship in every portal.** The wiki is generated from the commit's rule
   catalog, quirks ledgers and packs, so it describes the rules that server plays; the news mixes
   the project's posts with the operator's own. There is no central site (decision 2 stands).
10. **"Create table" and "Join" hand over to the native client by a link**; the page then shows the
    table fill. The browser's key stays queue-only (decision 4); joining is the ready signal. The
    brief's waiting room with seats and a ready check is not built on the web, but for the queue.
11. **Ranked tables are anonymous until the game starts, enforced by the server**: `ListGames` names
    no seat of a ladder's game before it runs (M1 T4). Casual tables show who sits there. This
    replaces the brief's anonymity of every table.
12. **Generated pictures are made from text descriptions only** (Nano Banana 3), in a style of our
    own; no original sprite is uploaded, traced or imitated (ADR-0009). Each committed picture keeps
    its prompt and model beside it.
13. **The design comes first, in rounds** (M0): glass and gradients are wanted; anything that looks
    like Bootstrap or a business dashboard is not. What binds every round:
    `docs/lanes/web/design/BRIEF.md`.
14. **No key fingerprint on a player** (a default; the brief asked for one): ADR-0019 point 1 shows
    a public key to its owner only, and the same password is the same key on every server, so a
    fingerprint would link a player's accounts. A server shows its key.
15. **The tier bands and the starting rating are the operator's** (the user, 2026-12-28, WEB-Q3). The
    defaults: Silver from 1200, Gold from 1500, Platinum from 1800, everybody starts at 1200. Bronze,
    the lowest, has no floor: it holds everything below Silver (a default; the brief had it from 1000
    and left open what stands below). The four tiers and their emblems are fixed, only their bounds
    move. The server sends both with its ladders; no page has a number of its own.

## What is known (read in the code, 2026-12-21, protocol v150)

**The wire has** (`crates/h3-protocol/src/wire.rs`), without a login: the server and others
(`Hello`/`Welcome`, `Describe`, `ListPeers`, `Lists`); ladders (`ListLadders`, `Leaderboard` by
season in pages of 50); games (`ListGames`: offers, phases, open seats, players' display names, the
ladder); replays (`ListReplays`, `FetchArchived`, `FetchArchivedMap` for a host's own map). With a
login: `Standing`, and the whole match (`Queue`, `Dequeue`, `MatchFound`, `AcceptMatch`,
`DeclineMatch`, `MatchReady`, `MatchCancelled`, `Unqueued`).

**It lacks:**

- **For M1.** `ReplayInfo` holds an id, the offer and the game's number: no date, players, ladder or
  result (`crates/h3-server/src/archive.rs` reads them off the file's name). `ServerCard` names no
  web address. Visitors would take the players' places: `connections` (64) and
  `connections_per_address` (8) count everyone (`net.rs`, `Place::take`). There is no TypeScript
  binding, and `wasm32` was never built (`h3-protocol` and what it depends on are `no_std` +
  `alloc`, so it should build; BACKLOG's inbox, 2026-09-30).
- **For M2.** Only the account's own key logs in: nothing carries a browser's limited key
  (`connection.rs`, `accounts.rs`, `players.rs`).
- **For M3.** No operator message, key or listener: the operator has the configuration, the signals
  (drain, stop) and commands such as `rebind`, which needs the server stopped (`main.rs`).

**How the server treats a page:**

- A connection in no game and no queue closes 60 s after its hello, whatever it sends
  (`lobby_timeout_ms`; `net.rs`, `serve`). So a page connects, asks and closes.
- A queued connection may stay, but closes after 300 s without a message (`idle_timeout_ms`): the
  page sends `Ping`. A closed connection leaves the queue (`ladder.rs`).
- An account may be logged in on several connections: the browser queues, the client joins. A
  match's game counts absences from its creation, so there are 5 minutes to join by default
  (E16-design §11).
- Behind the README's proxy every internet client reaches the server from loopback until
  `trusted_proxies` is set. "Operators from loopback only" on the public listener would then admit
  everyone, hence decision 5's second listener.
- **Ladders are single battles**; ranked whole games do not exist (E16, "Later").

**The native client** (`clients/crates/h3-battle-client`): `h3-view window --server … --game …
--seat … --login …` plays a seat as its account today, by a key derived once (`h3-view account`) and
kept in `accounts.txt`; `h3-view connect` does so headless, without the original's files. It handles
no link, takes no expected server key and opens no archived replay.

**The browser:** current Chrome, Firefox and Safari hold Ed25519 keys (WebCrypto, on `https` or
localhost); none has Argon2id, which only a password on the web would need. Chrome asks for a
permission before a public page may reach loopback, one more reason to open the operator's page
locally.

## M0 — The design (in progress)

Rounds of prototypes with invented data under `docs/lanes/web/design/round-<n>/`, each shown to the
user, who picks what to keep, mix or drop.

- **Round 1:** six directions that differ in structure and material, four views each.
- **Then** one or two directions over every screen (the brief's inventory joined with this epic's:
  lobby, queue and match, ladders, profile, statistics, replays, servers, news, wiki rule, creature
  and quirk pages, the pages for a server that is down, full or of another version, allowing a
  browser), phone to desktop, both themes; then the pictures (decision 12).

Exit: the user accepts one design; its tokens, components and screens are written down for M1 T3 and
T5; contrast, keyboard and phone width are checked. T1 and T2 do not wait for it; T3's look and T5
do.

## M1 — The open portal (refined)

Scope: everything a visitor may see without a login. No account, queue or operator. All of it runs
on synthetic packs over loopback: no original files, not the user's machine.

- **T1 — The skeleton** (its CI job in a `shared/` pull request first): `web/` with one build
  command to `web/dist/`, formatting, type check, unit tests, a licence check of what ships
  (ADR-0009 point 3; build tools reviewed by hand), and the Playwright suite with one test that
  opens the built page. The suite runs headless Chromium on every CI run, Firefox and WebKit in CI
  only; the cloud sandbox has its own Chromium and Playwright (use them, install none; a pinned
  version that differs starts `/opt/pw-browsers/chromium`). The ADR draft in
  `docs/lanes/web/adr-drafts/`: decisions 6 to 8, the content security policy.
- **T2 — The protocol module**: `h3-protocol` built for `wasm32` behind a small crate of the web
  workspace: the welcome's check, `card::read`, `card::chain`, `list::read`, `list::names`; its size
  measured. TypeScript types of the messages used (11 of the client's 52, and their answers), tested
  against frames the Rust types encode, so a wire change fails a test and not a visitor. If the
  module is too large or does not build, the server lane cuts the checks into a crate of their own.
- **T3 — The connection and the frame**: connect, ask, close per view, within the message rates; the
  server's key pinned with a loud warning on a change (ADR-0021 point 1); plain pages for a server
  that is down, full, draining or of another version; `portal.json` (the address to dial). The look:
  light and dark, phone to desktop, keyboard and screen reader; one text catalogue, English first.
  Text from a server or a player is untrusted: shown as text, never as markup.
- **T4 — The server's part** (server lane, by its inbox; one protocol step): `ReplayInfo` with the
  end's time, the ladder, the seats' display names and the result; the card's optional web address;
  a bound on connections without a login or a game, so that visitors never take the players' places;
  no names on a ladder's game before it runs (decision 11); the operator's tier bands and starting
  rating in the configuration and with the ladders (decision 15).
- **T5 — The pages**, each with its Playwright test against a real `h3-server` on loopback: the
  server; ladders and leaderboards by season, bots flagged; games; replays by ladder and player,
  with their download; other servers, with who vouches, the card's age and version, and a link to
  their own portal.
- **T6 — Serving it**: nginx and Caddy examples with the files and the WebSocket on one host and the
  security headers, tried in the sandbox; the server's README; a section of `docs/06-security.md`.
- **T7 — The closure**: the Playwright suite whole, against an `h3-server` with a ladder, bots and a
  peer, at phone and desktop sizes, in light and dark, by keyboard alone; a fresh reviewer agent;
  the checkpoint with the user, M2 refined.

Exit: one command builds the portal from a clean checkout; behind a proxy in the sandbox every page
shows a running server's data; a forged card, a changed key, markup in a name and a wrong version
are each tested in the browser (Playwright); no request leaves for a server the visitor did not
pick; no original art, text or font.

## M2 — A ranked match through the web (sketched)

- **The browser's key**: an amendment of ADR-0019, then the wire and the player log. It has an end
  date, is revocable from either side, and may queue, answer a match and read its standing; never
  join, re-key, rename or allow another key. Page and client show the same short code to compare.
- **The match**: the queue, the countdown with a sound and a notification, "Start the game"
  (browsers want a click to open a link), then the result and the rating's change; a player who
  comes back finds the unfinished match.
- **The links** (`h3://…`, the name provisional with Q2): one to allow a browser, one to play. Their
  form is this epic's; the client's `open <link>` is the client lane's, on the command line first,
  refusing a server key other than its pinned one. The client keeps no key unless the player ticked
  "Stay logged in" (E28 decision 10), so `open <link>` may first ask for the password; the ADR-0019
  amendment says so.
- Exit: a Playwright test queues two browsers and accepts their match, and two headless clients
  started by the portal's links play it rated, in CI. The same in the client's window needs the
  original's files: a check on the user's machine.

## M3 — The operator's page (sketched)

- The listener binds to loopback unless a setting names another address, which a container needs to
  publish it on its host's loopback (E22 M3).
- An ADR (from the server lane's proposal; ADR-0018 amended for the second listener): operator keys
  named in the configuration; each request signed over the connection's challenge and the action;
  the handshake's `Origin` checked; every action in an audit log.
- First set: the state (games, queues, connections, warnings), drain and stop, end a game, shut out
  an account or an address, rename a player, bind a new key without a stop, unlist a replay, open or
  close registration. The configuration stays a file. The same messages from the command line.
- Exit: the public address refuses every operator message, the operator's listener every unsigned,
  replayed or relayed one, each by a test.

## M4 — The library (sketched; needs no server and no other milestone)

The wiki as static pages built from the commit (rules with ids, sources, tests and quirk flags;
creatures with both stages and the modders' block; then spells, heroes, factions, quirks) with a
search over them, and the news: the project's posts from the repository, the operator's from a folder
beside `portal.json`. No flavor text, no original art (ADR-0009). Which posts and how they are
written: refined with the user.

## M5 — The records (sketched)

A player's page (rating history, record, games, opponents), and statistics over a server's games.
The data exist on the server (the ladders' results logs, the replays) but not on the wire, and the
archive drops its oldest replays (`replays_kept`): the server lane would keep running totals and
answer for them in pages, still without a database or HTTP. A player who opted out of the listing
(`SetListed`) has no page. The faction matrix, hero and team statistics need ranked whole games
(E16 "Later"): a ladder's battle fixes both armies, so its win rates say something about the
scenario and the side, not the faction.

## Non-goals

- Playing, watching or drawing a game in the browser (it needs the original's art).
- Ranked play inside the native client, its login dialog, server browser and pause (E28).
- Release archives, images, services, TLS, backups, the link's registration with the system (E22).
- An HTTP API, a database, a central site, accounts shared by servers, e-mail, analytics of
  visitors.
- Ranked whole games and tournaments (E16 "Later", E33).

## Dependencies: where E21 ends

- **E28** gets the links' form and the wire's additions, and gives `open <link>` its dialogs. Either
  may go first (the user, 2026-12-21, CLT-Q188, replacing 2026-11-10's "the first ranked play
  through the website"); whichever comes first asks the server lane for the wire both use (E28 M2's
  list), once.
- **E22** gets `web/dist/` from one command and the proxy examples; it ships them with the server of
  the same commit, registers `h3://` by a command of the unpacked client, and backs up the
  operator's keys' list with the configuration. E21 needs nothing of E22: until then an operator
  builds from a checkout.
- **Server lane**: M1 T4, M2's key, M3's listener. **Client lane**: M2's `open <link>`.

## Risks

- **The protocol moves** with every lane's wire change: T2's frame tests catch it in CI.
- **Node's package tree** lets foreign code in: few packages, versions locked, nothing loaded from
  another host at run time.
- **A public page draws visitors** to a server sized for 64 connections: short connections, T4's
  bound.
- **A hostile portal** can ask a player to allow *its* key: the client names the server and the
  account and shows the code; at worst such a key costs rated matches until it is revoked.
- **Names on replays** tell the public who played whom: display names only, as the leaderboards
  show; a player opts out of the listing (`SetListed`, ADR-0019 point 2).

## Later (other epics)

Signed results (E16 "Later"); translations; an archived replay opened in the client from the web;
seasons' archive pages and a comparison of two players (the brief).
