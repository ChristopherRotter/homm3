# E28 — Ranked play in the native client

Status: **refined** (2026-12-21, with the user, CLT-Q188); M1 refined, its T1 done, M2 to M4 sketched.
Lane: **client**, with server work in the server lane. Builds on E16 (the wire), E17 (the
battle client) and E27 (the shell), all done. Neighbours: E21 (the web portal), E22 (packaging and
hosting), E24 M8 (whole games over the wire), E32.

## Goal

A player starts the client, logs in to a server, queues for one of its ladders, accepts the match,
plays it and sees the new rating, all in the client's window and without a command line. The
client is also where an account lives: it makes and keeps the key, and allows a browser to queue
for it.

## Decisions

Settled before (binding):

1. **An account is a login name and a password that never leaves the device**; the client derives
   the key and keeps it (ADR-0019 point 1). Servers are independent (point 3).
2. **The client pins a server's key and warns loudly when it changes**; it contacts a server only
   when the player picks it (ADR-0021 points 1 and 3).
3. **The browser has a key of its own**, which the logged-in client allows for one account on one
   server, for a time and for the queue only; page and client show the same short code. A link
   carries no secret, and the client refuses a server key other than its pinned one (E21, WEB-Q1).
4. **The original's TCP/IP path is E24 M8's** and stays the original's, to the pixel (the user,
   2026-12-05). These screens come beside it.
5. **The screens' look is new design** (E27 decision 3); HotA's lobby is not built (E34 decision
   7).

The user, 2026-12-21 (CLT-Q188):

6. **The entrance is the Multiplayer dialog's own "Online" button** (E27's stub notice today), so
   the original's screens stay exact. Not chosen: a new entry in the main menu; both, by an
   option.
7. **The look: the original's materials** (its frames, fonts, buttons) **in new layouts**, picked
   from stills, after a **scouting of HotA's online lobby** for what its screens offer (the user's
   addition): ideas and structure only (screens, columns, filters, functions). Not chosen: a
   modern look; stills of both; HotA's art read from a player's own HotA installation.
8. **Neither E21 nor E28 waits for the other** (this replaces "the first ranked play through the
   website", 2026-11-10). Not chosen: the website's match first.
9. **A player waits in the queue anywhere in the menus**; starting a game leaves it, after a
   question. Not chosen: also during a local game (a box over play, the game saved); only on the
   queue's screen.
10. **"Stay logged in" is a tick, off by default**: ticked, the key goes to a file in the player's
    folder; else it is forgotten when the client closes. Not chosen: on by default (recommended);
    the system's key store (a dependency, code per system).
11. **Servers on the LAN are found by themselves (mDNS), in the last milestone** (ADR-0021 point 6
    left it to this epic). Not chosen: leaving it on the "Later" list (recommended).

Defaults (the agent's):

12. **Ladders are single battles.** Nothing on a screen assumes it, so ranked whole games can come
    later; this epic builds none.
13. **No list of servers ships with the client.** The first server is typed (or comes by a link);
    from it the others are found (M4: also on the LAN).
14. **The online screens are 800 × 600, drawn by the shell's compositor**, with the client's own
    texts in its catalogue (`clients/text/en.json`). No UI framework; mDNS is the one new
    dependency.

## What is known (read in the code, 2026-12-21, protocol v150)

**The wire has** (`crates/h3-protocol/src/wire.rs`): the login (`Login`, `Rekey`, `Rename`,
`SetListed`); ladders (`ListLadders`, `Leaderboard` in pages of 50, `Standing`); the match
(`Queue` with or without bots, `Dequeue`, `MatchFound`, `AcceptMatch`, `DeclineMatch`,
`MatchReady`, `MatchCancelled`, `Unqueued`, then `Join` without a token, `Rating` at the end); the
pause (`ProposePause`, `AnswerPause`); discovery (`Describe`, `ListPeers`, `Lists`; the checks in
`card.rs` and `list.rs`).

**It lacks:**

- **The ladder's terms.** `LadderInfo` has the id, name, season, waiting count and bots; not the
  accept time, the grace, the number and length of pauses, when a bot steps in, or the ruleset and
  scenarios.
- **The opponent.** `MatchFound` says only whether it is a bot. The name comes from `ListGames`
  (`GameInfo::seated`) once the game exists; no message gives the opponent's rating.
- **Absence.** No message says that the opponent is away or back, nor how much grace either side
  has left: the player sees a turn that does not come, then `Forfeit` (`session.rs`, `elapse`).
- **A paused game's due time.** `GameInfo` says `Paused`, not until when.
- **Giving up.** `Resign` is a whole game's. A ranked battle ends early only by the hero's Retreat
  or Surrender, or by staying away until the grace is over.
- **The browser's key** and its approval (E21 M2); `ReplayInfo` without date, players, ladder or
  result (E21 M1 T4).

**The client has**, for one battle on a server from the command line (`h3-battle-client`):

- The key: `h3-view account` derives it (Argon2id) and keeps the seed in `accounts.txt`; a
  password change re-keys each pinned server at its next login (`account.rs`).
- The connection: TLS, the welcome's checks, the pin per address, pings, the pace of sending
  (`net.rs`, `h3_view::remote`). `window --server … --game … --seat … --login …` plays the seat
  and re-joins after a drop (`online.rs`).
- The shell (`h3-client`, `h3_view::shell`): menus, dialogs, edits, lists, the standard button
  with its sample (`h3-ui`).

**It lacks:**

- Everything of ladders, pauses, ratings and discovery: no client code sends these messages; a
  `Rating` is only numbered and kept in the record.
- **An online battle in the shell**: `h3-client` never dials. `Online::open` waits for the server
  while the battle loads; in the shell no loop may stop for it (the user's rule of 2026-12-05).
- A password edit (`h3_ui::edit` shows what it types, and only the fonts' characters) and paste
  (`h3-sdl` has no clipboard).
- **A folder of the player's** (since 2026-12-22 there: M1 T1).
- Whole games as an account: `h3-map-client`'s `Remote` re-takes a seat by token only (E24
  design-m8 §8.16). The replay archive (`FetchArchived`) is not opened.

**No ladder a client can draw is shipped:** the example server's pool (`server.example.toml`) is
on the synthetic pack, and the client's asset tables are `base`, `ab` and `sod`.

## M1 — The account and the ladders in the window (refined)

Scope: from the main menu to a server, a login and its leaderboards. No queue. It needs nothing of
E21, E22 or a new wire, and can start at once.

- **T1 — The player's folder**: done 2026-12-22 with E22 M4 (`h3_battle_client::folder`,
  `h3_sdl::user_folder`; `clients/README.md`; `E22-log.md`, "M4 T1 to T5"). It holds the installation
  remembered (`install.txt`) too.
- **T2 — The online model, pure**: `h3_view::online`, sans-I/O as `remote::Client`: the servers
  known, dial, welcome, pin or warn, register, log in, re-key, rename, the listing's opt-out,
  ladders, pages of a season, the own standing; every refusal and goodbye in words. The adapter
  runs the socket and Argon2id off the window's loop. A connection in no game closes after 60 s
  (`lobby_timeout_ms`): the model asks and closes, and dials again when needed. A headless driver
  by words, as the shell's. *Synthetic data suffice (a server on loopback).* Sounds: none.
- **T3 — HotA's lobby scouted.** A table in `docs/epics/E28-design.md`: its screens, columns,
  filters and functions, each with its source, whether our wire has the fact, and take, later or
  no; the user picks. Sources: HotA's public pages and guides, the user's own screenshots; an
  agent neither logs in there nor calls its service. In our words, no picture or text of HotA's.
  *No files needed; the user's screenshots help.* Sounds: none.
- **T4 — The look, by stills, then the user.** Three screens (login, ladders with a leaderboard,
  the match found) in two or three variants each, side by side in `clients/out/`, all of decision
  7's materials and with T3's picks. The user picks; the choice becomes a short layout guide in
  the design file, with the samples and music (E32's options screen follows it). *Needs the user's
  files.* Sounds: chosen here.
- **T5 — The frame and the login**: the entrance (decision 6), the servers known with their pinned
  keys, a typed address, the warning on a changed key (no way past it but forgetting the pin on
  purpose), log in, register, change the password, log out. The password edit takes any character,
  so that the same password gives the same key everywhere, and shows none; paste in every edit.
  Without the tick (decision 10) nothing is written: a server not yet re-keyed after a password
  change then asks for the old password once. Accounts kept by today's `accounts.txt` still work.
  *Tests synthetic; the look needs the user's files.* Sounds: the standard button's `button.wav`
  and T4's choices; the ledger's rows of the Online button, if any.
- **T6 — Ladders and leaderboards**: the server's ladders, a table by season with bots flagged and
  the own row marked, the own standing; empty, long and unreachable states. *As T5.* Sounds: as
  T5.
- **T7 — The closure**: a fresh reviewer agent, a hand-test kit against an `h3-server` with a
  ladder, bots and two seasons, the checkpoint with the user, M2 refined. *Needs the user's
  files.*

Exit: from the main menu a player registers, logs in, sees the ladders and their own standing;
after a restart they are logged in only if they ticked it, and without the tick no key is on disk;
a changed server key stops the login; no password is ever on disk or in a log; the window never
freezes for the network or the key; the original's screens are as before in every capture.

## M2 to M4 — Sketched

- **M2 — The match.** First the server's part (server lane, one protocol step): the ladder's
  terms, the opponent's name and rating once both accepted, absence and the grace left, a paused
  game's due time, giving up a ranked battle; an example ladder on the `base` pack. Then the
  client: the queue (with or without bots, the time waited), the accept step with its countdown
  and a sound also when the window is in the background, the battle hosted in the shell with its
  loading off the loop, the opponent's absence and the clocks shown, the pause proposed and
  answered, the result and the rating's change, back to the queue. A player who comes back finds
  the unfinished match first. Exit: two clients on two machines play a rated match from the main
  menu, one of them dropping once; the same headless in CI.
- **M3 — The links and the browser's key** (after E21 M2's wire and link form): the dialogs over
  E21's `open <link>`: allow this browser (the server, the account, the code, how long), play this
  match; the login first if the key is not kept (decision 10); an unknown server first shows its
  address and key; the list of allowed browsers, each revocable. What a link does while a client
  already runs is decided here.
- **M4 — The server browser and what remains.** The servers that known servers relay, one entry
  per key with who vouches, the card's age, its version and whether the client has its content
  (`ListPeers`, `Lists`); a server is dialed only when picked. The account in E24's whole games
  (joined and re-taken without a token). mDNS (decision 11): the server announces `_h3._tcp.local`
  with its key's fingerprint, by its configuration, and the client lists what answers; the crate
  chosen with the user (licence, `deny.toml`), ADR-0021 point 6 amended, the server's part by its
  lane; a name found this way proves nothing until the welcome's check. A ladder's replays,
  fetched and watched (with E21 M1 T4's fields).

## Non-goals

- Ranked whole games, tournaments and turn timers (E16 "Later", E33).
- A lobby for unranked battles; whole games are E24's TCP/IP path. No chat, friends or
  invitations.
- The web pages, the wire of the browser's key, the links' form (E21); the operator's tools (E21
  M3).
- Installers, release builds, registering `hommage://` with the system (E22).
- A new item on, or a new look of, any of the original's screens. HD's and HotA's lobbies.

## Exit criteria (the epic)

- Everything a ladder player needs is done in the window; no command line, no file edited by hand.
- Each flow also runs headless over loopback in CI on synthetic data.
- Every online screen works by keyboard alone and has its `Sounds:` rows; text from a server or a
  player is shown as plain text, within bounds.

## Dependencies: where E28 ends

- **E21, either may go first.** E28's M1 and M2 need nothing of E21. E21's M1 needs nothing of
  E28; its M2 needs one step of the client lane, `open <link>` on the command line, over today's
  `accounts.txt` and `pins.txt` (in T1's folder once built). E28's M3 waits for E21's M2. Both use
  the ladder's terms, the opponent and the end's facts: whichever comes first asks the server lane
  for them, once, for both.
- **E22** puts the client where the system can start it, registers `hommage://` to run `open <link>`,
  and leaves the player's folder alone on an update or a removal (built 2026-12-22, E22 M4; `open`
  answers "not yet"). E28 expects no more. **The first public release waits until the packaged client can
  join a server** (the user, 2026-12-22, SRV-Q47): E24 M8's TCP/IP path does it since 53e2e8ebc, without an
  account; the user's hand test decides. What the release says is missing (Online, accounts, ranked play;
  `CLT-STUB-6`) goes with M1 and M2 here: `packaging/tests/test_release.py` names the places.
- **E24 M8** T7c to T7e change the same Multiplayer dialog (TCP/IP's stage 2). M1's T5 adds only
  what Online does; it merges after T7c or takes its merge.
- **E32** M6's options screen follows T4's layout guide.

## Risks

- **The dialog's code is shared with E24's running tasks**: a small hook there, our screens apart.
- **Few players**: the queue is often empty: bots, flagged, and an honest waiting time.
- **A stolen key file is the account**, for whoever ticked "Stay logged in", until a password
  change; on Windows the file has only the folder's own protection.
- **A forgotten password is a lost account** (ADR-0019): the registration says so.
- **Versions**: before 1.0 a server greets only its own protocol version, so client and server
  must come from the same release; the refusal is shown in plain words.

## Later (other epics)

Ranked whole games on these screens (E16 "Later" first); watching a running match; signed results;
the operating system's key store; translations.
