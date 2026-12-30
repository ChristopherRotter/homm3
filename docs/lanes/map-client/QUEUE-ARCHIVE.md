# Map client lane — QUEUE archive

Finished history and informational notices moved out of `QUEUE.md` on 2026-10-24, verbatim, so that the queue holds only what is open. Nothing here is a task. Grep it when a doc, a decision or a commit cites an entry (`git grep -n 'T21b' docs/lanes/map-client/QUEUE-ARCHIVE.md`). New finished items are appended at the top of their section.

## Notices from other lanes and finished items, newest first

- 2026-12-22 (the ai lane, E31 T7d6's fix; **nothing changed in your paths; one question, yours to
  decide with the server and client lanes**): a *fought* battle at a jump's exit its player had not
  in sight: `BattleStarted` names the defending hero before any view or event has shown it, until
  the command ends and the view shows it (on `master` too; found by reading, not met in a test). The
  quick battle tells `HeroSighted` first in the same case (E31 T7d6's fix: `BattleStart::newly`,
  `AdventureState::tell_seen`; ADV-FOG-004). The same line before a fought battle's start would
  change the events of human games, so nothing was changed. A client that names or draws the enemy
  hero at the battle's start from its own view would not find it until then. If you want it, the
  adventure lane builds it (the event's owner).
  *Closed 2026-12-28: CLT-Q199 (a), the user: the events stay. `BattleStarted` may name a hero the view does not hold
  yet; names and portraits come from the battle's own snapshot, as `h3-battle-client` takes them.*

- 2026-12-24 (E24 M8's T11 as the queue held it, done the same night; verbatim).

  ### E24 M8 T11 — the others' turns shown at the start of one's own (MCL-Q336, the user, 2026-12-23; not started)

  **The user's design:** (i) nothing moves a player's view during another player's turn; (ii) the map goes on being
  updated as the others' commands come in, a hero on its new tile at once; (iii) when the last player before him is done,
  all moves of the other players' heroes that he observed are replayed in one go, at the speed set for the enemies'
  heroes. **The hot seat too** (19:05): *"immediately showing enemy hero movement once the dialog is confirmed that starts
  the turn"*. In a server's view (`Hosted::others`) (i) and (ii) take the place of the followed walks of T5b1 and T5b2c1
  (design-m8 §8.20, §8.24) and are the original's; (iii) is the original's Replay Opponent Turn begun by itself.

  **The hot seat:** the replay starts at once at the OK of "<name>'s turn" and shows only what that seat's player observed
  (its own fog, its own events, never another seat's), then the turn. It does not wait for the cover's sound (MCL-Q89,
  `wait_for_sounds`): it runs while the sound plays, and what is left of that wait when it ends stays as built. A timed
  turn's clock starts after both. *Built already* (MCL-Q97 (b), `HandOver::replay`, design §5.50): the replay itself, but
  after the box **and** the wait; so its start moves to the OK.

  **Told to the user in the same message and not objected to** (no express answer; ask again only where the build shows
  one to be wrong):

  - A click or a key ends the replay at once at the present state (the original's too, below).
  - Computer Walk Speed "don't show" replays nothing (the original's button plays it at speed 4 then).
  - It runs before the turn's time starts, within the 15 s the server waits (MCL-Q168 (b)); after them the time runs.
  - Battles and meetings that concern the viewer stay live; the replay shows the walks alone.
  - A network game's computers are in it, in turn order.
  - A single game stays as it is (the computers live, the view following); the button there later (`MCL-STUB-7`).
  - The Adventure Options' button plays the same replay when they come.

  **Read already** (`exe.py`, 2026-12-23): `turn_records_replay` 0x49D7A0 whole. The game's records (+0x4E7B0 to +0x4E7B4)
  undone from the last to the first (each record's +0x14), the view drawn; then done again in order (+0x10), one input
  message read after each: a key down or a button (kinds 1, 8, 0x20, 0x200) and all that follow are done with the flag
  0, unshown, as are the current player's own. Computer Walk Speed above 4 is taken as 4 and Blackout Computer as off
  meanwhile (0x49D8D3 to 0x49D8FF), both put back; at the end the hero or town selected again, which centres the view.
  The button (`adventure_options_dialog_init` 0x4051D0, item 5) is enabled by 0x49DA70: a record of another player's.
  `turn_records_drop` 0x49D6C0 drops a player's own at his turn's start, so they reach back to his last turn.

  **To read first:** the records' own methods, six to a table from 0x63DE74 on: +0x10 (done) and +0x14 (undone) of a step
  (0x63DE8C, made by 0x49CD50), a relocation (0x63DEA4, `hero_relocate_inner`), a boat (0x63DEEC, `boat_step_record`), a
  hero aboard or ashore (0x63DF34, `hero_step_record`), a hero placed (0x63DF4C, `hero_move_record`: 0x49B800, 0x49B960)
  and the rest (0x63DEBC, 0x63DED4, 0x63DF04, 0x63DF1C, 0x63DF64, 0x63DF7C: makers not known); what a shown record draws in
  the shroud, by today's explored tiles or the turn's; which of them a remote step leaves on the waiting machine.

  **In the code:** the walks the viewer observed are the record's `Played::others` already; `Loop::ai_on` plays them. What
  changes is when: grafted as they come they set the map alone, and the turn's start plays them from the state before.
  `HandOver::replay` is the pattern: a view set back to where its viewer left it, then the others' walks. `Loop::rested` and `put_back`
  (design-m8 §8.24, the mend) stay for the replay's own walker.

- 2026-12-23 (the ai lane, E31 T7f4; **for sub2's queue's item 13, MCL-Q310: the engine's part is
  there**): the wire's `GuildPlayer::kind` (`wire::game::PlayerKind`: `Warrior`, `Builder`, `Explorer`,
  `Human`; protocol **v164**) is the Thieves' Guild's tactic line of each player shown, from level 3, none
  below (TWN-TAV-009; `TWN-STUB-18` lifted). `Tactic::of` still answers from the seat's human flag, its
  comment still names the stub: both yours. A colour handed over keeps the kind it was built with, as the
  original's record does, so take the line from the field alone.
  *Done the same day:* the line from the field alone, `Tactic` gone (design-m7 §7.104).
- 2026-12-23 (E24 M8's T10 as the queue held it, done the same night; verbatim).

  ### E24 M8 T10 — the review list's known differences made the original's (the user, 2026-12-22)

  From the audit of 2026-12-22 by the rule "Faithful to the original" (`docs/08-work-process.md`); its tables with the evidence: `docs/lanes/map-client/review-m6/AUDIT-M7-M8.md` on the branch `map-client/e24-m6-t8-review` (not for merging). The user, 2026-12-22 19:31:
  **build them like the original**. M8 closes with them built (or stubbed with what they wait for). Per item
  settle the original's first (code or a recording), then build it; each checked in the code before work
  starts.

  1. **The chat in a battle:** the battle screen shows the others' lines as they come and has an edit; ours has no
     typing and shows them back on the map (§8.30, §8.37; the client lane's crate, `cross-lane`).
  2. **A town just taken** can be chosen in the list at once, in a hot seat too (§8.51 fm2; `timeline.rs`,
     `captured`).
  3. **A click on an ally's town** selects it, on any turn (§8.24; `unselected_at`; the list holds own towns only).
  4. **An ally's hero who leaves his town's garrison** stands on the map at once (§8.51 fm1; a fact of the engine).
  5. **Attacked while waiting:** the attacked hero (else town) selected, the view centred on it, the game's window
     brought to the front (§8.49, §8.50 step 5).
  6. **The end's box** names a town the player never saw (the wire; §8.50).
  7. **Names of 20 characters** (the server takes 19; §8.46 "Known").
  8. **Search with a refused join** shows a second box with the error's text (§8.40, §8.46 "Left").
  9. **The Host's and Search's edits** wrap a long text (§8.46).
  10. **The minimap under the shield** at a computer's turn until its next draw (§8.24).
  11. **The battle's options and Auto Combat's switch on the other player's turn** (the user's finding, 2026-12-22;
      **MCL-Q178 (b)**, his answer: an exception for convenience): both enabled in play while a human opponent acts,
      by mouse and key, the other five buttons dimmed as the original's; Auto Combat switched off then holds from
      one's next stack on (over the wire: `GameAuto`, §8.39). The client lane's crate, `cross-lane`.

  The user's answers of 2026-12-22, 20:46, to the open questions (`QUESTIONS-ANSWERED.md`; the engine's and the
  server's parts told in their inboxes; the sizes are estimates):

  12. **A turn's time starts when the player's screen begins the turn** (**MCL-Q168 (b)**): the server waits for the
      seat's word, 15 s at most. With it "Your time has expired" keeps its OK or 15 s and costs no time any more
      (**MCL-Q167 (a)**). *Medium, needs the server.*
  13. **No wait for a hero with many spells** (**MCL-Q171 (b)**): one message asks a battle turn's targets whole.
      *Small, needs the server.*
  14. **A defender who leaves counts as retreated** (**MCL-Q152**; GENRLTXT 417, §8.49); an attacker who leaves stays
      as built, the computer fights on for him (an exploit of the original). *Small, needs the server.*
  15. **A computer-only colour is never a human's** (**MCL-Q100**), in a server's game made without the scenario
      screen too (`whole::MapOffer::build`): built as the computer's there, and a colour only a human may play
      refused as the computer's. *Small, in the server.* The runners that name Judgement Day's Purple with it.
  16. **Heroes face the way they last moved** (**MCL-Q58 (a)**), after a move the viewer did not see too: the view's
      `MapHero::facing`. *Medium, needs the engine and the wire.*
  17. **A choice open when a seat comes back** shows its box at the view's start, the player chooses
      (**MCL-Q172 (b)**; lifts `MCL-STUB-58`). *Medium, the client's alone.*
  18. **The setup chat's ping** answers under a word for the server, not under one's own name (**MCL-Q131 (b)**).
      *Small, the client's alone.*

  - Item 10 of the list, an ally's meeting shown on both machines, is **sub1's** (`map-client/e24-m6-t9-network`,
    with the message on sent resources). Item 38 (seated anew, the kept town and hero) **stays ours**: a slip of the
    original (the user, the same message).
  19. **System Options' effects on the map** (found by the sound's fixer, 2026-12-22; the inbox's notes of 2026-11-12 and
      E27 M5): Walk Speed, Computer Walk Speed and Blackout Computer, Window Scroll Speed, Show Route, Move Reminder
      and Town Outlines are set and kept, and change nothing in play. *Medium, the client's alone.*
  - Never compared: the audit's table (d) for M8; the kit `m8-net` settles most.

- 2026-12-22 (E24 M8's T7, T8 and T9 as the queue held them, moved by M8 T8b; T7c, T7d, T7e and T8b
  done the same day: the epic log's "M8 T7c" to "M8 T8b7", design-m8 §8.46 to §8.50; verbatim).

  ### E24 M8 T7 — the entry (next: T7c to T7e)

  The epic's M8 section: Host, Join, Search and the network scenario screen read and recorded under
  Wine, then built against the server. **Cut in five by the user at its start (2026-12-21), kept as
  M8's T7** (not a milestone of its own):

  - **T7a done** 2026-12-21 (docs, `docs/exe/map.toml` and the harness's recipes; PR at the
    session's end): the network entry read whole (design-m8 §8.40, 92 map entries added, 19 read
    whole), its setup phase proposed for the server (§8.41), MCL-Q113 to Q117; recorded under Wine
    9.0 as far as it goes (`net-host`, `net-search`: its DirectPlay over TCP/IP stubs EnumSessions,
    Open and Receive, so no session); the rest in the hand kit `clients/out/win/m8-net/` (delivered
    to the user's repo folder: 31 screens of two instances on one PC; its shots feed T7c to T7e).
  - **T7b** the server's setup phase and the headless client through it (design-m8 §8.41, §8.42;
    `cross-lane` server and protocol, the user's consent given at its start, 2026-12-21, the server
    lane reviewing the pull requests; MCL-Q113 (a), Q114 (a)). **Cut in three by the user at its
    start (2026-12-21):**
    - **T7b1 done** 2026-12-21 (`cross-lane` server; protocol v150; design-m8 §8.42 and its "As
      built", the log's "M8 T7b1"): the setup's wire, its pure core `h3_protocol::setup` and the
      server's thread, Begin aside; the list and the selected map's heroes come in pieces (the
      frame bound).
    - **T7b2 done** 2026-12-21: Begin on the server, **cut in two by the user, by layer:**
      - **T7b2a done** 2026-12-21 (`cross-lane` server; no wire change; design-m8 §8.43, the log's
        "M8 T7b2a"): the selected file checked against the summary the guests saw (MCL-Q113 (a)),
        the records made the engine's `GameSetup`, the game journaled, restored and archived with
        its choices.
      - **T7b2b done** 2026-12-21 (`cross-lane` server; protocol v151; design-m8 §8.44, the log's
        "M8 T7b2b"): the host's `SetupBegin` and its conditions, the file uploaded while the setup
        holds still, the setup turned into the whole game with each coloured slot seated.
    - **T7b3 done** 2026-12-22 (`cross-lane` server, client; protocol v152 with T9's fixes below;
      design-m8 §8.45, the log's "M8 T7b3"): the client's setup link `h3_map_client::setup`, which
      T7c to T7e stand on, `connect --host` and `--join`, the runner `setup.online.sh`. **T7b done.**
  - **T7c** the shell's stage 2 against the server (`cross-lane` client: `h3-view`, `h3-client`;
    `CLT-STUB-6` narrowed): TCP/IP's stage 2 (item 126 the server's address, the rows the server's
    games in setup by `muGstat`, the refresh each second, the selection by the game's id: MCL-Q116
    (a)),
    the Host dialog (the game's name; the password edit shown, unused), Join, Search's address
    dialog and its boxes (459, 463, 456), recorded under Wine where §8.40's "Recordings" says, the
    kit's stills for the rest.
  - **T7d** the network scenario screen as host and as guest (`cross-lane` client): E27's screen
    with a guest's controls disabled, the wait (GENRLTXT 510), the host's panels followed, the
    guests' requests sent and the state drawn from the server's, the chat items (131, 179 to 182,
    336, 389), the arrivals and departures (526, 527, 529), the session's loss (MCL-Q115
    (b): 329's box, then the main menu).
  - **T7e** Begin from the shell into the map client's play on the server: the guests' waits (731,
    534; MCL-Q117 (a)), the transfer's corner window (`ProgressBar` clip 63 at (622, 403), GENRLTXT 99
    and 100 with the share), the loading screen, play's seat from the setup's token; a runner from
    the main menu in two windows (Host, Search or Join, the choices, Begin, day 2).

  **M8's rest in parallel, whole (the user, 2026-12-22):** T7c to T7e, T8 and T9 built at once by
  several builders, one task each on its own branch, server and protocol changes consented
  (`cross-lane`); four pull requests in turn: A (T7b3 and T9's server fixes), B (the map view's
  fixes, the session under play), C (T7c to T7e), D (leaving and the end, the milestone's closure).

  ### E24 M8 T8 — drops, leaving seats, the game's end (in progress)

  The original's drops, leavings and end read (design-m8 §8.49), the cases designed (§8.50; MCL-Q146 to
  Q152, each built as recommended meanwhile), two builds:

  - **T8a done** 2026-12-22 (in B; `cross-lane`: `GameSession::tell`, `GameSeat::ask_again`; the log's "M8
    T8a", two parts): the session under play. Battles held in a row, a lost connection dialed again,
    a re-join inside a battle, the view opened again after a restart or a cut record, an attack
    without a walk (`MCL-STUB-32`, `-38`, `-39` lifted, `-58` new; MCL-Q171, Q172).
  - **T8b (next pull request)**: leaving, the eliminations' boxes, each seat's end (§8.50's b1 to b8).

  ### E24 M8 T9 — the closure (in progress)

  - **The review done** 2026-12-22: seven reviewers (R1 to R7) at `master` b86ddf6 and the review list,
    which goes to the user at the closure.
  - **The server's fixes done** 2026-12-22 (`cross-lane` server; design-m8 §8.51, the log's "M8 T9"):
    fs1 (R2: a host's map stored by its SHA-256, the whole journal's format 3, the upload's bounds)
    and fs2 (R7 and the session's of R3, R5, R6: the setup phase, protocol v152).
  - **The map view's fixes done** 2026-12-22 (in B; design-m8 §8.51): fm1 (R3: the running map's told
    facts, compared with the folded view after every turn; `MCL-STUB-14` narrowed, `-70`, `-71` new) and
    fm2 (R4, R5, R6: the others' turns, the grafts, the screens as the turn passes, the view's
    clock; MCL-Q167, Q168). **R4-4 is open** until the sub-lane sub1's `f8b1e8bba` is merged (the inbox).
  - **Left:** the kit `m8a`, the hand test and the milestone's closure (D).

- 2026-12-15 (both moved by `map-client-sub2` at E24 M7 T7a, informational, the town screen's
  readers and the events' box M7's; the town game `town-game.txt`, both of its town events
  firing, and its pinned hash unchanged on them; verbatim).

  - 2026-12-15 (the town lane, E09 T91e, `town/e09-t91e`, `cross-lane` with the user's consent;
    **changed in your crate, for your review; nothing to do**): protocol v141, the town readers by
    the part's creature index (`TWN-STUB-30` lifted; `h3_towns::index_creature` and
    `CREATURE_INDEXES` are gone, `TownRuleset::index_of`/`index_creature` in their place):
    `town/fort.rs`' rows and growths and `town/played.rs`' panel cells read the record's line
    `level + 1` at its step (the original's building ids and seven rows kept), the hire's town
    folds the view's list, `town/fired.rs`' added creatures go by line from the highest step; the
    wire's `TownBuildings::available` is a `Vec` (tests clone it) and `Week::Of::creatures` a list:
    `engine/played.rs`' Deity row keeps the first two steps (the original's box), the week passed
    by reference. `tests/engine.rs` adds a 3-step week. SoD's results unchanged.

  - 2026-12-15 (the town lane, E09 T91d2b, `town/e09-t91d2b`, `cross-lane` with the user's
    consent; **in your crate; for your review, nothing to do**): a town event's creatures are a
    `Vec` by line (`TownEvent::creatures`, the part's `lines()` of them; E09 design §169).
    `h3-map-view`'s `town/events.rs` box reads the added creatures by the part's indexes; SoD's
    boxes unchanged. The view's and the wire's fourteen counts (`fired.rs`, `TWN-STUB-30`) follow
    at E09 T91e, which changes your town readers (`cross-lane`, with your inbox told).

- 2026-12-15 (the map-client lane, **E24 M8 T5c's check done**, the agent's addition taken
  before T5c3 by the user, the three defects in one pull request; design-m8 §8.33; the entry as
  it stood in `QUEUE.md`'s T5c, verbatim).

  - **The window's check over a long human turn** (found by T5c2's run, design-m8 §8.32 "Found";
    the agent's addition, before or after T5c3 as the user chooses: T5c3's runner has a headless
    Blue whose turns end at once, which shows none): two defects of `--check` on a server's
    view and one of the window's start, the window's own drawing and play right. (1) A view that opens waiting (§8.23) shows
    the scenario's first message at its first own turn; the headless replay shows it at 20 ms.
    (2) After a waiting End Turn (§8.19), the turns told later are grafted at the End Turn's
    millisecond (`window.rs`: `replay.add_turns(turns_asked, …)` in the `Ended::Grew` branch,
    §8.20), so the replay run from 0 shows the viewer's next turn from then where the window
    showed the wait. (3) The window answers no ping while it loads (`open_window` before
    `view_due`): two windows loading at once on two CPUs, the creator's seat was closed
    `IdleTimeout` before its view opened. Reproduce: two idle windows (Red, Blue) in 1-minute
    Judgement Day, the hand run's recipe of T5c1 with Blue in a window too.

- 2026-12-08 (the map-client lane, **E24 M8 T2c3b done**, kept whole by the user at its start,
  the map's bytes whole in one frame: a custom map's fetch after its game, protocol v121, and
  `06-security.md`'s rules in a `shared/` pull request; the log's "M8 T2c3b"; **T2c done**; T2c's
  entry as it stood in `QUEUE.md`, verbatim).

  ### E24 M8 T2c — the host's map on the server (the accepted draft's points 1 to 3 and 6)

  Cut in three by the user at its start (2026-12-07), T2c2 in two at its own (2026-12-08; both done), T2c3 in two at its own (2026-12-08; T2c3a done), each one `cross-lane` pull request into the
  server lane's paths (the user's consent per pull request, the server lane told); the lobby's game
  from a host's map stays T4's and T7's.

  #### T2c3b — after the end: a custom map's fetch over the wire

  - **Scope:** the next protocol version (v120 is the town lane's Obelisks): a client's fetch of a
    finished game's custom map, read from `<id>.h3m` beside its archived replay (design §8.9, T2c3a):
    by the archive's id as `FetchArchived` (any client, a listed replay), and by a seat of the game
    after its end as `FetchReplay`; refused for a shipped map (none beside: the replay names it by
    hash), an offer's game, a game not over and a replay the archive does not list; the map's bytes
    within the outgoing frames' bound (base64, as the upload's; pieces if a map's file may exceed
    one frame: settled at the cut); the test client's fetch; `docs/06-security.md`'s rules for a
    client's map (the upload's bounds and refusals, the fog's rule while the game runs, the fetch
    after the end, the shipped maps never served: a `shared/` pull request).
  - **From T2c3a** (the user's cut, 2026-12-08): the table (the base game's 161 copies), the
    retention and the map beside its replay are done; the rest of T2c3's scope.
  - **Acceptance:** the fetch's rule tested (a custom map served after the end only to whoever may
    fetch the replay, a shipped one never, also when a host uploaded it); the decoder's mutation
    tests with the new messages; the log's "M8 T2c3b". **Depends on:** T2c3a (2026-12-08).
    **Status:** ready; its cut with the user at its start.

- 2026-12-08 (the map-client lane, **E24 M8 T2c3a done**, T2c3 cut in two by the user at its
  start: the table (the base game's 161 copies) and the retention now, the fetch over the wire and
  the security doc T2c3b; the log's "M8 T2c3a"; T2c3's entry as it stood in `QUEUE.md`, verbatim).

  #### T2c3 — after the end: the shipped maps' table and a custom map's fetch

  - **Scope:** the committed table of the shipped maps' identities (names and content hashes); the
    archive keeping a custom map beside its replay and dropping it with it; the fetch to whoever may
    fetch the replay, a shipped map never (also when a host uploaded it); `docs/06-security.md`'s
    rules for a client's map (a `shared/` pull request).
  - **The table's copies** (the user, 2026-12-07): a map shipped in byte-different copies is listed
    once per copy. Found at T2c's start: **Faeries** has two (the 1999 SoD copy and the Complete
    edition's, which HotA's and WoG's installations share); **All for One** and **Ascension** have
    one each, the 1999 bytes of the SoD and HotA installations: the user's Complete and WoG copies
    were saved again by accident (2024-12-29 and 2025-01-26; only the unused bytes of colours nobody
    plays differ), and `original-data` was set back to the shipped bytes the same day. A session
    without the user's computer needs the SoD copy of Faeries staged (`D:\Heroes3\HoMM 3 SoD\Maps`).
  - **Acceptance:** the fetch's rule tested (a custom map served after the end only to whoever may
    fetch the replay, a shipped one never); the log's "M8 T2c3". **Depends on:** T2c2 (done 2026-12-08).
    **Status:** ready; its cut with the user at its start.

- 2026-12-08 (the map-client lane, **E24 M8 T2c2b done**, kept whole by the user at its start:
  the rules in the lobby's `Games`, no upload bound listed; the log's "M8 T2c2b"; its entry as it
  stood in `QUEUE.md`, verbatim).

  #### T2c2b — the lobby names the rules for hosts' maps

  - **Scope:** the protocol version after v118: the server's rules for hosts' maps named where a host
    chooses (the lobby's `Games`, or the card: settled at the cut), each with what a `[[map]]`
    offer's entry names but the map (id, packs, profile, options, the ruleset's hash, difficulty,
    computer, clock), built from `[[host_rules]]` at start; the test client reading them; every
    build of the changed message in the clients' workspace (`scripts/verify-once.sh clients`).
  - **From T2c2a** (design §8.7): an upload names its rules by id; until T2c2b a client knows the id
    from its operator. T2c2's split by the user (2026-12-08): the rest of T2c2's scope.
  - **Acceptance:** the rules listed with their hashes, an upload under a listed id creating its
    game; the decoder's mutation tests with the new field; the log's "M8 T2c2b". **Depends on:**
    T2c2a (done 2026-12-08). **Status:** ready; its cut with the user at its start.

- 2026-12-08 (the map-client lane, **E24 M8 T2c2a done**, T2c2 cut in two by the user at its
  start: the upload now, the lobby's rules T2c2b; the log's "M8 T2c2a"; T2c2's entry as it stood
  in `QUEUE.md`, verbatim).

  #### T2c2 — the upload over the wire

  - **Scope:** the next protocol version (v117 is the town lane's Castle Gate): the upload's opening
    (its size and the ruleset), its pieces within `max_frame`, the game created from the finished
    upload; one upload per connection, its bound and its time; the card or the lobby naming the
    rulesets for hosts' maps; the decoder's mutation tests; `h3-server`'s test client uploading; a
    game created and played end to end.
  - **From T2c1** (design §8.6): the messages call `registry::accept_host_map` (off the async
    runtime: it parses and imports) and `create_host_map`, whose `expect(dead_code)` then go
    (`MCL-STUB-29` lifted); `host::Refused`'s kinds map to the wire's refusals. The rates bound an
    upload's time (`max_frame` 4 KiB at 20 messages a second: a 4 MiB map is over a minute): the
    design settles a piece's size or the upload's own allowance.
  - **Acceptance:** the wire's refusals (each bound, a piece out of order, a second upload, a hostile
    file); an end-to-end game from an uploaded map; the log's "M8 T2c2". **Depends on:** T2c1
    (done 2026-12-07). **Status:** ready; its cut with the user at its start.

- 2026-12-07 (the map-client lane, **E24 M8 T2c1 done**: the log's "M8 T2c1"; its entry as it
  stood in `QUEUE.md`, verbatim).

  #### T2c1 — the server accepts a host's map, in-process, no wire (**in progress**, 2026-12-07)

  - **Scope:** the configuration's rulesets for hosts' maps (none: refused) and the server's bound
    below `h3_map::Limits`; the load (the bound, the parse, the import under the named ruleset, the
    setup's start, the pictures), any refusal refusing it whole with no state touched; the map
    stored under its content hash in the data folder, written by the game's thread before its
    journal; the whole game's journal naming the stored map (a format step), its restart, resume and
    verification reading it there, a missing or changed map voiding the game; a game from a host's
    map never ranked (by construction: whole games have no ranked path before E28).
  - **Acceptance:** the server's tests of the load's refusals (each bound, a hostile file, a ruleset
    not allowed: no file, no journal, no game), of a game created from a host's map, of a restart
    from its stored map and of a missing or changed stored map voiding it; the log's "M8 T2c1".

- 2026-12-07 (the map-client lane, **E24 M8 T2b done** with T2b3c: the log's "M8 T2b3c"; its
  entry as it stood in `QUEUE.md`, verbatim).

  ### E24 M8 T2b — the pictures over the wire (the accepted draft's points 4 and 5)

  - **Scope:** the draft `adr-drafts/0020-amendment-map-from-host.md` (accepted by the user at T2a,
    2026-12-05) built for the pictures: `h3_map` gives the picture layer beside the import's map
    (the adventure lane's paths: each tile's terrain, river and road pictures and flags, each
    object's template; never in the engine's state); the protocol's session keeps it and the wire
    carries it with a viewer's snapshot and reveals, each template once with the first object that
    uses it (the server lane's paths, a protocol bump; the snapshot's and reveal's sizes measured on
    an XL map as E16 M5 T7a1 did); `h3_map_view` takes a view's art from its frames, the hot seat's
    too (this lane's; the captures keep their files, `drawn` as before). `cross-lane` pull requests
    by this lane with the user's consent per pull request, the adventure and server lanes told;
    the ADR's `shared/` pull request (ADR-0020 point 8, ADR-0018 points 8, 11, 12) merged before
    the first build.
  - **Acceptance:** play's views (the hot seat's, the scripted games') drawn from the wire alone,
    no map file read in play, as today's (`drawn` the same); the protocol's wire form test; the
    log's "M8 T2b".
  - **Cut by the user** (2026-12-06): the ADR's `shared/` pull request (#1474, merges first);
    **T2b1** the layer (`h3_map::pictures`, done 2026-12-06, the log's "M8 T2b1"); **T2b2** the
    wire (protocol v113, done 2026-12-06, the log's "M8 T2b2"); **T2b3** the view from the frames,
    cut by the user at its start (2026-12-06; design §8.3): **T2b3a** done 2026-12-06 (the hot
    seat's session pictured, `h3_map_view::art::told::ToldArt` from a view's pictures, drawing
    unchanged; the log's "M8 T2b3a"); **T2b3b** cut by the user at its start (2026-12-06):
    **T2b3b1** done 2026-12-06 (the wire's objects in the map's order among those told, MCL-Q99
    (a): protocol v115, `Pictures::places`, `cross-lane`; the log's "M8 T2b3b1"); **T2b3b2** done
    2026-12-07 (kept whole by the user at its start: play's view on its told objects, no map file
    in the live calls; the log's "M8 T2b3b2"; `MCL-STUB-28`); **T2b3c** below.
  - **T2b3c** (next; its cut with the user at its start): what play still reads from the file that
    is no picture: Pandora's text and a guarded object's message (`paint::Bodies`, `MCL-STUB-28`:
    the hot seat's host's file since T2b3b2), the hero types' names (`MCL-STUB-27`): over the wire
    (T3's list, `cross-lane`) or the file's until T3, each a stub. (A hero's portrait and name are
    the view's looks' since M6 T3a, the towns' names the wire's `Town::name`, the teams the view's
    since T2b3b2.)

- 2026-12-07 (`map-client-sub2`, **E24 M7 T3 done** with T3b2b: the log's "M7 T3b2b"; its
  entry as it stood in sub2's queue, verbatim; and the inbox note it acted on, verbatim).

  ### E24 M7 T3 — the town screen in play (cut by the user at its start, 2026-12-06: T3a, T3b)

  Offered in two at the bars (or three, or whole); the user took two, T3a first. The facts found at
  the cut: the engine's view has what the screen shows but the growths' map inputs (`TownBuildings`:
  `built` by the faction's town record's index, `available`, `portal`, `pond`; `TownOwnerFacts`:
  hall, income; `Garrison::army` by slot for the owner's team; `GarrisonHero` with its `OwnMapHero`;
  the visitor the own hero on the entrance); `h3_game`'s `GrowthInputs` are no view's fact. The
  engine's `Open` runs the Vortex, then the learning (E09 design §90); a hero's entry already ran
  both at its visit's end (§89), so it sends none. The original's opening runs
  `town_visit_buildings` 0x5BD8E0 at `town_screen_init`'s end (0x5C65C5, after the load's fades):
  the Vortex's box GENRLTXT 580, the Stables' 581, the hero buildings' 582 to 586 (`docs/exe/
  map.toml`); `town_heroes_learn_spells` 0x5BE030 shows nothing.

  #### E24 M7 T3b — the bars in play (offered in two, three or whole; taken whole by the user, then cut at the map's side, 2026-12-06: T3b1, T3b2)

  The cut's finding: play's map model (`h3_map_view::timeline`) learns no hero leaving or arriving
  outside a walk or a battle, so a heroes' move on the town screen would leave the map's heroes stale
  after its close. T3b1 (the moves recorded, modelled and played, the heroes' a notice in play) is
  done (the log's "M7 T3b1", design §7.22).

  #### E24 M7 T3b2 — the map learns the town screen's heroes' moves (offered in two, the map's side first, or whole; cut by the user at its start, 2026-12-06: T3b2a, T3b2b)

  T3b2a (the map's model told of the moves at the screen's close, `reach::TownAfter`,
  `Closing::after`) is done (the log's "M7 T3b2a", design §7.23).

  #### E24 M7 T3b2b — the town screen's heroes' moves played

  - **Scope:** the heroes' moves played in play (`town_play::Hosted::answer`: `Ask::Heroes` through
    `Bars::command`'s `TownCommand::Heroes` and the session, the refusals' boxes T3b1's;
    `MCL-STUB-203` lifted, `Notice::TownHeroes` and its catalogue key gone where unused); the close's
    `TownAfter` built from the session's views before the screen and after it (the heroes gone and
    come by their ids, a come one's look and facing as the view's, the kingdom's heroes in the
    engine's list order with their rows and status windows as `engine::panels` builds a turn's, the
    towns' windows) into `Closing::after` for the replay and `start`'s `Hosted` (the lane's TRAPS: a
    hosted screen's close is the start's too); the visitor's army after T3b1's stacks' moves in the
    map's windows.
  - **Acceptance:** the Definition of Done; a played window game (`castle-pair` or `castle-bars`)
    with each move (in, out, the swap by the portraits and Space) whose heroes' moves are the
    engine's, the map after the close as the engine's view (the lists, the windows, the heroes on
    the view, the mouse-over), every frame read back exact and every change the headless loop's.
  - **Depends on:** T3b2a (done). **Status:** next.

  - 2026-12-06 (`map-client-sub1`, E24 M6 T3b2a; **for your harness, a failing check on
    `master`**): `python3 -m unittest test_h3map` from `clients/capture/` fails
    `TownSequences.test_every_sequence_passes_its_checks` on `master` (9890e4c) as on this branch:
    `castle-visit`'s situation has no town still (`None != [20, 20]`). Nothing of M6's touches it.

- 2026-12-05 (this lane, **E24 M5 closed** at T8: the fifth hand test and T13, the review list's
  additions accepted, M5 archived; the log's "M5's closure"): the task as it stood, verbatim but
  its end.

  ### E24 M5 T8 — M5's closure

  - **Scope:** fresh reviewers (one per area), their findings fixed or asked, M5's review list for
    the user, the epic's M5 archived, a hand-test kit on the user's machine (`clients/out/win/`).
    T7b's findings left (design §5.39): a hot seat's human whose last hero another human beat
    (Blue's day 8 of `judgement-day.window.txt`) has its cover with no "Blue's turn." box, read and
    fixed; `MCL-STUB-17` (the Idol's and the Camp's visits told nothing) and `-18` (a walk's
    revealed objects the map file's) kept or lifted as the review decides.
  - **Acceptance:** the exit (the epic's M5); the user's checkpoint.
  - **Depends on:** T7b (done). **Status:** kept whole by the user at its start (2026-12-01), its
    checkpoint after the client lane's "Begin calls play" (merged, #1298). The box, the six
    reviewers and their fixes **done** 2026-12-02 (the log's "M5 T8", design §5.40; #1308). **The
    checkpoint** 2026-12-02 (the log's "M5 T8's checkpoint"): the kit in the user's
    `clients/out/win/` (`m5.cmd`, `m5-part3.cmd`, `m5-notes.txt` with the user's notes, `m5/`); the
    hand test's findings cut into T9a to T9c by the user; the review list read (the log). T9a
    **done** 2026-12-02 (the log's "M5 T9a", design §5.41: `MCL-STUB-18` lifted); T9b **done**
    2026-12-03 (the log's "M5 T9b", design §5.42: `MCL-STUB-19` lifted); T9c1 to T9c3 **done**
    2026-12-03 (design §5.43 to §5.45: `MCL-STUB-17` lifted). The second kit **built** 2026-12-03
    (the log's "M5 T9's kit": `m5b.cmd`, `m5b-notes.txt`, `m5b/` in the user's
    `clients/out/win/`). **The second hand test** 2026-12-03 (the log's "M5's second hand test":
    `m5b-notes.txt`, staged; MCL-Q89 (a) and MCL-Q91 confirmed, MCL-Q90 answered): its findings
    cut by the user into T10a to T10d; T10b (the battle's cursor) and T10d (the mouse-over's
    marks) **done** 2026-12-03 (the log's "M5 T10b", "M5 T10d", design §5.46), T10c and T10a
    **done** 2026-12-03 (the log's "M5 T10c", "M5 T10a", design §5.47, §5.48). The third kit
    **built** 2026-12-04 (the log's "M5 T10's kit": `m5c.cmd`, `m5c-notes.txt`, `m5c/`, attached to
    the session's chat as `m5c-kit.zip`; T10c's coverage gap fixed in the same pull request).
    **The third hand test** 2026-12-04 (the log's "M5's third hand test": `m5c-notes.txt`, staged):
    its findings cut by the user into **T11a** (the battle after a cast: its cursor, the active
    stack's shadow, the map's options after it), **T11b** (two humans meeting: play ended at Blue's
    attack on Red; Blue's hero hidden in Red's view), **T11c** (the battle's start and sound in
    play: the fade-in's freeze, the map's music in the battle, the buttons' clicks) and **T11d**
    (the map's: the attack cursor beside a guard, the options' "Return to game" delay), in that
    order; a fourth hand test after them, then M5 archived. T11a **done** 2026-12-04 (the log's
    "M5 T11a", design §5.49: a hero's cast's turn goes on; `cross-lane`); T11b **done** 2026-12-04
    (the log's "M5 T11b", design §5.50: the attacker in turn through a two humans' battle; the
    engine's `HeroSighted`, protocol v104, and a view's start with it; another human's turn seen
    live, not played again before the cover; `cross-lane`); T11c **done** 2026-12-04 (taken whole
    by the user at its start, one pull request; the log's "M5 T11c", design §5.51: the battle's
    tracks decoded ahead, a decoding settled before the hand-over, a regain keeps a pending track
    (MCL-Q95), the panel buttons' press sample, the battle's sound in the report; `cross-lane`);
    T11d **done** 2026-12-04 (taken whole by the user, one pull request; the log's "M5 T11d", design
    §5.52: the guarded tiles in the engine's `Moves`, protocol v109, MCL-Q37 (a) for them; a hosted
    dialog's close drawn at once; `cross-lane`). The fourth kit **built** 2026-12-04 (the log's
    "M5 T11's kit": `m5d.cmd`, `m5d-notes.txt`, `m5d/` in the user's `clients\out\win\`, also
    `m5d-kit.zip`). **The fourth hand test** 2026-12-04 (the log's "M5's fourth hand test"): its
    findings cut by the user into **T12** (one pull request, `cross-lane`): **done** 2026-12-05 (the
    log's "M5 T12", design §5.53: a hero a walk reveals drawn at once, MCL-Q94 (a); the battle
    loaded once, its clips decoded ahead; the cursor after a battle reported and set again).
    The fifth kit **built** 2026-12-05 (the log's "M5 T12's kit": `m5e`). **The fifth hand test**
    2026-12-05 (the log's "M5's fifth hand test"): two findings reproduced here (the user's rule
    since: `docs/08-work-process.md`, "Checkpoints"), cut by the user into **T13** (one pull request:
    the cursor after a zone's fight, a random monster's attack picture), **done** 2026-12-05 (the
    log's "M5 T13", design §5.54); the third, MCL-Q97, to a recording of the original (below).
    **M5's closure** 2026-12-05 (the log's "M5's closure"): no sixth kit (the user); the review
    list's additions accepted with the user's conditions, the epic's M5 archived, the README's E24
    row (`shared/`); the follow-ups queued (the visit's end redrawn item by item, the battle loaded
    without a freeze, MCL-Q97's recording).

- 2026-12-03 (this lane, E24 M5 T9c done: T9c1 to T9c3, the user's cut at its start; the log's
  "M5 T9c1" to "M5 T9c3", design §5.43 to §5.45, MCL-Q92, MCL-Q93, `MCL-STUB-17` lifted): the task
  as it stood, verbatim but T9c3's done.

  ### E24 M5 T9c — the map's facts left (the user's group C)

  - **Scope:** `MCL-STUB-17` (the boxes of the 17 classes whose visit shows none; the user saw
    nothing at an Idol). Placed elsewhere by the user: the map's right-click popups to M6; the red
    path past today's reach to the adventure lane (MCL-Q88). **Cut in three by the user at its
    start** (2026-12-03), one kit and the second hand test after all three:
    - **T9c1 — Judgement Day's and the primary skills':** the Idol of Fortune (38, the Temple's
      shape by the day of the week) and the four primary-skill objects (the Mercenary Camp 51, the
      Marletto Tower 23, the Garden of Revelation 32 as the Star Axis' find; the Library of
      Enlightenment 41 with its refusal). **Done** 2026-12-03 (the log's "M5 T9c1", design
      §5.43).
    - **T9c2 — the luck, morale and movement objects:** the Buoy 11, the Swan Pond 14, the Faerie
      Ring 28, the Fountains of Fortune 30 and of Youth 31, the Mermaids 52, the Oasis 56, the Rally
      Flag 64, the Watering Hole 110. **Done** 2026-12-03 (the log's "M5 T9c2", design §5.44;
      MCL-Q92).
    - **T9c3 — the rest:** the Magic Spring 48, the Sirens 92, the Stables 94. **Done**
      2026-12-03 (the log's "M5 T9c3", design §5.45; MCL-Q93).
  - **Depends on:** T9b (done 2026-12-03). **Status:** done.

- 2026-12-03 (this lane, E24 M5 T9b done, kept whole in one pull request by the user and done
  by six workers in turn: the log's "M5 T9b", design §5.42, MCL-Q89 to Q91, `MCL-STUB-19` lifted,
  `MCL-STUB-25`, `-26`): the task as it stood, verbatim.

  ### E24 M5 T9b — the hand-over, the sounds and the review's changes (the user's group B)

  - **Scope:** the hand test's notes (`m5-notes.txt`, parts 1, 4, 5), each read in the original
    where the reading is missing: after the hand-over box's OK the map stays covered until the new
    week's sound ends (the original starts the turn at once: design §5.31's wait for the cover's
    sound); the new week's sound played twice, and again when the selection switches between hero
    and town; the step sound looping while a box at a walk's end is open (a chest), the chest's
    sound; System Options stopping the music at once (the client lane's dialog or play's); a
    single scenario's first day without the new day's or week's sound, and whether the original
    lowers the music under it; the Move Reminder asked with no points left (`next_hero`'s
    `movable`). From the review list (the user, 2026-12-02): `MCL-STUB-19` lifted (a defending
    human's level-up after a two humans' battle asked of that human); Auto Combat's fallback for a
    refused choice Defend, never a retreat or a surrender (the original has no such case).
  - **With it:** the inbox's note from the client lane (2026-12-02, E27 M5 T1c2), its (2) Move Hero
    under a hot seat's first cover and (3) the cover's wait after its OK (`wait_for_sample` holds
    4 s with no sample playing; the original starts the turn in the OK's step): the same code.
  - **Depends on:** T9a (done 2026-12-02). **Status:** queued.

- 2026-12-03 (this lane, E24 M5 T9b: the client lane's note below acted on: its (2) and (3)
  built at T9b, the shell's moved shots told in the client lane's inbox): the note as it stood,
  verbatim.

  - 2026-12-02 (the client lane, E27 M5 T1c2, `client/e27-m5-t1c2`; **two findings for you
    (decision 90, CLT-Q181 (a)), and the client lane's `cross-lane` change coming in your play's
    start (decisions 89, 90; CLT-Q180 (a))**): the shell's in-play recipes played under Wine and
    compared with your play in the replay (`docs/epics/E27-log.md`, "M5 T1c2"). (1) **The pointer
    at play's start** (the client lane's, at its M5 T2, with (4)): `paint::played_start` gives
    play `pointer: PARK` (700, 300, the harness's park), so play draws its cursor there until the
    first move, in a real window too; the original keeps it where the player left it
    (`end-score-press`'s `turn`: at Begin's click, 497, 555). (2) **Move Hero under a hot seat's
    first cover** (yours): the original shows its horseman (as enabled) under the cover of a
    game's start, blank once the map shows; play leaves it blank (`end-score-press`'s `turn`,
    (681, 261) to (709, 291); your `seat-start` reads "move hero's state 1 to 0" at the start).
    (3) **The cover's wait after its OK** (yours): `wait_for_sample` holds the start only while
    `NewWeek.wav` plays (at most 4 000 ms). The shell's runs have no sound driver and the effects
    at 0: no sample starts, and the original starts the turn in OK's own step (Return at 1 000,
    the map and the day-1 box at 1 100); with sound at volume 5 at 5 000 (as your `seat-start`);
    with sound and the effects poked to 0 no sample and no wait. Play waits 4 s always (5 010 in
    the replay, 10 ms after the original's rule: not looked into). The client lane's T6 needs (2)
    and (3) for `end-score-press`. (4) **The map's fade in at play's start** (the client lane's,
    `cross-lane` at its M5 T2, you told then): after a single game's Begin the original shows the
    black with the map's first fade-in step at once, a second 50 ms later, the map whole 100 ms
    after the black (0x6032E0, not read); its 180-ms redraws run on a grid from Begin's time (the
    load). Play draws the map whole at the black: every in-play shot of a single game is 100 ms
    early. (5) **Masks:** `opt-first`'s `map` (`clients/capture/shell/options.toml`) masks the
    engine's draws (seed 0: the town, the hero, monsters, panels, the starting bonus) and every
    animated object (the original's phases are its draws at the load, your design §1.6); outside
    them your play's map is the original's pixel for pixel, at every pairing of 2 s of both sides'
    animation.

- 2026-12-02 (this lane, E24 M5 T9a done, kept whole by the user at its start with a monster's
  word for the mouse-over folded in, the kit after T9c: the log's "M5 T9a", design §5.41,
  `MCL-STUB-18` lifted): the task as it stood, verbatim.

  ### E24 M5 T9a — the hand test's blockers (the user's group A)

  - **Scope:** `MCL-STUB-18` lifted: a random monster revealed mid-view drawn as what it became (the
    user saw "MON 3" placeholders on every monster walked toward): the painter's monster shapes and
    an overlay of the reveal's `became` laid over the map's objects (the draw, the mouse-over's
    class), as `Owners` is. Its other blocker, the walk's error from the shell (a key or a click
    just after a walk's click), was found and fixed at T8's checkpoint (the log).
  - **Not here:** the walk's stop and the step-by-step reveal (MCL-Q87, MCL-Q39: the adventure and
    server lanes'; `MCL-STUB-24` meanwhile).
  - **Acceptance:** a walk toward a random monster on Judgement Day shows its creature under Xvfb;
    `check.sh`; a kit for the user.
  - **Depends on:** T8's checkpoint. **Status:** queued.

- 2026-12-01 (this lane, E24 M5 T6e done in three parts, cut by the user at its start: the
  log's "M5 T6e1" to "M5 T6e3", design §5.37: the guards' fights in play and in the record
  player, MCL-Q84, MCL-Q85, MCL-Q48 added to, `MCL-STUB-7` narrowed, `MCL-STUB-9`, `-10` lifted,
  `MCL-STUB-14`, `-15`): the task as it stood, verbatim.

  ### E24 M5 T6e — the guards' fights in play

  - **Scope:** the guards' questions T4c left notices (`MCL-STUB-7`'s fights: a mine's, a
    dwelling's, a bank's, a guarded pile's question asked in play, Part A's questions in
    `visits::opened`, an OK that fights in `wire_answer`), their battles hosted as T6a's, each
    object's boxes and flag after the battle (Pandora's Box's rewards, `MCL-STUB-10`); an event's
    guards told as a find (`MCL-STUB-9`); the record player's walks' and answers' battles by the
    switch as play's (design §5.33: `battle_start` fades every shown battle; §5.20's plain cut was
    no reading).
  - **Acceptance:** each kind played in a hot-seat game under Xvfb, `--check` exact; the record
    player's battles as recorded (`drawn`); the scoped verify.
  - **The cut** (the user's confirmation at its start, 2026-12-01; on `map-client/e24-m5-t6e`,
    stacked on T6d's branch, one worker a part, one pull request after T6e3): **T6e1** the guards'
    questions asked in play (`MCL-STUB-7`'s fights: a mine's, a dwelling's, a bank's, a guarded
    pile's, in `visits::opened`), an OK that fights in `wire_answer`, their battles hosted as T6a's
    (**done** 2026-12-01: design §5.37, the log's "M5 T6e1"); **T6e2** each object's boxes and flag
    after the battle (Pandora's Box's rewards, `MCL-STUB-10`), an event's guards told as a find
    (`MCL-STUB-9`) (**done** 2026-12-01: design §5.37, the log's "M5 T6e2"); **T6e3** the record player's walks' and answers' battles by the switch as
    play's, the sequences `drawn` as recorded, each kind played in a hot-seat game under Xvfb with
    `--check` exact (T6e1's change at a battle's close not as the headless loop's fixed at T6e2:
    design §5.37), the scoped verify, T6e's pull request.
  - **Depends on:** T6a. Cut out of T6a at its end (2026-11-28: the runner's, the guards' questions
    were T4c's notices). **Status:** in progress (T6e1, T6e2 done; T6e3 next).

- 2026-12-01 (this lane, E24 M5 T6c done, kept whole by the user: the log's "M5 T6c", design
  §5.35: the defended and the two humans' battles built, the six sequences in `sequences.toml`,
  MCL-Q81 to Q83, `CLT-STUB-5` and `MCL-STUB-3` lifted, `MCL-STUB-12`, `-13`): the task as it
  stood, verbatim.

  ### E24 M5 T6c — the defended and the two humans' battles built

  - **Scope:** `MCL-STUB-3` (play and the record player hand a defended battle over, with its
    cover) and `CLT-STUB-5` (one battle seat over both humans' sides, each command its side's
    player's: this lane's change in `h3-battle-client`, a `cross-lane` pull request with the user's
    consent of 2026-11-28, the client lane's inbox told); the result in each human's view. T6b's
    findings (design §5.34, "What T6c builds from these"): the defended battle is a computer's attack
    only, so play's waits for `MCL-STUB-5` and the record player's comes first; the result window in
    the viewing player's colours (MCL-Q79); the panel built in the defender's colours; no town screen
    after a capture. First: a town's garrison in `h3_map::writer` (both sieges' garrisons are written
    into the original's memory only: an additive `cross-lane` change, the adventure lane's inbox
    told) and the level-up's hero in the harness (TRAPS); each sequence moved into `sequences.toml`
    once played.
  - **Acceptance:** both played in a hot-seat game as T6b recorded them; the scoped verify and the
    client lane's check.
  - **Depends on:** T6b. **Status:** queued.

- 2026-11-28 (this lane, E24 M5 T6b done, kept whole by the user: the log's "M5 T6b", design
  §5.34: the defended and the two humans' battles read and recorded under Wine, six sequences in
  `clients/map/to-record.toml`, MCL-Q79, MCL-Q80): the task as it stood, verbatim.

  ### E24 M5 T6b — the defended and the two humans' battles read and recorded

  - **Scope:** another human's hero attacking a human's hero and town in a hot seat, read and
    recorded under Wine (`h3map.py`'s `hot_seat`): the cover before it (`adventure_battle` 0x4AE194
    to 0x4AE233: GENRLTXT 48 with 49, 50 or 430, the cover with the defender's colour; design §5.31,
    "A defended battle's cover"), the one combat screen with both sides by mouse, the return to the
    attacker's view; what `MCL-STUB-3` and `CLT-STUB-5` need; `seat-*` sequences.
  - **Acceptance:** each recorded twice the same; the readings in the design.
  - **Depends on:** T6a. **Status:** queued.

- 2026-11-28 (this lane, E24 M5 T5 done, kept whole by the user, in five parts: the log's
  "M5 T5, parts one and two" to "part five", design §5.31 and §5.32: the hand-over and the
  clock read, recorded in a hot seat under Wine and built, MCL-Q70 to Q77, `MCL-STUB-8`): the
  task as it stood, verbatim.

  ### E24 M5 T5 — the hand-over and the clock

  - **Scope:** the original's human start in a hot seat read whole (`next_player_turn` 0x4C6FE0's
    human branch at 0x4C7710: the covered view 0x699538, GENRLTXT 14 "%s's turn.",
    `turn_start_screen` 0x419E00; GENRLTXT 352 "It's %s's turn." read for its caller) and its turn
    timer (`turn_time_expired_end` 0x4087F3: GENRLTXT 202; the warnings, GENRLTXT 627 to 630),
    recorded under Wine in hot seat (the harness's `hot_seat`, two humans and a turn's duration),
    built on the session's clock (the duration from `begin::Game`, CLT-STUB-11's lift with the
    client lane).
  - **Acceptance:** the hand-over and the clock's boxes as recorded, frame by frame; the scoped
    verify.
  - **Depends on:** T3b (T4a for the clock's input). **Status:** queued; original data and Wine
    needed.

- 2026-11-27 (this lane, E24 M5 T4c done, kept whole by the user, in four parts: the log's
  "M5 T4c, part one" to "part four", design §5.28 to §5.30: the screens' notice closing a
  decision the view does not ask (`MCL-STUB-7`), the facts audit (MCL-Q61 to Q69), the creatures'
  handles, T4's game on `Barbarian Breakout`): the task as it stood, verbatim.

  ### E24 M5 T4c — the screens' notice, the facts audit, T4's game

  - **Scope:** a screen of M6 or M7 (the hero and town screens, the spell book, a visit window) a
    notice in the client's words, its decision closed (`MCL-STUB-7`, planned); the facts audit
    (**facts first**, the user at T0): no rules table of the client's and no map text read from the
    file in play (the finds' and the hints' tables, the visit marks, the town names), each fact the
    view lacks an `MCL-Q<n>` and a note in the engine lanes' inboxes; the list of facts the view
    lacks completed in the epic's risks (begun at T4a). From T4b: MCL-Q59's client part (the
    replies taken from the record's events where they carry them); a decision the view does not
    ask (a dwelling's or a Refugee Camp's hire dialog, a Shipyard's boat, a University, a market,
    an Altar, a Hill Fort, a map Tavern, a meeting, an army dialog) holds the game until answered:
    the notice closes it (its `Close` or decline) so play goes on.
  - **Acceptance:** a hot-seat game played by keys and mouse from Begin (until the shell's crate,
    `h3-map-view play`) through several days, every command accepted by the engine; scripted games
    compared with the original's frames where the commands are the same; the list in the epic's
    risks; the scoped verify.
  - **Depends on:** T4b (done). **Status:** queued (next).

- 2026-11-26 (this lane, E24 M5 T4b done, kept whole by the user, in two sessions: the log's
  "M5 T4b, part one" and "part two", design §5.27: a visit's questions, choices and level-ups
  and Space's visit answered through the host, the client's own random picks, MCL-Q59 and
  MCL-Q60): the task as it stood, verbatim.

  ### E24 M5 T4b — every box answered as its command

  - **Scope** (T4 cut in three by the user at its start, 2026-11-26; T4a done: the walks through
    the engine, design §5.26): every box M4 shows answered by the player as the command through the
    host (a question, a choice, a level-up, a find's OK where the engine waits, the week's and
    month's messages), as T4a asks a walk (the loop marks the answer's millisecond, the host plays
    the session's `Answer` and gives the record's facts, the loop runs again from before it); Space's
    visit; the original's random picks (a computer turn's music, the pickup sounds, an unnamed
    town's name) from the client's own seeded generator in play (M4's review item 2), the recorded
    draws kept for recordings and records; **facts first**: each fact a box lacks an `MCL-Q<n>` and
    a note in the engine lanes' inboxes. Seen at T4a: the Redwood Observatory's visit tells nothing.
  - **Acceptance:** a hot-seat game's visits (a pile, a chest's choice, a question's yes and no, a
    level-up, a week's start) answered in the window under Xvfb, every answer accepted by the
    engine, every view's frames read back exact and as the headless loop's; the records played by
    `h3-map-view record`; the scoped verify.
  - **Depends on:** T4a (done). **Status:** **in progress** (kept whole by the user at its start,
    2026-11-26; branch `map-client/e24-m5-t4b`, no PR yet). **Done** (the log's "M5 T4b, part
    one", design §5.27): every question and choice of a visit and every level-up answered through
    the host, a next question (a monster's flight), a visit's level-ups alone, checked under Xvfb.
    **Left:** Space's visit (`Unplayable::Visit` live: the engine's `Revisit`, its visit read from
    the record: `engine::played` takes no `Revisit` yet); the week's and month's boxes (whether
    the engine waits); the original's random picks in play from the client's seeded generator (a
    computer turn's music, the pickup sounds, an unnamed town's name; the recorded draws kept for
    recordings and records); the facts' questions (`MCL-Q59` on: the replies built from the
    client's tables and the map's text, the epic's risks; the Redwood Observatory's find); the
    acceptance's week's start; then the PR.

- 2026-11-26 (this lane, E24 M5 T3b done, kept whole by the user: the log's "M5 T3b", design
  §5.25: each human's view in turn from its record since it was left, End Turn through the
  session, the same human's next day in place, the clock on the window's): the task as it stood,
  verbatim.

  ### E24 M5 T3b — the session in the window

  - **Scope** (T3 cut in two by the user at its start, 2026-11-25; T3a done: `h3_map_client::hot_seat`,
    the session hosted headless): the window's End Turn through the session (`HotSeat::end_turn`:
    the timeline's End Turn with no next turn known asks the host), the map drawn from the current
    human's view and switched at each human's start (set up from that human's current
    `GameObservation`, not only the game's first snapshot: `engine::start`'s `Cut` for a live
    start), the session's `elapse` and `deadline` on the window's clock (a turn whose time ran out
    switching the view too); each seat's record kept as the game goes (`--records` at play's end,
    as T3a's headless run). Started from the shell's Begin once the client lane's shell crate
    calls `play` (lifts `CLT-STUB-13` with it, its inbox told at T2b); Load once the engine changes
    a loaded game's humans (the adventure lane's inbox, 2026-11-21). No input yet but End Turn.
  - **Acceptance:** a two-human game on a shipped map begun by `h3-map-view play` (the shell's Begin
    when its crate is there), each End Turn passing to the next human's view, under Xvfb with
    `--check`; each seat's record played by the record player (`h3-map-view record`) as the game
    went; the scoped verify.
  - **Depends on:** T3a (done); the client lane's shell crate for Begin (until then `h3-map-view
    play`). **Status:** queued (next).

- 2026-11-25 (this lane, E24 M5 T2c done: the log's "M5 T2c": `h3_protocol::record`, one
  reader of both kinds of record beside the server's writer, MCL-Q57; `h3-view`'s and
  `h3-map-view`'s readers moved onto it): the task as it stood, verbatim.

  ### E24 M5 T2c — one record reader shared with the client lane (the layering's third part)

  - **Scope:** one record reader shared by both lanes (`h3_view::game_record` and `h3-map-view`'s
    own): the place, in the common foundation or beside the server's writer, agreed with the
    client lane and, beside the writer, the server lane; both lanes' readers moved onto it.
  - **Acceptance:** as T2a's and T2b's (`drawn` all the same, the golden records as before, the window under
    Xvfb, `check.sh`), and the client lane's record tests as before.
  - **Depends on:** T2a (done). **Status:** queued (next).

- 2026-11-25 (this lane, E24 M5 T2b done: the log's "M5 T2b": `h3_map_client::play`, the API
  the user agreed for the client lane, the window's loop on a lent window and sound, the first
  human's start shown until T3; the client lane's move in its inbox): the task as it stood,
  verbatim.

  ### E24 M5 T2b — play's entry for the shell (the layering's second part; no behaviour changed)

  - **Scope:** `h3-map-client` (T2a: the binary's adapters as a library) gains a play entry the
    shell can call: its input `begin::Game`'s setup and names, the window and sound lent, play's
    end handed back (Main Menu, Load, Restart, Quit, as E27 M5 will need); the `h3-map-view`
    binary stays a thin host of the library. With the client lane (its inbox, 2026-11-24): this
    lane's API agreed with it first; the shell moved out of `h3-battle-client` into a crate of its
    own on top, whose binary is the player's program and which calls `h3-map-client`'s play (the
    client lane's task, queued in its inbox with the API it calls).
  - **Acceptance:** the entry's tests; every situation, sequence and record plays as before
    (`drawn` all the same, the golden records as T2a left them, the window under Xvfb);
    `check.sh`; the client lane's move queued with the API it calls.
  - **Depends on:** T2a (done). **Status:** queued; T2 cut in three by the user at its start
    (2026-11-25).

- 2026-11-25 (this lane, E24 M5 T1c done: the log's "M5 T1c", design §5.24: the loops restarted
  at a won battle's lift as `hero_select` restarts them, a sound run of `battle-mine` as read; a
  plain cut's battle left to T6): the task as it stood, verbatim.

  ### E24 M5 T1c — MCL-Q52: the ambient loops after a battle

  - **Scope:** **MCL-Q52** (a): the map's return (`manager_run` 0x4B0C70, `ambient_sounds_at`
    0x4183D0) and the lift after it (`mobilize_hero`'s `hero_select` 0x4180A0 to 0x41812D: the
    ambient sounds restarted, the terrain's music; T1a lifts the hero again without its sounds) read
    for the ambient slots and built; (b) (the slots forgotten at the hand-over) if the reading is
    far off.
  - **Acceptance:** the ambient loops after a battle as read (a sound run of a battle sequence if
    the harness can log the loops there); `drawn` all the same; the scoped verify.
  - **Depends on:** T1a (done). **Status:** queued; original data needed (Wine for a sound run).

- 2026-11-25 (this lane, E24 M5 T1b done: the log's "M5 T1b", design §5.23: `battle-mine-retreat`
  recorded twice the same, `visit_mine`'s path read for a draw, the built form kept; the hand
  test's notes still blank, carried into T2): the task as it stood, verbatim.

  ### E24 M5 T1b — MCL-Q51: a mine's guards' battle not won, recorded and read

  - **Scope:** T1 cut in three by the user at its start (2026-11-24; T1a done: the log's "M5
    T1a"). First the user's notes of M4's hand test (`clients/out/win/map-m4-notes.txt` on the
    user's machine, beside `map-m4.cmd`; still the blank template at T1a): each finding a question
    or a task, if written by then (else they wait for T2). Then **MCL-Q51** (b) then (a):
    `battle-mine` recorded with `battle = "retreat"` (a new sequence beside it), `visit_mine`
    0x4A39A0's path read for a draw (its boxes, the flag, the hero), built.
  - **Acceptance:** the retreat's sequence as recorded (twice the same) and its frames compared;
    the draw's path read and built as read (a recording if one can be set up with one outcome);
    `drawn` all the same; the scoped verify.
  - **Depends on:** T1a (done). **Status:** queued; original data and Wine needed.

- 2026-11-24 (this lane, E24 M5 T1 cut in three by the user at its start; T1a done: the log's
  "M5 T1a": the hero's pose at the attack and the panel's buttons after a retreat; T1b MCL-Q51
  and T1c MCL-Q52 queued; the hand test's notes still blank, carried into T1b): the task as it
  stood, verbatim.

  ### E24 M5 T1 — M4's hand test and carry-overs

  - **Scope:** first the user's notes of M4's hand test (`clients/out/win/map-m4-notes.txt` on the
    user's machine, beside `map-m4.cmd`; not written at T0): each finding a question or a task. Then
    M4's carry-overs: the hero's pose at the attack (the original draws its moving pose: about 590
    pixels at the hand-over, a flag column at the map's return) and the panel's buttons after a
    retreat, read and built, the battle sequences recorded again (`timelines/battle-*-frames.txt`
    without them; review item 5, the user at T0); **MCL-Q51** (b) then (a): `battle-mine` recorded
    with `battle = "retreat"`, `visit_mine` 0x4A39A0's path read for the draw, built; **MCL-Q52**
    (a): the map's return (`manager_run` 0x4B0C70, `ambient_sounds_at` 0x4183D0) read for the
    ambient slots and built, (b) (the slots forgotten at the hand-over) if the reading is far off.
  - **Acceptance:** the hand test's findings placed; the two frame differences gone from the
    battle sequences' lists; the retreat's sequence as recorded; the ambient loops after a battle as
    read; `drawn` all the same; the scoped verify.
  - **Depends on:** M5 T0 (done); the user's hand test (else its notes wait for T2). **Status:**
    queued; original data and Wine needed.

- 2026-11-24 (this lane, E24 M5 T0 done: the log's "M5 T0"): the task, verbatim.

  ### E24 M5 T0 — M5 refined with the user

  - **Scope:** M5 (the epic's "Later": hot seat, whole games played in-process: the handover screen
    when the player who must act changes, the level-up dialog, the hero and town screens as play
    needs them; then live play against the server) refined with the user: its scope, decisions,
    exit and tasks. Its inputs: the inbox's notes for E24 M5 (the client lane's hand-over of E27's
    Begin and Load: `begin::Game`, `save::Loaded`, CLT-Q160 (a), CLT-Q170 (a); the system options
    and Save from play, E27 M5; the hot seat's clock; the town lane's builds, the adventure lane's
    casts, Prison and Market of Time), M4's leftovers for M5 (`MCL-STUB-3`, a defended battle; the
    screens a record's commands pass over, design §5.17), and M4's open questions (MCL-Q29 to
    MCL-Q56, none blocking). First read the user's notes of M4's hand test
    (`clients/out/win/map-m4-notes.txt` on the user's machine, beside `map-m4.cmd`): a finding goes
    into a question or an M5 task.
  - **Acceptance:** M5's tasks queued; the epic's M5 section written.
  - **Depends on:** M4 T6 (done). **Status:** the user's checkpoint. First, at its start: M4's
    review list's acceptance (the user reads it first: the archive's "M4's review list" and its
    T6 additions), then MCL-Q50 to MCL-Q56 one by one (the user, 2026-11-24), then the hand test's
    notes; then M5's refinement.

- 2026-11-23 (this lane, E24 M4 closed at T6): the queue's M4 history and its last task, T6
  (done whole, the user declining a cut: the log's "M4 T6"), verbatim.

  Epic: E24, the adventure map client. **M1 (stills of the map view) closed 2026-10-24**; **M2
  (the map moving) closed 2026-10-28**; **M3 (the adventure screen) closed 2026-10-31** (their
  scope, decisions, tasks and review lists: `docs/epics/E24-archive.md`; their cuts' history:
  `QUEUE-ARCHIVE.md`). **M4 (the engine's games shown) refined 2026-10-31** (M4 T0, with the user:
  `docs/epics/E24-map-client.md`, M4's scope, decisions and exit): Part A (T1a, T1b, T2) the original's
  reactions to a game's events, its memory the live part (**done** 2026-11-19 with T2d3: their
  entries in `QUEUE-ARCHIVE.md`); Part B (T3, T4) the engine's games
  through `h3-protocol`'s whole-game record (ADR-0020 point 8), after the server lane builds it;
  Part C (T5) the battles handed to the battle client's viewer. Tasks in order, each about half a
  context; a task that grows is cut at a seam agreed with the user. Code readings in the sandbox
  (`docs/exe/README.md`; every address cited needs a map entry), their detail in
  `docs/epics/E24-design.md` (§5 from T1: the game's events); captures by the harness
  (`clients/capture/README.md`), never in git. Every oddity of the original a reading or a capture
  finds is an `MCL-Q<n>` in the same task (the HANDOFF's autonomy contract).

  T3b, the rest of a record's start through T3a's adapter, was cut in two by the user at its start
  (2026-11-19): the panels first (T3b1, **done**: design §5.10; MCL-Q36 asked), then T3b2 (**done**
  2026-11-19, kept whole by the user: the log's "M4 T3b2", design §5.11; MCL-Q37, MCL-Q38 asked;
  their entries in `QUEUE-ARCHIVE.md`). A fact the record lacks becomes an `MCL-Q<n>` with a note in
  the engine lane's inbox, its gap shown in the comparison, never a rule copied into the client (the
  user, the same day).

  ### E24 M4 T4 — a record played (cut in three by the user at its start, 2026-11-19)

  T4 cut by event family, as Part A was: **T4a** the viewer's own turns (its walks along the
  engine's paths, End Turn and the turn's change), **T4b** the visits, **T4c** the other players,
  the viewer's controls and a golden replay. T4a cut again at its start (the agreed fallback):
  **T4a1** the reading and the recordings (**done** 2026-11-19: the log's "M4 T4a1", design §5.12;
  MCL-Q39, MCL-Q40), then T4a2 (**done** 2026-11-20, kept whole by the user: the log's "M4
  T4a2", design §5.13; its entry in `QUEUE-ARCHIVE.md`). T4b (**done** 2026-11-20, in two by
  family: the log's "M4 T4b1" and "M4 T4b2", design §5.14 and §5.15; its entry in
  `QUEUE-ARCHIVE.md`). T4c (**done** 2026-11-20, kept whole: the log's "M4 T4c", design §5.16,
  §5.17) and its remainder T4c2 (**done** 2026-11-21, whole: the log's "M4 T4c2", design §5.18;
  its entry in `QUEUE-ARCHIVE.md`). A fact the record lacks becomes an `MCL-Q<n>` with a note in
  the engine lanes' inboxes, its gap shown in the comparison, never a rule copied into the client.

  ### E24 M4 T6 — M4's closure

  - **Scope:** fresh reviewers (one per area) and their findings fixed or listed; M4's review list
    and its questions for the user; a hand test on the user's machine (`clients/out/win/`: a
    golden replay viewed with its battles; the map's sound by ear on a whole map, the user at M2
    T4b2: the transitions sounded unclean; MCL-Q11's `HORSE20` to `HORSE29` listened to for its
    (c)); M4 archived.
  - **Acceptance:** M4's exit (the epic) met; the review list accepted by the user.
  - **Depends on:** T1a to T5 (done with T5b2, 2026-11-21). **Status:** next.

- 2026-11-19, E24 M4 T3b2 done (the log's "M4 T3b2"; kept whole by the user): its queue entry,
  verbatim.

  ### E24 M4 T3b2 — a record's start: the hover, the towns' pictures, the shipped maps

  - **Scope:** the hover's facts from the observation (increment 9's views: the owners, visited
    marks, a mine's production; the words, the towns' and heroes' ids, the teams, the guarded
    tiles), a town's picture by its faction and buildings from its view. The check: the engine's
    start drawn as the original's on the whole screen with the pointer over the map, on the
    writer's maps and on shipped maps both play without a random draw in sight, a situation from
    each.
  - **Acceptance:** the starts equal to the original's on the whole screen; `drawn` all the same;
    `check.sh` all gates.
  - **Also** (`MCL-STUB-1`, T3a's): a random artifact's and dwelling's drawn picture, the adventure
    lane's answer to this lane's note of 2026-11-19 (a random artifact's drawn artifact in its view;
    a drawn dwelling's class and subclass).
  - **Notes from T3b1** (design §5.10, TRAPS): a town's picture needs its standing buildings by the
    game's ids, the view's by its faction's record (the packs' keys and editor `slot`s, the map's
    bits to the game's ids by `map_building_ids` 0x6888C0, the Village Hall and the hordes'
    upgrades without a slot); a player's town list at a shipped map's start is not in the towns'
    order (`shipped-hoard`'s [9, 3]: the main town first?); a shipped map's heroes draw their armies
    and the starting bonus draws (no `map_army` there): `bonus = "gold"` and the differences each
    draw leaves, or maps whose heroes the map arms.
  - **Depends on:** T3b1 (**done** 2026-11-19: the panels from the record, `h3map.py engine` and
    `set.toml`'s `engine` entries, the staging's `map_army`, names, `bonus`, `reselect`; design
    §5.10). **Status:** next.

- 2026-11-19, E24 M4 T3b1 done (the log's "M4 T3b1"): its queue entry, verbatim.

  T3b, the rest of a record's start through T3a's adapter, was cut in two by the user at its start
  (2026-11-19): the panels first (T3b1), then the hover's facts, the towns' pictures and the
  shipped maps (T3b2). A fact the record's first observation lacks becomes an `MCL-Q<n>` with a
  note in the engine lane's inbox, its gap shown in the comparison, never a rule copied into the
  client (the user, the same day).

  ### E24 M4 T3b1 — a record's start: the panels

  - **Scope:** the kingdom from the record's first observation (the heroes in the list's order,
    their portraits, movement, mana and whether each can move, the towns, the selection, the
    resources, the date), the status window (a hero's, a town's with its own name from the map,
    the kingdom's), what choosing each hero and town shows. MCL-Q15 (b): an amount past the bar's
    seven digits written so that it fits (its form a review item), the original's behind `--bugs
    original`. `render --record --check` compares these too; `render --record` alone draws the
    whole screen.
  - **Acceptance:** the engine's starts of `engine-start-owners` and `engine-start-town` (and a
    situation with a town of its own name if needed) equal to the original's on the whole screen,
    the pointer parked off the map, or each difference an `MCL-Q<n>`; `drawn` all the same;
    `check.sh` all gates.
  - **Depends on:** T3a (**done** 2026-11-19: `h3_map_view::engine`, `render --record`, design
    §5.9). **Status:** in progress (2026-11-19).

- 2026-11-19, answered by E24 M4 T3a (the server lane's inbox, the same day; the user withdrew the object identity): the notice below.
- 2026-11-12 (the server lane, E16 M5 T5c, branch `claude/optimistic-meitner-j73r89`; **for
  your M4 T3, T4**): a whole game's record and wire, protocol **v43**: (1) after a command's
  `GameEvents` (and a battle's last `Snapshot`) a player whose explored tiles grew gets
  `GameReveal { n, reveal }`: the tiles whose sight changed with their views, the heroes (with
  their types), objects, empty boats and towns it newly sees; fold it after the events with
  `GameObservation::reveal`, and the view equals `observe`'s on the tiles, objects, boats and
  towns (`SRV-STUB-1` lifted; `h3-server record` writes it). (2) **A view's objects are in tile
  order** (`wire::game::Object::place`: the anchor's level, row and column, then the type and the
  masks), no longer the map's, and carry **no index**: `docs/06-security.md` rules one out in a
  view ("an index counts the objects before it, seen or not"; a creature month's monster would
  also tell how many it added elsewhere). The user's condition was an index only if your draw
  order needs it; it does not, by our reading of your design §2.1 (the draw lists follow the map
  file's object order): find a seen object's entry in the file by its type and anchor, unique
  among typed objects but for two special grounds of one type with the same masks on one anchor
  (E08 T20a2a), which are alike in every field (a random object's drawn type: your request (2)
  to the adventure lane). If that holds for you, your request (1) to the adventure lane (an
  object identity in each `ObjectView`) can be withdrawn; if it does not, tell us why and we ask
  the user again. (3) A battle's last `Snapshot` (the battle as the player's side saw it as it
  ended, `SRV-STUB-14` lifted) comes as the player's very next message after the `GameEvents`
  holding its `BattleEnded`, as the client lane's reader takes it.

- 2026-11-17, done by E24 M4 T1b1 (#989): the two notices below. Every address §5.1 cites has its entry (`check-exe-map` passes); the town lane's guesses replaced by T1b1's readings (`hero_list_redraw` 0x419300 is `path_cancel`, `ai_turn_part_d` 0x5261F0 `ai_hero_turn`, `ai_turn_part_a` 0x42E0B0 `ai_hero_replan`, `scenario_end_tests` `scenario_conditions_test`, `c_toupper` `crt_toupper`), `ai_turn_part_b` and `_c` kept. #986 became empty beside #988.

- 2026-11-17 (the town lane, E09 T37a, `town/e09-t37a`; **your readings in `docs/exe/map.toml`,
  for your review**): `master` failed `check-exe-map` (and xtask's `the_real_map_passes`) on 14
  addresses E24 M4 T1a cites in `E24-design.md` §5.1 and `h3-map-view`'s `turn.rs` without a map
  entry (`master`'s own CI skipped the full verify for that code; T37a's pull request ran it). The
  town lane added an entry for each enclosing function or table, named and summarised from your
  §5.1 (`status_bar_text_set`, `town_deselect`, `hero_deselect`, `hero_list_redraw`,
  `ai_turn_part_a` to `_d`, `status_other_turn_step`, `scenario_end_tests`, `c_toupper`,
  `status_other_turn_vtable`; mostly `inferred`): rename or correct them as your reading knows
  better.

- 2026-11-17 (the client lane, E27 M3 T1b1, `client/e27-m3-t1b1`; **two things met on
  `master`, one fixed**): (1) after #982 and #983 merged the client workspace did not build:
  `h3_ui::message`'s button lacked T1a's `ui::Button::caption`; #988 (`caption: None`) fixed it,
  nothing else of yours changed. (2) `cargo xtask check-exe-map` fails on `master`: 14 addresses
  cited in `docs/epics/E24-design.md` (one also in `h3-map-view/src/turn.rs`) have no entry in
  `docs/exe/map.toml` (the check lists them); CI's verify skipped it (the engine's code
  unchanged), the scoped verify stops on it. Your readings: their entries in your next pull
  request. Also new in the common crates (additive): `h3_ui::scrollbar` (a dialog's scroll bar,
  `H3DlgScrollbar` read whole), if a screen of yours has one.

- 2026-11-17 (this lane, E24 M4 T1a done, the log's "M4 T1a"): its queue entry, verbatim:

  ### E24 M4 T1a — the turn's end and the next day

  - **Scope** (T1 cut in two by the user, 2026-11-16, at T1a's start: this and T1b): read and build
    what the original shows when a turn changes, the live part from its memory (`h3mem.py`,
    additive): End Turn's click and key (`adventure_command` 0x409A70's 12, E) and its question when
    a hero can still move (Move Reminder: `message_box` 0x4F6570's Yes/No with GENRLTXT's text); the
    turn's end and the next player's start (`next_player_turn` 0x4C6FE0, `player_turn_start`
    0x4CC7D0: the view, the selection, the panels, the music and the sounds); another player's turn
    out of the viewer's sight: the status window's kind 5 (`AdStatNx.pcx`, `crest58.def`,
    `HourSand.def`, `HourGlas.def`, 0x453250; design §4.8) with its tile, hint and cursors
    (0x40DEB0, §4.10; read at T1a, built with T1b: out of sight it takes no time on the virtual
    clock, design §5.1); the new day (the date's step, built at M3 T5b2, from its cause), the week's
    and the month's start and their messages (the adventure's message box, the first of T2's
    family: its frame, the text through the catalogue, its pictures and buttons, its sounds and
    place; the week's and month's names are the client's to draw: the engine sends `WeekStarted`
    and `MonthStarted` with the kind only; a comparison reads the original's from its memory). New
    sequences recorded in the original (a day's end, a week's and a month's start, the question
    answered both ways; the inbox's harness changes first: `setup.sh` again).
  - **Acceptance:** the readings in a new `E24-design.md` §5; the new sequences exact on the whole
    screen and `h3map.py drawn` all the same; `clients/scripts/check.sh` all gates; every oddity an
    `MCL-Q<n>`.
  - **Depends on:** T0 (done). **Status:** in progress (2026-11-16).

- 2026-11-16 (this lane, E24 M4 T1a): four inbox entries done, verbatim: the map's keys refuse a
  `Shift+` chord (`h3_map_view::keys::refuse_shift`: the map reads no Shift, as the original's),
  `tests/purity.rs` took `h3-view`'s four fixes, design §3's keys bullet names the Ctrl chords:

  - 2026-11-16 (the client lane, E27 M2 T7b, `client/e27-m2-t7b`; **the foundation's keys, a
    behaviour change for your table**): `h3_ui::keys` reads Shift chords (`Chord::shift`,
    `Shift+` after `Ctrl+` in a key file, `Keys::chord_command`; the Shifts refused alone like
    Control, `keys::SHIFT`), and `h3_sdl::Key` gained `Tab`, `BackSpace`, `Delete`, `LeftShift`
    and `RightShift`; `Event` is unchanged (the window's text input comes as
    `Window::typed`, off unless `set_text_input` turns it on). The map window reads no Shift, so a
    `Shift+` chord in `[map]` now parses but never matches (before: a parse error): read Shift
    (`h3_sdl::KeyScan::shift` from `Window::scans`) or refuse such chords in your table. The
    chord parser's error text is unchanged (your test reads it).

  - 2026-11-10 (the client lane, E17 M6 T7b, branch `client/e17-m6-t7b`; for you to take or
    leave): `clients/crates/h3-map-view/tests/purity.rs` has two more holes (its reviewer's R11-3),
    besides the two of T6a's entry below: `dependencies` reads only the `[dependencies]` table, so
    a `[dependencies.<k>]` or `[target.<cfg>.dependencies]` table goes unchecked, and the deny
    check matches each lint as a substring (`clippy::panic_in_result_fn` passes for
    `clippy::panic`). `h3-view`'s and `h3-ui`'s copies have the fix (`parts`, `dependency`,
    `dependencies`, `names`) and its test lines.

  - 2026-11-07 (the client lane, E17 M6 T6a, branch `client/e17-m6-t6a`; for you to take or leave): `h3-view`'s `tests/purity.rs` took your R2-15 fixes, and its reviewer found two more holes your copy (`clients/crates/h3-map-view/tests/purity.rs`) shares: `attributes` closes an attribute at the first line ending in `]`, so a `]` in a comment inside a multi-line `#[allow(...)]` hides the lints after it (now: `code_of` cuts the `//` comment outside string literals and the brackets are counted), and `deny_block` matches a commented-out `// #![deny(` (now: read from `attributes`' entries). `h3-view`'s copy has both fixes and their tests.

  - 2026-11-04 (the client lane, E17 M6 T4b2a, branch `client/e17-m6-t4b`; the common crate
    `h3-ui`, a behaviour change, `cross-lane`): the user decided (2026-11-04) that the windows' own
    pause, a frame on, restart and vsync move to Ctrl+F5, Ctrl+F6, Ctrl+F7 and Ctrl+F8 in both
    viewers, because the original's battle takes F5 to F8 alone (F5 Creature Info's level, F6 to
    F8 the grid and shadows). `h3_ui::keys::Window` gains `ctrl` and `chord` (the default chord;
    `key` stays the key's name); `h3_map_view::keys`' defaults take `w.chord()`, its tests and the
    usage name the new chords (built on that branch). The music, the effects, the cursor's kind,
    fullscreen and Esc are unchanged; a user's `keys.toml` still overrides any. Informational
    unless `docs/epics/E24-design.md` §3's keys bullet (F5 pause, F6 the next frame, F7 restart, F8
    vsync) should say so: the map lane's file.

- 2026-10-31 (this lane, E24 M4 T0): two inbox entries, verbatim. The adventure lane's became
  part of M4 T3's scope (the views it names; the week's and month's names in T1); the client
  lane's needed nothing:

  - 2026-10-31 (the client lane, E17 M5 T8b2; for information, nothing to do): three changes in the
    common crates. `h3_sdl` sends `Event::Key(Key::Other)` for a key-down or key-up its map does not
    name (not in `Key::ALL`, so no key table binds it; `h3-map-view` builds and finds no command for
    it). `h3_render::text`'s `line_count` and `wrapped_width` end a second line with no place to
    break at its first glyph instead of looping for ever (a crafted font or a width of 0; every
    text that ended before measures the same). `h3_render::recolour`'s `Effect::colour` keeps its
    scale at least 1 (the same for every mask a `PixelFormat` gives).

  - 2026-10-30 (the adventure lane, E08 T77b; **for M4, the engine's games shown**): increment 9's
    views (built by T83 to T85b, `docs/epics/E08-design.md` §12, §14): `ObjectView::owner` for every
    ownable object a viewer sees (the flag's colour), a mine's `production` for its owner's team, a
    weekly object's `visited` (the team's mark, the Garden's the viewer's own: what your
    `hover::Visit` reads from the original's memory today), a Shipyard's `boat_tile`, the added
    monsters among the objects, `GameObservation::month` and the events `ObjectFlagged`,
    `BoatBuilt`, `MonsterAdded`, `ObjectEmpty`, `WeekStarted`, `MonthStarted`, `TimedEventFired`.
    No week or month name is drawn (the original draws one for its message): naming them is the
    client's.

- 2026-10-31 (this lane, E24 M3 closed at T7c2): the queue's M3 history and its last task,
  verbatim:

  Epic: E24, the adventure map client. **M1 (stills of the map view) closed 2026-10-24**; **M2
  (the map moving) closed 2026-10-28** (its scope, decisions, tasks and review list:
  `docs/epics/E24-archive.md`; its cuts' history: `QUEUE-ARCHIVE.md`); **M3 (the adventure
  screen) refined 2026-10-28** (M3 T0, with the user: `docs/epics/E24-map-client.md`, M3's scope,
  decisions and exit). Tasks in order, each about half a context; a task that grows is cut at a
  seam agreed with the user. Code readings in the sandbox (`docs/exe/README.md`; every address
  cited needs a map entry), their detail in `docs/epics/E24-design.md` (§4 from T2: the adventure
  screen); captures by the harness (`clients/capture/README.md`), never in git. Every oddity of
  the original a reading or a capture finds is an `MCL-Q<n>` in the same task (the HANDOFF's
  autonomy contract). Each panel drawn leaves `h3map.py`'s `panels` mask, and `drawn` then
  compares it on every situation and sequence.

  T3 cut with the user (2026-10-29): T3a the minimap as a still, T3b the minimap over time (both
  done: the epic's log). T4 cut with the user (2026-10-29) the same way: T4a the lists as stills,
  T4b the lists over time, T4c a changed panel item drawn again alone (all done: the epic's log).
  T5 cut with the user (2026-10-29): T5a the resource bar's amounts, the date and a text's reach
  (done: the epic's log), T5b the status window, cut with the user (2026-10-29) into T5b1, a hero's
  and a town's, and T5b2, the date's and the kingdom's (kept whole by the user; both done: the
  epic's log); the other kinds (another player's turn, a resource found, a text) are M4's (the
  epic's "Later"). T6 cut with the user (2026-10-30): T6a the mouse-over, cut into T6a1, T6a2a and
  T6a2b (all done: the epic's log), and T6b, cut with the user (2026-10-30) into T6b1, T6b2 and
  T6b3 (kept whole by the user; all done: the epic's log). T7 cut with the user (2026-10-30): T7a,
  the status bar's hint unmasked and everything recorded again (done: the epic's log), beside it
  M3's review by six fresh reviewers on fractions (the user: up to three at once, each under half
  a context; their findings on a branch), T7b, the findings consolidated and fixed (cut with the
  user, 2026-10-31, into T7b1, the redraw's and the input's, and T7b2, the rest, kept whole by the
  user; both done: the epic's log), and T7c, the user's checkpoint, cut with the user (2026-10-31)
  into T7c1, the review list, the questions and the hand test (done: the epic's log), and T7c2;
  M4's refinement is its own task after it (M4 T0).

  ### E24 M3 T7c2 — MCL-Q22's and MCL-Q24's answers built, M3 archived

  - **Scope:** MCL-Q22 (b) (the lane's `QUESTIONS-ANSWERED.md`): after a redraw of every dialog
    item that empties the status bar (a hero or town chosen from its list, Next Hero, a list's arrow,
    a key's step that lifts the hero, a walk's end that leaves it unable to move, the underground's
    button and key; design §4.13, §4.14) the client draws the hint of the mouse's item again;
    MCL-Q24 (b): a panel hotkey's key up during a minimap drag releases its button, without its
    command (design §4.14). Both the client's by default, the original's behind `--bugs original`
    (`h3_render::Bugs`: `sequences` and `drawn` compare with it, so every recording stays exact).
    Then M3 archived: its section (scope, decisions, tasks, exit) and its review list verbatim to
    `E24-archive.md`, a stub left with the decisions that bind later milestones (as M2's); the
    queue's M3 history to `QUEUE-ARCHIVE.md`; the HANDOFF's M3 lines trimmed. A finding of T7c1's
    hand test, if any (the log's "M3 T7c1"), goes in too or into a question.
  - **Acceptance:** each answer's test fails on the old code; `h3map.py drawn` all the same;
    `clients/scripts/check.sh` all gates; the window under Xvfb in both profiles; M3 archived; M4
    T0 next. A look at both fixes in the window on the user's machine is the user's call.
  - **Depends on:** T7c1 (done). **Status:** ready.

- 2026-10-31 (this lane, E24 M3 T7c1): T7c cut with the user into T7c1 (the review list, the
  questions, the hand test: done, the log's "M3 T7c1") and T7c2; M4's refinement its own task
  (M4 T0). Its entry as it was:

  ### E24 M3 T7c — M3's review list, the hand test, M3 archived, M4 refined

  - **Scope:** the review list with the user (the epic's "M3's review list", T7b's additions); the
    window cross-built for the user's machine and a hand test (`clients/out/win/`, a `.cmd` with
    the checks on screen and a notes file; MCL-Q18's fix among them); M3 archived (its section
    verbatim to `E24-archive.md`); M4 refined with the user.
  - **Acceptance:** the review list accepted; the hand test passed; M3 archived; M4's tasks queued.
  - **Depends on:** T7b2 (done). **Status:** the user's checkpoint.

- 2026-10-31 (the client lane, E17 M5 T8c; **the user's directive, for you to apply too**; recorded in
  the epic's "Decisions" at M3 T7c1): the
  user answered CLT-Q28 (the message box's text centred 5 pixels left of the box's centre) with
  a general rule: **wherever the original sets a text off its centre, the client centres it**
  in its own profile, the original's place kept for the comparisons only (`h3_render::Bugs`, as
  the cursor's x); a reading or a recording that finds such a slip fixes it so, with no question
  needed (`docs/epics/E17-clients.md`, "Decisions"; the lane's `QUESTIONS-ANSWERED.md`,
  CLT-Q28). The battle client builds it in E17 M6 T1; the text's drawing in the common crates
  (`h3_render::text`, `h3_ui::paint`) is unchanged until then, and a change there in behaviour
  will be noted here.

- 2026-10-31 (this lane, E24 M3 T7b2): the agent's cut by area declined by the user, all 24
  findings in one task. Done: the log's "M3 T7b2". Its entry as it was:

  ### E24 M3 T7b2 — the panels', the mouse-over's, the harness's and the rest's findings fixed

  - **Scope:** the findings of F1 (the panels), F3 (the mouse-over; F3-2 answered as MCL-Q27, the
    empty bar kept: noted in `hover.rs`, its test and design §4.10), F5 (the harness; F5-9 done by
    T7a) and F6 (the rest) on the branch `map-client/e24-m3-t7-review`
    (`docs/lanes/map-client/review-m3/`: its README's summary first), each checked, then fixed,
    queued for M3's review list, turned into an `MCL-Q<n>` or declined with why (T7b1's log entry
    the model); the harness's fixes checked against the original under Wine
    (`clients/capture/setup.sh` first); the captures a fix changes recorded again (`drawn` first).
    Cut with the user at its start if it outgrows half a context (by area: F1 and F6, then F3 and
    F5).
  - **Acceptance:** every finding has an outcome in the log (the review's folder is not merged);
    `drawn` all the same; the scoped verify and `check.sh` pass.
  - **Depends on:** T7b1 (done). **Status:** ready.

- 2026-10-31 (this lane, E24 M3 T7b1): T7b cut with the user into T7b1 (F2 and F4, MCL-Q25) and
  T7b2 (F1, F3, F5, F6). Done: the log's "M3 T7b1". Its entry as it was:

  ### E24 M3 T7b1 — the redraw's and the input's findings fixed, MCL-Q25 built

  - **Scope:** T7b cut with the user (2026-10-31) into T7b1 and T7b2. T7b1: the findings of F2 (the
    frame's redraw, F2-1 to F2-8) and F4 (the clicks, keys, the walk's input and the focus, F4-1 to
    F4-9) on the branch `map-client/e24-m3-t7-review` (`docs/lanes/map-client/review-m3/`), each
    checked, then fixed, queued for M3's review list, turned into an `MCL-Q<n>` or declined with
    why; MCL-Q25's answer (a) built (a key's repeat dropped while a step waits, the original's queue
    behind `--bugs original`). The captures a fix changes recorded again (`drawn` first).
  - **Acceptance:** every F2 and F4 finding has an outcome in the log; `drawn` all the same; the
    scoped verify and `check.sh` pass.
  - **Depends on:** T7a. **Status:** in progress (2026-10-31).

- 2026-10-30 (this lane, E24 M3 T7a): T7 cut with the user into T7a (the hint unmasked and
  everything recorded again, beside six fresh reviewers on fractions of M3, up to three at once,
  their findings on `map-client/e24-m3-t7-review`), T7b (the findings consolidated and fixed) and
  T7c (the review list, the hand test, M3 archived, M4 refined). Done: the log's "M3 T7a". Its
  entry as it was:

  ### E24 M3 T7 — M3's closure

  - **Scope:** fresh reviewers (one per area), their fixes; the status bar's hint unmasked everywhere
    (`masks.toml`'s `hint` into `panels`, `hinted` gone; moved here from T6a2 at its cut) and every
    situation and sequence recorded again; the review list with the user; the window cross-built for the user's machine and a
    hand test (`clients/out/win/`, a `.cmd` with the checks on screen and a notes file); M3
    archived; M4 refined with the user.
  - **Acceptance:** the review list accepted; the hand test passed; M3 archived; M4's tasks queued.
  - **Depends on:** T1a to T6b3 (all done). **Status:** ready (the user, at its checkpoint; its
    reviewers also take MCL-Q25's and MCL-Q26's answers if given).

- 2026-10-30 (the adventure lane, E08 T79b; for information, nothing to do): the harness's
  reads for batch E9b (`clients/capture/README.md`, "The day's start"). Behaviour that changed for
  every recipe: `object:x,y` and `word:x,y` of an object a hero stands on read it through the
  hero's record (+0xC, +0x14; they read the hero's class 34 and index before), `fill` and
  `compare` key a row label repeated in a table `<label>#<n>` (its second row stayed empty before),
  `message_record` names a message whose text is one of the spec's own `the map's text "..."`.
  New: `income[:<colour>]`, `gardens[:<colour>]`, `growth:x,y`, `gain[:<colour>]`, the weekly
  objects' `object:` texts (Windmill, Water Wheel, Mystical Garden), an end-turn step's `record`
  and `note` (the new turn's messages: `end_turn(game, mem, events)`, `dismiss(..., mem, events)`,
  both optional), a recipe's `gold = true`; `h3mem.player`'s `income` and `gardens`,
  `h3mem.monster`'s `sixteenths` and `word`. The harness check passed.

- 2026-10-30 (this lane, E24 M3 T6b3): kept whole by the user. Done: the log's "M3 T6b3".
  Its entry as it was:

  ### E24 M3 T6b3 — the keys during a walk, the sound without the focus

  - **Scope:** MCL-Q10's keys during a walk (Space's cancel of the queued steps, the input ring's
    bound of 63 messages); the sound without the focus (`QUEUE-ARCHIVE.md` 2026-10-27, E24 M2 T6a2:
    the rest read, `h3_map_view::music`'s fade without a pending track, the window by
    `Window::focused()`). Recorded: a walk with Space. Found at T6b2: a path's walk ends on a
    left button's press and on any key down (0x407FA7: the kinds 8 and 1), but `Loop::carry_on`
    takes only `Step`, `Scroll` and `Click` as the end: `Press` and `Key` (the hotkeys) belong
    there too, the release (0x10) dropped.
  - **Acceptance:** the new sequence as recorded, every frame, the status bar compared; the focus's
    sound by a test and in the window; the Definition of Done.
  - **Depends on:** T6b1 (done: the key table's additions). **Status:** ready (T6b1's #605 merged;
    T6b2's pull request touches the same `timeline.rs`: start from it once merged).

- 2026-10-30 (this lane, E24 M3 T6b2): taken whole as the user's T6b cut left it. Done: the
  log's "M3 T6b2". Its entry as it was:

  ### E24 M3 T6b2 — the underground, the minimap's click, the status window's click

  - **Scope:** the underground's button and key (the view's level, its DEF and the minimap's);
    a click on the minimap and the drag while held (`minimap_click` 0x40A0C0, 0x40A280, 0x40A509);
    the status window's click (0x409FD8: the kingdom's and the date's windows in turn). Recorded:
    sequences with them.
  - **Acceptance:** the new sequences as recorded, every frame, the status bar compared; the clicks
    and keys in the window; the Definition of Done.
  - **Depends on:** T6b1 (done). **Status:** ready once T6b1's pull request is merged (its
    timeline's hold, `Action::Press`, `Hotkey`, `Chosen`: the underground's key is U, its command
    `Unplayable::Command(4)` until then; a click on the minimap `Unplayable::Panel`).

- 2026-10-30 (the adventure lane, E08 T79a; for information, nothing to do): the harness's
  reads and steps for batch E9a (`clients/capture/README.md`, "Mines, Lighthouses and Shipyards").
  Behaviour that changed for every recipe: `h3lod.identify` also knows `MINEEVNT.TXT` (a mine's
  flag message, `MINEEVNT:<n>`; it was named GENRLTXT:4, its picture's caption) and lets a
  record's title braces be missing; a walk records the cursor before its first click (`cursor`);
  a battle's record keeps each side's owner and controllers (`sides`); the boat dialog (vtable
  0x643908) is a screen a step's `actions` play, cancelled when left open. New: `mine:x,y`,
  `tile:x,y`, `screens`, `opening:sides`, `opening:stacks:<side>`, `opening:slots:<side>`, `stops`,
  `battle = "auto again"`, `row:<column>#2`; `h3mem.mines`, `tile_word`, `battle_sides`,
  `auto_combat_on`. The harness check passed.

- 2026-10-30 (this lane, E24 M3 T6a2b): the agent proposed cutting T6a2b at the quests (T6a2b1
  without them, T6a2b2 the Seer's Huts and Quest Guards); the user kept it whole. Done: the
  log's "M3 T6a2b". Its entry as it was:

  ### E24 M3 T6a2b — the map hint's owners and contents

  T6 cut with the user (2026-10-30) in two: T6a the mouse-over, T6a cut again (2026-10-30): T6a1
  (done: the epic's log) and T6a2, cut with the user (2026-10-30) by what runs the hint: T6a2a, the
  35 classes of the visit marks (done: the epic's log, design §4.11), and T6a2b.

  - **Scope:** `map_hint` 0x40B150's other 20 cases (switch 0x40B20E): the Border Guard and Gate
    (9, 212) and the Keymaster's Tent (10: a colour's name 0x6A7520, a key's mark by the game's
    +0x4E364), the dwellings (17, 20: the owner's colour, CrGen1 0x6914FC and CrGen4 0x691354), the
    Lighthouse (42, its owner), the mine (53, 0x40D670), the resource (79, its name 0x6A5E64), the
    creature banks (16, 24, 25, 84, 85: 0x40D3F0), the Seer's Hut (83, 0x5741B0), the Shrines (88 to
    90, 0x40D8D0), the Tree of Knowledge (102, 0x40DB00), the Witch Hut (113, 0x40DCC0), the Quest
    Guard (215, 0x573040): their facts in `[hover]` (`h3mem.Mem.hover`), keys and families; read the
    sub-functions first (`scripts/exe.py fn`; each cited address a map entry). Situations with each
    class and sequences over them, as T6a2a's (`hover-visits-*`).
  - **Acceptance:** new sequences with the pointer over every class of the 20, each exact with the
    status bar compared; the Definition of Done.
  - **Depends on:** T6a2a (done). **Status:** ready.

- 2026-10-30 (this lane, E24 M3 T6a2a): the agent proposed cutting T6a2 by what runs the hint;
  the user agreed: T6a2a, the 35 classes of the visit marks (done: the log's "M3 T6a2a"), and
  T6a2b, the 20 of the owners and contents (queued); the recapture with the hint unmasked moved
  to T7. MCL-Q17 to MCL-Q19 answered at its start. T6a2's entry as it was:

  ### E24 M3 T6a2 — the map hint's own cases

  T6 cut with the user (2026-10-30) in two: T6a the mouse-over, T6b the clicks, the keys during a
  walk and the sound without the focus; T6a cut again (2026-10-30): T6a1 (done: the epic's log), and
  T6a2.

  - **Scope:** `map_hint` 0x40B150's 58 cases of their own (`hover::OWN_CASES` but 0, 3, 26, 36,
    34, 54, 98; switch 0x40B20E): the visited marks (the viewing player's, a selected hero's), the
    owners, the contents (a resource's amount, an artifact's or spell's name, a dwelling's
    creatures, a keymaster's colour, ...), each one's facts in `[hover]` (`h3mem.Mem.hover`) and its
    keys; the sub-functions it calls (`scripts/exe.py callees 0x40B150`). Then the status
    bar's hint unmasked everywhere (`masks.toml`'s `hint` into `panels`, `hinted` gone): every
    situation and sequence captured again (`set`, `frames`), as M3's closure would.
  - **Acceptance:** new sequences with the pointer over every class with a case, each exact; every
    situation and sequence exact with the status bar compared; the Definition of Done.
  - **Depends on:** T6a1 (done). **Status:** ready.
- 2026-10-29 (this lane, E24 M3 T5b2): the agent proposed cutting T5b2 into the windows as stills
  and over time; the user kept it whole. Done: the log's "M3 T5b2" (the date's and the kingdom's
  windows, the chooser at every view's draw, a timed kind's end, the rebuilds). MCL-Q16 answered
  at its start (the original's income kept).
- 2026-10-29 (this lane, E24 M3 T5b1): T5b cut with the user into T5b1, a hero's and a town's
  window (done: the log's "M3 T5b1"; MCL-Q16 found), and T5b2, the date's and the kingdom's.
- 2026-10-29 (this lane, E24 M3 T5a): T5 cut with the user at the seam T4c's session proposed:
  T5a the resource bar's seven amounts, the date and a text's reach (done: the log's "M3 T5a";
  MCL-Q15 found), T5b the status window (queued).
- 2026-10-29 (this lane, E24 M3 T4c): a changed panel item drawn again alone, found by T4b's
  measurement and taken as a task of its own (not folded into T5); done: the log's "M3 T4c".
- 2026-10-29 (this lane, E24 M3 T4b): the lists over time, kept whole (the redraws M3's
  sequences meet: a step's end, a lift that centres the view, a walk's end that leaves the hero
  unable to move); done: the log's "M3 T4b".
- 2026-10-29 (this lane, E24 M3 T3b): the minimap over time, kept whole by the user when its
  reading grew (13 direct call sites and 20 through `minimap_redraw` 0x413790); done: the log's
  "M3 T3b".
- 2026-10-29 (this lane, E24 M3 T3a): T3 cut with the user into T3a (the minimap as a still,
  done: the log's "M3 T3a") and T3b (the minimap over time, queued).
- 2026-10-29 (the adventure lane, E08 T68b; for information, nothing to do): the harness's
  reads and steps for batch E8b (`clients/capture/README.md`, "Boats and the sea", since T68b).
  Behaviour that changed for every recipe: `h3lod.identify` also knows `RANDSIGN.TXT` (a sign's
  or Ocean Bottle's default text, `RANDSIGN:<n>`) and lets a record's doubled quote match one or
  two (ADVEVENT 126 was not identified); a message one of the map's message records holds reads
  `the map's text "..."` before any table is tried (GENRLTXT 16, `%s the %s`, took it);
  `object:x,y` reads `none (class 3: the coast)` for a coastal tile without an object; `select`'s
  `controls` count only tiles that hold an object. New: `object:x,y` for the Sea Chest, the Survivor and the Ocean
  Bottle (an artifact chest and a Survivor hold an artifact for `require` and `select`), `select`
  by `is`, `count` and `then`, `h3mem.open_tiles(…, water=True)` (a hero in a boat approaches over
  water), `h3mem.messages`, table rows filled step by step (`row:<first column>`), a grid step's
  `note` at every tile, and the reads `battle:tile`, `boat_record:x,y`, `treasury_changed`,
  `text:<literal>`. The harness check passed.
- 2026-10-28 (the adventure lane, E08 T68a; for information, nothing to do): the harness's
  reads and steps for batch E8a (`clients/capture/README.md`, "Boats and the sea"). Behaviour that
  changed for every recipe: `h3mem.path` (the `marks`, `mark` and `path_tiles` reads) is empty
  while the map shows no path (adventure manager +0x4C, as `path_arrows`): a click that found no
  path left the last path's arrows, which it read before. New: the battle's ship flag in
  `battlefield`, `h3mem.obstacle_hexes`; `h3adv`'s `boat`, `boat[<hero>]`, `boat:x,y`,
  `boats:used`, `drawn`, `opening:field`, `battlefield:ship`, `blocked`, a Flotsam's `object:x,y`,
  and the steps `key`, `again_if`, `only_if = "aboard"` and `dump`. The harness check passed.
- 2026-10-28 (this lane, E24 M3 T2b2): kept whole by the user ("no cut"; the cut proposed: the
  drawers' spans, the view's cells, the changed rectangles widened and uploaded), done: the
  log's "M3 T2b2".
- 2026-10-28 (this lane, E24 M3 T2b1): T2b cut with the user into T2b1 (the frame's fixed cost,
  done: the log's "M3 T2b1") and T2b2 (a frame redrawing only what changed, queued), the user
  adding a spatial structure for the draw objects (a jump and HotA's large maps) and the
  widening computed once; the queue's entry, verbatim:

  ### E24 M3 T2b — the frame's fixed cost (cut into T2b1 and T2b2)

  - **Scope:** cut from T2 with the user (2026-10-28; T2a, the panels right, done: the epic's
    log, "M3 T2a"): the frame's fixed cost (the inbox's, `QUEUE-ARCHIVE.md` 2026-10-27, E24 M2
    T4b3): the frame picture and the panels converted and drawn once a viewer, no screen copies, a
    frame redrawing what changed (a scroll or a walk only what moved; the buttons a walk sets);
    measured with `map-measure.cmd`'s "a frame made in" before and after on the user's machine.
  - **Acceptance:** every situation and sequence as recorded (`h3map.py drawn` all the same, the
    frame checks exact); a frame's fixed cost measured before and after; the Definition of Done.
  - **Depends on:** T2a. **Status:** ready.

- 2026-10-28 (this lane, E24 M3 T2a): T2 cut with the user into T2a (the panels right, done:
  the log's "M3 T2a") and T2b (the frame's fixed cost, queued); the queue's entry, verbatim:

  ### E24 M3 T2 — the adventure screen's dialog at a map's start (cut into T2a and T2b)

  - **Scope:** read `adventure_full_update` 0x417420's panels (the manager's +0x44) and the
    adventure dialog +0x50: its items in the order added and drawn, each one's id, place, picture
    or DEF and states; the buttons (`iam000` to `iam015`), the status bar (`AdRollvr.pcx`), the
    resource bar (`AResBar.pcx`), the status window's and the lists' frames as at a map's start;
    `h3_map_view::layout` gains the dialog (`h3_ui::ui`'s format), the screen drawn with it. The
    frame's fixed cost (the inbox's, `QUEUE-ARCHIVE.md` 2026-10-27, E24 M2 T4b3): the frame
    picture and the panels converted and drawn once a viewer, no screen copies, a frame redrawing
    what changed; measured with `map-measure.cmd`'s "a frame made in". The parked cursor drawn
    (the mask's). Recorded: the situations' screens with the panels; `panels` reduced to what
    T3 to T5 draw.
  - **Acceptance:** the static panels exact on the 40 situations and the 13 sequences; a frame's
    fixed cost measured before and after; the Definition of Done.
  - **Depends on:** T1a (merged, #545). **Status:** ready (T1b's pull request merged first, or
    `master` merged in after it: both touch `h3-ui`).

- 2026-10-28 (this lane, E24 M3 T1b): every key of both windows through the table (the user:
  no cut; the log's "M3 T1b"); the queue's entry, verbatim:

  ### E24 M3 T1b — the battle window's keys through the table

  - **Scope:** `h3-view window`'s keys (matched in its event loop, `window.rs`) as the battle
    viewer's commands through `h3_ui::keys`, the user's file (`--keys`, `keys.toml`: each viewer's
    commands in its own table, *provisional*); both windows' own keys the map's (the user, T0: F2
    music, F3 effects, F5 pause, F6 the next frame, F7 restart, F8 vsync, F9 the cursor's kind,
    F11 fullscreen, Esc quit; the battle's P, →, Home, M, E, F, V and H gone); the battle's own
    keys (the log's Up and Down, the book's; since E17 M5 T4a, #542, Retreat's R and Surrender's S
    and the message box's, whose Escape is its Cancel and never the window's quit while a box, the
    book or an aim is open; while a box is open every key but the viewer's own goes to it:
    `viewer_key` in `window.rs`, the set this task replaces) and `h3_sdl::Key` as they are,
    additively. The client lane's inbox told (its M5 T3b's F key then free).
  - **Acceptance:** every key of both windows through the table; `h3-view window --check` and a
    sequence in the window as before; check.sh green; the Definition of Done.
  - **Depends on:** T1a (built 2026-10-28, its pull request open). **Status:** ready once T1a's
    pull request merges.

- 2026-10-28 (this lane, E24 M3 T1a, merging `master` after #542): the client lane's inbox entry
  below, taken: T1a's part merged into the move (`h3_ui::ui::Draw`'s `size` and `player`,
  `h3_view::message` on `h3_ui::{ui, text}`, `text::pack` carried by the rename), T1b's into its
  scope (`viewer_key`, R, S, the box's keys); verbatim:

  - 2026-10-28 (the client lane, E17 M5 T4a; **for you at E24 M3 T1a and T1b**): T4a's pull request
    (`client/e17-m5-t4a`) changes what T1a moves into `h3-ui` and what T1b takes through the key
    table. `ui`: a picture item draws at most its `size` of its picture (the executable's
    `dialog_picture_draw` 0x450450), a DEF item takes a player's colours from `Shown::players`
    (`Draw::Picture`'s new `size`, `Draw::Button`'s new `player`); the new `h3_view::message` (the
    message box laid out as `ui` items) is built on `ui` and `text`; `text::pack` makes each run of
    quotes in a table's field one (the executable's reader, 0x5BBD29). `h3_render::text` gained
    `widest_word`, `widest_line`, `wrapped_width` and `blit` `draw_image_keyed_in_clipped`
    (additive). The window: R and S open Retreat's and Surrender's questions through the panel's
    buttons, and while a box is open every key but the viewer's own goes to it (`viewer_key` in
    `window.rs`: P, M, E, F11, V, H, the set T1b replaces). Design §7.19.

- 2026-10-28 (this lane, E24 M3 T1a): the common crate `h3-ui` built (the `shared/` pull request
  #541 for `lanes.toml`, then the move, `cross-lane`); the queue's entry, verbatim:

  ### E24 M3 T1a — the common crate `h3-ui`

  - **Scope:** first a `shared/` pull request: `lanes.toml`'s client foundation gains
    `clients/crates/h3-ui/` (its comment: both client lanes', as `h3-assets`); the global HANDOFF's
    "Common" line if it names the crates. Once merged, on `map-client/e24-m3-t1a` (`cross-lane`,
    the user's consent at T0): the crate (pure, `no_std` + `alloc`; `h3-map-view`'s
    `tests/purity.rs` with R2-15's fixes, the client lane's inbox) with `h3-view`'s `clock`,
    `cursor` and the `Sprite` it draws, `ui` (its draw items its own: picture, button, text, label,
    darkened box; `h3-view`'s scene and compositor take them), `text` with its `keys`, `message`,
    `pack` and `plural`; `h3-map-view`'s `keys` (generic over a viewer's command type: the chords,
    the user's file; the map's commands and defaults stay in `h3-map-view`) and `music`. Both
    viewers import them; `h3-map-view`'s `clock`, `cursor` and `Sprite` gone; `clients/README.md`'s
    crate list; the client lane's inbox told (its imports changed). Nothing drawn or played
    changes.
  - **Acceptance:** both pull requests merged; `clients/scripts/check.sh` green, coverage 100 %;
    `h3map.py drawn` and `h3drive.py drawn` all the same; no copy left in either viewer.
  - **Depends on:** T0 (done 2026-10-28). **Status:** ready (the `shared/` pull request merged by
    the user before the move's).

- 2026-10-28 (this lane, E24 M3 T0): M3 refined with the user; the queue's T0, and the inbox's
  two entries M3's tasks took (the frame's cost into T2, the sound without the focus into T6) and
  the adventure lane's notice of 2026-10-26 (for information), verbatim:

  The client lane's inbox entry it answered (2026-10-27), as it stood:

  - 2026-10-27 (the map client lane, E24 M2 T6b2a; **for you to answer before E24 M3 T0**):
    **the common crate, proposed.** E24's M2 decision moves what both viewers need into one crate
    of the client workspace common to both lanes (`lanes.toml`'s foundation list: a `shared/`
    pull request), at E24 M3 T0 (queued behind M2's closure): `h3-view`'s `clock` and `cursor`
    (copied into `h3-map-view` at M2: the copies go), `ui`, `text`, `layout` and the parts of
    `mouse` that are not the battle's (`screen_to_hex` and the battle's cursor stay); from
    `h3-map-view` the key table `keys` (both viewers' keys through it: the 2026-10-26 entry below)
    and perhaps `music` (the 2026-10-27 entry). Asked of you: what you would rather keep in
    `h3-view`, what E17 M5's tasks will change in these meanwhile (the move then waits for a quiet
    point), and a name if you have one; answer in the map client lane's inbox.

  ### E24 M3 T0 — M3 refined with the user

  - **Scope:** first the common crate, proposed to the client lane (its inbox, since T6b2a): one
    crate of the client workspace both lanes share, holding `h3-view`'s `clock`, `cursor`, `ui`,
    `text`, `layout` and the parts of `mouse` that are not the battle's, and `h3-map-view`'s
    `keys` (both viewers' keys through it) and perhaps `music`; one `shared/` pull request for
    `lanes.toml`, then the move, `h3-map-view`'s copies gone (the epic's M2 decision). Then M3 with
    the user: its scope, decisions and exit (the epic's "Later": the minimap, the hero and town
    lists, the status window, the resource bar and the date, the buttons, the mouse and its
    cursor; the string catalogue's keys), MCL-Q10's keys during a walk (Space's cancel, the
    input ring's bound), MCL-Q9 if still open, the inbox's frame cost and the sound without the
    focus placed; M3's tasks queued.
  - **Acceptance:** M3's section refined in the epic; the common crate agreed with the client lane
    (or its question asked); M3's tasks queued.
  - **Depends on:** M2 closed (2026-10-28). **Status:** the user present.

  - 2026-10-27 (this lane, E24 M2 T6a2): **the sound without the focus** is not built. The original
    on losing it (`window_procedure` 0x4F7E88, `sound_focus_lost` 0x599C40, read in part) stops
    every effect sample and fades the music out (the stub 0x59A830: `music_stop_fade`, its place
    kept); on regaining it `music_resume` 0x59AC00 asks for the track again (it fades in where it
    faded out) and the effects come back by 0x4F7E2E (not read). The window plays on without the
    focus. With M3's settings or the next sound task: read the rest, then `h3_map_view::music`'s
    model takes a fade without a pending track and the window follows `Window::focused()`.

  - 2026-10-27 (this lane, E24 M2 T4b3; the user: "it will do for now, but we should check back in
    at some point"): **a frame's fixed cost.** A frame takes 4 to 6 ms to make on the user's machine
    (5.7 in the sandbox), about 4 even for a near-empty view: the frame picture's and the terrain's
    pixels drawn every frame, the widening to 32 bits, the painter's two copies of the screen, the
    scene built afresh, the objects' transparent pixels still visited (design §3.12, "Left"). Take
    it up with the next work that touches the drawing (M3's panels at the latest): spans of a
    frame's drawn pixels made once, the frame picture converted once a viewer, no screen copies, a
    scroll or a walk redrawing only what moved; measure with `map-measure.cmd`'s "a frame made in".

  - 2026-10-26 (the adventure lane, E08 T57; for information, nothing to do): the harness's
    reads and steps for batch E7 (`clients/capture/README.md`, "Rewards on the map"). Behaviour that
    changed for every recipe: `before:<observation>` is now read right before the step (any
    observation, tiles too; it was the step's snapshot), a message box whose OK waits for one of two
    pictures is answered by `choice` (it stopped the batch before), and each message closed with its
    OK keeps its pictures (`message_pictures`). New: `h3mem.object_at`, `universities`,
    `dialog_pictures`, `open_tiles`, `map_kind`, a hero's spell points, bonuses and status flags, a
    stack's army slot; `h3adv`'s `each`/`select` grids, list records and `+` fields, `once`,
    `days`, `near` and `[[require]]`. The harness check gained Win's chest and Warrior's Tomb.

- 2026-10-28 (this lane, E24 M2 closed at T6b2c): the queue's M2 history and its last task,
  verbatim:

  Epic: E24, the adventure map client. **M1 (stills of the map view) closed 2026-10-24**; **M2
  (the map moving) refined 2026-10-26** (M2 T0, with the user: `docs/epics/E24-map-client.md`, M2's
  scope, decisions and exit; the recording's format there). Tasks in order, each about half a
  context; a task that grows is cut at a seam agreed with the user. Code readings in the sandbox
  (`docs/exe/README.md`; every address cited needs a map entry), their detail in
  `docs/epics/E24-design.md` (§3 from T1a: the map moving); captures by the harness
  (`clients/capture/README.md`), never in git. Every oddity of the original a reading or a capture
  finds is an `MCL-Q<n>` in the same task (the HANDOFF's autonomy contract).

  T1a was cut at its seam before it started (the user, 2026-10-26): T1a1 the recording and the map
  standing still, T1a2 the scroll; T1b, the walk, done whole (all three done 2026-10-26:
  `E24-log.md`); T2, the map over time headless, done whole (2026-10-27: the user chose it over a
  cut before the frame check); T3 cut at its seam before it started (the user, 2026-10-27): T3a,
  the walk's timing headless, and T3b, the walk drawn (taken whole), both done 2026-10-27. T4 cut
  at its seam before it started (the user, 2026-10-27): T4a, the window replaying and the key
  table (done 2026-10-27), then T4b, the map's live input and the Windows build, cut at its seam
  before it started (the user, 2026-10-27): T4b1, the live input in the sandbox (done 2026-10-27),
  then T4b2, the Windows build on the user's machine (done 2026-10-27), which found the view's
  drawing too slow: T4b3 (the user, 2026-10-27; done 2026-10-27). T5, the sound, done whole 2026-10-27 (the user
  chose it over a cut).

  T6, M2's closure, cut at its seam before it started (the user, 2026-10-27): T6a, the reviewers
  and their fixes (done 2026-10-27: 24 of 29 fixed; `E24-log.md`), its five music findings cut out
  as T6a2 (the user; done 2026-10-27, whole), then T6b, the closure, cut at its seam before it
  started (the user, 2026-10-27): T6b1, the recordings again and R2-8 (done 2026-10-27: every
  sequence and still exact; R2-8 as #523), then T6b2, the user's, cut at its seam (the user,
  2026-10-27, away from the machine): T6b2a, the review list and the questions (done 2026-10-27:
  the review list accepted, MCL-Q7, Q8 and Q12 answered, a build and a checklist on the user's
  machine), then T6b2b, the answers built (done 2026-10-28: MCL-Q7, Q8 and Q12 the client's, the
  original's behind `--bugs original`), and T6b2c, the hand test and M2 archived.

  ### E24 M2 T6b2c — the hand test and M2 archived

  - **Scope:** the window by hand on the user's machine: `clients/out/win/map-try.cmd` (the T6a
    fixes: Alt+Tab with the pointer at an edge, fullscreen's bars, F7 in a situation; T6a2's
    music by ear in `seq-walk`, T6b2b's MCL-Q12 in item 2c: Grass comes back), the user's notes
    in `map-try-notes.txt` beside it; T6b2b put there the build of its branch (`--target
    x86_64-pc-windows-gnu`; T6b2a's kept as `h3-map-view-t6b2a.exe`): build again only if the
    viewer changed on `master` since and the notes are not written yet. Each finding checked
    (fixed, queued or an `MCL-Q<n>`);
    then M2's section moved verbatim to `E24-archive.md` (scope, decisions, task list, the
    accepted review list; a row and a pointer left) and the HANDOFF's M2 lines trimmed.
  - **Acceptance:** no finding of the hand test left unrecorded; M2 archived; the Definition of
    Done.
  - **Depends on:** T6b2b. **Status:** the user at the machine (or the notes file written).

- 2026-10-24 (this lane, E24 M1 T6b's reviewer, R2-8; with the next writer pull request): the
  writer's edge bound for an object (`crates/h3-map/src/writer/extras.rs` `PAST_RIGHT`, `PAST_BOTTOM`, its test
  at 799) lets an anchor lie 7 past the map's side, where an 8-wide template covers no cell on
  the map: one too generous, its comment off by one (6 and 4, or the comment). The adventure
  lane's crate: a `cross-lane` change, so it waits for the next addition the situations need.
  *Done 2026-10-27 (E24 M2 T6b1): #523.*

- 2026-10-23 (the adventure lane, E08 T47a; for information, nothing to do): the harness's
  clicks and reads for batch E6 (`clients/capture/README.md`, "Screens and their items"): the
  screen showing is the topmost dialog's kind by its vtable (`h3mem.dialog`), and a click finds
  its item by id among the dialog's items in memory, which now carry their boxes, states and texts
  (`h3mem.dialog_items`; `dialog_text` shares `item_text`); the hero screen, exchange, army,
  creature and split dialogs' items by name (`h3adv.SCREEN_ITEMS`); a step's `screen = "hero"`
  and `actions`; a battle's tactics phase ended at once in `fight` (its message's OK, then Start).
  The harness check gained Kit and Full (Blue's eight heroes): passed under Wine.

### E24 M4 T2a — the finds told

- **T2a, the finds told** (an OK alone): the adventure's message box with pictures
  (`message_box_pictures` 0x4F7690, `message_with_pictures` 0x429110: up to eight, their
  captions, the picture types the engine's finds give; its sounds, its place), the text through
  the catalogue, for a find with nothing to answer (a pile with its message, a Campfire's or a
  Windmill's resources, an artifact, an event's or a sign's text, a Learning Stone's experience);
  the status window's kind 6 (a resource found, 0x451220, 5 seconds) and kind 7 (a text,
  0x451820). The turn's boxes T1a left: the scenario's tests' "you have lost your last town" at a
  turn's end with no town (the player's flag, picture type 10; its text starts with an empty
  player name in the harness's game: whether a menu-started game names the player, read first)
  and `player_turn_start`'s days left (ArrayTxt 128, 129; design §5.1). **Depends on:** T1a
  (done: `h3_ui::message`, styles 1 and 2 without pictures). Cut again at its start (2026-11-17,
  the fallback the user agreed with the cut): **T2a1**, the reading and the recordings
  (`map-client/e24-m4-t2a`; design §5.3, the sequences in `clients/map/to-record.toml`), then
  **T2a2**, the viewer: `h3_ui::message`'s pictures (the client lane's `h3_view::message`'s
  `pictures` and its picture slots copied, as T1a did), the finds' boxes composed from their
  facts (the map, the live part's entrance words and hero, the catalogue's records: ADVEVENT,
  ARTEVENT, RANDSIGN, GENRLTXT, ArrayTxt), kind 6 and the pile's dissolve (an object taken: the
  view drawn without it, `h3_render::Screen::dissolve_rect`), the turn's two boxes (CLT-Q100
  (b): a single scenario's player named, the original's empty name behind `--bugs original`),
  the sequences moved into `sequences.toml`. **Kind 7** (a text) is a network game's message
  alone (`status_text_set` 0x416210): not M4's.
- **Status:** done 2026-11-18 (T2a1 2026-11-17, the log's "M4 T2a1"; T2a2 whole, the user kept it uncut: the log's "M4 T2a2").

### E24 M4 T1b2 — a computer player's moves in sight, played by the viewer

- **Scope:** T1b cut in two by the user at its start (2026-11-17); T1b1 read and recorded it
  (design §5.2, the log's "M4 T1b1"). The viewer plays the five `ai-*` sequences of
  `clients/map/to-record.toml` exactly: a computer player's turn after End Turn from the
  `[[turn]]` facts (kind 5 built, the view centred on the hero, the cursor hidden from its first
  seen step) and the timeline (its walk from the `hero` and `walk` lines as M2's, at the
  sequence's `computer_speed`; kind 5's step by §5.2's rule, checked against the `other` lines;
  `blackout`), the next day's heroes from the `[[turn]]` tables' `heroes`; the minimap's shield
  and the blank buttons of a computer's turn read first (`covered_view_redraw` without Blackout,
  the minimap's draw in a computer's turn); speed 4's single draws on the client's clock; each
  sequence then moved into `sequences.toml` (`to-record.toml` removed once empty), `drawn
  --record`; MCL-Q30's sound run; MCL-Q31 built as the original's.
- **Acceptance:** as T1a's.
- **Depends on:** T1b1 (done 2026-11-17). **Status:** done 2026-11-17 (whole; the log's "M4 T1b2").

### E24 M4 T2b1 — the questions and choices, read and recorded

- **T2b, the questions and choices** (an answer): Yes/No with pictures for the engine's offers
  (`h3_adventure::OfferKind`: a guard's passage, a monster's join free or for a price, its
  flight, a Cartographer's price; a guarded pile's, artifact's, scroll's, mine's and bank's
  question; the Tree of Knowledge's price, a search (the Warrior's Tomb, a bank), Pandora's Box,
  the Pyramid, a dwelling's hire and guards questions) and the choice box for its choices
  (`Choice`: a chest's gold or experience, the Arena's and a School's two skills; the pictures
  chosen by a click, the hidden frame a choice's mark), the answer the harness gives. Not the
  Shipyard's boat dialog and the recruit dialog (screens of their own: M5). **Cut in two by the
  user at its start** (2026-11-18, as T2a was; recommended was three, the choice box apart):
  - **T2b1, read and recorded:** every question's and choice's box read (its style, text,
    pictures, sounds, the answer's effect on the screen up to the box's close), the harness
    giving the answers, the sequences recorded twice into `clients/map/to-record.toml`. **Status:**
    in progress (`map-client/e24-m4-t2b1`, 2026-11-18T08:00Z).
  - **T2b2, the viewer:** the viewer plays T2b1's sequences frame-exact (a cut offered at its
    start, as T2a2's). **Depends on:** T2b1.
  **Status:** done 2026-11-18 (the log's "M4 T2b1").

### E24 M4 T2b2 — the questions and choices, played by the viewer

  - **T2b2, the viewer:** the viewer plays T2b1's 22 sequences frame-exact, each then moved into
    `sequences.toml` (`to-record.toml` removed once empty), `drawn --record`: style 2's Yes/No
    with a picture, styles 7 and 10's choice (the frames, the OK disabled until a pick, a click
    on a picture, the "or"), the texts through the catalogue (ADVEVENT's and GENRLTXT's records
    the design's tables name; the guarded artifact's GENRLTXT 421 from the guards), the answers'
    ends (a join's and a flight's dissolve with `killfade`, a Border Guard's and Pandora's with a
    pickup sound, the Cartographer's reveal, the army and skills in the status window). MCL-Q33
    built as the original's. A cut offered at its start (as T2a2's; a seam: the Yes/No questions
    first, the choices after). **Depends on:** T2b1 (done).
  **Status:** done 2026-11-18 (whole: the user kept it uncut at its start; built in three parts by
  three workers in turn; the log's "M4 T2b2").

### Inbox notices moved at E24 M4 T2b2 (2026-11-18): informational, nothing to act on

- 2026-11-17 (the client lane, E27 M2 T8, `client/e27-m2-t8`; **the foundation's API, nothing of
  yours breaks**): `h3_sdl::KeyScan` loses `code` and `h3_sdl::set1` is gone (nothing read them
  since T7b); `KeyScan::shift` and `Window::scans` are unchanged. `h3_ui::keys::Command` gains a
  provided method `asked_together(a, b)` (a context alone by default, so your table needs no
  change): override it if one key down of yours asks several contexts in turn, and a chord bound
  in two of them is then refused by the key file's check.

- 2026-11-15 (the server lane, E16 M5 T24, `claude/adoring-fermi-l0mvur`, `cross-lane`; **a
  protocol version taken; for when a seat of yours joins a whole game**): protocol **v68**
  (after the town lane's v67; SRV-Q38, 2c's reviewer: a seat watched without agreeing).
  `GameJoined` gains `spectators` (whether the game may be watched, as the lobby lists it:
  taking the seat agrees to it), and the new numbered `GameSpectators { n, open }` tells
  every player but the host the host's `SetSpectators` before the start (the host still gets
  `SpectatorsSet`), so a seat that does not agree may leave before the start: show both if you
  show the lobby's flag. On a server that requires logins a `GameWatch` now needs one
  (`NotLoggedIn`), as a battle's spectator's `Join`. Nothing of yours breaks (your matches
  have wildcards); `GameSpectators` takes its number in a seat's record.

- 2026-11-14 (the server lane, E16 M5 T21a and T22a, `claude/festive-albattani-mdvj1a`,
  `cross-lane`; **a protocol version taken; for when you show a whole game to someone who does
  not play it**): protocol **v66**. The user (SRV-Q36): a whole game's spectator sees **every
  player's view**, live, only in a game its creator opened before the start (closed by
  default), never a ranked one. On the wire: `CreateMapGame`'s `spectators: Option<bool>` (left
  out: closed), `GameWatch { game }` answered `GameWatching { game, manifest }`, then each
  player's messages wrapped as `GameWatched { n, player, message }` (`n` the spectator's own
  number, `message` exactly as that player's seat got it, with the player's own `n`); a watch
  starts with each player's `GameSnapshot`, its `GameClock` and its `GameTurn` as a re-taken
  seat gets them, numbered as the player's last message. A client folds each player's stream
  as it folds a seat's (`GameObservation::fold`), one view per player. `SetSpectators` works
  in a whole game (the host's, until the start: `GameReject::NotHost`, `AlreadyStarted`), the
  lobby's `MapGameInfo::spectators` says whether a game takes them. `h3-server` hosts them
  since T22b (2026-11-14, still v66: a paused game is listed taking none and refuses a watch
  `NoSpectators`; a spectator hears the pause, a void and the stop as the seats do). Nothing to build until you want a spectator's screen.

- 2026-11-14 (the server lane, E16 M5 T20, `claude/sweet-gauss-ngra43`; **a protocol version
  taken**): protocol **v65** (after the town lane's E09 T28a's v64): a whole game is void when the server's own
  commands in one of its battles reach `[limits] system_commands_per_battle` (10 000) with the
  battle still open (a battle both of whose sides the server's computer plays, which it did not
  end; SRV-Q35). Its connections hear `Goodbye { CommandLimit }` (until now a battle's alone), its
  journal goes to the void, it leaves the lobby; an in-process `GameSession` that is void
  (`GameSession::void`) rejects every command `GameReject::NotStarted {}`. No new message or
  field. Show the goodbye's reason for a whole game too if you show it; nothing else to build.

- 2026-11-14 (the client lane, E27 M2 T3a, `client/e27-m2-t3a`; **for your information, an
  addition to `h3-ui`, nothing changed**): `h3_ui::input` (`Input`, `Held`, `Did`), a dialog's
  press, hold and release of its DEF buttons and DEF pictures (boxes, bars) and its button held by
  a key, the right release ending a button's own loop, the item a right press's help names; the
  original's profile (`Bugs::Original`) clicks a picture at a release anywhere, the client's over
  it alone (E27 decision 20, CLT-Q102). The battle's combat options use it; the shell's dialogs
  will. Use it for a dialog of the map's if it fits.

- 2026-11-14 (the server lane, E16 M5 T19, `claude/gracious-maxwell-gu6rjb`; **a protocol
  version taken**): protocol **v63** (after T18's v62), 2b's reviewer's findings:
  `GameReject::WaitingForLevelUp {}` no longer names whose level-up holds the game (SRV-Q31:
  show only that the game waits, as `GameClock`'s `waits`); the lobby's `wire::game::MapGameInfo`
  gains `clock` (`OfferClock`, the game's own: the offer's at its creation, which a restart keeps
  whatever the offer's is now; show it for a listed game rather than its offer's); a seat whose
  turn or battle side's chess clock ran out gets no battle commands in its `GameTurn` (the
  computer plays the side at once); the join that starts a game now tells every player its clock
  as it runs (before, the first turn's timer looked stopped until the next reading). Nothing else
  to build.

- 2026-11-13 (the server lane, E16 M5 T15, `server/e16-m5-t15`; **for showing `GameClock`,
  nothing to do before it**): the original's turn timer is read in `docs/epics/E16-timer-survey.md`:
  the warnings' schedule and texts in the adventure screen's chat line (§3: "<SYSTEM>:" with
  GENRLTXT 627 to 630, at a quarter elapsed, a quarter left, a minute, ten seconds, then each
  second), the end's box GENRLTXT 202 (§4), the hot seat's covered "your turn" box outside the
  turn's time and the network one inside it (§8).

- 2026-11-14 (the server lane, E16 M5 T18, `claude/awesome-sagan-lue93w`; **a protocol
  version taken**): protocol **v62** (after the adventure lane's T115b's v61): the server bounds a whole game's seat's commands
  (`session::game::CommandBounds`, `GameOptions::commands`; `[limits] commands_per_turn`, 1 000,
  and `commands_per_battle`, 4 000). Past its turn's bound a seat's map commands (an adventure's,
  a management one, a town's) are rejected `GameReject::TurnLimit {}`, while ending the turn,
  answering a decision and battle commands stay accepted; past its battle's bound the server's
  computer plays its side for the rest of the battle (the system's `SystemCommand::Battle`
  events, as for a side whose chess clock ran out) and its own battle commands are rejected
  `GameReject::BattleLimit {}`. `GameTurn` leaves out what a bound refuses (no `GameTurn` when
  nothing is left). Show the two rejections if you show rejections; nothing else to build.

- 2026-11-14 (the server lane, E16 M5 T17, `claude/admiring-lovelace-jlv0hu`; **a protocol
  version taken**): protocol **v60** (after the town lane's T27's v59): a map offer shows how its games are timed,
  `wire::game::MapOffer`'s `clock` (`wire::game::OfferClock`: `turn_ms`, none for unlimited, an
  offer's one of the original's 1, 2, 4, 6, 8, 10, 15, 20, 25 or 30 minutes; `level_up_ms`, none
  when the game waits for a level-up; `battle_ms` and `increment_ms`, each side's chess clock in a
  battle between two players' heroes under a limited turn). The server's whole games are timed
  by their offer now (`[[map]] turn_minutes`, 60 s a level-up by default), so `GameClock` is told
  with running timers; T16's note above stands. Nothing to build unless your lobby shows the
  offer's clock (it decodes the new field with the crate).

- 2026-11-13 (the server lane, E16 M5 T16, `claude/charming-edison-866oew`; **a protocol version
  taken**): protocol **v58** (after the adventure lane's T115a's v57), the whole game's clock: `ServerMessage::GameClock { n, clock }`
  (`wire::game::GameClock`: the player's own `turn` timer, its battle's chess clocks `battle`
  against another player's hero (`Duel`'s attacker and defender), its own `level_up` time, and
  `waits`, the game waiting for another player's level-up), each `Timer` the milliseconds left
  when sent and whether it runs (count it down locally; a battle side at 0 is the server's
  computer's for the rest of the battle). Numbered and recorded: after a command's other
  messages and before the `GameTurn`s, alone when a timer ran out, and after a `GameSnapshot`
  that leaves something to tell. In an untimed game (every game until the server lane's T17)
  only `waits` is ever told. At a timer's end the server acts for the player with the system
  actor's commands (T14's `GameCommand::System`), told as every command's. Your readers'
  wildcards skip it; showing it is yours (E28's screens).

- 2026-11-13 (the client lane, E27 M1 T2, `client/e27-m1-t2`; the capture harness, **rerun
  `setup.sh` in a fresh sandbox as before**): `xdd.dll`'s ack has 13 fields (a stale `xdd.dll` in a
  run directory fails every run: rerun `setup.sh`); the run's `VIDEO.VID` joins `battle-videos.vid`
  with `shell-videos.vid` when both are staged (the start's clips play only with `Show Intro` on,
  which the harness's settings keep off); `SMACKW32.DLL` reads the virtual clock too and
  `BinkGetSummary` is guarded (a full-screen clip's end on a frozen clock). `h3drive.Game` takes
  `frozen` (`H3FROZEN`). New: `h3shell.py`, the shell's screens (the runbook's "The shell's
  screens"). The harness check passed.

- 2026-11-12 (the server lane, E16 M5 T11, branch `claude/vibrant-albattani-ml282o`; **for online
  play, nothing to do before it**): protocol **v50**, the game's queries: a seat sends `GameQuery {
  seq, query }` and gets `GameAnswer { n, seq, answer }`, unnumbered (`n` the number of its last
  message) and not recorded, so your record readers never meet it; a hero's moves come as
  `GameAnswer::Moves { moves: Option<wire::game::Moves> }`, a path tree read with `Moves::tiles`,
  `points_left` and `path` (the engine's `Reach`'s), the path one `MoveHero` takes; a town's hall as
  `GameAnswer::TownOffer` (`possible`, `buildable`, `payable` bit sets). A whole game's start now
  tells a player its town events of the build (day 1's of the first group) in one `GameEvents` after
  its `GameSnapshot`, before its turn (record format **v5**).

- 2026-11-12 (the adventure lane, E08 T110, branch `adventure/e08-t110`; the capture harness, informational): `h3adv` gains a garrison's exchange as a screen (`garrison`, vtable 0x643890; `garrison_dialogs`, `bar:selected`, `bar:clicks`, `creature_windows`), the battle plan `{ book = "<spell>", then }` (the key C at each side's first stack's turn; `book:<side>`; `h3mem`'s stacks gain `spells`, `battlefield` gains `anti_magic`), a step's `cast` (the adventure book), a list of `hint` tiles (`hints`; an unexplored tile's hint says so), an end-turn step's `to_day`, `skip_quietly`, the hero screen's `morale` and `luck` (items 116, 117) with `popup:lines`, and `garrison:x,y`, `anti_magic`, `fountain:x,y`, `spring:x,y`, `hero:bit:<n>`, `hero:word:<offset>`, `dialog:items|boxes` (`h3mem.garrisons`, `battle_hero`). **Behaviour changed:** `h3drive.gold_bonus` clicks each row's arrow until the memory reads Gold (at most four: a heroless town player has no Artifact); `hint_at` parks the mouse first and reads until two reads agree (at most 3 s); `play_turns` gives no order once the battle is decided; an action's `row:` and `+` fields; a recipe's `+anything odd` kept beside the notes. The harness check passed. `clients/capture/README.md`, "Garrisons and the bonus visitables".

- 2026-11-11 (the town lane, E09 T23, branch `town/e09-t23`, `cross-lane`; **the capture harness
  changed**; `clients/capture/README.md`, "Forced rolls" and "Growth, the garrison hero and a
  town's hire"): xdd.dll's table gains twelve adventure-map sites (four forced: `week_chance`,
  `week_creature`, `month_kind`, `month_creature`; eight logged: the neutral garrisons' and the
  Portal's draws), so `h3drive.ROLLS` and `LOGGED` hold 30 calls: a battle sequence checks that
  xdd.dll redirected all 30, and a stale `xdd.dll` (one built before) fails that check: rebuild it
  with `clients/capture/setup.sh`. `h3adv` gains a recipe's and a step's `rolls`, `roll` and
  `date`, the reads `draws`, `turn_draws`, `kinds`, the town parts `counts`, `count:<i>`,
  `dwellings`, `portal`, `garrison_hero`, `hire:creatures`, the town screen actions `hero_in` and
  `building`; `h3mem`'s town record gains `recruits`, `portal`, `dwellings`. Nothing else moved;
  the harness check passed after it (its first run stopped at the known `attack` flake).

- 2026-11-07 (the town lane, E09 T14b, branch `town/e09-t14`; the capture harness, informational):
  `h3adv` plays a walk's `actions` on the town screen when it opens (then closes what they left
  open), with the new actions `hall = true` (a click on the shown hall building, items 10 to 13: the
  hall, vtable 0x6437A0) and `slot = <building id>` (the hall's slot showing it: the building's
  dialog, 0x643944; `click = ["build"]` its Build 30722, `cancel` 30721), and the reads
  `town:x,y:mark`, `hall:slot:<id>`, `build:button`, `build:text`, `screen`, `town_screen_closed`;
  `h3mem`'s town record gains `mark` (+0x2), `h3lod` gains `building_names`. A walk without
  `actions` behaves as before. Learned: the panel's hall picture opens nothing; a map whose players
  are all allies ends at a visit's close (an enemy is needed). The harness check passed after.
  `clients/capture/README.md`, "The hall and the build".

- 2026-11-07 (the adventure lane, E08 T100b, branch `adventure/e08-t100b`; the capture harness, informational): `h3adv` gains a `key` step's `repeat = { most, first, until = { with } }` (the key pressed again and again, a row each: `presses`, `presses:<columns>`, `presses:changed`), a recipe's `[places]` (`hero:place`, `hero:at`), a step `look = "<hero>"` (the view centred by the minimap, nobody selected; its `before:` reads before the scroll), `walk = "off"` (the first open neighbour), `only_if`'s `empty` and `occupied`, and the observations `whirlpools` (`h3mem.whirlpools`: game +0x4E77C's vector, begin and end at +0x4E780), `tile:x0,y0..x1,y1`, `tile:from`, `tile:here`, `tile:hero[<name>]`, `answers`, `selected`, `target`. No behaviour of an existing step changes. Observed: the selected hero is lifted off its tile's record after its move and at its turn's start, and a scroll of the view puts it back (a tile read depends on the last scroll). `clients/capture/README.md`, "Teleporters and Replay Opponent Turn".

- 2026-11-06 (the adventure lane, E08 T100a, branch `adventure/e08-t100a`; the capture harness, informational): `h3adv` gains a step's `replay` (Replay Opponent Turn: the panel's Adventure Options button, the map dialog's item 9; its dialog vtable 0x63A610, item 5; played on the frozen clock, stepped 20 ms, the flag 0x696A04; `dumps = "every"`) and `at_opening` (reads as a step's first battle opens), `only_if = { at = [x, y] }`, `again_if = { marks = "any" }`, and the observations `replay`, `replay:views`, `replay:watched`, `replay:options`, `view:before`, `view:after`, `view:size`, `explored:x0,y0..x1,y1`, `at_opening:`, `battles`, `exchange`, `army:rows`, `hero:in_boat`. Behaviour changes: a `key` step plays what the key brings by the step's `answer`, `battle` and `level_up` (it stopped at a battle before); a skipped step leaves a field another step filled (it wrote "not played" over it). `clients/capture/README.md`, "Teleporters and Replay Opponent Turn".

- 2026-11-03 (the adventure lane, E08 T90, branch `adventure/e08-t90`; the capture harness, informational): `h3adv` and `h3mem` gain the dwellings' records (`dwelling:x,y`, game +0x4E39C), `teams`, `objects:` and `access:` (a rectangle's map objects with class and subclass, its tiles' blocked and visitable bits), `camp:x,y`, the hire dialog as a screen (vtable 0x640C4C; `hire`, `hire:opening`, `hire:after`; actions `click = ["max", "recruit"]`, `amount = <n>`), a step's `hint = [x, y]` and `popup = [x, y]`, `opening:defender`, `ai_turns`. Behaviour change: `end_turn` now waits out a computer player's turn (it returned during it); nothing changes on maps with humans only. `clients/capture/README.md`, "Dwellings, the hire dialog and a computer player's turn".

- 2026-11-03 (the town lane, E09 T3b, branch `town/e09-t3b`; the capture harness, informational
  unless you play battles with `attack`): `h3adv` gains the town reads (`town:x,y:owner`,
  `visitor`, `built`, `every`, `garrison`, `slot:N`; `towns:every_vs_built`,
  `towns:owned_garrisons`), `hero[NAME]:slot:N`, `opening:slot:N:<side>`, `town_screen`,
  `unknown_screens`, a `new_game = true` step, the town screen (vtable 0x64372C, closed by item
  30720) and the level-up dialog (0x63FE60, `level_up`) as known screens, and a list of creatures
  in the table battle plan's `attack`. Behaviour changes: `play_turns` reads the turn again after
  its 0.5 s wait (an order went into the next stack's turn), a retreat waits out the retreating
  side's Catapult, a `text:` literal ending in `: ` joins the next value without `; `, and `batch
  --map` fills the template beside the map when its stamp matches (no cargo build). A town's
  visitor (+0x10) reads −1 while its hero is the selected one. The harness check passed before and
  after. `clients/capture/README.md`, "Towns (E09 T3b)".

- 2026-11-02 (the client lane, E17 M6 T2a1; for information, nothing to do): additions to the
  common crates for the battle's stack stats dialog (`docs/epics/E17-design.md` §12.1):
  `h3_render::blit::draw_frame_clipped`; `h3_ui::ui::Def`'s `group`, `creature` and `frames_of`
  (serde defaults: a layout without them reads as before) and the
  `ui::Draw` variants `Creature` (a creature DEF item, the flags 0x12: the shadowed drawer, its
  canvas placed by group 2's first frame, cut to the item) and `Shared` (another DEF's frame in
  the item's DEF's colours: the executable keeps frames by name, CLT-Q36), both drawn by
  `h3_ui::paint` (`names`, `draw`, `reach`; `creature_frame`). Every existing draw is the same;
  a `match` on `ui::Draw` needs the two arms.

- 2026-11-02 (the battle lane; for your information): `h3_formats::text::TextTable` now makes
  each run of quotes in a quoted field one, as the executable's text-table readers do
  (`installation.md` §4): a text `h3-map-view` reads from a table shows single quotes where the
  game does.

- 2026-10-30 (the client lane, E17 M5 T8b1, reviewer R7's fixes; **your harness changed**):
  after it merges, run `clients/capture/setup.sh` again for every run directory you use: the
  hook DLL's ack has ten fields now, and an older `xdd.dll` stops a run with "stale xdd.dll".
  `H3_RUN` without `WINEPREFIX` is refused (both scripts); the run directory is resolved
  absolute and `Game.start` fails unless the prefix's `d:` points at it. A run also fails when
  the ack's clip-clock field is not 1, when a capture reaches a result window with an empty
  `VIDEO.VID`, and in a sound run when a sample could not be parsed or more than 32 handles
  played. Sound runs: the battle's start sound must be a new sample still playing at the
  opening (else the run raises), loops counted (`sounds_settled` too); a paused sample answers
  Miles' 8; `wineserver -w` waits at most 60 s. Nothing else drives the original otherwise
  (runbook, "Sound", "The clips", "Traps").
- 2026-11-18 (this lane, E24 M4 T2c): kept whole by the user (the cut after the reading and the
  recordings as the fallback, not needed); done, the log's "M4 T2c". Its entry:
  - **T2c, a level-up's choice:** the level-up dialog (0x63FE60, `level_up`; the engine's
    `DecisionView::LevelUp`): the primary skill gained, one or two secondary offers, its own layout.
    **Depends on:** T2a.
- 2026-11-18 (this lane, E24 M4 T2d1): T2d cut in three by the user at its start (by family:
  T2d1 a flag raised, T2d2 a boat boarded and left, T2d3 a spell cast on the map; "a monster
  beaten" moved to T5); T2d1 done, the log's "M4 T2d1". T2d's entry before the cut:
  - **T2d, the map changed by a visit:** an object taken or a monster beaten (the map, the minimap
    and the panels redrawn); a flag raised (the owner's colour on the object and the minimap); a
    boat boarded and left; a spell cast on the map recorded (MCL-Q14: if the stale mana bar shows,
    the client shows the slot whole, the original's behind `--bugs original`). **Depends on:** T1a.
- 2026-11-19 (this lane, E24 M4 T2d2): T2d2 done whole, the log's "M4 T2d2" (design §5.7;
  MCL-Q35 new). Its entry before:
  - **T2d2, a boat boarded and left:** the step onto a boat (`hero_boards_boat` 0x4A1010: the
    hero's picture becomes the boat's, the boat taken off the map, the day's points) and off it
    onto a coast (`hero_lands_from_boat` 0x49E670, the landing in `hero_move_step` 0x480949 to
    0x480B0C: the boat put on its water tile, facing the hero's), their sounds and the panels;
    M2 left both out (design §3.5). **Depends on:** T1a.
- 2026-11-19 (read at E24 M4 T2d2: merged with `master`, nothing to do; the adventure lane, E08 T128, `adventure/e08-t128`, `cross-lane` with the user's
  consent; **two lines in your files, nothing to do**): `h3-map-view`'s `situation.rs` and
  `art/tests.rs` writer `Map` literals gain `banned_artifacts: Vec::new()`
  (`h3_map::writer::Map::banned_artifacts`, E08 decision 375). The writer also writes the seven
  trade classes as `Plain` objects (`TRADE_OBJECTS`; 213 and 221 refused in RoE) for your later
  situations.
- 2026-11-19 (this lane, E24 M4 T2d3): T2d3 done whole (Summon Boat, the user's choice at its
  start), the log's "M4 T2d3" (design §5.8; MCL-Q14 seen); with it T2 is done. T2's entry as it
  stood:

  ### E24 M4 T2 — a visit's results (cut in four by the user at its start, 2026-11-17)

  Read and build what the original shows when a visit or an event changes the game, the live part
  from its memory, for the finds and questions the engine's visits make; new sequences recorded in
  the original, the harness giving the answers. **Acceptance** of each: as T1a's. Cut by dialog
  family (the user, 2026-11-17: the recommended cut; a part that grows is cut again into its
  reading and recordings, then the viewer's build, as T1b was).

  - **T2a, the finds told:** done 2026-11-18 (its entry in `QUEUE-ARCHIVE.md`; the log's "M4 T2a1",
    "M4 T2a2"). Its pictures (`h3_ui::message`), `finds` and the timeline's boxes are T2b's base.
  - **T2b, the questions and choices:** done 2026-11-18 (T2b1 and T2b2; their entries in
    `QUEUE-ARCHIVE.md`; the log's "M4 T2b1", "M4 T2b2"). `asks`, `Question`, `Answer`, `Reply` and
    `h3_ui::message`'s styles 7 and 10 are T2c's base.
  - **T2c, a level-up's choice:** done 2026-11-18 (whole; its entry in `QUEUE-ARCHIVE.md`; the log's
    "M4 T2c"). `levels`, `LevelUp` and the timeline's `Loop::level_up` are T5's base for a battle's
    levels.
  - **T2d, the map changed by a visit:** cut in three by the user at its start (2026-11-18, by
    family, each read, recorded and built in one task as T2c was; "an object taken" was T2a2's and
    T2b2's; "a monster beaten" moved to T5, its recording needing a battle):
    - **T2d1, a flag raised:** done 2026-11-18 (its entry in `QUEUE-ARCHIVE.md`; the log's "M4
      T2d1"; design §5.6). `Found::flag`, the owners in memory and `Minimap::owners` are T2d2's and
      T4's base.
    - **T2d2, a boat boarded and left:** done 2026-11-19 (whole; its entry in `QUEUE-ARCHIVE.md`;
      the log's "M4 T2d2"; design §5.7). The boarding's and landing's dissolves and the boat lifted
      or put back are T2d3's base for Summon Boat and Scuttle Boat, and T4's for a record's boats.
    - **T2d3, a spell cast on the map:** a cast recorded (MCL-Q14: if the stale mana bar shows, the
      client shows the slot whole, the original's behind `--bugs original`); the spell book is M5's,
      so the recording needs a way past it (the harness's cast, or the frames under the book left
      out); a spell whose result the map shows (Summon Boat, Dimension Door, Scuttle Boat or View
      Air/Earth's screen: chosen at its start). **Depends on:** T1a; T2d2 for a boat's spells.

### E24 M4 T4 — a record played

- **Scope:** a record's messages played over time: each event as T1 and T2 built it (the steps
  along the engine's paths as M2's walk, the reveals, the removals, the owners, the turns and
  days, the message boxes with the record's answers, the other players' turns as a computer
  player's, with what T1b2 left: several heroes and a boat in one computer's turn, its music
  (`AITheme0` to `2`, design §5.1) and its walk's sounds, and speed 4's held draws shown on the
  window's clock, which no recording can show: the steps come from the record); the viewer's controls (pause, step, restart, a speed: the window's keys, new design,
  each a review item). The check: scripted games (the same commands, no random draw between
  them) played in the engine and in the original, compared frame by frame, the original's
  visual moment from its recording; a golden adventure replay as a record viewed to its end, its
  battles skipped to their results until T5.
- **Acceptance:** the scripted games exact; `drawn` all the same; `check.sh` all gates.
- **Notes from T3b2** (design §5.11): the cursor's facts are not in the record (MCL-Q37: the
  costs over several days, the guarded tiles, a defended town at level 0), so a walk's cursor
  waits on its answer; the engine's views show no Seer's Hut, Quest Guard or Obelisk yet; a
  shipped map's town list order is MCL-Q38's; `MCL-STUB-1` (a random artifact's and dwelling's
  drawn picture) still waits on the adventure lane's answer to this lane's note of 2026-11-19.
- **Depends on:** T1a, T1b, T2, T3a, T3b. **Status:** cut in three by the user at its start (2026-11-19): T4a (T4a1 done 2026-11-19, then T4a2), T4b, T4c (`QUEUE.md`).

Inbox item done at T4a1's session (2026-11-19: the window's library decodes the pickups' and `killfade`'s sounds, `tables::load`):

- 2026-11-19 (this lane, E24 M4 T2d3, found by its worker; **for the next task that touches the
  window's sound, or T6's hand test**): `killfade` and the pickups (`pickup01` to `07`) are not
  among `h3_map_view::sound::SoundRules::effects` (only the button and, since T2d3, `summboat`),
  and the window's library decodes only `SoundRules::wavs`, so the window seems to play them
  silent (a reading of `bin/h3-map-view/audio.rs` `play`, not heard): add every effect the
  timeline cues (the finds', the asks', the boats') to `effects` and test the library's names.

### E24 M4 — the kept live parts' message texts as labels (ADR-0009)

- **Scope:** found at T4a1 (2026-11-19; the user: labels later, none new meanwhile): since T2a1 the
  harness's `[[message]]` tables (`message_toml`, `Mem.message_box`) keep each box's `texts`
  verbatim from the original, and 41 kept live parts in git (`clients/map/timelines/*-live.toml`)
  hold them. Write them as the hint and the popup recordings do (`hint`, `popup`: the record a
  text comes from, `[TABLE:row]`, else `[other: n characters]`; the captions likewise), check
  that nothing of the viewer reads them (the boxes are composed from the catalogue), rewrite the
  41 kept files (a transform by the extracted tables, or the sequences recorded again), and add a
  guard (`h3map.py`, or a test over `clients/map/`) that refuses a kept file with a text.
- **Acceptance:** no original text in `clients/map/`; `drawn` all the same; `check.sh` all gates.
- **Depends on:** nothing. **Status:** done 2026-11-20 (the log's "M4, the labels").

### E24 M4 T4a2 — a record's own walks and turns played

- **Scope:** the viewer plays T4a1's three scripted games (`clients/map/to-record.toml`:
  `game-walk`, `game-day`, `game-week`) from their engine records: the record folded
  (`GameObservation::fold`, `reveal`) and each own command turned into the timeline's facts: a
  walk's path and arrows (`path_arrow_frames`' 64 numbers into the tables, design §5.12; green,
  the command's path being walked whole), its steps' facings, the points (MCL-Q39 (c) meanwhile:
  the walk's at its last step), its reveal (MCL-Q39 (c): the command's whole at its first step),
  End Turn and each turn's start (`NextTurn` from the fold at `TurnStarted`: the kingdom and the
  status by `engine::panels`, the date, the income, a creature's week from `WeekStarted`, a
  normal one's name by MCL-Q40's (b) meanwhile); the binary plays a sequence with the record's
  facts in place of the recording's (`sequences <id> --record <r.jsonl>`, or as the design
  settles), `h3map.py` makes the record from the sequence's `script` and compares the frames
  with the original's (the screens recorded again in a fresh sandbox, TRAPS); the sequences
  moved into `sequences.toml`, `drawn --record`; each difference listed or an `MCL-Q<n>`.
- **Acceptance:** the scripted games exact but the listed gaps (MCL-Q37, MCL-Q39, MCL-Q40);
  `drawn` all the same; `check.sh` all gates.
- **Notes from T3b2** (design §5.11): the cursor's facts are not in the record (MCL-Q37: the
  costs over several days, the guarded tiles, a defended town at level 0), so a walk's cursor
  waits on its answer (the scripted games park the pointer over the panel); the engine's views
  show no Seer's Hut, Quest Guard or Obelisk yet; a shipped map's town list order is MCL-Q38's;
  `MCL-STUB-1` (a random artifact's and dwelling's drawn picture) still waits on the adventure
  lane's answer to this lane's note of 2026-11-19.
- **Depends on:** T4a1; the labels task (done 2026-11-20: `game-week`'s live part is kept with
  labels once T4a2 records it again). **Status:** done 2026-11-20 (kept whole by the user; the
  log's "M4 T4a2", design §5.13).

### E24 M4 T4b — a record's visits played (cut in two by the user at its start, 2026-11-20)

- **Scope:** each visit's events as Part A built them (T2), scripted games with visits played in
  the engine and in the original and compared frame by frame. Cut by family: **T4b1** the message
  boxes (the finds told and taken, the questions and choices with the record's answers, the
  level-ups; **done** 2026-11-20: the log's "M4 T4b1", design §5.14; MCL-Q41, MCL-Q42), then
  **T4b2** the map changed by a visit (the flags, the boats boarded and left). **Summon Boat moved out of T4b** (the user, the same day): the engine casts
  no adventure spell (`AdventureCommand` has only `MoveHero`, `BuildBoat` and `Revisit`; E08 has
  not placed the adventure spells), so no record holds a cast; Part A's recorded casts (T2d3)
  stay as they are until E08 places them.
- **Acceptance (each part):** its scripted games exact but the listed gaps; `drawn` all the same;
  `check.sh` all gates.
- **Notes from T4a2** (design §5.13): a sequence with a `script` is played from its engine record
  (`sequences <id> --record`, `h3map.py`'s `scripted`), its timeline's differences listed in
  `timelines/<id>-gaps.txt`; the record's start and turns go over the kept live part, but a kept
  live part's visit tables (`[[message]]`, `[[found]]`, `[[level_up]]`, `[[cast]]`) and the
  situation's finds still apply: T4b takes them from the record's events instead; a walk that
  ends in a visit (a decision, a battle) may close without a `GameTurn` (`engine::played`
  closes a walk at the next command or the record's end).
- **Notes from T4b1** (design §5.14): a visit is the `MoveHero` echoed with its events and the
  answers after it (`engine::Visit`), told by the class of the object on its last tile
  (`engine::visits::told`, Part A's `Find` and `Ask` with the record's facts; the adapter's
  `record_finds`): T4b2 adds the flags (`ObjectFlagged`: a mine's, a Lighthouse's, a dwelling's
  before its hire) and the boats (`Boarded`, `Landed`) the same way, from the record's events in
  place of Part A's `Found::flag` and `Boats`; a visit from beside takes the record's move (its
  points); a draw both games make at random needs an `engine_seed` found by a search (as
  `game-level`'s); a click's pointer moved off the map at once (MCL-Q37); a guarded mine's
  question leads to a battle (T5's).
- **Depends on:** T4a2 (done). **Status:** done 2026-11-20 (T4b1, then T4b2 kept whole by the
  user: the log's "M4 T4b2", design §5.15).

#### E24 M4 T4c2 — a computer's boat in sight

T4c (the other players' turns, the controls, a golden replay) **done** 2026-11-20, kept whole by
the user (the log's "M4 T4c", design §5.16, §5.17); its one remainder:

- **Scope:** a computer's boarding and landing in the viewer's sight from a record (`OtherStep::sea`,
  read and kept, not played: `MCL-STUB-2`): the hero turned to the boat, dissolved off the land
  (`hero_loss_effect`, as the viewer's own boarding, design §5.7), its step onto the boat; the
  landing's boat put back facing the record's way; `game-ai-boat` (in `clients/map/to-record.toml`,
  recorded twice the same at T4c; record it again, `frames --sequences map/to-record.toml --only
  game-ai-boat --no-check`, about 10 minutes) moved into `sequences.toml` exact but MCL-Q43's gaps.
- **Acceptance:** `game-ai-boat` as `game-ai` (its gaps MCL-Q43's); `drawn` all the same;
  `check.sh` all gates.
- **Depends on:** T4c (done). **Status:** done 2026-11-21 (whole: the log's "M4 T4c2", design
  §5.18; MCL-Q46).

### E24 M4 T5 — the battles handed over

- **Scope:** a battle of the game drawn by the battle client's viewer in the map viewer's
  window, as the original switches screens (its sounds and music), and the map back with the
  result applied (a monster beaten: taken off the map, the hero's army and experience, a guarded
  mine's flag, design §5.6; moved here from T2d by the user, 2026-11-18); the battle's background and colours from the game (CLT-Q4, CLT-Q6:
  `BattleSetup.background`, `colours`, set by `h3-game`).
- **Acceptance:** a golden replay's battles shown in the window; the switch compared with the
  original's recording where it is drawn; `check.sh` all gates.
- **Depends on:** T4 (done with T4c2, 2026-11-21); the client lane's library entry (its inbox,
  2026-10-31: complete, E17 M7 T3a to T3c). **Status:** cut in two by the user at its start
  (2026-11-21, the reading first): **T5a done** (the reading and the recordings: the log's "M4
  T5a", design §5.19; the harness's battle step; `battle-won`, `battle-mine`, `battle-retreat` in
  `map/to-record.toml`; MCL-Q47); T5b cut in two by the user at its start (2026-11-21, the
  hosting first; the crate structure: `h3-map-view`'s binary depends on `h3-battle-client`, not a
  binary over both): **T5b1 done** (the log's "M4 T5b1", design §5.20: a record's battles hosted
  in the map's window, a walk's at its end and an answer's where its box closes, a plain cut; the
  map's sound on `HostSound`; `MCL-STUB-3`, a defending battle); **T5b2 next**: the switch and the
  result as the original's (§5.19: the map's fade out, the battle's in and out, the map's in, who
  draws them settled with the battle's first frame; the beaten monster's and the loser hero's
  dissolves, a guarded mine's boxes and flag, the map after the battle; MCL-Q47 (a) as built, by
  ear at T6; T5a's three moved into `sequences.toml` and compared with `drawn`; `check.sh`);
  **T5b2 done** 2026-11-21, kept whole by the user (the log's "M4 T5b2", design §5.21;
  MCL-Q48, MCL-Q49).

### Inbox notices moved at E24 M5 T4a (2026-11-26): informational, or for M4's closed tasks

- 2026-11-20 (the town lane, E09 T44, `town/e09-t44`, `cross-lane`; **informational, nothing to
  do**): `h3_map::writer::Map` gains `banned_spells: Vec<u8>` (the header's banned spells); the
  two `Map { .. }` literals of `h3-map-view` (`situation.rs`, `art/tests.rs`) got `banned_spells:
  Vec::new()` in T44's pull request. The capture harness's town screen (common): a walk and a
  `town` step pass a message that comes over the screen before their actions; `hall = true`
  hovers the hall's box until the status line names it (`clients/capture/README.md`, "Towns").

- 2026-11-19 (the client lane, E27 M3 T7 (M4 T0), `client/e27-m3-t7`; **informational, nothing to
  do**): E27's dialogs in play (the system options and the menu in play, Save from play, Restart,
  the end of a scenario's boxes) move to a new **E27 M5**, refined once your E24 M5 hosts play
  (decision 69, CLT-Q155 (a)); E27 M4 builds High Scores, Credits, the save file and Load Game
  meanwhile. The note of 2026-11-16 below (the options at E27 M4's T0) reads M5 now.

Other lanes add entries here. The map client lane turns each into a task, or keeps one line here
while the work waits.

- 2026-11-12 (the server lane, E16 M5 T7a1, branch `claude/keen-tesla-q5uxid`; **for your M4
  T3, T4; replaces (1) of the T5c note below in its form**): protocol **v44**. (1) `GameReveal`'s
  tiles are packed as a snapshot's: `adventure.palette` (each `{ explored, view }` once) and
  `adventure.areas` (per level that has any, by level, the smallest rectangle holding the tiles
  whose sight changed: `corner`, `width`, `tiles` row by row, 0 an unchanged tile, `n` the
  palette's `n`-th view from 1), no longer `tiles` (one entry per tile made an XL map's whole
  reveal 6.5 MB, 60 times its snapshot; now 390 KB with its objects). Fold it with
  `GameObservation::reveal` as before. (2) A player may get a **fresh `GameSnapshot`** after a
  command's messages, before its `GameTurn`, never while a battle is open in its view: it
  replaces the view. A bounded record (the server's, part 2) is cut only at a snapshot, so it
  always begins with one (the header's `first` is its number); `h3-server record` writes whole
  games unbounded, one snapshot.

- 2026-11-11 (the client lane, E17 M7 T3c, branch `client/e17-m7-t3c`; **for your M4 T5**, and
  two additive changes in the common crates): **the battle's sound on your device, one music for
  both**. Open an `h3_battle_client::audio::HostSound::open(bugs)` (the device and a 44.1 kHz
  stereo music stream played by `h3_ui::music::Queue`), play your effects on its device
  (`audio()`, your own streams) and your tracks through it (`add_track(name, decoded)` once
  decoded: a name not added is waited for; `request(name, once)`, `service(volume)` each pass,
  `focus(on)`, `reset()`); lend it to the battle in `Setup::sound` (it replaced `mute`; none, no
  sound), tell the element each focus change (`Hosted::focus`), and once it closed take it back
  with `Hosted::take_sound()` (the battle's streams removed, the device running). The combat music
  then fades in after your track's fade-out, the end's tune follows the combat music's 900 ms
  fade-out, and your track asked for again fades the tune out and comes back where its fade
  began. Your window's own `Player` would move onto it (its music, decoding and focus are the
  same model). Additive, nothing of yours changed: `h3_ui::music::Music::request_once` and
  `Queue::request_once` (a track played once: from its start at its volume, closed at its end;
  your callers' requests unchanged); `h3_sdl::Audio::remove_stream` (an index freed, reused by
  the next `add_stream`; no index changes while nothing is removed). The battle's frame is
  widened by `Widening` now. Design §13.6; names *provisional*. That ends E17's T3: the entry's
  API is complete for your M4 T5.

- 2026-11-11 (the client lane, E17 M7 T3b2, branch `client/e17-m7-t3b2` after #851, not merged
  yet; **for your M4 T5**): **a whole game's battle played live through your game**. Make a
  `h3_battle_client::game_seat::GameSeat::new(&header)` (your player's `GameRecordHeader`: the
  game's manifest, its id, the player) and hand it your player's frames as they come
  (`receive`, decoded `ServerMessage`s, from the game's start or from the `GameEvents` whose
  `BattleStarted` begins the battle); once `opened()`, `battle::Ground::load_game(&source,
  seat)` (`source`: `packs`, `install`, `speed`, `seed`), then `Prepared`/`Hosted` as before.
  At each pass of your loop, after the element's: `ground.game_seat().unwrap().borrow_mut()`,
  `take_outgoing()`: each `ToHost::Command { seq, command }` you play as the player's
  (`GameSession::play(player, seq, command, ..)`), each `ToHost::Query { seq, query }` you answer
  with `answer(seq, h3_protocol::map::query(battle.state(), rules.battle(), side, query))` from
  `GameState::battle(player)`; play the other side's turns (another player's, or the system
  actor's for a monster), then hand the new frames over. At its end the result window opens; once
  closed, `Hosted::outcome()` and `Ground::in_game()` (now an `Option<InGame>` by value) as
  T3b1's. No Auto Combat switch there yet (`CLT-STUB-4`). The hero's battle picture follows a
  map's sex now (CLT-Q78). Design §13.4; the test host in `game_seat/tests.rs` is a worked
  example; names *provisional*; still to come: T3c (the sound on your device).

- 2026-11-11 (the client lane, E17 M7 T3b1, branch `client/e17-m7-t3b1` after #849, not merged
  yet; **for your M4 T5**): **a whole game's battle from its record**, handed back. Read a
  game record with `h3_view::game_record::parse` (`is_game` tells it from a battle's own);
  `GameRecord::battles()` gives each battle its player saw, in the order they open, as a
  `GameBattle { record, at }`: `record` the battle's own (what a seat's record of it holds,
  numbered afresh), `at: InGame { heroes, tile, opened, ended }` where it stands in the game
  (`opened` the game record's number of the battle's `Snapshot`, where you switch to it;
  `ended` the number of the `GameEvents` holding `BattleEnded` and the result, where you switch
  back and go on folding: that message's adventure events come after the battle's). To play it:
  `battle::Source { input: <the game record's path>, battle: k (from 1), packs, install, .. }`,
  `Ground::load`, then `Prepared`/`Hosted` as before; its result window opens at its end and
  once its OK closed the screen (`Hosted::closed`) `Hosted::outcome()` gives the wire's
  `Outcome` and `Ground::in_game()` the `InGame`. `h3-view window <record> --battle k` plays one
  (`--check 60 --close-result` unattended). Also read now: the battlefield picture's variant
  and each side's colour (CLT-Q4, CLT-Q6); the hero's picture by a map's sex comes with T3b2. The
  battle lacks its own last snapshot (`SRV-STUB-14`: no Eagle Eye picks). Design §13.3; names
  *provisional*; still to come: T3b2 (live), T3c (the sound on your device).

- 2026-11-11 (the client lane, E17 M7 T3a1 and T3a2, branch `claude/ecstatic-thompson-cjowg2`,
  not merged yet; **for your M4 T5**): the battle entry's shape, agreed by the user for both
  lanes at T3's start (your session was not running): **the host owns the window, its loop and
  the frame; the battle is an element of it, drawn natively as any other**, so that a later
  layout (HD's) shows it as a dialog over the adventure screen. Built so far: the crate
  `clients/crates/h3-battle-client` (h3-view's binary's adapters as a library, the `h3-view`
  command line its binary; `h3-view` stays the pure scene model) and in it `window::Prepared`
  (loaded before your window opens: `frame_size`, the first cursor), `Prepared::start(Setup,
  ticks_ns, lines)` and `window::Hosted`, whose pass your loop runs in order: `timeout`, `before`
  (`Flow`), each event to `event` (`Took`: quit, redraw, or fullscreen, vsync and the cursor for
  you to do), `take_moved`, `closed`, `after`, the cursor (`cursor_at`, `cursor_image`), `sound`,
  `due` and `showed`; everything in the battle's frame's coordinates (draw `Frame::screen` at its
  place, move the mouse's events by it). `h3-view window` is its first host (the record:
  `docs/epics/E17-design.md` §13.2). **Still to come**, before your T5 can start: T3b, a battle
  started from a whole game's battle messages and its outcome handed back (the wire's
  background, colours and sex read); T3c, its sound on your audio device and its music through
  `h3_ui::music` (until then it opens a device of its own: do not play beside it). The names are
  *provisional*; tell this lane's inbox what your host needs changed.

- 2026-11-10 (the server lane, E16 M5 T6, branch `claude/vigilant-brown-m2nolc`; **for M4 T3
  and T4: the whole game's record is there**): `h3-server record [--packs-dir packs] [--root .]
  [--out .] [--game 0] <replay.toml>...`, run from the repository's root, runs an adventure replay
  through the in-process game session (`h3_protocol::session::game`; checked to its checkpoints
  and final hash) and writes each player's record to `<out>/<stem>.player-<k>.jsonl`
  (`h3_server::record`). The form (record format v4): JSON lines; the first a
  `wire::game::GameRecordHeader { format, game, player, manifest, first }` (the manifest's `map`
  names the map by its file's content hash, `h3_sim::adventure::replay::map_content_hash`, and
  import version, not by its path: draw it from the client's own copy when both match; its key
  tables give each handle's content key), then one `wire::ServerMessage` per line numbered `n`
  from `first` (1): `GameSnapshot { observation }` first, then after each command
  `GameAccepted` (the player's own), `GameEvents { events }` (every player, also empty), a
  battle's own `Snapshot` when one opens for the player (its events inside `GameEvents`) and
  `GameTurn` while it may act. `wire::game::GameObservation::fold` keeps the view from the
  events; what it cannot fold yet is stubbed (`SRV-STUB-1` the tiles a reveal shows, `-2` to
  `-11`, `-14` a battle's last snapshot; the fold's gate, `h3-protocol`'s
  `tests/game_fold.rs`). The 55 golden replays make 26 MB of records, the largest 1.4 MB.

- 2026-10-31 (the adventure lane, E08 T83b2b; **for E24 M4 T3**, the "increment 9's views" it
  waits on): `ObjectView` carries `owner` (every viewer that sees the object), `production` (a
  mine's resource and daily amount, its owner's team only), `guards` (`GuardsView`: `creature`
  when all stacks are of one, none for the original's generic text; `count_word` of the total
  count, every stack counted; `army`, the stacks, for the owner's team only), `visited` (a weekly
  object's mark, the viewer's own) and `boat_tile` (a Shipyard's); it is no longer `Copy`. The
  object identity, the random objects' drawn types and MCL-Q21 (b) of your note stay open in the
  adventure lane's inbox; the month's kind comes with T85.

- 2026-12-01 (archived at E24 M5 T7b: the doc line on `begin` changed; the client lane, E27, `client/e27-shell-crate`; **the first half of your T2b ask
  done; nothing breaks for you**): the game shell has its own crate on top, `clients/crates/h3-client`
  (its binary `h3-client` the player's program; `h3-view shell` and `h3-view save` are `h3-client
  shell` and `h3-client save` now, and the common harness's `h3shell.py` runs the release
  `h3-client`: build `-p h3-client` before its `drawn`). `h3-battle-client` keeps `maps` (your
  play's `maps::rules`); its `begin`, `save`, `saves` and `shell` moved, so your `play.rs`'s doc
  line on `begin` names `h3_battle_client::begin`, now `h3_client::begin` (yours to change). The
  second half, Begin calling your `play::play` (`CLT-STUB-11` lifted, `CLT-STUB-13` narrowed to
  Load), is the client lane's next queued task; your T7's game from the shell's Begin waits on it.
  Also your report of 2026-11-23 is fixed: the combat options dialog's press sample is looked up
  as `BUTTON` (`h3_battle_client::audio::stem`), so a hosted battle no longer prints `sound: not
  found: BUTTON.WAV`.

### Inbox notices moved at E24 M5 T8's checkpoint (2026-12-02): reviewed, nothing to change

The client lane's E27 M5 T1a and T1b in `h3-map-view` and `h3-map-client` read at the checkpoint
(the diffs 4286094e, 8705b7f1, 9e288e13 and T8's merges c58aca02, 170ac30b): no bug found; T1b's
*provisional* choices put on M5's review list; what stays ours is the inbox's note of 2026-12-02.
"Begin calls play" was T8's hand test's start.

- 2026-12-02 (the client lane, E27 M5 T1b, `client/e27-m5-t1b`, `cross-lane` in your
  `h3-map-view` and `h3-map-client` with the user's consent, E27 decisions 79, 86; **for your
  review; nothing breaks**): the hosted dialogs' trait (`docs/epics/E27-log.md`, "M5 T1b").
  (1) `h3-map-view`: `panels::id::SYSTEM` (10); `reach::Hosted::dialogs` and `Hosted::closed`;
  the timeline's System Options command asks play's host (`Loop::dialog_asked`,
  `Loop::close_dialog`, the `Replay`'s pass-throughs) only with `dialogs`, else unbuilt as
  before (`h3-map-view play` lends none). (2) `h3-map-client`: the module `dialogs` (re-exported
  by `play`: `Dialogs`, `Dialog`, `Input`, `Closed`, `Settings`) and its run `dialogs::host` (the
  map's clock, frames and cues on under the dialog, the composite presented whole, the arrow);
  `play::play` takes `Option<&mut dyn Dialogs>`; the window's `Session` gains `dialogs`,
  `system_options`, `save`, `dialog_closed`, `settings` (defaults for the other sources); the
  window's loop hosts the dialog where `dialog_asked` comes due (before a walk asked); play's view
  ends play on the dialog's Load, Main Menu, Quit, Restart; `HotSeat::saved` (the game so far, a
  save's); `Painter::cursor_onto` and `Painter::widen`. (3) **The settings are now in play's
  reach:** `window::Session::settings` gives the host's `Settings` as last read (at play's start
  and after each dialog); their effects in play are yours (the note of 2026-12-01 (3) below).
  Agent decisions there, *provisional*: a timed turn's clock runs under the dialog; the map's key
  repeats stay on.

- 2026-12-01 (the client lane, E27 M5 T1a, `client/e27-m5-t1a`, `cross-lane` in your
  `h3-map-client` with the user's consent, E27 decisions 79, 82; **for your review; nothing
  breaks**): play's data hooks (`docs/epics/E27-log.md`, "M5 T1a"). (1) `play::End` is no longer
  `Copy`: `End::Over(GameResult)` (play's loop ends with it where no human's turn runs and the
  game is over: `HotSeat::result`, each seat's view's; `GameResult` and `EndReason` re-exported)
  and `End::Restart(Box<GameSetup>)` (the restart's setup, `HotSeat::restarted`; nothing produces
  it before E27 M5 T3's dialog). (2) `play::Game::played`: the commands a loaded game played
  already, each with its actor; `HotSeat::start` restores such a game by `GameSession::restore`
  (each seat's record beginning at the load). (3) `play::DrawnStart`, `drawn`, `restarted`,
  `HotSeat::drawn` (each player's faction and first hero as the game drew them, moved from
  `h3-client`'s `save::drawn`; the restart's setup fixes them, CLT-Q97 (a), CLT-Q178 (a)).
  (4) `h3-content` among `h3-map-client`'s dependencies (the ids). The boxes at a scenario's end
  stay yours (decision 80): E10 T4's end facts (`PlayerDefeated`, `LastTownLost`, `DaysLeft`,
  `GameOver`; GENRLTXT 96, 6, 7, 8, 9, 660) and E10 T6a's hand-over chat line (GENRLTXT 470 with
  the player's name) are play's to show before play ends with `Over`.

- 2026-12-01 (the client lane, E27 "Begin calls play", `client/e27-begin-play`; **the shell hosts
  play: your T7's Begin leg can start from it**): `h3-client shell --window` (the player's program)
  hands a game begun from the scenario screen to `h3_map_client::play::play` at the loading
  screen's black, as T2b's API says: `begin::Game::for_play` (the installation's `Maps/<file>`,
  the validated setup, the names by colour, the advanced options' duration: `CLT-STUB-11`
  lifted, a seed from the system's randomness), the shell's rules (`h3_battle_client::maps::rules`),
  `Folders::new(install)` with the shell's `--keys` file and its drawing (`Bugs::Fixed`), the
  shell's window (800 × 600 at its scale) and its `HostSound` lent. Play's `End` is the shell's:
  `MainMenu` the main menu, `Load` Load Game's menu, `Restart` the same game again at once with a
  new seed (*provisional* until E27 M5: no loading screen, CLT-Q97's drawn towns not fixed yet),
  `Quit` the program's end; an `Err` shows `shell.stub.play-refused` over the main menu. After
  play returns the shell sets its cursor again (the key repeats and text input at its loop's
  top). A load still ends at the client's notice (`CLT-STUB-13`, narrowed to Load). Played by
  hand under Xvfb: Arrogance begun, the adventure map shown, Escape back to the main menu, then
  Quit. Nothing in your paths changed.

## map-client-sub1 (E24 M6), T1b1 as queued (done 2026-12-04)

##### E24 M6 T1b1 — the creature dialog on the map with its facts

- **Scope:** the engine's facts (`h3-game`'s view of an own hero, `h3-protocol`'s `HeroInfo`,
  the fold's gap a stub; the adventure and server lanes' inboxes told); the dialog on the map
  (`creature_dialog` 0x4C6C50, `creature_dialog_create` 0x5F3B50: the viewer's colours, the lines
  with the hero's, morale and luck with their descriptions, Dismiss with its question answered by
  `Manage::Army`'s dismissal, Upgrade with its payment for M7, the ability text without either);
  recorded under Wine over the original's hero screen, the host masked, and compared frame by
  frame.
- **Acceptance:** the dialog's recordings exact; the facts from the engine (no client table);
  Dismiss's command the engine's; the Upgrade's seam told in sub2's inbox.
- **Depends on:** T1a (done). **Status:** in progress. **Part one done** 2026-12-04 (the log's
  "M6 T1b1, part one": the reading, the engine's facts at protocol v108, `Form::Map`,
  `h3_map_view::creature` with the Dismiss's question, `h3_view::account` shared, the hot seat's
  `facts`; PR #1416). **Part two next:** the harness (a map sequence that opens the original's
  hero screen with `h3adv`'s helpers and clicks a stack, the frames masked but the dialog's
  rectangle at (119, 20), 298 × 311; ours drawn from the engine's facts), the recordings (an army
  of one stack: the ability text; of more: Dismiss and its question; a hero with artifacts and a
  specialty; morale and luck's right-click texts), the provisional points settled (the name by
  count, the picture's DEF, the B DEFs on the map), the Upgrade's entry told in sub2's queue.

## E24 M5's follow-up, a visit's end, as queued (done 2026-12-05; design §5.55)

- **Scope:** M5's review list's addition 7 (the user at M5's closure, 2026-12-05): after a visit's
  box the timeline draws the visiting hero's slot, the buttons and the gain's status window and
  bar, not the original's redraws (`visit_and_update` 0x4AAAA0: `hero_list_update` (−1, 1, 0),
  `town_list_update`, the quest log's, cast's and sleep's buttons, `status_window_choose` (1, 1,
  1), the resource bar), because the whole dialog's redraw (`Loop::draw_lists`) empties the hint
  the original keeps (design §5.44). Read the three updates' draws, draw those items as they do
  with the hint kept, and use them at a visit's end.
- **Acceptance:** the eighteen T9c2 and T9c3 sequences and `h3map.py drawn` as recorded; a test
  of a visit whose end changes another list item.
- **Depends on:** nothing. **Status:** queued (the user, 2026-12-05); written in full and cut with

## E24 M5's follow-up, the battle loaded without a freeze, as queued (done 2026-12-05; design §5.56)

- **Scope:** M5's review list's addition 10 and the epic's decision "No freeze for loading
  content" (the user at M5's closure, 2026-12-05: freezes for loading content are not
  acceptable). Since T12b play loads the battle (`Ground::load_game`, about 120 ms here) and
  decodes its clips (`Setup::library`, 33 to 62 ms) in the window's loop at the walk's or the
  answer's reply, so the map stops just before the hero walks (design §5.53). Move that work off
  the loop (a thread from the reply, its result taken at the switch, the black held only while
  it is not done), measured; look for other loads in play's loop (a view's set-up at a
  hand-over, the record read again) and list them.
- **Acceptance:** the window's report shows no frame late by the load at the walk's reply (the
  kit's game under Xvfb before and after; `--measure`); the battle's start as T12b's; the drawn
  checks as recorded.
- **Depends on:** nothing (the client lane's `h3-battle-client` touched: `cross-lane`, the user's
  consent at the start). **Status:** queued (the user, 2026-12-05); written in full and cut with
  the user at its start.

## E24 MCL-Q97's recording, as queued (done 2026-12-05; design §5.50)

- **Scope:** MCL-Q97 settled as the user chose (2026-12-05): a hot seat recorded in the original
  under Wine with the harness (`hot_seat`; the runbook, `clients/capture/README.md`): one
  human's hero walks in another human's sight, then the hand-over to that human, its frames
  recorded from the cover's box to the view's first input; what the original shows of the walk
  (nothing, as T11b's reading says, or the moves again) decides: as built, or another human's
  moves in sight played before the cover lifts (design §5.50's rule changed, M5's review list's
  T11b item).
- **Acceptance:** the recording in `clients/map/to-record.toml` or `sequences.toml`, the
  finding in the design (§5.50) and MCL-Q97 answered; play changed only if the recording shows a
  replay, with its sequence as recorded.
- **Depends on:** nothing (M5's closure may come first). **Status:** queued (the user,
  2026-12-05); written in full and cut with the user at its start.

## From `map-client-sub2`'s inbox (2026-12-05, M7 T2c3: the bars' hover and selection shared, design-m7 §7.19)

- 2026-12-05 (`map-client-sub1`, E24 M6 T1c1, `map-client/e24-m6-t1c1`; **for your M7 T2c, the
  bars' hover and selection**; built on your T2b's `h3_map_view::garrison`, your branch merged
  in): **the selection's frames are built in your module**, as your note asked (whoever comes
  first): `garrison::frames(bar, army, Selection::Place(Some(Place::Slot(i) | Place::Portrait))
  | Selection::Place(None) | Selection::Split { creature, place }, &mut shown)`, as
  `garrison_bar_draw` sets them (design-m6 §6.3). The army dialog (`h3_map_view::army`) also
  builds the town manager's garrison logic for its bars, *provisional* in `army::Open` until
  your T2c shares it with the town screen: the hover's texts and click modes
  (`town_garrison_hover` 0x5C7400 without a town, `town_garrison_hover_other` 0x5C8080), the
  select (`town_garrison_click` mode 0: the selected place's frame, Split enabled) and Split's
  mode (take the hover's arms as they are; the town's case of the hero's last stack,
  `town_garrison_hover`'s +0x38 branch, is yours). The status texts are catalogue keys now:
  `map.garrison.hint.*` (TCOMMAND 0 to 7, 11, 12, 32 to 34; the town's selects 12 and 32
  included), the table TCOMMAND added to the client lane's test with the user's consent. Recorded:
  the hover over a slot hits its hidden selection frame, the disabled Split takes the hover too.

## From the inbox (2026-12-08, M8 T3c: `Host::facts` gone, `MCL-STUB-100` lifted)

- 2026-12-06 (`map-client-sub1`, E24 M6 T3a, `map-client/e24-m6-t3a`; **for M8, nothing to
  do**): protocol v114's `GameObservation::hero_looks` (a hero's own name and portrait: public,
  constant, a fold keeps it from the first observation, so a W read) replaces `MapArt::hero_names`
  in play; the hero's totals ride in `HeroFacts` (still `Host::facts`' G read, `MCL-STUB-100`);
  `LevelUp::levels` and `LevelUpOpened`'s `levels` on the wire (design-m6 §6.5).

## E24 M8 T4, as queued (done 2026-12-09; design-m8 §8.16 to §8.18)

Cut in three by the user at its start (2026-12-09), each its own pull request; the battle client's
`h3-view connect` the template (`h3_battle_client::connect`, `h3_view::remote`).

#### T4a — the seat over a connection (**done** 2026-12-09; design-m8 §8.16, the log's "M8 T4a")

- **Scope:** `h3_map_client::remote::Remote`, the `Host` over a connection (`h3_battle_client::net`):
  the dial, the hello and the welcome's checks (`h3_view::remote::Client` until welcomed; the pins
  file as `h3-view connect`'s), then the lobby's ask: a game created of a host's map file
  (`UploadMap`, its pieces after `UploadReady`) or of a server's offer (`CreateMapGame`), or one
  joined (`GameJoin` by game and player, a token); `GameJoined`'s token, manifest and `last`; the
  content check (the manifest's packs, profile and options compiled here, its four ruleset hashes
  compared); a command numbered by the seat and answered once its events came, a query answered
  over the wire, what came since folded at each pass. The seats' side generic over its host
  (`hot_seat::Seats<H>`, `HotSeat` the in-process host's, its own reads `Local`'s); the client's
  picks seeded by the game's number and the seat (design §8.2, *provisional*). `h3-map-view
  connect`: a plain player ending its turns (an open decision answered by its first legal answer)
  until the game's end or a day limit, a line per step. Tests over a loopback host in the crate
  (`h3-protocol`'s gate and `GameSession`, the duel map; an upload and a join by two clients).
- **Out:** play by script, the computer's colours (T4b); a re-join, the seat's record (T4c); a
  battle seat's numbers over the wire and Auto Combat (T4b, T6; MCL-Q98); accounts (E28).

#### T4b — Judgement Day by script over the wire (**done** 2026-12-09; design-m8 §8.17, the log's "M8 T4b")

- Kept whole by the user. The creator names the colours the computer plays (protocol v132, built
  as the original's scenario screen builds them, the user's choice over a hand-over at the start);
  the operator's pinned `seeds` (the user's choice; ADR-0018 point 8 amended, `shared/` #1582); the
  script over a `Remote` (its waits, a battle numbered by the connection, `MCL-STUB-31` narrowed to
  Auto Combat), `connect --computer --script`, the plain player fighting its battles; the runner
  `clients/map/games/judgement-day.online.sh` with its own script (the server's computer plays
  Purple, so the hot seat's lines were rewritten from day 4).

#### T4c — re-join and the seat's record (**done** 2026-12-09, kept whole by the user; design-m8 §8.18, the log's "M8 T4c")

- A drop and a re-join by the token (`GameJoined`'s `last` for the numbers, the fold from the new
  snapshot); the seat's record written, the same bytes as the server's `FetchRecord` and `h3-server
  record`'s.

### E24 M8 T5 — the window's live play (cut in three by the user at its start, 2026-12-09)

#### T5a — the window on a connection (**done** 2026-12-09; design-m8 §8.19, the log's "M8 T5a")

- The queries asynchronous (the user's answer at T5's start); battles in the window over the wire
  T6's (`MCL-STUB-33`). Play's view generic over the host (the hot seat's own reads apart: Save,
  Restart, SoD, a default answer); `h3-map-view connect --window` (the dial, the content check's
  ruleset, then the seat's view in the window); the reach's `GameQuery::Moves` and the hall's
  `GameQuery::TownOffer` sent, each given once its answer came (the in-process host answers at
  once); End Turn keeps the view open and polls the connection until the viewer's next turn, the
  others' turns then played as a computer's; loopback tests.

#### T5b1 — the others' turns grafted live (**done** 2026-12-10; T5b cut in two by the user at its start; design-m8 §8.20, the log's "M8 T5b1")

- Each window pass polls the connection (since T5a it does, `tick`), the others' turns grafted on
  as they come (each turn's start, the other-turn panel with the mover's crest; their walks in
  sight at Enemy speed from their arrival) where T5a plays them only once the viewer's next turn
  came (`Session::waited`'s `Again`); the viewer's next turn then starts in place without playing
  the turns since again.

#### T5b3 — the heroes sighted while the view waits (**done** 2026-12-10, kept whole by the user at its start; design-m8 §8.21, the log's "M8 T5b3"; the entry as it stood in `QUEUE.md`, verbatim)

  - **T5b3 — the heroes sighted while the view waits** (the user's addition at T5b1's end,
    2026-12-10; next): another player's hero not in sight at the view's start has its walks left
    out (`engine::played`'s `MCL-Q53 (c)`, a whole record's viewer; `MCL-STUB-34`): a hero the
    record tells by `HeroSighted` (protocol v104) while the view waits added to it as it comes
    (a new map hero: its look, name and owner from the record, the timeline's heroes, the
    mouse-over), its walks then grafted on as a known hero's (T5b1). In a server's game most of
    the others' heroes come out of the fog. The hot seat's view set up again folds them into its
    start already (`HotSeat::since`'s `sight`): the same facts, added to a running view.

#### T5b2b — the original's waiting turn read (**done** 2026-12-10; T5b2 cut in three by the user at its start; design-m8 §8.22, the log's "M8 T5b2b"; T5b2's entry as it stood in `QUEUE.md`, verbatim)

  - **T5b2 — a seat joined in another's turn, the waiting view's input** (next): a seat joined in
    another's turn opens its view at once (T5a waits headless until its turn:
    `play::online_viewed`); the input a waiting view takes, read from the original's network turn
    first (`network_map_redraw` 0x405E30 and around: scrolling, right-click, the hero's and town
    screens, the chat), its oddities as questions, then built.

#### T5b2a — a seat joined in another's turn opens its view at once (**done** 2026-12-10; design-m8 §8.23, the log's "M8 T5b2a"; the entry as it stood in `QUEUE.md`, verbatim)

    - **T5b2a — a seat joined in another's turn opens its view at once** (next): T5a waits
      headless until its turn (`play::online_viewed`); the view set up from the seat's record at
      once, the others' turns grafted as T5b1 grafts them (the computer's screen, the crest), its
      first own turn starting in place. Run by hand under Xvfb against a local server.

#### T5b — the others' moves live (**done** 2026-12-14 with T5b2c4b; design-m8 §8.20 to §8.30; the entry as it stood in `QUEUE.md`, verbatim, T5b2c4b marked done)

- **T5b — the others' moves live** (cut in two by the user at its start, 2026-12-10; each its own
  pull request, the map client only):
  - **T5b1 done** 2026-12-10 (its entry in `QUEUE-ARCHIVE.md`; design-m8 §8.20).
  - **T5b3 done** 2026-12-10 (kept whole by the user at its start; its entry in
    `QUEUE-ARCHIVE.md`; design-m8 §8.21).
  - **T5b2 — a seat joined in another's turn, the waiting view's input** (cut in three by the
    user at its start, 2026-12-10, the agent's offer taken; each its own pull request, the map
    client only):
    - **T5b2b done** 2026-12-10 (the reading; its entry in `QUEUE-ARCHIVE.md`; design-m8 §8.22).
    - **T5b2a done** 2026-12-10 (its entry in `QUEUE-ARCHIVE.md`; design-m8 §8.23).
    - **T5b2c — the waiting view's input built** (cut in four by the user at its start,
      2026-12-10, the agent's offer taken; each its own pull request; MCL-Q101 (b) and MCL-Q102 (a)
      answered then):
      - **T5b2c1 done** 2026-12-10 (the map's own input on another's turn in a server's view,
        `Hosted::others`; design-m8 §8.24; the log's "M8 T5b2c1").
      - **T5b2c2 done** 2026-12-10 (kept whole by the user; docs only: the screens' own tests,
        the network listener's hold; MCL-Q103, Q104; design-m8 §8.25; the log's "M8 T5b2c2").
      - **T5b2c3 — the screens opened on another's turn** (cut in three by the user at its start,
        2026-12-10, the agent's offer taken; each its own pull request, the map client only):
        - **T5b2c3a done** 2026-12-10 (the hero screen, its changes disabled; design-m8 §8.26;
          the log's "M8 T5b2c3a").
        - **T5b2c3b done** 2026-12-11 (kept whole by the user; the town screen, its changes
          disabled, a hire read-only from the view; MCL-Q105; design-m8 §8.27; the log's "M8
          T5b2c3b").
        - **T5b2c3c done** 2026-12-11 (kept whole by the user; a kept message closes the screens,
          their windows and the map's boxes with their cancel; MCL-Q104 (b); design-m8 §8.28; the
          log's "M8 T5b2c3c").
      - **T5b2c4 — the chat over the server** (MCL-Q102 (a); cut in two by the user at its start,
        2026-12-14, the agent's offer of three declined; each its own pull request):
        - **T5b2c4a done** 2026-12-14 (the reading and the wire, `cross-lane`: the server lane's
          protocol and relay, protocol v140; MCL-Q106, Q107; design-m8 §8.29; the log's "M8
          T5b2c4a").
        - **T5b2c4b done** 2026-12-14 (kept whole by the user at its start, the agent's offer of
          two declined; MCL-Q106 (b) and Q107 (c) answered then; the chat edit, the players' and
          system lines, the wire's lines, whispers, ping and turn line in the window; MCL-Q108;
          design-m8 §8.30; the log's "M8 T5b2c4b").

#### T5 — the rest of its entry (**done** 2026-12-15 with T5c3; design-m8 §8.31 to §8.34; the entry as it stood in `QUEUE.md`, verbatim, T5c3 marked done)


- The epic's M8 scope: the window's view fed from a server's connection (`remote::Online` in
  `play`'s window, as `HotSeat` is now), the other players' moves live in its sight (the
  other-turn panel, Enemy speed), the server's turn clock (`GameClock`). From T4: the window's
  synchronous `moves` answered over the wire (design-m8 §8.2's table), a drop and re-join in the
  window (`Online::rejoin`; inside a battle `MCL-STUB-32`, T8's), the seat's record written as
  `connect --record` writes it.
- **The user's answers** (2026-12-09): three parts, each its own pull request, the map client
  only; **the queries asynchronous now** (offered: a blocking round trip), latency hiding perhaps
  later (a prefetch). Battles in the window over the wire stay T6's (a stub meanwhile).
- **T5a done** 2026-12-09 (its entry in `QUEUE-ARCHIVE.md`; design-m8 §8.19).
- **T5b done** 2026-12-14 (its entry in `QUEUE-ARCHIVE.md`; design-m8 §8.20 to §8.30).
- **T5c — the server's clock, a re-join, the record:** cut in three by the user at its start
  (2026-12-14), each its own pull request; a level-up's own time goes with T6's battles
  (`MCL-STUB-37`).
  - **T5c1 done** 2026-12-14 (the server's clock in the window; design-m8 §8.31).
  - **T5c2 done** 2026-12-15 (kept whole by the user; a drop and re-join in the window, the
    seat's own drop, the view living on; `MCL-STUB-38`; design-m8 §8.32).
  - **T5c's check done** 2026-12-15 (the agent's addition, taken before T5c3 by the user; the
    window's check over a long human turn: the replay's grafts kept in the window's start, a
    quiet seat's keep-alive; its entry in `QUEUE-ARCHIVE.md`; design-m8 §8.33).
  - **T5c3 done** 2026-12-15 (kept whole by the user; the runner
    `clients/map/games/judgement-day.online.window.sh`: Red's window by mouse and keys against a
    headless Blue on a local server, timed turns, the drop, the expiry, the chat heard, the
    records and the journal checked; design-m8 §8.34). The entry as it stood: the window (Red, by
    keys: `--keys`) against a headless Blue on a local server under Xvfb, a script as
    `judgement-day.online.sh` (T5a ran it by hand: design-m8 §8.19, the log), with `--check`, a
    timed game's expiry and T5c2's drop (`--drop` with `--window`, design-m8 §8.32) among its
    expectations; `--record` and the record's check at the end work with `--window` since T5a.

## From the inbox (2026-12-10, E24 M8 T5b2c1's session: the quest log told, Judgement Day's window run)

Done in `map-client/e24-m8-t5b2c1`: `hot_seat::number` numbers `GameQuests` and the seat's and the record player's folds take it (`quests_told`; before, the connection's reader dropped it and the next frame's number broke the sequence); Judgement Day's window file run again with the installation (its replay the script's, the pin `0x8a9a_1108_015e_e5e0` held). The notes as they came:

- 2026-12-10 (the town lane, E09 T88, `town/e09-t88`, `cross-lane`; **MCL-Q67 built; your
  readers changed in our pull request, for your review**): the engine draws an unnamed town's name
  at the new game (TWN-NAM-001); protocol **v137**: `wire::game::Town::name` is a `String` (the
  map's text, else the listed name's text from the packs; empty only with a part without lists, the
  synthetic packs) and `Town::listed: Option<ListedName { faction, index }>` the list's place, your
  catalogue's `town-name` row `faction × 16 + index` (`status::listed_town`). The readers
  (`town/played.rs` `name`, `engine/hover.rs`, `engine/panels.rs`' status window) go through
  `status::town_name_value`: the listed row, else the name; `picks::town_name` is kept only for a
  town with neither (an empty name and no place), so the picks' town seed and `town_after`'s
  `picks` stay. Retire them when you like (a map's own empty name then shows empty, as the
  original). New test: `tests/engine.rs` `a_town_s_name_is_the_engine_s`. MCL-Q302 stays yours.
  The game state hash v49 moved `script/tests.rs`' Judgement Day pin (the installation's map):
  re-pinned from the script's replay (`0x8a9a_1108_015e_e5e0`), the window file's run not repeated
  (no display in our session): repeat it at your next session with the installation.

- 2026-12-10 (the adventure lane, E12 T17, `adventure/e12-t17`, protocol v136; **for you, before
  E12 T19 types the quest objects**): the session now tells a player's quest log
  (`ServerMessage::GameQuests { n, quests }`, after `GameDetails`, whenever the log changed;
  `GameObservation::quests` in every snapshot; the fold's `quests_told`). Handle it in
  `h3-map-client`'s `hot_seat.rs` (`number()`'s numbered messages, and the message match:
  `view.quests_told(&quests)`; today `_` drops it, so the view's log goes stale) and in
  `h3-map-view`'s `engine/played.rs` (`observation.quests_told(quests)`). The log's entries
  (`QuestLogEntry`: type, anchor, `QuestMission` with a hero target by type and a monster by creature
  and anchor, the deadline, a hut's reward) are the facts a default quest text and the quest log
  window need (`quest_log_open` 0x52E430; the items' texts `quest_log_item_text` 0x52E270, not
  read: yours). Nothing sends it until a map holds a quest (T19).

## E24 M8 T6, as queued (done 2026-12-17; design-m8 §8.35 to §8.39)

### E24 M8 T6 — battles over the wire (T6a, T6b, T6c done)

**The cut** (the user at T6's start, 2026-12-15; offered: three tasks, the window's battles whole,
or Auto Combat first): **three tasks**, each its own pull request.

- **T6a done** (2026-12-15, `map-client/e24-m8-t6a`; design-m8 §8.35, log "M8 T6a"): the seat's
  own battle in the window against monsters in its turn, the turn's timer the server's, a turn
  run out in the battle; `connect --pressed`; the runner `battle.online.window.sh`.
- **T6b** cut in three by the user at its start (2026-12-15; offered: three, two (every battle in
  the waiting window, then the clocks), whole), each its own pull request:
  - **T6b1 done** 2026-12-15 (design-m8 §8.36, the log's "M8 T6b1"; `MCL-STUB-39`): the
    server's computer attacks a waiting seat, the box-less defended battle in the waiting window; the runner
    `defend.online.window.sh`.
  - **T6b2 done** 2026-12-15 (kept whole by the user; design-m8 §8.37, the log's "M8 T6b2";
    `MCL-STUB-33` lifted; `cross-lane`): two humans' battle in both windows, the attacker's turn
    timer stopped through it, the chess clocks as warnings in each side's battle's log (the user's
    choice); the runner `duel.online.window.sh`.
  - **T6b3 done** 2026-12-16 (kept whole by the user; design-m8 §8.38, the log's "M8 T6b3";
    `MCL-STUB-37` lifted, `MCL-Q109` new): a level-up's own time (its warnings in the chat, its
    run-out the server's default, in the seat's turn and as a waiting defender) and the wait for
    another's as the original's (`adventure_battle` 0x4AE3DA: GENRLTXT 472 over a creature
    walking in place), the turn's timer held through both; the runner `levelup.online.window.sh`.
- **T6c done** 2026-12-17 (design-m8 §8.39, the log's "M8 T6c"; `MCL-STUB-31` lifted,
  `MCL-STUB-40`, `-41` new; `cross-lane`): Auto Combat over the wire (MCL-Q98, `MCL-STUB-31`;
  `cross-lane`: the server's part, then the client's); the runner `quick.online.window.sh`, the
  hot seat's `quick.window.txt`. **Kept whole by the user** at its start (2026-12-16; offered: two (Auto
  Combat end to end, then Quick Combat), three (the server's part, the window's, Quick Combat),
  whole), one `cross-lane` pull request (`map-client/e24-m8-t6c`). Its shape, the user's:
  - **Auto Combat in a shown battle** as MCL-Q98 (b) refined: the seat's per-turn request and its
    question's answer over the wire, the server deciding as the original's computer for a human's
    side (all-seeing, the hero's cast, the retreat question, the offer), journaled as the player's
    commands (the server lane's wire and session).
  - **Quick Combat** (the system options' setting, `option_quick_combat` 0x69877C) **as the
    original's mark**: the player's setting in the game's state (a command, the state hash, the
    replays re-recorded; `cross-lane` into `h3-game`, the adventure lane's), a battle hidden by
    the original's rule (`battle_is_hidden` 0x46A4A0: two humans' battle in a network game when
    both players' copies are on, else the setting), so GAM-BAT-016's round-30 end (BAT-END-004)
    holds for it; the human's side played by the host to the end, only the result or the retreat
    question reaching the client (MCL-Q98).
  - **In both hosts**: over the wire (the server plays the hidden battle) and in the hot seat (the
    in-process host), the setting sent as the original's network game sends it (`play_run`,
    `system_options_run` 0x5B30B0: message 0x3F1).

- The epic's M8 scope: a seat's battles over the wire, two humans' among them; the exit's
  Judgement Day has both (`judgement-day.online.txt`: Blue's Griffins on day 4, Red against Blue
  on day 8, Red against Purple's hero). Headless they run since T4b (`connect --script`, each
  side's lines or its plain player); **the window's** since T6a, T6b1 and T6b2 (the seat's own,
  the server's computer's attack on a waiting seat, two humans' in both windows).
- **Auto Combat over the wire** (MCL-Q98, the user at T3's cut): the server plays it one action at
  a time so that the client can interrupt it; a quick combat from the map tells only the result or
  the retreat question (`MCL-STUB-31`: the connection's host refuses Auto Combat meanwhile;
  `cross-lane`: the server lane's wire and session).
- **A level-up's own time** in the window (`MCL-STUB-37`, from T5c1: `GameClock::level_up`, the
  waits for another's level-up not shown).
- The runner (`judgement-day.online.window.sh`, design-m8 §8.34) is the place to add the window's
  battles' run once built.

## The sub-lane `map-client-sub2` (E24 M7, closed 2026-12-23): its queue's archive, moved here from `sub2/` as it stood, newest first

A doc that names the sub-lane's inbox means these entries. "`QUEUE.md`" in them is the sub-lane's own.

## M7's closure, as queued (done 2026-12-23; the log's "M7's closure")

### E24 M7 — what is left, in this order

- **The user's hand test of the kit `m7d`** (built 2026-12-23 at c1ed1285a with T9, in place of `m7c`: T6e's windows,
  `m7b`'s parts 2 and 7, the hall's bar's boxes, the bars' Upgrade; decide first whether a new build with
  T9 replaces it: the held buttons, the press at half its volume, a build's show about 1.2 s longer);
  its findings fixed.
- **M7's closure**, once it passes: the review list's new entries read with the user (the epic names
  them; no question of M7's is open: its last five answered 2026-12-23, 17:10); the epic's M7 section
  and review list to `E24-archive.md`; the README's row (a `shared/` pull request; the same one gives
  the lane's ledger its place: `docs/rules/quirks-map-client.md` in `lanes.toml`, `../QUIRKS.md`
  moved there); the sub-lane's end as `docs/08-work-process.md` says ("Sub-lanes"), its open stubs to
  the epic's "The last task".

## The inbox's finished items (moved 2026-12-23, the user's answers, design §7.105: each looked at)

**The results.** The first: the block stands before `input_of`'s `match` since the join (`town_play`,
`holds_box`), nothing to do. The second: the creature stood, but the hire's shared deadline moved on under a
description, under a card's held dialog and under the no-room box, so the first step after their close came up to
100 ms late; built as over the map (`Screen::hire_covered`; read, not recorded).

- 2026-12-22 (`map-client-sub1`, E24 M6 T9, `map-client/e24-m6-t9`; **for `map-client/e24-m7-t9-press`,
  whoever merges second**): `town_play::Playing::input_of` ends a held box at the left button's press
  (the early `holds_box` block before its `match`; `popup_run_held` 0x602A40, design-m6 §6.59). Your
  branch rewrites that function's left button: keep the block before it.
- 2026-12-22 (`map-client-sub1`, E24 M6 T9, `map-client/e24-m6-t9-126`; **for your town screen's hire;
  nothing to change, look once**): `MCL-STUB-126` is lifted (design-m6 §6.49). A right press over the
  creature dialog a card of the recruit dialog runs now holds the description of the item there; the town's
  hire over the screen or the fort runs the same `recruit_play::Recruit`, so it has it too: `hides_cursor`
  is true then, `step_at` steps no creature. `recruit::Answer` has a third thing to lay out, `Described`:
  `town_frames/windows.rs`'s `Hire::drive` got the one match arm it needs to compile (changed, nothing
  laid out, as its `Open`). The popup's rules moved from `creature::Open` into `h3_ui::stats::Modal`
  (`hold`, `describes`, `right_release`, `boxes`), your bars' dialog's behaviour the same. One thing to look
  at: under a description held over the hire's creature dialog the town screen's shared deadline still
  moves on, where the original's popup runs no procedure; the creature stands all the same.

## Done 2026-12-23 (M7 T9's item 13; the log's "M7 T9: the guild's style", design §7.104)

- **T9's item 13, the Thieves' Guild's style of a computer** (Warrior, Builder, Explorer; **MCL-Q310**,
  the user's answer: as the original's). *Small; waits for E31's #1809* (`TWN-STUB-18` lifted there, the
  wire's `GuildPlayer::kind`: the ai lane's note in the lane's inbox comes with it): `Tactic::of`
  (`h3_map_view::town::thieves`) takes the told kind in place of the seat's human flag; until then a
  computer's line stays empty.

## Done 2026-12-23 (M7 T6e, T8 and T9, but for what `QUEUE.md` keeps; T9's record: the log's four "M7 T9" entries, design §7.89 to §7.102; its item 8 void since MCL-Q321 (a))

### E24 M7 T6e and T8 (T8 taken whole 2026-12-16; T6e written in full and cut at its start)

- **T6e** M6's market, Tavern, Shipyard and University over the town screen (the user,
  2026-12-09), gated on another player's turn as the inbox's 2026-12-11 entry reads. **Cut by the
  user at its start (2026-12-21):**
  - **T6e1** the town's Shipyard and the Conflux's Magic University: **done** 2026-12-21 (the
    log's "M7 T6e1", design §7.65 to §7.68; `MCL-STUB-208` the University on another player's
    turn).
  - **T6e2** the town's Tavern with its Thieves' Guild button, taken whole by the user with
    `MCL-STUB-208`: **done** 2026-12-22 (the log's "M7 T6e2 and MCL-STUB-208", design §7.69 to
    §7.72; MCL-Q313 answered (c); `MCL-STUB-208` lifted: the University on another player's turn
    read-only from the view).
  - **T6e3** the market's screens over the town screen (the Marketplace, the Freelancer's Guild, the
    Artifact Merchants): **done** 2026-12-22 (the log's "M7 T6e3", design §7.73 to §7.77;
    MCL-Q314 (b), built).
  - **MCL-Q315 (a)** (the user, 2026-12-22): the Artifact Merchants' stock told with the town screen's
    facts, their window read-only on another player's turn: **done** 2026-12-22 (design §7.88,
    protocol v159, `MCL-STUB-209` lifted).
  - **T6e4** the Castle Gate (the user, 2026-12-22: included): **done** 2026-12-22 (the log's "M7
    T6e4", design §7.78 to §7.81; MCL-Q320 (b), MCL-Q321 (a), `MCL-STUB-212`).
- **T8** M7's closure: the reviewers, the review list, the kit `m7a`, a hand test (taken whole by
  the user 2026-12-16; T6e after it). **The reviewers and their fixes done** 2026-12-16 (the
  log's "M7 T8", design §7.62). **The checkpoint done** 2026-12-16 evening: the user's hand test
  of `m7a` (parts 3 to 5 good), M7's review list read with the user (the structural items, R1 and
  R2 accepted; R3 to R9 to fix), the findings triaged (design §7.63); **M7 stays open until a
  kit `m7b` passes** (the user). **T8b** (the findings' fixes, the user: "distribute the work
  across subagents") **done** 2026-12-16/17 on `map-client/e24-m7-t8b` (the log's "M7 T8b"): the
  press sample of every map dialog, the town's `buildtwn`, the Transformer's and the level-up's
  samples, the music at the close, the map's clicks on an own town and its entrance's hero, a
  turn's first selection, play's wake at the town's deadline, the screen's dead clicks, the
  Portal's hire, a hero out of the garrison, an event's Shipyard. **Left of T8:**
  - **R6** (the Upgrade's offer asked of the engine) with the first day's facts and a first day's
    dwelling's base: **done** 2026-12-22 (the log's "M7 R6", design §7.85, §7.86).
  - **R8 (a)** (the Vortex's box to the town's owner), `MCL-STUB-206`, `-207` and the review of T6e1
    and T6e2 (eleven findings, ten fixed; T6E-3 is MCL-Q326 (a): the guild's button
    disabled on another's turn): **done**
    2026-12-22 (the log's "M7 leftovers", design §7.82 to §7.84; MCL-Q325 open).
  - **The last kit, `m7c`** (built 2026-12-22 with T6e's windows, `m7b`'s parts 2 and 7, the hall's
    bar's boxes and the bars' Upgrade): the user's hand test; its findings fixed; M7 closes when it
    passes (then: the epic's M7 section to the archive, the README's row, the sub-lane's end as
    `docs/08-work-process.md` says).

### E24 M7 T9 — the review list's known differences made the original's (the user, 2026-12-22)

From the audit of 2026-12-22 by the rule "Faithful to the original" (`docs/08-work-process.md`); its tables with the evidence: `docs/lanes/map-client/review-m6/AUDIT-M7-M8.md` on the branch `map-client/e24-m6-t8-review` (not for merging). M7's list was accepted as a
whole on 2026-12-16 without these being spelled out; the user, 2026-12-22 19:31: **build them like the
original**. M7 closes with them built (or stubbed with what they wait for). Per item settle the original's
first (code or a recording), then build it; each checked in the code before work starts.

1. **The press sample's volume:** `button.wav` at volume 64, about half; ours full in every map and town
   dialog (`Cue::Effect` carries no volume; §7.63; the ledger's 0x4568B8).
2. **Buttons held by the mouse** on the town screen go down under it, up as it leaves, with the sample again on
   coming back; ours draws none pressed (§7.20, §7.63; `Screen::down`).
3. **An OK box over the town screen** closes by its OK button or keys alone; ours at a press anywhere (§7.20,
   §7.35; `town_play::input_of`).
4. **The bars' hero portraits:** the hero's own, a map's repainted one too (§7.20; `town/played.rs`).
5. **A build's show** waits for `buildtwn` to end (at most 4 s) before the restore; the Tavern's hire and the
   ship's show the same (§7.25 step 5, §7.63, §7.69).
6. **The Transformer's sound** is cut when its window closes (§7.63).
7. **The terrain's music** is asked for after the last tile's visit at a walk's end, not before (0x408153, §7.63).
8. **The split mode after a switch:** a select draws the frame of its place alone (0x5D4C79, §7.62).
9. **An ally's hero's portrait** in the town opens his hero screen (his details are not on the wire; §7.30).
10. **The guild's spell book offered to an ally's hero** visiting your town, for your gold (engine and wire; R1
    was about an ally's town; §7.35, §7.62).
11. **A visit's boxes** go to the player they are for when he sits at this machine (R8 (a); engine; §7.21).
12. **A new game's town list** in the original's order (Hoard's Red: the Fortress before the Castle; **MCL-Q38**).
    *Small, after a reading* of how the list is built (`setup_towns` 0x4CAA70 or the turn's start).

12 and 13 are the user's answers of 2026-12-22, 20:46, to the open questions (`../QUESTIONS-ANSWERED.md`).

Never compared (record or read, then the same): the audit's table (d) for M7, nine items.

## The inbox's finished items (moved 2026-12-23, M7 T9: `hero_looks` read by the bars since item 4; the town screen opens no meeting: the exchange screen's one caller is `visit_hero`)

- 2026-12-10 (`map-client-sub1`, E24 M6 T4b4, `map-client/e24-m6-t4b4`; **for the town screen's
  two heroes' meeting, when you take it; nothing to change now**): the meeting is hosted in play
  (design-m6 §6.20): `crate::meeting_play::Hosted` over the session's `Decision::Meeting`, drawn
  with `hero_play::Fixed` (`no_dismiss` for its portraits' screens). `Session::artifact_held`
  (`Host::artifact_held`) now takes two heroes, `(off, onto)`: the hero the held artifact is off
  and the one dropped on (the hero screen's `(hero, hero)`). A session without the reads leaves
  `meeting::Open::with_artifact_moves` off.

- 2026-12-06 (`map-client-sub1`, E24 M6 T3a, `map-client/e24-m6-t3a`; **for your town
  screen, when you draw a hero's name or portrait**): protocol v114's
  `GameObservation::hero_looks` (`HeroLooks::of(hero, hero_type)`: the map's own name and
  portrait, none the type's) and an own hero's `HeroFacts::primary` (with its artifacts'),
  `morale`, `luck` (its own, unclamped) and `mana_max`: no map text or client table for them in
  play (design-m6 §6.5).

## The inbox's finished items (moved 2026-12-22, M7 T6e3 and T6e4: the market and the Castle Gate hosted on the town screen)

- 2026-12-22 (`map-client-sub1`, E24 M6 T6h, `map-client/e24-m6-t6h`, **#1785**; **for your T6e3
  and the town's bars; nothing to change now**): (1) a creature dialog's morale and luck text held
  by the right button over it is ready for the town screen's bars (`MCL-STUB-126`):
  `h3_map_view::creature::Open`'s `describe` (the text and picture under a point), `hold` (the box
  laid out by `h3-map-client`'s `creature::popup`) and `right_release`; the step missing is
  `town_play::Over::step`'s (design-m6 §6.49, the pattern `army_play`). (2) SoD's combination
  question after a purchase from the Artifact Merchants comes with the market window you host
  (`crate::market_play`, `market::Answer::Asked`; design-m6 §6.48): its yes is `Manage::Assemble`
  once the market's decision is closed.

- 2026-12-21 (`map-client-sub1`, E24 M6 T6d3b, `map-client/e24-m6-t6d3b`; **for your T6e's
  Marketplace and Artifact Merchants; nothing to change now**): the market window's **screen 3**
  (a town's artifacts sold) is built and recorded from a Dungeon's Marketplace
  (`h3_ui::market::Screen::SellArtifact`, design-m6 §6.40; `market_sell_artifact_create`
  0x5E5730; reached only through screen 2's button 19). **Every screen is drawn now**: a town's
  window with its merchants (`[Trade, Transfer, Buy, SellArtifact]`) is `drawn`
  (`Notice::Trade`, `crate::market_play::Market` hosts it; `Notice::Market` reaches no window the
  engine opens) and opens on screen 0 (`first_screen`; the merchants' click opens screen 2 in the
  original: host it with the screen you open, `h3_ui::market::Open::new`'s). **The host's
  parameters** (`Market`): `buttons` `(Screen::SellArtifact, 0)`, `(…, 1)`, `(…, 2)` (16
  `TPMrkBu5.def` (515, 471), 17 `TPMrkBu1.def` (18, 521), 18 `TPMrkBu2.def` (18, 471): never
  hidden by the screen); `worn` (the hero's 18 worn positions in the original's order, the
  artifacts' numbers: SoD's fifth misc position never shown, MCL-Q228 (a)), `backpack` (in order),
  `sale_prices` (by (artifact, resource), the view's `MarketWindow::artifact_sales`) and `bugs`
  (T-20's prices after a scroll: `Bugs::Fixed` in play prices and sells the place shown;
  `Bugs::Original` the comparisons' labels of place p − 18, MCL-Q217 (b)); all built by
  `h3_map_view::market::of` from the view with a **`Sale`** (the engine's position of each of the
  original's worn positions, `h3_map_view::hero::engine_worn(rules, &layout.hero.positions)`, and
  the profile; `market_play::Market::open` makes it from the session's rules). The texts
  (`Texts::merchants` BLDGSPEC 22 whatever the kind, `hero_artifacts` GENRLTXT 272, `sale_offers`
  GENRLTXT 269 by (artifact, resource, price), `artifact_names`, `untradable` GENRLTXT 22, the
  hints Help.txt 617 to 621) come from `of` too. Trade sells one (`Answer::SellArtifact { place,
  take }`: the engine's `MarketAnswer::SellArtifact`, a worn position by the engine's position);
  the host gives the hero's artifacts and the treasury after it (`Open::after` does both from the
  view). **A war machine's or the book's press** answers `h3_map_view::market::Answer::Told`
  (GENRLTXT 22): the host lays out an OK box, centred (`crate::hero::told_box` with
  `Style::Ok`), and gives it back (`Open::tell`); it is modal over the window until its OK or
  Enter (`market_play` does it). A place's right press holds its artifact's box
  (`Held::Artifact { artifact, spell }`, a scroll's spell with it); the keys Left and Right the
  backpack's arrows (`market_play` passes them). The new layout keys `[market]`
  `sale_background`, `sale_frame`, `backpack_left`, `backpack_right` are decoded by `market_play`
  as it opens. Not recorded: a town's screen 2 (the merchants' stock is the original's own draw),
  a Conflux (its Marketplace's screen 0 has no button 18 in the original: the faction test lacks
  8, E09 T52 §2.2; the engine's screens offer it).

- 2026-12-21 (`map-client-sub1`, E24 M6 T6d3a, `map-client/e24-m6-t6d3a`; **for your T6e's
  Artifact Merchants; nothing to change now**): the market window's **screen 2** is built
  (`h3_ui::market::Screen::Buy`, design-m6 §6.39; `market_buy_artifact_create` 0x5E3730, the
  town's `town_artifact_merchants_trade` 0x5E9D20 runs it at the same place, kind 0, with the
  visiting hero alone: none, its message and no window). **Kind 0's parameters are the host's**
  (`Market`): `buttons` `(Screen::Buy, 0)`, `(Screen::Buy, 1)` and `(Screen::Buy, 3)` (the
  buttons 16 `TPMrkBu5.def`, 17 `TPMrkBu1.def` and 19 `TPMrkBu3.def` (`MarketLayout::to_sale`),
  shown and enabled at kind 0 whatever the town (E09 T52), hidden at the map's kind 2; screen 0's
  button 18 to it: `(Screen::Resources, 2)`), `treasury`, `stock` (the Artifact Merchants' seven
  by entry, the artifacts' numbers, none bought: the view's `MarketWindow::stock`) and `prices`
  (by (entry, resource), the view's: the town's at its Marketplaces' count, never 0 for the human
  there, TWN-QUIRK-17; the original's zero branch gives the artifact free at a count of 0, E09
  T52); the title by the kind is the host's (`Texts::stock_title`: `h3_map_view::market::of` gives
  BLDGSPEC's row 22, "Artifact Merchants", `map.market.title.merchants`, for `MarketSeen::Town`,
  and GENRLTXT 350 for a Black Market), the right header GENRLTXT 169, the offers GENRLTXT 268 by
  (entry, resource) (`Texts::purchases`), the entries' names (`Texts::artifacts`, the hover).
  Trade buys one (`Answer::Buy { entry, pay }`: the engine's `MarketAnswer::Buy`); the host gives
  the stock and the treasury after it (`Open::stock`, `traded`; `h3_map_view::market::Open::after`
  does both from the view), a refusal the view as it is with the picks kept (`Open::refused`,
  MCL-Q227 (a) built: a hero without room). An entry's right press holds its artifact's box
  (`h3_map_view::market::Held::Artifact`: `h3_map_view::hero::artifact_box` laid out as a popup,
  `crate::hero::told_box`; `crate::market_play::Market` does it, its `Fixed` now with the map's
  `art`). Screen 2 has no Max and no bar. A town window with screen 3 (`SellArtifact`) is still not
  drawn (`drawn` false: `Notice::Market` its fallback) until T6d3b, which reads and records screen
  3 from a town for you to host; the button 19 to it does nothing meanwhile.

- 2026-12-20 (`map-client-sub1`, E24 M6 T6d2, `map-client/e24-m6-t6d2`; **for your T6e's
  Freelancer's Guild; nothing to change now**): the market window's **screen 4** is built
  (`h3_ui::market::Screen::Sell`, design-m6 §6.38; `market_sell_creatures_create` 0x5E7C80, the
  town's `town_freelancers_guild_trade` 0x5E9EA0 runs it at the same place, kind 0, with the
  visiting hero alone: none, its message GENRLTXT 274 and no window). **Kind 0's parameters are the
  host's** (`Market`): `buttons` `(Screen::Sell, 0)` and `(Screen::Sell, 1)` (the buttons 16
  `TPMrkBu5.def` and 17 `TPMrkBu1.def`, kept at kind 0, hidden at the map's kind 3; screen 0's
  button 20 to it with a hero in a Stronghold whose guild stands: `(Screen::Resources, 4)`),
  `army` (the visiting hero's by slot, the creatures' original numbers), `sales` (the view's
  `MarketWindow::sales` by (slot, resource); the town's rates by its Marketplaces' count are the
  engine's, E09-trades §2.5); the title is BLDGSPEC's Freelancer's Guild whatever the kind
  (`Texts::guild`, `map.market.title.guild`) and the left header the hero's "%s's Creatures"
  (`Texts::creatures`). `h3_map_view::market::of((catalogue, numbers), view, window)` lays it out
  from `Decision::Market` (`numbers`: a creature handle's original number, the battle's asset
  tables through the manifest; `drawn` now also true for a window whose screens are Trade,
  Transfer and Sell: a town with the guild and without the merchants); `crate::market_play::Market`
  hosts it session-less as before, its `Fixed` now with the battle's `tables` and the `manifest`
  (the creatures' numbers and the right press's creature dialog: a slot's right press holds the
  map's creature dialog of the hero's stack at (119, 20) without Dismiss, `Open::right_press`,
  `hold`). Screens 2 and 3 (the merchants) follow in T6d3.

- 2026-12-17 (`map-client-sub1`, E24 M6 T6d1, `map-client/e24-m6-t6d1`; **for your T6e's
  Marketplace; nothing to change now**): the market window is `h3_ui::market` (design-m6 §6.37;
  `market_window_run` 0x5EA130 with its screens 0 and 1, the town's `town_marketplace_trade`
  0x5E9FE0 runs the same window at the same place, **(100, 3)**): `layout(&MarketLayout, Screen,
  (place, player))` and `Open::new(&layout, (&Market, &Texts), first screen, (PLACE, player))`.
  **Kind 0's parameters are the host's** (`Market`): `title` (GENRLTXT 159, the key
  `map.market.title.town`: `h3_map_view::market::of` gives it for `MarketSeen::Town`), `buttons`
  (each screen's button to another, `(on, to)`: at a town 0 and 1 always; to 2 (18) with a hero
  in a Tower or Dungeon whose Artifact Merchants stand, not the Conflux's; to 4 (20) with a hero
  in a Stronghold whose guild stands: E09-trades §2.2), `treasury`, `lots` (the view's, by pair),
  `recipients` (colours). `h3_map_view::market` lays it out from the engine's `Decision::Market`
  (`open`; `drawn` only when every screen the view names is built: today Trade and Transfer, a
  town without the merchants or the guild) and `crate::market_play::Market` hosts it
  session-less (`open(s, Fixed)`, `input(s, input, now)`, `draws`, `closed`); its layout
  `[market]`. Max's picture is `TPMrkB.def`'s arrows in `TPMrkBu6.def`'s palette (the game takes a
  frame by its name from the DEF loaded first: `h3_map_view::batch::FRAMES_BY_NAME`; a batch of
  your own must lend the same). Later (sub1): T6d2 screen 4 (`Screen::Sell`, the Freelancer's
  Guild), T6d3 screens 2 and 3 (`Screen::Buy`, `Screen::SellArtifact`, screen 3 recorded from a
  town for you to host); each a `Screen` variant with its items, its buttons shown by your
  `Market::buttons`. On another player's turn the Marketplace's click does nothing (your
  design-m8 §8.25 table): the window's answers need the current player's turn.

- 2026-12-15 (`map-client-sub1`, E24 M6 T5e, `map-client/e24-m6-t5e`; **for the town screen's
  Castle Gate, when you host it; nothing to change now**): the town list dialog of Town Portal
  and the Castle Gate (`town_gate_dialog_create` 0x5C1AB0, `TPGate.pcx`) is built shared:
  `h3_ui::town_gate` (its caller `Caller::TownPortal` or `Caller::CastleGate`, a title, a
  subtitle and the towns), its layout `[town_gate]` in `clients/map/layouts/adventure.toml`
  (read with the recruit dialog's). What the Castle Gate needs (design-m6 §6.28, its last
  point): `Caller::CastleGate` (the `hallinfr.def` frame 22 picture), JKTEXT 40 and 41 as title
  and subtitle (keys of its own to add), its towns the screen player's own Infernos with
  building 22 and no visitor but the screen's (every row takes), Cancel `town_screen_refresh`,
  OK the screen's town changed with the visitor relocated (`town_castle_gate` 0x5D8480); no
  visitor: GENRLTXT 127 (`town_castle_gate_click`).

- 2026-12-11 (the lane, E24 M8 T5b2c3b; taken from the lane's inbox; **for `map-client-sub2`,
  M7's T6d**; T6d's own windows gated and dropped at T6d4, design-m7 §7.54; **the rest stands for
  the windows still a notice**): the town screen opens on another player's turn in a server's view since T5b2c3b (`Screen::wait`, design-m8
  §8.27). A window T6d builds must be gated there as design-m8 §8.25's table reads: the Tavern no
  rumour, Recruit disabled, its hint the offer's name and class (read again by T6e2: not written;
  ours an empty line, MCL-Q313 (c)); the Shipyard's Build disabled;
  the Castle Gate's OK never enabled; the Marketplace nothing (built: its click does nothing
  then); the Artifact Merchants', the Freelancer's Guild's and the University's changing
  controls disabled (MCL-Q103 (a)). The model knows the turn (its `waiting`, `Screen::wait`), the host
  (`town_play::Fixed::waiting`); no command may be sent then (a server refuses it). Since T5b2c3c
  (design-m8 §8.28) a message the session keeps on such a turn ends the screen with its cancel:
  a window T6d adds over the screen must be dropped there too (`town_play::Hosted::cancel` for
  the host's, the model's `Screen::cancel` for its own).

## The inbox's finished items (moved 2026-12-22, M7 T6e1 and T6e2: the Shipyard, the University, the Tavern hosted on the town screen; `MCL-STUB-208` lifted)

- 2026-12-17 (`map-client-sub1`, E24 M6 T6c2b, `map-client/e24-m6-t6c2b`; **for your Tavern,
  informational; one change in your module**): the map Tavern's Thieves' Guild button (and T)
  opens your window over the dialog in play (design-m6 §6.36; `MCL-STUB-110` lifted): the click
  asks `Session::thieves_guild` (new: `GameQuery::ThievesGuild` asked without waiting, as
  `Session::rumour`; `None` answered: told, nothing opens), and once it came
  `crate::tavern_play::Tavern` opens `crate::thieves_play::Guild` over itself, the clip paused until
  its Exit and resumed then, the dialog redrawn whole (`h3_ui::tavern::Open::redrawn`, new).
  **Your module changed:** `thieves_play::Hosted` is split into the session-less `Guild` (`open(s,
  fixed, &guild)`, `input(s, input)`, `draw`, `changed`, `report`, `hides_cursor`, `sounds`,
  `closed`; each call lends the session) and `Hosted { s, guild }` over the map (its `open` and the
  Den's hosting as before). **Your town's Tavern** gets the guild with the dialog: hosting
  `tavern_play::Tavern` over the town screen (the town's case of the previous entry), give its
  `Fixed` the town screen's `TownLayout` (`town`, new: the window's and the kingdom bar's) and the
  engine answers the guild at the viewer's tavern count (1 to 4 there, design-m7 §7.42's stills);
  nothing more to add. A level-0 still from a map Tavern joined your set (`map/town/thieves.toml`
  `map-tavern`, `opens = "map-tavern"`, situation `thieves-map-tavern`; ours drawn from the
  engine's guild, `thieves_window::engine_facts`).

- 2026-12-17 (`map-client-sub1`, E24 M6 T6c2a, `map-client/e24-m6-t6c2a`; **for your Tavern,
  informational**): play hosts the map Tavern's dialog (design-m6 §6.35) by
  `crate::tavern_play::Tavern`, which holds no session (each call lends it: `new(Fixed)`,
  `ask(s, now)` asks `Session::rumour` and opens once it came, `input(s, input, now)`,
  `tick(s, now)`, `due` the clip's next frame, `draw`, `sounds`, `closed`), as
  `university_play::University`. It is the map's today: it opens on a `Decision::Tavern` and
  answers `TavernAnswer::Hire`/`Close`; the town's case is yours to add (its place: the opening
  without a decision, `tavern::of`'s `visitor`, the hire as the town's command and its
  `buildtwn.82M`). The hired hero reaches the map at the close as a town screen's heroes come out
  (`Closing::after` = `engine::town_after`, `come_out`, `note_come_out`). Its guild button opens
  nothing until T6c2b (`MCL-STUB-110`).

- 2026-12-17 (`map-client-sub1`, E24 M6 T6c1b, `map-client/e24-m6-t6c1`; **for your Tavern**):
  the tavern dialog is `h3_ui::tavern` (design-m6 §6.34; `tavern_dialog` 0x5D7EC0 and its
  functions), the same for a map Tavern and a town's (both at (202, 48), not centred). Build it
  with `h3_map_view::tavern::of(sources, view, (rumour, visitor, human), large_portraits)` and
  `tavern::open((&tavern, &texts), (&layout.tavern, viewer), (clip, bugs))`: **`visitor` is the
  town's case** (Recruit disabled with TvrnInfo's third hint while the town has a visitor:
  `tavern_recruit_visitor_test` 0x5D821E; the map's `false`); `rumour` is the text of the rumour
  the engine answers `GameQuery::Rumour` with (protocol v149, asked as the dialog opens: `None` no
  rumour), made by `tavern::rumour(sources, view, &rumour, (map_rumours, names))` (the map file's
  rumours' texts, the players' own names). Its clip `TAVERN.BIK` (`[tavern].clip`) the host's to
  decode (`h3_view::clip::Video`) and give as 24-bit pictures named by `Open::clip_picture`; pause
  it (`Open::pause`, `resume`) around a held hero screen and around the Thieves' Guild's window.
  Answers: `Held(slot)` (lay out `hero::tavern(sources, view, (slot, tavern::facts(..)?), ..)`
  over it until the right release), `Recruit(slot)` (the town's hire: the engine's
  `TownCommand::Hire`), `Thieves` (the guild's window at **the viewer's
  tavern count**: the engine's `GameQuery::ThievesGuild`, your T6b4's `thieves_play::Hosted`),
  `Cancel`; the press samples by `Open::sounds`. Its layout `[tavern]`
  (`AdventureLayout::tavern`). Recorded from a map Tavern only (thirteen, `clients/map/tavern/`);
  the town's opening (`town_tavern_click` 0x5D82B0: the town screen's Tavern, building 5 or 22)
  is yours to record. MCL-Q224 (the hints not shown until a whole redraw) and MCL-Q225 (the second
  portrait after a missing first) are play's to settle: `Bugs::Fixed` shows both.

- 2026-12-16 (`map-client-sub1`, E24 M6 T6b, `map-client/e24-m6-t6ab`; **for your T6e**): a
  University's dialog is `h3_ui::university` (design-m6 §6.32; `university_dialog` 0x5EF500 and
  its functions), run from the engine's `Decision::University` by `h3_map_view::university`
  (`open` from the view: a `UniversitySeen::Town` lays out **at `TOWN_PLACE` (135, 206)**, not
  centred, with the Conflux's building `hallelem.def` frame 21; `Kit` and `child` for a refused
  slot's OK box and the right presses' popups, Buy's with `secsk82.def`; `Open::after` the
  engine's view after Buy) and hosted by `crate::university_play::University` (session-less, as
  `recruit_play::Recruit`: `open(s, Fixed)`, `input(s, input, now)`, `draws`, `boxed`,
  `hides_cursor`, `closed`); its layout `[university]` (`AdventureLayout::university`). The
  town's (`town_university_open` 0x5D2DA0, E09-trades §6.2): a left press on building 21 of a
  Conflux; the student the visitor, else the garrison hero, the garrison hero when an upper-bar
  stack is selected; no hero: building 21's description in an OK box, no dialog; then the
  dialog with the flag 1 and Fire, Air, Water and Earth Magic (the engine opens it with
  `TownCommand::University { town, hero }`, the student yours to name: TWN-UNI-001), the resource bar drawn again at its close.
  Recorded from the map only (thirty, `clients/map/university/`): the town's is yours to record.

- 2026-12-16 (`map-client-sub1`, E24 M6 T6a, `map-client/e24-m6-t6ab`; **for your T6e**): a
  Shipyard's boat dialog is `h3_ui::shipyard` (design-m6 §6.31; `shipyard_dialog_create`
  0x5D1EF0, its procedure `shipyard_dialog_proc` 0x5D25A0): its layout `[shipyard]` in
  `clients/map/layouts/adventure.toml` (`AdventureLayout::shipyard`, read with the recruit
  dialog's), the boat by faction `ShipyardLayout::boat` (Castle `AB02_.def`, Necropolis and
  Conflux `AB01_.def`, Fortress `AB03_.def`, none else), the facts `Shipyard { boat, frames (its
  group 7's count), price (gold, wood), build }`, the texts `Texts` (the keys `map.shipyard.title`,
  `.cost`, `.build`, `.cancel`: `h3_map_view::shipyard::texts`), `layout(…, (PLACE, viewer))`,
  `Open` (`press`, `moved`, `release`, `key`, `key_up`, `hover` for the status line, `step` at each
  frame deadline, on by `STEP_MS` 100, `draws` with the boat; `Answer::Build`, `Cancel`). The
  town's (`town_screen_proc` 0x5D36B4, read): a left click on building 6 with 64 boats in use
  GENRLTXT 52 at (208, 40) (`map.shipyard.taken`, the map's placement:
  `h3_map_view::shipyard::placed`), else the dialog with the town's faction and **no treasury test
  first** (the map's is the visit's): Build disabled when the viewing player has less than the
  price (`build: false`; the only way the disabled Build shows; and on another player's turn, the
  inbox's 2026-12-11 entry), the town's Exit set aside while it runs (0x200/5 and 6 with 0x4008 to
  0x7800 around it); at its close `resource_bar_redraw`, and Build `TownCommand::BuildBoat`: the
  boat on the town's boat spot, `town_screen_show_build` with 20 (the ship's build) and the price;
  no hero, owner or spot test. Recorded from the map only (eight sequences, design-m6 §6.31):
  the town's is yours to record with the town screen's harness.

## The inbox's finished items (moved 2026-12-17, M7 T8b: `MCL-STUB-8` lifted, design §7.63; MCL-Q309's hand test in the kit `m7b`)

- 2026-12-15 (the town lane, E09 T92b, `town/e09-t92`, `cross-lane`; MCL-Q309 (b) narrowed,
  answered; **built for you, docs left**): protocol **v143** (no new bump). The guild's
  `GuildHero::hero` is the best hero's id where `hero_looks.heroes` gives it a look of its own,
  else none (any other id would tell a tavern's history, TWN-Q53). `thieves::hero_look` now takes
  `(hero, hero_type)` and shows that hero's own look over its type's (`HeroLooks::of`), else the
  type's look as before; play passes the guild's id, the stills (`thieves_window`) none. Its test
  `a_best_heros_look_by_its_id_else_its_type`. Left for you: design-m7 §7.41/§7.44 (the lines
  "by its type's look (MCL-Q309 (a))") and your HANDOFF's "Open: MCL-Q309"; a hand test with a
  renamed map hero as a column's best when convenient. **The docs done** (map-client-sub2, E24 M7 T7c2
  and T7c3's pull request, 2026-12-15: §7.41, §7.44 and the HANDOFF); the hand test left (T8's).

- 2026-12-15 (the town lane, E09 T92a, `town/e09-t92`, `cross-lane`; MCL-Q311 (a); **for you
  to build: `MCL-STUB-8` stands**): protocol **v143**. The game's start now tells day 1's start
  whole, in a new message `ServerMessage::GameStartEvents { n, events }`, once, right after the
  viewer's first `GameSnapshot` (and its `GameClock`), before the turns, to each viewer that may see
  any of it (`h3_game::GameState::start_events` projected as a later turn start's `GameEvents`:
  `ResourceGained`/`ResourceLost`, `TimedEventFired` and `TownEventFired` with their texts, each town
  event's `TownBuilt` with its views and visits, the creatures' `TownChanged`), in the order they
  fired, **without `TurnStarted`**. **Told, not folded:** the snapshot already shows what they
  made (folding would count the gains twice and list `events_today` twice); a restore and a
  re-taken seat never get it. The old opening `GameEvents` (each `TownEventFired` alone) is gone.
  The client only counts its number (`hot_seat.rs`' `number`, `tests/engine.rs`' `live_since`) and
  ignores it otherwise. Left for you: read it in play's record (`engine::played`: the opening's
  boxes, e.g. a `fired` entry for the first turn, which `TurnStarted` does not mark) and lay them
  out over the opening's cover (`Painter::play_seat`'s `None` arm, a single game's first day);
  `town::fired::of` needs the view before them, and the snapshot is after them (the creatures'
  counts before = the snapshot's less what the events added). Then lift `MCL-STUB-8`.

## The inbox's finished items (moved 2026-12-16, the inbox's E09 T92d read-in)

- 2026-12-15 (the town lane, E09 T92d, `town/e09-t92`; taken from the lane's inbox; **for you to
  act on when you choose**):
  `TWN-STUB-23` is lifted: a stack of a town's visitor or garrison hero whose specialty upgrades
  its creature (Gelu's Archers, Marksmen, Wood Elves, Grand Elves into Sharpshooters; Dracon's
  Monks, Zealots, Mages, Arch Mages into Enchanters; HER-ADV-010) may name the specialty's target in
  `TownCommand::Upgrade` (no wire change, protocol unchanged), whatever the town's faction and
  dwellings, and the legal listing names it after the town's. The original's town screen, which
  passes the row's hero, offers the specialty's target in place of the town's (survey
  `E09-hero-buildings.md` §8.2 point 4; batch TWN-7's TWN-7-9), its Kingdom Overview the town's.
  `h3-map-view`'s `creature::upgrade` (the town screen's offer) reads the town's alone and its doc
  still names the stub: pass the row's hero's details and take `h3_towns::upgrade_targets(...)[0]`
  (the specialty's) where it is `Some`, else the town's.
  **Done** 2026-12-16 (`map-client/e24-m7-twn-stub-23`; the log's "M7 E09 T92d read-in", design-m7
  §7.61): `creature::upgrade` offers `h3_towns::upgrade_targets`' first with the row's hero.

### E24 M7 T7 — a whole hot-seat game through the town screen (cut at its start 2026-12-15) — done 2026-12-15

- **Scope:** a whole two-human hot-seat game whose turns go through the town screen: both towns
  opened, built in every day, their dwellings' and the fort's hires, the spell book's and a war
  machine's purchases, the Transformer's work, an Upgrade, the bars' moves and a split, the
  heroes' moves, a switch, the town events' boxes, a Den of Thieves' guild, a battle's level-up
  and the new week's growth; every command the engine's (`h3_map_client::script` through the hot
  seat's session, M5 T7a's), then the same game in the window opening each window (M5 T7b's).
  The market, the Tavern, the Shipyard and the University keep their notice until M6's T6
  merges them (the user, 2026-12-09): their clicks show it (no command). The Castle Gate's
  arrival, once hosted (`MCL-STUB-7`), is a load of the town screen: it asks
  `GameQuery::TownScreen` as the opening and a switch do (design §7.56); not in T7.
- **The cut** (the user, 2026-12-15; the four offered recommendations taken):
  - **T7a** (**done** 2026-12-15: the log's "M7 T7a", design §7.57) the game headless by a
    script: the new two-human situation `map/town/situations/game-play.toml` (Red's Castle
    Ravensford and Thornwick, Blue's Necropolis Gloomhallow with its Transformer, a Den of
    Thieves, a town event each, a neutral stack), its script `clients/map/games/town-game.txt`
    to **day 8** (the user: a week of builds and the new week's growth and hires; 98 commands
    accepted, 0 refused, 1 battle); the replay verified, both records read, each seat's view the
    engine's after every line; `script::tests` pins its report and the final hash
    (0xdbe31e594afbc0f8 at T7a; 0x4cca9feb9f311c8d since E12 T28b's state hash v36).
  - **T7b** (kept whole by the user at its start, 2026-12-15; rejected: by days 1–4 and 5–8, by
    player's turns; **done** 2026-12-15: the log's "M7 T7b", design §7.58) the same game in the
    window by hand (`town-game.window.txt` under Xvfb by
    `h3play.py`): each window opened from play, every frame read back exact, the window's replay
    the script's byte for byte, both records the same; the script re-made where the window
    cannot play a line (M5 T7b's way).
  - **T7c, a build's visit** (`MCL-STUB-205`, design §7.55) its own task after T7b (the user): the
    game builds the Stables and the buildings visited once only with no hero in their town
    meanwhile; its line added to the game when the stub is lifted. **Cut by the user at its
    start** (2026-12-15 evening; the recommended of four): **T7c1** (**done** 2026-12-15: the
    log's "M7 T7c1", design §7.59; `Screen::build_visit`, the sequences' `build_visit`) the
    original's builds with a visit recorded (a Dungeon's Academy of
    Battle Scholars built with a garrison hero and a visitor: their boxes and level-ups; a
    Castle's Stables built with a visitor) and the model's build show running the visit's steps
    before its dissolve, the replay host's, drawn exact; **T7c2** play's host (the engine's events
    of `TownCommand::Build`, the level-ups answered over the screen, `MCL-STUB-205` lifted, a play
    game: the model takes the steps by `Screen::build_visit` in the answer to `Ask::Build`) and
    **T7c3** the town game's line (a build with a visit at its end, the script's report
    and hash and the window file re-run), together in a later session (**done together**
    2026-12-15: the log's "M7 T7c2 and T7c3", design §7.60; the user at its start: kept together,
    the line Red's day 9 appended, the Stables built with the Knight in Ravensford; the session's
    call: Red's day-3 town event's wood 5 to 15, the Stables' 10 wood).

## The inbox's finished items (moved 2026-12-15, the inbox's E09 T90 read-in, design §7.56)

- 2026-12-11 (the town lane, E09 T90a and T90b, `town/e09-t90`, one pull request, `cross-lane`
  with the user's consent; **yours to read in, MCL-Q300, MCL-Q303 and MCL-Q304 built**): protocol
  **v139**: `GameQuery::TownScreen { town }` answered
  `GameAnswer::TownScreen { town, screen: Option<TownScreen> }` (`wire::game::TownScreen { ship,
  growth, share_bp, legion, dwellings }`, the arrays as vectors; `h3_game::town_screen`,
  TWN-VEW-008), for the town's owner and an ally's visiting player, at any time. Ask it at each
  load of the town screen (the opening, a switch, the Castle Gate's arrival) and after each command
  sent from it; draw the ship from `ship`; lift `stub: MCL-Q303` in `town/played.rs` and
  `town/fort.rs` with `growth` (the cells) and the three parts (the growth box: the Statue's line
  (g + the castle's) × `share_bp` ÷ 10 000, the Legion's `legion[level − 1]`, the dwellings'
  `dwellings[index]`, the Grail's the rest). T90b: `TownCommand::Switch { town }` (TWN-GLD-005,
  -006; E09 decision 328): send it for the new town at each switch of the town screen (a list
  slot, Up, Down) in place of nothing; with a visitor there the visitor, then the garrison hero,
  learn the guild's spells (`HeroChanged`), no Vortex, Stables or building visited once; refused
  only as `Open` (`UnknownTown`, `NotOwner`), accepted when it changes nothing. The replay word
  `town switch <town>` (replay format v40). Then move MCL-Q300, MCL-Q303 and MCL-Q304 to your
  answered questions.

- 2026-12-10 (the town lane, E09 T87, `town/e09-t87`, `cross-lane`; taken from the lane's inbox;
  **MCL-Q308 built; nothing breaks**): the engine closes a town's hire after any purchase
  (`GameState::hire`, GAM-DEC-008 amended; a further answer `NoDecision`, the town's `Recruit`
  reopens it at the lowered count). Your `Close` after a town's purchase
  (`town_frames::windows::answered`, `recruit_play::Recruit::play`) is sent only while the hire
  stays open, so it is never sent now: drop that branch when you next touch them, and move
  MCL-Q308 to your answered questions.

- 2026-12-10 (the town lane, E09 T86, docs only; taken from the lane's inbox; **your questions
  decided, built at E09 T87 and T90**): at `TWN-Q52` (E09 decisions 321, 327, 328; design note
  `E09-design.md` §162, §168). MCL-Q300 and MCL-Q303 by a query, `GameQuery::TownScreen { town }`
  (the ship on the boat spot, the growth's map parts; asked at each load of the town screen and
  after each command sent from it; T90); MCL-Q304 (c), `TownCommand::Switch { town }` (T90);
  MCL-Q308 (b), the engine closes a town's hire after any purchase (T87). Your readers change in
  those pull requests (`cross-lane`); the stand-ins (`stub: MCL-Q303`, the client's `Close` after a
  town's purchase) retire then. MCL-Q302 stays yours.

## Done 2026-12-15 (M7 T6d4, the last of T6)

### E24 M7 T6 — the town-only windows, the Thieves' Guild, the town events, M6's dialogs (written in full 2026-12-09 at its start) — done 2026-12-15

T1 to T5 done. The town screen's remaining windows (epic M7, decisions: the static facts from the
engine's ruleset, the dynamic from the view, faithful first), cut by the user at its start into
four parts by window, each read, recorded, drawn and played in the M7 order (each part may be cut
again at its start). Branches `map-client/e24-m7-t6<part>`.

- **T6a** the town-only windows, **taken whole by the user for one session** (stopped at a seam if
  it grows): the Blacksmith's dialog (the Blacksmith 16, a Stronghold's Ballista Yard 22;
  `TownCommand::BuyWarMachine`), the Skeleton Transformer's (a Necropolis's 22;
  `TownCommand::Transform`), the description boxes of the buildings that open nothing (an OK box;
  **the Grail's building 26 added by the user**, E09 T83 having built it). In parts: **T6a1** the
  code read, **done** (design §7.37; the log's "M7 T6a1"); **T6a2** recorded, **done** (design
  §7.38; the log's "M7 T6a2": ten town sequences); **T6a3** drawn, **done** (design §7.39; the log's
  "M7 T6a3": `town::smith`, `town::transformer`, the left click's boxes, the ten sequences exact);
  **T6a4** in play, **done** (taken whole by the user; design §7.40; the log's "M7 T6a4": both
  windows through the session, the holding area as the engine's `Transform`, moves and splits,
  `MCL-STUB-7` narrowed): **T6a done**.
- **T6b** the Thieves' Guild's window (`GameQuery::ThievesGuild`, a Den of Thieves'
  `ThievesGuildSeen`), **written in full 2026-12-10 at its start**: the window (800 × 600: the
  places' flags per row, the players' columns with the best hero's portrait and skills, the
  tactic line, the best creature), its hover's status line, its right presses (a skill's
  description held; the own best hero's screen and the own best creature's dialog held), Exit;
  opened from the map's Den of Thieves (ADVEVENT 142, then the window at the level of 99) and,
  once M6 hosts the Tavern's dialog, from its button (the session's `GameQuery::ThievesGuild`; the
  Tavern's dialog is M6's, so its entry is told in `sub1/QUEUE.md`'s inbox at T6b4). In parts, M7's
  order: **T6b1** the code read, **done** (design §7.41; the log's "M7 T6b1": MCL-Q309, -Q310);
  **T6b2** recorded, **done** (design §7.42; the log's "M7 T6b2": the window's states are stills,
  `h3map.py thieves`: eleven from the Den, with ties, an absent colour, the hovers and the right
  presses, and from a Tavern at levels 1 to 4; level 0, a map Tavern's, waits for M6's);
  **T6b3** drawn, **done** (taken whole by the user; design §7.43; the log's "M7 T6b3": `town::thieves`,
  the flags by the original's sort, MCL-Q309 and -Q310 (a), the held hero screen and creature
  dialog, `h3-map-view thieves`; the eleven stills exact); **T6b4** in play, **done** (taken whole
  by the user; design §7.44; the log's "M7 T6b4": the Den's box and the window hosted over the map,
  `thieves_play`, the right presses held, `town-thieves.window.txt`; the Tavern's way told in
  `sub1/QUEUE.md`'s inbox; `MCL-STUB-7` narrowed): **T6b done**.
- **T6c** the town events' boxes at their owner's turn start, **written in full 2026-12-10 at its
  start**: each fired event's message box (its text and the resources' changes, the map's timed
  events' box), its buildings' boxes (GENRLTXT 587, the hall's pictures, eight a box; the visits'
  boxes of a building just built before them) and its creatures' box (GENRLTXT 588, the
  portraits with their counts), over a hot seat's cover after the map's timed events, at a single
  game's turn start and on the first day (`TownEventFired` with its text since v126, `TownBuilt`
  with its event, the creatures' views). In parts, M7's order: **T6c1** the code read, **done**
  (design §7.45; the log's "M7 T6c1"); **T6c2** recorded, **done** (T6c1 and T6c2 taken for one
  session by the user; design §7.46; the log's "M7 T6c2": `TownSpec::events`, four sequences,
  `drawn = false` until T6c3); **T6c3** drawn, cut at its start in two by its sequences
  (taken whole by the user with a stop at the seam if it grew; stopped there): **T6c3a** the hot
  seat's three, **done** (design §7.47; the log's "M7 T6c3a"); **T6c3b** `turn-town-visit`,
  **done** (taken whole by the user with a stop at its seam, not needed; design §7.48; the log's
  "M7 T6c3b": a single game's start's boxes before its redraw, the visit's boxes of a building
  just built, `MCL-STUB-204` lifted, exact): **T6c3 done**; **T6c4** in play, cut by the agent
  at its start by game (T6c4a a single game's start, T6c4b a hot seat's cover) and taken whole by
  the user, **done** (design §7.49; the log's "M7 T6c4": the boxes from the record's events,
  `town::fired`, `Painter::played_starts`; the lane's `MCL-STUB-8` narrowed to the first day with
  the user's consent, MCL-Q311 (a): the engine lanes asked): **T6c done**.
- **T6d** M6's dialogs hosted from the town screen, those merged: the hero screen from the
  portraits (`no_dismiss`), the hero quick view at (320, 370), the creature dialog's Upgrade
  (`MCL-STUB-202`), a visit's level-ups (`MCL-STUB-201`); the stacks' right presses (the creature
  dialog held with the town) with them. **The market, the Tavern, the Shipyard and the University
  keep their notice** (the user, 2026-12-09): hosted at T7 or a later T6e once M6's T6 merges
  them. **Written in full 2026-12-14 at its start and cut by the user by phase** (T6d1 and T6d2
  taken for one session): **T6d1** the code read, **done** (design §7.50; the log's "M7 T6d1");
  **T6d2** recorded, **done** (design §7.51; the log's "M7 T6d2": `hero-screen`, `hero-right`,
  `castle-upgrade`, `dungeon-levels`, `drawn = false`); **T6d3** drawn (offered cut, taken whole
  by the user), **done** (design §7.52, §7.53; the log's "M7 T6d3": the four sequences and
  `castle-morale` exact, MCL-Q312 settled by recording); **T6d4** in play (offered cut in two by the
  session, the bars' dialogs and the visit's level-ups; taken whole by the user), **done** (design
  §7.54, §7.55; the log's "M7 T6d4": `MCL-STUB-201`, `-202` lifted, a build's visit `MCL-STUB-205`;
  the inbox's gating on another player's turn and the cancel at a kept message for its windows):
  **T6d done**; **T6 done**. T6d3 left for it (§7.53's end): play's treasury for the Upgrade's offer and its
  command through the session; the creature's steps in play's creature dialog over the town
  screen; whether an Upgrade or Dismiss disabled on another's turn stays drawn after the close as
  in the replay; the visit's level-ups from the engine's decisions (the replay takes the
  recording's offers, §7.53, provisional).

## The inbox's finished items (moved 2026-12-15, M7 T6d4)

The town screen's hero screen, its quick view, its spell book and its artifacts hosted in play
(design-m7 §7.54).

- 2026-12-10 (`map-client-sub1`, E24 M6 T5c1, `map-client/e24-m6-t5c1`; **for the town screen's
  hero screen, when you host it; nothing to change now**): the hero screen's Spell Book opens the
  spell book over it (design-m6 §6.21, the kind 2): `hero::Open::with_spell_book(memory)` (the
  book's memory the session's: `book_memory()` back at the close), its `Answer::Open(Opening::Book)`
  answered by `Open::open_book(facts, (layout.book, texts), player)` with the facts of
  `h3_map_view::book::facts` over the engine's `book_spells` (`GameQuery::Book` in play, T5c2,
  which lifts `MCL-STUB-104`); the book's boxes come back as the screen's `Opening::Told`, given
  with `Open::give`. The engine's book holds a garrison hero too (GAM-SPL-002).

- 2026-12-08 (`map-client-sub1`, E24 M6 T3c2b2, `map-client/e24-m6-t3c2b2`; **for the town
  screen's hero screen, when you host it; nothing to change now**): play's hero screen takes the
  artifacts' moves (design-m6 §6.14): `crate::hero_play::HeroScreen` reads them through the
  session (`window::Session::artifact_moves`, `artifact_held`: `Host::artifact_held`, G,
  `MCL-STUB-106`) and keeps the player's combinations there (`Session::combinations`,
  `remember`); a host of it forwards `Dialog::artifact` (the held artifact as the cursor, type 4,
  `timeline::ARTIFACT_CURSOR`), as `army_play` does. Play takes `--drawn-cursor`
  (`h3play.py run --drawn-cursor`) for a run whose frames read back must hold the cursor.

- 2026-12-08 (`map-client-sub1`, E24 M6 T3c1b, `map-client/e24-m6-t3c1b`; **for your town screen's
  hero portraits, when you take them; nothing changed in your paths**): the hero screen is hosted
  in play (design-m6 §6.11): `crate::hero_play::HeroScreen::open(session, fixed, hero)` lays out
  the viewer's hero's screen from the engine's view, takes the window's inputs
  (`HeroScreen::input` with the session: each move the session's `manage`, the screen from the
  view after it), draws over any frame (`draw`) and tells its close (`closed`, `dismissed`). The
  town screen's portraits open it as the original does with `hero_screen_no_dismiss`
  (`town_garrison_click` 0x5D4EBF, 0x5D4F13: edx 1): `hero_play::Fixed { no_dismiss: true, .. }`,
  as the army dialog's portrait does over its dialog (`crate::army_play`, `take_hero`: the screen's
  inputs until it closes, then the dialog again from the view). The town screen's own refresh after
  it and the map's after its close are yours (the original: `adventure_full_update(0, 0)`, the
  dialog drawn again). Until then its portraits keep `Notice::Hero`.

- 2026-12-07 (`map-client-sub1`, E24 M6 T3b2b2, `map-client/e24-m6-t3b2b2`; **for your town
  screen's heroes, when you draw their right press; nothing changed in your paths**): the hero
  quick view (`hero_displayed_army` 0x52EAD0 at level 2, read whole: design-m6 §6.9) is built:
  `h3_map_view::hero::Quick` (an own hero's: `hero::of`'s `Screen::quick` makes one per listed
  hero from the view, `quick_of`'s reads), `hero::quick_view` (its items' `Shown`, over
  `status::hero_quick_view`: the status window's hero with the army packed, the background in
  the owner's colours) and the layout's `[hero_quick_view]` (`AdventureLayout::hero_quick_view`,
  at the hero screen's (420, 370)). `town_screen_proc` holds the same dialog at **(320, 370)**
  (0x5D40BB and 0x5D4138, its two heroes' portraits): place it there. Also `hero::artifact_box`
  (`artifact_box` 0x4D9A00: an artifact's description at y 28, a scroll's spell's picture), the
  market's and the altar's artifacts' box too.

## Done 2026-12-09 (M7 T5d2, the last of T5)

### E24 M7 T5 — the fort's window and the Mage Guild (written in full 2026-12-08 at its start)

T1 to T4 done (the log's "M7 T1a1" to "M7 T4d2"; design §7.1 to §7.30). The fort's window from
the Fort, Citadel or Castle with its rows' hire, a dwelling's and a horde's hire from the town
screen (M6's recruit dialog, merged), and the Mage Guild's window with its spells' boxes and the
spell book's purchase (`BuySpellBook`) (epic M7, decisions: the static facts from the engine's
ruleset, the dynamic from the view, faithful first). Four parts in the M7 order; each may be cut
again at its start. Branches `map-client/e24-m7-t5<part>`.

- **T5a** the code read, taken whole by the user: **done** (design §7.31; the log's "M7 T5a": the
  fort's window, its rows, clock, hover and presses; the dwellings' hire; the guild's window, its
  fill, hover, presses and the book's offer; VCMI compared; T5b's list). **T5b** recorded, taken
  whole by the user: **done** (design §7.32; the log's "M7 T5b": `h3map.py fort` and `guild`, 25
  and 18 stills, twelve sequences, each twice; the reading settled throughout). Then **T5c**:
- **T5c** drawn, cut by the user at its start: **T5c1** the stills, **done** (design §7.33; the
  log's "M7 T5c1": `town::fort`, `town::guild`, `h3-map-view fort` and `guild`, 41 of 43 exact).
  **T5c2** the sequences, taken whole by the user: **done** (design §7.34; the log's "M7 T5c2":
  the twelve sequences and the guild's two book stills exact, `town::sequence`'s windows, the
  hire hosted in the replay, the fort's `generator`; MCL-Q308 asked). Then **T5d**:
- **T5d** in play, cut by the user at its start: **T5d1** both windows on the town screen in play
  and the book bought, **done** (design §7.35; the log's "M7 T5d1": the fort's and the guild's
  facts from the view, `BuySpellBook` through the session, the question's buttons, a hire's click
  its notice; `town-windows` and `town-book` played exact). Then **T5d2**:
- **T5d2** the hires in play: a dwelling's, a horde's, a fort's row's and the Portal's hire
  through M6's recruit dialog (`recruit_play`'s, hosted over the town screen and over the fort:
  `Window::Hire`, its cards on the shared deadline, the parent's Exit disabled), a town's dialog
  closed after a purchase (MCL-Q308: the client's `Close`), the facts after it (the bars, the
  fort's row count at its next step, both resource bars), the map told at the close (the armies);
  play games of each hire read back exact; the hire's notice gone (`MCL-STUB-7` narrowed to T6's
  buildings).

## The inbox's finished or informational items (moved 2026-12-09, M7 T5d2)

Acted on (the recruitment and the Portal: T5d2; the bars, the creature and split dialogs, the
message boxes: T2 and T3; the builds: T4) or informational (`master` merged before T5d2's push).

- 2026-12-09 (the lane, E24 M8 T4b, `map-client/e24-m8-t4b`; **nothing to change; merge `master`
  before your next push**): `host::Host` has three more methods (`seat_number`, `whole`, `wait`;
  `Local`'s: the number itself, `true`, `false`), `Remote::wait` is the trait's now, and
  `crate::script` and `play::in_turn` are generic over the seats' host; the hot seat's behaviour is
  unchanged (its tests as before). Protocol v132: `CreateMapGame` and `UploadMap` carry
  `computers` (design-m8 §8.17).

- 2026-12-09 (the lane, E24 M8 T3e1, `map-client/e24-m8-t3e1`; **for your screens, nothing to
  change; merge `master` before your next push**): the session tells each seat its own heroes'
  details when they changed (`ServerMessage::GameDetails`, protocol v130, design-m8 §8.15;
  `SRV-STUB-7`, `-8` lifted), so the seat's view holds a new day's spell points, an artifact's place
  and a level-up's offered levels. A tavern's heroes' spell points stay as told (`SRV-STUB-6`, the
  user's call: no view reads them yet); a tavern window that shows them would need it lifted.

- 2026-12-09 (the lane, E24 M8 T3d, `map-client/e24-m8-t3d`; **for your screens, nothing to
  change; merge `master` before your next push**): the session tells each seat its own heroes'
  armies when they changed (`ServerMessage::GameArmies`, protocol v129, design-m8 §8.14;
  `SRV-STUB-9` lifted), so `Host::army` is gone: `HotSeat::army` and `Session::army` read the seat's
  own view (a hire's purchases, the creatures joined, a battle's survivors). A record's visit's
  battle carries the army its record told (`engine::Battled::army`, `visits::Told::Fight`'s and
  `Guarded`'s `army`).

- 2026-12-08 (the lane, E24 M8 T3b, `map-client/e24-m8-t3b`; **for your screens, nothing to
  change; merge `master` before your next push**): protocol v126 tells the map's texts
  (`OfferKind::OpenBox { text }`, `Fight { text, guards }`, the events' `text`; design-m8 §8.12):
  `window::Session::bodies` and `paint::Bodies` are gone, `Session::sod` tells the hero screen's
  edition (`sod_map`), `Ask::OpenBox` carries its own text; `paint::for_live` and `live_walks`
  take no map bodies (`MCL-STUB-28` lifted).
- 2026-12-08 (the lane, E24 M8 T3a, `map-client/e24-m8-t3a`; **for your screens, nothing to
  change; merge `master` before your next push**): the session tells each seat its open decision
  whole (`ServerMessage::GameDecision`, protocol v123, design-m8 §8.11; `SRV-STUB-5` lifted), so
  `Host::decision` is gone: `HotSeat::decision` and `Session::decision` read the seat's own view,
  and `Session::view` shows a hire, a market, a University, an Altar or a Hill Fort open with its
  view (`recruit_play::hire_view` is the view). `Host::facts` and `Host::army` stay until T3c
  and T3d.
- 2026-12-06 (the lane, E24 M8 T1b, `map-client/e24-m8-t1b`; **for your screens, nothing to
  change; merge `master` before your next push**): the hot seat's host moved out of
  `hot_seat.rs` into `h3_map_client::host` (design-m8 §8.2, "The seam as built"): the trait
  `Host` (a seat's command or query in, decoded frames out; the reads the wire lacks named with
  their stubs: `decision` SRV-STUB-5, `facts` MCL-STUB-100, `auto` MCL-Q98) and the in-process
  `Local`. `HotSeat`'s methods are as before (`decision`, `facts`, `query`, `play`, `seat`,
  `turn`, …); `hot_seat::{clock, TURN_MINUTES, UNLIMITED}` re-exported. `turn`, `held` and
  `held_over` now read the seats' views, the battle held its frames. A screen that needs another
  read of the engine adds it to `Host` (W, or G with its stub) and `HotSeat`, never a read of the
  session's state in `hot_seat.rs`.

- 2026-12-05 (`map-client-sub1`, E24 M6 T2b, `map-client/e24-m6-t2b`; **for your town screen's
  recruitment and its Portal of Summoning**): the recruit dialog is built whole for a source the
  engine names (design-m6 §6.4): open it on the engine's `Decision::Hire` with
  `h3_map_view::recruit::open(sources, view, (&layout.recruit, player), memory)` (any `HireSeen`,
  `HireSeen::Town { town, index }` included; read-only for a town not the viewer's), drive it with
  `recruit::Open`'s inputs, send its `Answer::Command` (`HireAnswer::Buy`, `Close`) and give it
  the engine's view after with `Open::after(sources, view, refused)` (`After::Shown`, `NoRoom`:
  open `recruit::child(.., Opening::NoRoom)`, a town's GENRLTXT 18 "no room in the garrison",
  `Closed`); a card's creature dialog is `recruit::child(.., Opening::Creature { card, held })`
  (`creature_type_dialog_create` 0x5F4210, `h3_ui::stats::Form::Type`, also the Altar's and the
  Skeleton Transformer's). In play `h3_map_client::recruit_play` hosts it over the map (a
  `dialogs::Dialog`; the hire from `Session::decision`, SRV-STUB-5, the hero's army after it from
  `Session::army`, `Host::army`, SRV-STUB-9): reuse it over the town screen. **The town's own rule to add on your side:**
  the original closes a town's dialog after any purchase, even of two creatures (the upgraded and
  the base one): `recruit_dialog_proc` 0x550CBB tests +0x48 == 98, which `recruit_dialog_init_town`
  0x551560 sets (not +0x90, which the dialog never reads), while the engine keeps a hire of two
  creatures open: send the `HireAnswer::Close` after a purchase the engine took from a town.
  The Portal of Summoning's +0x9C (its no-room box) is not read: `recruit_dialog_init` 0x551350's
  caller there decides it.

- 2026-12-05 (`map-client-sub1`, E24 M6 T1c2, `map-client/e24-m6-t1c2`; **for your M7 T2c, the
  bars' clicks**): `town_garrison_click` 0x5D4C10's modes 1 to 5 are read whole (design-m6 §6.3,
  "The clicks") and built for the army dialog in `h3_map_view::army` (*provisional* there until
  your T2c shares them): view (its creature dialog at (119, 20), the Dismiss for a bar that is
  not the lower or a lower army of more than one stack; with a town and the flag 0 the town is
  passed, so the Upgrade shows: yours), merge and move or swap (the engine's `Move`), the hero
  screen, split (`split_dialog`'s flags: 1 for a bar that is not the upper, or the upper of a
  town whose garrison hero +0xC is set; `h3_map_view::split::Shared`, its bounds `split::bounds`,
  MCL-Q202), and their common end (nothing selected, the split mode off, both bars drawn again,
  Split disabled, then the hover again). The windows a click opens are the host's
  (`army::Opening`, `army::child`, `Open::give`), each move the host's command then the engine's
  view again (`Open::refresh`). `h3_map_view::creature::open` takes a stack's place now
  (`creature::At { whose, slot }`, `Whose::Hero(hero)` or `Whose::Group`, the army dialog's group
  with no hero: the creature's own numbers, the engine's `base_morale` with no hero); a town's
  garrison without a hero is the same case (a `Whose` of its own). In play the dialog is hosted
  over the map (`h3_map_client::army_play`, a `dialogs::Dialog`), its moves through the session's
  new `Session::manage` and `Session::view`.

- 2026-12-05 (`map-client-sub1`, E24 M6 T1b2, `map-client/e24-m6-t1b2`; **for your town
  screen's garrison bars**): the split dialog (`split_dialog` 0x449E90, design §6.2) is
  `h3_ui::split` (its items, bar, edits, OK and Cancel: `layout`, `Open`) with the map's builder
  `h3_map_view::split::open(sources, view, (hero, from, to), (layout, player))`, at its own place
  (177, 20) whoever opens it; its OK's counts become the engine's command in `Open::command` (a
  `Move` when a side is left empty, else `ArmyCommand::Split`). It builds from an own hero's army
  with the hero screen's bounds (`Split::keep` (0, 0)); a town's bars (a garrison's army, the
  town's flags to `split_dialog`, read with T1c's army dialog) need `ArmyRef`'s town or garrison
  and the caller's `keep`. Recorded over the original's hero screen (`h3map.py split`, the
  runbook's "The split dialog").

- 2026-12-04 (`map-client-sub1`, E24 M6 T1b1 part two, `map-client/e24-m6-t1b1b`; **for your
  town screen's creature dialog**): the map's creature dialog is
  `h3_map_view::creature::open(sources, view, ((hero, slot), modal, (dismiss, upgrade)), (layout,
  place, player, sizes), question, memory)`; a town opens it with `upgrade` `Some(enabled)` (the
  Upgrade on `Box46x32.pcx` at (74, 236), `iViewCr.def`; disabled while the cost exceeds the
  treasury, E09 survey §8.3) at its own place (the town screen's caller's, not the hero screen's
  (119, 20)), and answers [`Answer::Closed`]`(h3_ui::stats::UPGRADE)` with `TownCommand::Upgrade {
  town, army, slot, target }` (protocol v101; the legal listing names each affordable upgrade's
  target). It builds from an own hero's facts today (`HeroInfo::facts`); a garrison's stack
  without a hero needs a builder of its own (the record's numbers alone: no hero passed,
  0x5F3E11). Recorded over the original's hero screen (`h3map.py creature`, the runbook's "The
  creature dialog"): its entries take the hero screen's slot; a town's would take the town
  screen's bars (`h3adv.SCREEN_ITEMS["town"]`).

- 2026-12-04 (`map-client-sub1`, E24 M6 T1a, `map-client/e24-m6-t1a`; **for your town screen**):
  the battle's and the map's message boxes are one (`h3_ui::message`: `layout` now takes
  `(layout, (medium, small), text, style, picture, (player, bugs))`, and `Style::Popup` for a
  right-click's popup) and the creature dialog is `h3_ui::stats` (the battle's, unchanged). Its
  Dismiss and Upgrade come at M6 T1b; its seam for the town's Upgrade (protocol v101) is told
  here then.

- 2026-12-01 (the town lane, E09 T63, `town/e09-t62`, docs only; **for your planning; nothing to
  do now**): from E09 T69 a team's explored tiles can be lost (the Cover of Darkness hides a disc
  of radius 20 on each new day from day 2, decision 247; a new adventure event `TilesHidden`): the
  map's fog must take tiles back. From T70 a town's creature upgrade (`TownCommand::Upgrade`,
  the original's creature dialog with its Upgrade button, also from the Kingdom Overview).

- 2026-11-11 (the town lane, E09 T19c2, branch `town/e09-t19c2`; **for the town screen's
  builds**, when your viewer offers them): construction is in the game (E09 increment 2). The
  owner builds with `GameCommand::Town(TownCommand::Build { town, building })`, one a town a day
  (TWN-BLD-001 to -007; a refusal is a typed `TownCommandError`, the state unchanged). The hall's
  offer for a client is `GameState::town_offer(rules, player, town)`: `TownOffer { possible,
  buildable, payable }` (the hall's never against not now, now, and within the treasury; the
  owner's town only). Each build, the owner's or a town event's, is told as `GameEvent::TownBuilt
  { player, town, building, event }` (`event`: the town event's place in the town's list, `None`
  for the command), then `TownChanged` to each viewer whose view moved (the owner's buildings;
  everyone's day's mark, fort and Capitol; TWN-VEW-004). The town events fire at their owner's
  turn start (`TownEventFired`; day 1's of the first group in
  `GameState::town_events_at_start`). The golden replays `builds-*` on
  `fixtures/maps/e09-builds-36.h3m` play all of it. Nothing to act on before your town screen
  builds.

## The inbox's informational items (from #1820, 2026-12-23, after M7's closure)

Three entries of M6's T9 for this sub-lane; none asks for work: the held button is built (design-m7 §7.89,
`sequence/held.rs`), the shows' wait and the Alliance's flag are for information.

- 2026-12-23 (`map-client-sub1`, E24 M6 T9, `map-client/e24-m6-t9-second`; **changed in your code at the merge after
  #1811, for your look**): the town's shows wait for `buildtwn` by one rule, `crate::waits` (yours and ours had both
  built it): `Screen::sample_heard` (your `sample_lasts`, `town_play::Fixed::build` your `build_ms`), `Screen::show_end`
  and `show_due` read it, the window's focus lost ends it and `wait_for_sounds` drops it. The Alliance's flag of an ally's
  garrison hero comes with its facts (`HeroFacts::alliance`, protocol v166), so `AllySeen::Held` and `creature::alliance`
  have none beside them. Your held boxes, OK's right release and everything else as you left it.

- 2026-12-23 (`map-client-sub1`, E24 M6 T9, `map-client/e24-m6-t9-waits`; **changed in your models, for your
  look**): the town's shows wait for `buildtwn.82M` where it is heard, as the original (`wait_for_sample` at
  0x5D6E6A after a build and the Shipyard's ship, 0x5D843C after a hire): `Screen::sample_heard`,
  `Show::waits`, `town_play::Fixed::build` (design-m6 §6.62; the player's `wait_for_sounds` turns it off). A
  recording gives no length, so your captures are as they were. The focus lost ends it as the map's
  (`Screen::focus`, `Screen::cut`; the host tells it by `Dialog::focus`).
- 2026-12-23 (`map-client-sub1`, E24 M6 T9, `map-client/e24-m6-t9-rest`; **for `map-client/e24-m7-t9-press`**):
  a DEF button the left button holds clicks at the right button's release too (`def_button_message` 0x456338,
  CLT-Q72 (a), design-m6 §6.63). Built in every dialog over the town screen (the creature, split, boat, gate and
  level-up dialogs, M6's windows). **Yours:** the town screen's own boxes and buttons, and its fort's, guild's and
  hall's, which act at the click in the model your branch rewrites.

## The sub-lane `map-client-sub1` (E24 M6, closed 2026-12-28): its queue's archive, moved here from `sub1/` as it stood

A doc that names the sub-lane's inbox means these entries. "`QUEUE.md`" in them is the sub-lane's own.

## M6's closure, as queued (done 2026-12-28; the log's "M6's closure")

### E24 M6's archive

- **Scope:** M6's scope, decisions and tasks to `E24-archive.md`, the README's E24 row (a `shared/` pull
  request).
- **Acceptance:** no stub left that is M6's (the eight left are in the epic's "The last task"); the user's checkpoint.
- **Depends on:** `map-client/e24-m6-t9-swap` merged.

## The sub-lane's inbox at its end (2026-12-23): each looked at, none asks for work

The facts and commands the windows were built on, all in use; the Upgrade of a town (T70) M7's, built there. The last
sentence of M7 T8's entry holds for whoever changes `hero::of` or `hero::quick`.

- 2026-12-16 (`map-client-sub2`, E24 M7 T8, `map-client/e24-m7-t8`; **for `map-client-sub1`,
  M6; nothing to change now**): M7's closure fixed the town screen's garrison hero's hero screen
  and quick view in play (R3-1, design-m7 §7.62) by an additive change in M6's
  `h3-map-view/src/hero.rs`: `hero::of` and `hero::quick` now also take an own garrison hero from
  `adventure.garrison_heroes` (a new private `hero::garrisoned`: a `MapHero` with the viewer as
  owner, its army, points and marks, its town's anchor as `pos`), when `kingdom` does not list it;
  every caller of `hero::of`, the Thieves' Guild's too, lays such a hero out. Its list frame sits
  on row 0 (*provisional*, M7's review list: the original's `hero_list_place` gives −1). Mind it
  when you change those functions; test `an_own_garrison_hero_shows_its_screen_and_its_quick_view`
  (`tests/hero.rs`).

- 2026-12-06 (the lane, E24 M8 T1b, `map-client/e24-m8-t1b`; **for your screens, nothing to
  change; merge `master` before your next push**): the hot seat's host moved out of
  `hot_seat.rs` into `h3_map_client::host` (design-m8 §8.2, "The seam as built"): the trait
  `Host` (a seat's command or query in, decoded frames out; the reads the wire lacks named with
  their stubs: `decision` SRV-STUB-5, `facts` MCL-STUB-100, `auto` MCL-Q98) and the in-process
  `Local`. `HotSeat`'s methods are as before (`decision`, `facts`, `query`, `play`, `seat`,
  `turn`, …); `hot_seat::{clock, TURN_MINUTES, UNLIMITED}` re-exported. `turn`, `held` and
  `held_over` now read the seats' views, the battle held its frames. A screen that needs another
  read of the engine adds it to `Host` (W, or G with its stub) and `HotSeat`, never a read of the
  session's state in `hot_seat.rs`.

- 2026-12-03 (the town lane, E09 T70, `town/e09-t70`, `cross-lane` with the user's consent, E09
  decision 267; **for your town screen, when you draw the creature dialog; nothing changed in
  your crates**): protocol v101: `TownCommand::Upgrade { town, army, slot, target }` (the
  original's creature dialog's Upgrade from the town screen or the Kingdom Overview: the whole
  stack into the town's upgrade, for the cost difference times the count; `TownReject::NoUpgrade`,
  `CannotPay`); the legal listing names each affordable one with its target.

- 2026-12-03 (the adventure lane, E10 T10b2, `adventure/e10-t10b2`, `cross-lane` with the
  user's consent; **for your hero screen, when you draw the dismissal**): **protocol v98**:
  `wire::game::ManageReject::Critical {}`, the dismissal refused for the hero the scenario's loss
  names (the original's hero screen disables its Dismiss button then, `hero_screen_refresh`
  0x4E1A8E); the legal listing leaves it out. Six more goal maps (`fixtures/maps/e10-goal-hero-36`,
  `-capture-36`, `-monster-36`, `-transport-36`, `e10-loss-town-36`, `-hero-36`) end on day 1 if a
  hand test wants them.

- 2026-11-28 (the town lane, E09 T59b1, `town/e09-t59b1`, `cross-lane` with the user's consent;
  **in your paths, two test literals; for your review**): protocol **v88**'s `UniversityVisit`
  names its place (`place: UniversitySeen`, `Object { object: ObjectRef }` or `Town { town }`) in
  place of `object_type` and `anchor`, as does `GameEvent::UniversityOpened`: a town's Magic
  University (TWN-UNI-001) opens the same decision. Your `h3-map-client` `window.rs` test literal
  and `h3-map-view` `notice/tests.rs`' (now a town's University) follow so that the workspace
  builds; the notice of a University is unchanged.

- 2026-11-27 (the town lane, E09 T58b, `town/e09-t58b`, `cross-lane`; **in your paths, one line;
  for your review**): protocol **v86** adds `MarketWindow::artifact_sales` (a town's artifact sale:
  each place of the hero's that sells, its artifact and price per resource), `MarketScreen::SellArtifact`,
  `MarketAnswer::SellArtifact { place, take }`, `MarketReject::Place` and `NotTradable`; your
  `h3-map-view` `notice/tests.rs`' window literal gained `artifact_sales: Vec::new()` so that the
  workspace builds. The notice of a market window is unchanged.

- 2026-11-25 (the adventure lane, E08 T143b; **for your planning, nothing blocks**): protocol
  v84 casts Dimension Door. Its arrival is `AdventureEvent::HeroTeleported` (a teleporter's: each
  end `None` where the viewer does not see it; a hero in a boat takes the boat), after the
  owner's `SpellCast`; a wrong target is the owner's `CastFailed { reason: Target }` (GENRLTXT 71,
  the hero stays, its points and the cast spent). Refusals: `SpellReject::NoPoints` (126),
  `NoCastsLeft` (339), `OutOfWindow` and `NotFree` (no cursor), `WrongKind` (an explored water or
  land target of the wrong kind under `strict-fixed`: no cursor there; under `faithful`,
  `ADV-QUIRK-55`, the original's cursor and 71). The door's cursor: under `faithful`
  (`ADV-QUIRK-51`) the original's on any free tile of the 19 × 17 window, hidden ones too; under
  `strict-fixed` on a seen free tile of the hero's kind or any hidden tile, the hidden target
  revealed alone when it fails. `SpellReject::NotBuilt` is gone. `legal_commands` lists no cast
  until T144a.

- 2026-11-25 (the adventure lane, E08 T143a; **for your planning, nothing blocks**): protocol
  v83 casts Summon Boat and Scuttle Boat. A cast's `SpellCast` now comes before its effect's
  events; a charged failure follows it as the owner's `GameEvent::CastFailed { hero, spell,
  reason }` (`Chance`: GENRLTXT 337 Summon Boat, 338 Scuttle Boat; `NoBoat`: 336; `Target`: a
  hidden target revealed empty under `strict-fixed`). The boats: `AdventureEvent::BoatSummoned
  { boat, from, to, facing }` (the original's dissolve at each end the viewer sees; an end it
  does not see is `None`, as a jump's), `BoatCreated { tile, boat_type }` (facing 2, as
  `BoatBuilt`), `BoatScuttled { tile, boat }`; refusals `SpellReject::NoWater` (335),
  `OutOfWindow`, `NoBoat` (no cursor; 334 aboard is `InBoat`, as Fly's 193). Scuttle Boat's
  cursor: under `faithful` (`ADV-QUIRK-52`) the original's, on any empty boat of the 19 × 17
  window, hidden ones too; under `strict-fixed` on a seen empty boat or any hidden tile of the
  window, the hidden target revealed alone at the cast. `legal_commands` lists no cast until T144a.

- 2026-11-24 (the adventure lane, E08 T142a; **for your planning, nothing blocks**): protocol
  v82 carries the cast on the map: `GameCommand::Cast { hero, spell, target }`, the owner's
  `GameEvent::SpellCast { hero, spell, mastery, cost }` and `AdventureEvent::DaySpellsChanged
  { hero, spells }` (Fly's and Water Walk's levels, the day's Dimension Doors), and
  `OwnMapHero::spells`; the refusals `GameReject::Cast` mirror the original's boxes (GENRLTXT 207
  the points, 748 Cursed Ground, 685 an anti-magic garrison, 193 Fly aboard; a re-cast is the
  original's silent nothing). Fly and Water Walk only so far (T143 the boats and the door), and
  `legal_commands` lists no cast until T144a.

- 2026-11-20 (the adventure lane, E08 T134a, `adventure/e08-t134a`, `cross-lane`; **built, for
  your view's fold; nothing to do now**): the Altar of Sacrifice is entered and its visit sets the
  team's kind mark (k 28: `KindKnown`), then opens `DecisionView::Altar` (`AltarView`: the screens,
  the places, each artifact's and stack's experience, the experience to the next level) with
  `GameEvent::AltarOpened`; a sacrifice tells `HeroChanged` (each removal, then the experience) or
  `StackChanged`, and when its levels open a level-up `DecisionClosed`, `LevelUpOpened`, then
  after the level-ups `AltarOpened` again (decision 371, your note of 2026-11-18 below).
  `h3-map`'s `tests/view.rs` folds `Open::Altar` beside `Open::Market`.

## Tasks (moved at M6 T4a, 2026-12-09)

### E24 M6 T8 — M6's closure

- **Scope left:** the rest of M6's review list (the epic, "Review lists") read with the user, what
  changes cut with him; by his rule of the same day (`docs/08-work-process.md`, "Faithful to the
  original") each **known** difference the list still calls *provisional* built as the original's, or a
  stub with the task that closes it, before M6 closes; M6 archived (`E24-archive.md`), the README's E24 row (a `shared/` pull request).
- **Acceptance:** the exit; the user's checkpoint.
- **Depends on:** nothing. **Status:** the reviewers' 65 findings fixed, asked or stubbed and every
  branch merged 2026-12-22 (`map-client/e24-m6-closure`; design §6.50 to §6.56, the log's "M6 T8");
  the kit `m6a`'s hand test passed the same day (the log's "M6 T8's hand test").
  Its review list went on as T9 (the log's "M6 T9" entries).

### E24 M6 T1 — the army's parts (cut by the user at its start, 2026-12-04: T1a to T1c)

The army's parts the hero screen, the meeting and the town screen share: the creature dialog, the
split dialog, the army dialog's two bars. Cut in three; the message box under the creature dialog
made one in `h3-ui` (the user's choice over extending the map's copy). **T1a done** 2026-12-04
(the log's "M6 T1a": one message box and the creature dialog in `h3-ui`, `h3_ui::message` and
`h3_ui::stats`).

#### E24 M6 T1b — the creature dialog on the map and the split dialog (cut by the user at its start, 2026-12-04: T1b1, T1b2)

The user's choices at T1b's start: two pieces, the creature dialog **with its facts** first (each
stack's numbers with the hero's, its morale and luck with their sources, added to the engine's view
under T0's `cross-lane` consent), then the split dialog; both **recorded over the original's hero
screen with the host masked** (the order kept: play reaches them with T1c's army dialog, then T3's
hero screen); and (17:54) **`cross-lane` into the ai and battle lanes to avoid duplicated
derivations** (the computer's port of a stack's morale and luck shared, not copied). The reading:
design §6.1.

##### E24 M6 T1b1 — the creature dialog on the map with its facts

**Done** 2026-12-04 in two parts (the log's "M6 T1b1, part one" and "part two": the engine's facts
at protocol v108, PR #1416; eight recordings over the original's hero screen exact,
`h3map.py creature`, MCL-Q200). The Upgrade's seam told in `../QUEUE-ARCHIVE.md`'s inbox.

##### E24 M6 T1b2 — the split dialog

**Done** 2026-12-05 (the log's "M6 T1b2": `h3_ui::split`, `h3_map_view::split`, `h3-map-view split`,
`h3map.py split`; fifteen recordings over the original's hero screen exact).

#### E24 M6 T1c — the army dialog and a mine's Leave Guards (cut by the user at its start, 2026-12-05: T1c1, T1c2)

The army dialog (`army_dialog_with` 0x5D12B0 over `garrison_dialog_create` 0x5CE830's two bars;
GAM-DEC-004: a join's group or a reward's creatures with no room) and a mine's Leave Guards
(ADV-MIN-002). The user's choices at T1c's start: its overlap with M7 T2b checked first (the
garrison bars alone: `map-client-sub2` builds `h3_map_view::garrison`, T1c works around it and
builds on it), then two pieces. The reading: design §6.3.

##### E24 M6 T1c1 — the army dialog drawn and recorded as it opens

**Done** 2026-12-05 (the log's "M6 T1c1": `h3_map_view::army`, `h3-map-view army`, `h3map.py
army`; twenty-five recordings exact; MCL-Q201; TCOMMAND's keys, `cross-lane` by one word in the
client lane's test with the user's consent).

##### E24 M6 T1c2 — the army dialog's moves and the dialog in play

**Done** 2026-12-05, whole (the user's choice; the log's "M6 T1c2": the clicks' modes 1 to 5
and the right press as the engine's commands, the dialog hosted in play in place of its notice,
`crate::army_play`; twenty-two recordings more exact, Leave Guards walked off and on again;
MCL-Q202, MCL-STUB-101).

### E24 M6 T2 — the recruit dialog (cut by the user at its start, 2026-12-05: T2a, T2b)

The recruit dialog for a dwelling's and a Refugee Camp's hire (GAM-DEC-008, `Decision::Hire`,
`HireAnswer`; the dwelling's hire question play asks since M5 T6e1 leads to it), its counts, cost
and maximum, built so that the town screen's recruitment (M7) opens the same dialog with a town's
dwelling; read, recorded and compared. The user's choices at T2's start: two pieces, the seam as
T1c's (drawn and recorded with its controls first, then the purchase and play), and **the War
Machine Factory taken in T2** (its machines through the same dialog and decision). The reading:
design §6.4.

#### E24 M6 T2a — the dialog read, drawn and recorded

**Done** 2026-12-05 (the log's "M6 T2a": `h3_ui::recruit`, `h3_map_view::recruit`,
`h3-map-view recruit`, `h3map.py recruit`; eighteen recordings exact).

#### E24 M6 T2b — the purchase, the dialog in play and the War Machine Factory

**Done** 2026-12-05, whole (the user's choice; the log's "M6 T2b": the purchase and
`creature_type_dialog_create` read, `h3_map_view::recruit::Open`, the hire questions asked and the
dialog hosted in play, `crate::recruit_play`; twenty-one recordings more exact: the War Machine
Factory, a Refugee Camp, an ally's; MCL-Q203; sub2's inbox told).

### E24 M6 T3 — the hero screen (cut by the user at its start, 2026-12-06: T3a, T3b, T3c)

The hero screen (`hero_screen_proc` 0x4DD2D0, `hero_screen_refresh` 0x4E1A50,
`hero_screen_redraw_stats` 0x4E16D0) from the hero list's portrait and a hero clicked on the map.
The user's choices at T3's start: three pieces, the facts **whole** in T3a (over a cut of the
looks from the totals), and the looks as **a public table in the observation** (over a field of
`HeroInfo` with a fold's gap and over an index on the events). The design: §6.5.

#### E24 M6 T3a — the facts in the engine's view

**Done** 2026-12-06 (the log's "M6 T3a": MCL-Q61, Q65, Q66 built at protocol v114, game state
hash v47, map import v33; the adventure replays re-recorded; play reads them, the client's tables
gone).

#### E24 M6 T3b — the screen drawn and recorded as it opens (cut by the user at its start, 2026-12-06: T3b1, T3b2; T3b3 added by the user's answer to MCL-Q204)

The user's choice at T3b's start: the still first (every item as the screen opens), then the
mouse. The reading (`hero_screen_create` 0x4DE710, `hero_screen_refresh` 0x4E1A50 whole): design
§6.6.

##### E24 M6 T3b1 — the screen's still

**Done** 2026-12-06 (the log's "M6 T3b1": nine recordings exact, the situations giving the
Catapult and the experience; MCL-Q204, the engine's heroes lack the Catapult).

##### E24 M6 T3b2 — the screen's mouse (cut by the user at its start, 2026-12-06: T3b2a, T3b2b)

The user's choice at T3b2's start: the status line first, then the boxes.

###### E24 M6 T3b2a — the status line

**Done** 2026-12-06 (the log's "M6 T3b2a": `hero_screen_hover` 0x4DB660 read whole, design §6.7;
`hero::hint` and `hero::Open`, keys `map.hero.hint.*` over HEROSCRN, `cross-lane` by one word in
the client lane's test with the user's consent; thirty-one recordings exact).

###### E24 M6 T3b2b — the boxes (cut by the user at its start, 2026-12-07: T3b2b1, T3b2b2)

The user's choice at T3b2b's start: the hero's own boxes first, then the things' boxes.

###### E24 M6 T3b2b1 — the hero's own boxes

**Done** 2026-12-07 (the log's "M6 T3b2b1": design §6.8; the primary skills', the specialty's, the
experience's, the spell points', morale's and luck's and the secondary skills' boxes, left and
right; `h3map.py hero`'s presses; twenty recordings exact).

###### E24 M6 T3b2b2 — the things' boxes

**Done** 2026-12-07, whole (the user's choice; the log's "M6 T3b2b2": design §6.9; the portrait's
biography, an artifact's description and SoD's combination questions, the Catapult's box, the
buttons' right-press texts, the army's creature dialog held, a listed hero's quick view
(`hero_displayed_army` read whole); thirty recordings exact; MCL-STUB-102; sub2's inbox told).

##### E24 M6 T3b3 — every hero's Catapult in the engine (MCL-Q204 (a); the user, 2026-12-06)

**Done** 2026-12-07, whole (the user's choice; the log's "M6 T3b3": the core's Catapult a war
machine's artifact, "the same way the other war machines are done", every hero record wearing it,
game state hash v48, `cross-lane`; the replays and reports re-recorded; ninety hero recordings
exact without the situations' Catapult, `worn = []`).

#### E24 M6 T3c — the screen's actions and the screen in play (cut by the user at its start, 2026-12-08: T3c1, T3c2)

The user's choice at T3c's start: two pieces, the screen in play with its buttons and the army's
moves first, then the artifacts' moves; `judgement-day.window.txt`'s fix (the inbox) with T3c1.
No engine change: the engine's `Manage` (`Army`, `Formation`, `Tactics`, `Artifact`, `Assemble`,
`Disassemble`, `Dismiss` with protocol v98's `Critical`) is there.

##### E24 M6 T3c1 — the screen in play, its buttons and the army's moves (cut by the user mid-task, 2026-12-08: T3c1a, T3c1b)

The user's cut mid-task (the play's half being code, not recordings): the moves and buttons first,
the screen in play after.

###### E24 M6 T3c1a — the moves and buttons read, drawn and recorded

**Done** 2026-12-08 (the log's "M6 T3c1a": design §6.10; `h3_map_view::hero::Open`'s moves,
buttons and windows; twenty-one recordings exact, the engine's army and flags the original's;
MCL-STUB-103).

###### E24 M6 T3c1b — the screen in play

**Done** 2026-12-08, whole (the user's choice; the log's "M6 T3c1b": design §6.11; the hero screen
hosted from the list's slot and the map, its moves the session's, its dismissal the engine's with
the hero dissolved off the map at the close, the army dialog's portrait; `judgement-day.window.txt`
in step; sub2's and the client lane's inboxes told).

##### E24 M6 T3c2 — the artifacts' moves (cut by the user at its start, 2026-12-08: T3c2a, T3c2b)

The user's choices at T3c2's start: the held artifact first (read, drawn and recorded, the
engine's moves played in `h3-map-view hero`), then the combinations and play; the hero's stats
while one is held **a read of the engine, no state** (over the engine's stats kept and over a
held place in the hero model). The reading: design §6.12.

###### E24 M6 T3c2a — the held artifact read, drawn and recorded

**Done** 2026-12-08 (the log's "M6 T3c2a": `GameState::artifact_off`, `cross-lane`;
`h3_map_view::hero::Held`, `crate::held`; twenty-two recordings exact, `worn-to-backpack-gap` the
original's gap, MCL-Q205; MCL-Q206; MCL-STUB-104, -105).

###### E24 M6 T3c2b — the combinations' questions and the artifacts' moves in play (cut by the user at its start, 2026-12-08: T3c2b1, T3c2b2)

The user's choices at T3c2b's start: two pieces, the combinations' questions first (in
`h3-map-view hero`), then the artifacts' moves in play; the original's once-per-player memory of
a combination's question (the player record's bits +0xE8) **the client's, per session** (over the
engine's player state, `cross-lane`, and over a question at every completing drop): lost when a
game is reloaded.

###### E24 M6 T3c2b1 — the combinations' questions

**Done** 2026-12-08 (the log's "M6 T3c2b1": design §6.13; the right press's yes the engine's
`Assemble`/`Disassemble`, a drop's question once per player and combination, the move at its
answer; `hero::Open::with_combinations`; twelve recordings exact; `judgement-day.window.txt` run
again).

###### E24 M6 T3c2b2 — the artifacts' moves in play

**Done** 2026-12-08, whole (the user's choice; the log's "M6 T3c2b2": design §6.14; the held
artifact's reads the `Host` seam's G read, `MCL-STUB-106`; the moves in play with the give-back
at the close and the memory per player in the hot seat's seat, `MCL-STUB-105` lifted; the artifact
cursor (type 4) drawn, twelve held recordings exact with it; `hero-artifacts.window.txt` run).
**T3 done.**

### E24 M6 T4 — the meeting and a garrison's exchange (as it stood before its cut)

- **Scope:** the meeting of two heroes (GAM-DEC-003; `meeting_exchange_screen` 0x4AADF0: both
  armies and artifacts, HER-ART-005) and a map garrison's exchange (GAM-DEC-009, `ArmyRef`'s map
  garrison while its exchange is open), on T1's and T3's parts; read, recorded and compared.
- **Acceptance:** both in play in place of their notices; their recordings exact.
- **Depends on:** T3 (done). **Status:** next.

## Inbox items (moved at M6 T4a, 2026-12-09)

- 2026-12-08 (the lane, E24 M8 T3b, `map-client/e24-m8-t3b`; **for your screens, nothing to
  change; merge `master` before your next push**): protocol v126 tells the map's texts
  (`OfferKind::OpenBox { text }`, `Fight { text, guards }`, the events' `text`; design-m8 §8.12):
  `window::Session::bodies` and `paint::Bodies` are gone, `Session::sod` tells the hero screen's
  edition (`sod_map`), `Ask::OpenBox` carries its own text; `paint::for_live` and `live_walks`
  take no map bodies (`MCL-STUB-28` lifted).
- 2026-12-08 (the lane, E24 M8 T3a, `map-client/e24-m8-t3a`; **for your screens, nothing to
  change; merge `master` before your next push**): the session tells each seat its open decision
  whole (`ServerMessage::GameDecision`, protocol v123, design-m8 §8.11; `SRV-STUB-5` lifted), so
  `Host::decision` is gone: `HotSeat::decision` and `Session::decision` read the seat's own view,
  and `Session::view` shows a hire, a market, a University, an Altar or a Hill Fort open with its
  view (`recruit_play::hire_view` is the view). `Host::facts` and `Host::army` stay until T3c
  and T3d.

## Moved at M6 T4b2b (2026-12-09)

### Tasks

##### E24 M6 T4b2 — its boxes and every move (cut by the user at its start, 2026-12-09: T4b2a, T4b2b)

On T4b1's screen, read, recorded and compared (`h3-map-view meeting` playing the engine's
commands in-process, as `hero`). The user's cut: the boxes and the portraits' hero screens, then
every move and OK's close.

###### E24 M6 T4b2a — the boxes and the portraits' hero screens

**Done** 2026-12-09 (the log's "M6 T4b2a"; design §6.17: twenty-seven recordings exact).

###### E24 M6 T4b2b — every move and OK's close

- **Scope:** the armies' moves (`swap_army_click` 0x5AF2B0's selection, `swap_army_move`
  0x5B0DA0's refusals, the split dialog with both flags 1, the creature dialog's Dismiss while that
  army keeps another stack, Split and Shift) with their status texts and frames
  (`sub_5AEDC0`); the artifacts' (`swap_worn_click` 0x5AF590, `swap_backpack_click` 0x5AF990: the
  book and the Catapult never traded, GENRLTXT 22; a drop's swap or insertion; the held artifact
  and its cursor, T3c2's; the lit positions, `swap_worn_refresh`'s frame 144 over the layers; a
  combination's question's yes) and the backpacks' arrows; the buttons (`sub_5B10D0`); OK's close
  with the held artifact given back to the visitor (`swap_manager_close`).
- **Acceptance:** each move as recorded; the heroes' armies and artifacts after the inputs the
  original's.
- **Depends on:** T4b2a (done). **Status:** next.

### Inbox (done by T4b2b's merge of `master`)

- 2026-12-09 (the lane, E24 M8 T4b, `map-client/e24-m8-t4b`; **nothing to change; merge `master`
  before your next push**): `host::Host` has three more methods (`seat_number`, `whole`, `wait`;
  `Local`'s: the number itself, `true`, `false`), `Remote::wait` is the trait's now, and
  `crate::script` and `play::in_turn` are generic over the seats' host; the hot seat's behaviour is
  unchanged (its tests as before). Protocol v132: `CreateMapGame` and `UploadMap` carry
  `computers` (design-m8 §8.17).

- 2026-12-09 (the lane, E24 M8 T3e1, `map-client/e24-m8-t3e1`; **for your screens, nothing to
  change; merge `master` before your next push**): the session tells each seat its own heroes'
  details when they changed (`ServerMessage::GameDetails`, protocol v130, design-m8 §8.15;
  `SRV-STUB-7`, `-8` lifted), so the seat's view (`Session::view`, the hero screen's) holds an
  artifact picked up, bought or won where it landed, a new day's spell points and a level-up's
  offered levels; `Told::Ended` is gone (a seat's view after its battle is its frames' alone,
  the hot seat's tests compare it with the engine's but for the fold's open stubs).

- 2026-12-09 (the lane, E24 M8 T3d, `map-client/e24-m8-t3d`; **for your screens, nothing to
  change; merge `master` before your next push**): the session tells each seat its own heroes'
  armies when they changed (`ServerMessage::GameArmies`, protocol v129, design-m8 §8.14;
  `SRV-STUB-9` lifted), so `Host::army` is gone: `HotSeat::army` and `Session::army` read the seat's
  own view (a hire's purchases, the creatures joined, a battle's survivors). A record's visit's
  battle carries the army its record told (`engine::Battled::army`, `visits::Told::Fight`'s and
  `Guarded`'s `army`).

## Tasks (moved at M6 T4b4, 2026-12-10)

### E24 M6 T4 — the meeting and a garrison's exchange (cut by the user at its start, 2026-12-09: T4a, T4b)

The meeting of two heroes (GAM-DEC-003) and a map garrison's exchange (GAM-DEC-009, `ArmyRef`'s
map garrison while its exchange is open), on T1's and T3's parts; read, recorded and compared,
both in play in place of their notices. The user's choice at T4's start: the garrison's exchange
first (the army dialog's base), the meeting's screen after.

#### E24 M6 T4a — a map garrison's exchange

**Done** 2026-12-09 (the log's "M6 T4a"; design §6.15: fifteen recordings exact, the exchange
hosted in play as the army dialog, `MCL-STUB-7` narrowed).

#### E24 M6 T4b — the meeting (cut by the user at its start, 2026-12-09: T4b1 to T4b4)

The meeting's exchange screen (`meeting_exchange_screen` 0x4AADF0, `swap_manager_create`
0x5AE500, `swap_manager_proc` 0x5AFDF0, `swap_manager_close` 0x5AED20; survey `E08-army.md` §2.3,
§3.2, §5.2): read, recorded and compared, in play in place of its notice. The user's cut: the
screen as it opens with its status line, then its boxes and moves, then an ally's hero's facts
(the user's `cross-lane` consent given at the cut), then the meeting in play.

##### E24 M6 T4b1 — the screen as it opens, and its status line

**Done** 2026-12-09 (the log's "M6 T4b1"; design §6.16: twenty-six recordings exact,
`h3_map_view::meeting`, `h3-map-view meeting`, `h3map.py meeting`).

##### E24 M6 T4b2 — its boxes and every move (cut by the user at its start, 2026-12-09: T4b2a, T4b2b)

**Done** 2026-12-09 (the log's "M6 T4b2a", its follow-up and "M6 T4b2b"; design §6.17, §6.18):
T4b2a twenty-seven recordings exact (two more by its follow-up), T4b2b taken whole by the user
(the hero screen's parts shared), fifty-five exact; MCL-Q207 to Q211.

##### E24 M6 T4b3 — an ally's hero (cut by the user at its start, 2026-12-09: T4b3a, T4b3b)

The meeting with an ally's hero (GAM-TEM-003, as `details` and `army` since E10 T3b1): the
engine's view and the wire first, then the screen drawn, recorded and compared.

###### E24 M6 T4b3a — its facts in the engine's view and on the wire

**Done** 2026-12-09 (the log's "M6 T4b3a"; `cross-lane`, the user's consent given at T4b's cut):
`h3_game::hero_facts_of`, `observe`'s `HeroInfo::facts` for the visitor's owner while the meeting
is open, protocol v133 (`GameFacts` after the own heroes', the close's end in the fold); both
lanes' inboxes told.

###### E24 M6 T4b3b — the meeting with an ally's hero drawn, recorded and compared

**Done** 2026-12-10 (the log's "M6 T4b3b"; design §6.19; taken whole by the user): `hero::met`,
the owner tests' gifts alone, twenty-six recordings exact; `cross-lane` (MCL-Q212: the engine
takes a merge onto an ally's hero's stack of its creature); MCL-Q213 to Q215.

##### E24 M6 T4b4 — the meeting in play

**Done** 2026-12-10 (the log's "M6 T4b4"; design §6.20; taken whole by the user): the meeting
hosted in play in place of its notice (`crate::meeting_play`), the held reads of the hero dropped
on (`Host::artifact_held`'s two heroes), `meeting::Open::with_artifact_moves`;
`meeting.window.txt` 47 of 47 frames exact; `MCL-STUB-7` narrowed. **T4b done; T4 done.**

## Inbox (done by T5f1, 2026-12-15)

- 2026-12-15 (the adventure lane, E12 T28b, `adventure/e12-t28b`, `cross-lane` server; taken
  from the lane's inbox at T5f1, its cast part M6's; **T5f1 acts on it**): Visions and Disguise
  are cast on the map since this change (`GameEvent::SpellCast` as every cast; ADV-INF-004): the
  original shows **GENRLTXT 66** to a human at either cast (`adventure_spell` 0x41C490, Visions'
  case 0x41C551, Disguise's likewise; E12's increment 3 design note §42). Protocol v142: the own
  hero view's `DaySpells` holds the two levels (`visions`, `disguise`, the mastery 0 to 3, none
  when off), told after the command as `DaySpellsChanged`. View Earth and View Air stay refused
  until E12 T34 (`ADV-STUB-19`).

Done by T5f1 (design-m6 §6.29): Visions shows 66; **Disguise shows no box** (`adventure_spell` 0x41C607 read, `cast-disguise` recorded: the note above is corrected in the adventure lane's inbox); View Earth and View Air a notice under `MCL-STUB-109`.

## Tasks (moved at M6 T5f2, 2026-12-16)

### E24 M6 T5 — the spell book and the casts on the map (cut at its start 2026-12-10)

- **Scope:** the spell book moved from `h3_view::book` into `h3-ui` (`cross-lane` with the client
  lane, consented at T0; the battle's use and captures unchanged) with its adventure spells and
  the map's boxes; the casts (`GameCommand::Cast`, GAM-SPL-001; the inbox's E08 T142a, T143a and
  T143b notes: Fly, Water Walk, Summon and Scuttle Boat, Dimension Door, their cursors under
  `faithful`, `CastFailed`'s boxes, `DaySpellsChanged`; E09 T78's Town Portal) as the engine
  casts them; read, recorded and compared. **The information spells** (Visions, Disguise, View
  Earth, View Air: the user at the cut) are left to E12's increment 3, which binds them
  (`ADV-STUB-19`): the book lists them, their click in play a notice under a stub (T5f); the
  world view built when E12 binds them.
- **The cut** (the user, 2026-12-10, the six offered; each may be cut again at its start):
  - **T5a** the book moved into `h3-ui` (`h3_ui::book`, `BookLayout::checked`; the battle's
    draws its own free functions): **done** 2026-12-10 (the log's "M6 T5a").
  - **T5b** the book's facts in the engine's view: **done** 2026-12-10 (the user's choice: a
    query asked as the book opens, `GameQuery::Book`, protocol v135;
    `h3_game::GameState::book_spells`, GAM-SPL-002; the log's "M6 T5b").
  - **T5c** the book on the map, cut in two by the user at its start (2026-12-10; three
    offered; design §6.21):
    - **T5c1** (**done** 2026-12-10, the log's "M6 T5c1") the book drawn as it opens from the
      cast button (kind 1) and the hero screen's Spell Book (kind 2), with the remembered
      bookmark, tab and page by kind; its turns, hover lines and keys (the map's table); its
      boxes (GENRLTXT 207's; a spell's whole text with its picture in an OK box) and the right
      button's held boxes (a place's text and picture; the others' `Help.txt`), recorded and
      compared; a damage spell's damage the engine's (the user's choice: `BookSpell::damage`,
      protocol v138, `cross-lane` into `h3-battle`, `h3-game`, `h3-protocol`; GAM-SPL-002).
    - **T5c2** (**done** 2026-12-10, taken whole by the user, the log's "M6 T5c2") the book in
      play through the `Host` seam's `GameQuery::Book`: the cast button and C, the hero screen's
      Spell Book (`MCL-STUB-104` lifted); a cast closed and reported (`MCL-STUB-107`), one memory
      per session (the battles' link `MCL-STUB-108`). **T5c done.**
  - **T5d** (**done** 2026-12-15) the casts without a target recorded, cut in two by the user
    at its start (2026-12-11; three offered; design §6.23):
    - **T5d1** (**done** 2026-12-11: the log's "M6 T5d1", design §6.23) every case that shows
      only the book's close and a box: Fly and Water Walk (their
      casts, the boat's GENRLTXT 193 and Water Walk's charged cast afloat, the silent nothing of
      a level on or Angel Wings and Boots of Levitation worn), Summon Boat's chance and refusals
      on M4 T2d3's timeline (GENRLTXT 334, 335, 336 free, 337 charged), the ground's refusals
      (Cursed Ground's 748 above level 1, an anti-magic garrison's 685); recorded and compared,
      the outcome in the `[[cast]]` table, the engine's refusals and failures mapped to the same
      boxes for T5f. With it the engine's fix (MCL-Q216, the user's: `cross-lane` into
      `h3-game`): Summon Boat's 336 free, after its draw.
    - **T5d2** (**done**) Town Portal below Advanced, cut in two by the user at its start (2026-12-11; two
      offered; design §6.24):
      - **T5d2a** (**done** 2026-12-11: the log's "M6 T5d2a", design §6.24) its four refusals,
        each a free OK box after the book's close (GENRLTXT 126 the movement points, 125 no town
        of the team, 136 in a boat, 124 the nearest town occupied); recorded and compared, the
        engine's refusals mapped to the same boxes for T5f.
      - **T5d2b done** the cast that lands, cut in two by the user at its start (2026-12-14; three
        offered: the landing then the fix, the fix then the landing, whole):
        - **T5d2b1 done** 2026-12-14 (the landing read, design §6.25; built; `cast-portal-lands`
          exact; MCL-Q219 confirmed by a run not kept; the log's "M6 T5d2b1").
        - **T5d2b2 done** 2026-12-15 (taken whole by the user; the engine's fixes MCL-Q218 (a)
          and MCL-Q219 (a), `cross-lane`, the adventure, town and ai lanes' inboxes told;
          `cast-portal-in-town` exact; `cast-portal-guild` not kept, design §6.26; the log's
          "M6 T5d2b2").
  - **T5e done** 2026-12-15 (taken whole by the user; the log's "M6 T5e (part A)" and "(part
    B)"): the casts with a target recorded — Dimension Door's and Scuttle Boat's target dialogs
    and cursors, 732, 71, 339, 126, 338 (eight recordings exact, design §6.27); Town Portal's
    town list from Advanced, `h3_ui::town_gate` shared with the Castle Gate, the caster's own
    town listed (four recordings exact, design §6.28).
  - **T5f** the book and the casts in play through the session (`legal_cast_targets` for the
    targets; `casts::portal_list` for Town Portal's list), the information spells' notice under
    a stub, a window game; the adventure cursor set back at a cast box's close, the original's
    book cursor behind `--bugs original` (MCL-Q217 (b), the user, 2026-12-11); the book's close
    with no cast (Escape: the harness's `[[cast]]` with `spell = -1`, `live` to parse it; the
    close redraws (288, 233) to (743, 292), design §6.26). **With it the engine's change of
    MCL-Q220 (a)** (the user, 2026-12-15; `cross-lane` into the adventure lane's
    `h3-adventure`, its inbox told then): Dimension Door's target on the caster's own tile
    accepted under `faithful` (lands in place, charged as a landing), refused under
    `strict-fixed` (`NotFree` today in every profile).
    **Cut in two by the user at its start** (2026-12-15; four offered: two by target, three,
    the engine's change first, whole):
    - **T5f1 done** 2026-12-15 (design-m6 §6.29, the log's "M6 T5f1"): the casts without a
      target through the session (`Session::cast`, `casts::played`, `Loop::add_cast`), Visions'
      GENRLTXT 66 (Disguise shows none: the reading and `cast-disguise` agree, the adventure
      lane told), View Earth and View Air a notice (`MCL-STUB-109`), MCL-Q217 (b), the book's
      Escape close; `cast-visions`, `cast-disguise`, `cast-escape` exact twice;
      `book-casts.window.txt` 178 of 178 frames exact; `MCL-STUB-107` narrowed.
    - **T5f2 done** 2026-12-16 (design-m6 §6.30, the log's "M6 T5f2"; taken whole by the user at
      its start, four offered: three, two by spell, the engine first, whole): the casts with a
      target in play. The targets by a query (the user's choice of three: a new `GameQuery`, a
      `Host` read with the wire stubbed, the book's answer carrying them): `GameQuery::CastTargets
      { hero, spell }`, protocol v145, its answer with the refusal the original shows before its
      dialog (`refused`, *provisional*), `cross-lane` server; MCL-Q220 (a)'s engine change
      (`ADV-QUIRK-86`, `quirk.adventure.door_onto_own_tile`, registered by the shared pull
      request #1713, `cross-lane`); the door's and the scuttle's dialogs and Town Portal's list
      in play; `cast-door-own` exact twice; `book-targets.window.txt` 222 of 222 frames exact;
      `MCL-STUB-107` lifted.
- **Acceptance:** the book and every adventure spell the engine casts played through it; their
  recordings exact.
- **Depends on:** T3 (done). **Status:** done 2026-12-16 (T5a to T5f).

## Inbox (done by T6c2b, 2026-12-17)

Taken by T6c2b: the 2026-12-16 entry's (1) read and answered (MCL-Q226: the original's kept, the
move not aborted; its (2) informational); the 2026-12-10 entry built (the guild from the map
Tavern hosted over the dialog, design-m6 §6.36). Verbatim:

- 2026-12-16 (`map-client-sub2`, E24 M7 T8b, `map-client/e24-m7-t8b`; **one for you, the rest
  informational**): (1) **For you** (the user's hand test of kit `m7a`): in the hero screen, a right
  click while an artifact is held "should probably abort" the move: read the original's
  `hero_screen_proc` for a right press with an artifact on the cursor. (2) Built in your models by
  T8b (no change needed from you): every button of the hero screen, the meeting, the army, recruit,
  split and creature dialogs, the level-up and the spell book's box plays `button.wav` at its press
  (`h3_ui::press`; `Dialog::sounds()` has no default now); the level-up over the town screen plays
  `nwherolv` as the map's. The sound ledger `docs/exe/sounds.toml` (shared #1719) names your rows
  (`hero`, `spellbook`): a task of yours sets their status (`docs/08-work-process.md`, "Sounds").

- 2026-12-10 (`map-client-sub2`, E24 M7 T6b4, `map-client/e24-m7-t6b4`; **for the tavern dialog,
  when you host it; nothing to change now**): the Thieves' Guild's window is hosted in play
  (design-m7 §7.44): `crate::thieves_play::Hosted::open(s, fixed, &guild)` over the map (the
  `Dialog` of `dialogs::host`; its hover, Exit and right presses its own), opened today from a
  Den of Thieves' box. The tavern dialog's button 11 (`thieves_guild_new` with −1: the viewer's
  tavern count, its towns with a Tavern or Castle's Brotherhood; a map Tavern counts nothing)
  opens the same window with the guild the engine answers `GameQuery::ThievesGuild` with: add a
  `Session` method asked without waiting as `Session::offer` is (`play.rs`'s `hot.ask`,
  `GameAnswer::ThievesGuild { guild }`), the dialog's video paused while it runs
  (`videos_pause`, `videos_resume`). Recorded as stills at levels 1 to 4 from a town's Tavern
  (`h3map.py thieves`, `tavern-1` to `-4`; design-m7 §7.42); level 0, a map Tavern's, waits for
  yours.

## Tasks (moved at M6 T6e, 2026-12-22)

From T6's entry (E24 M6 T6, the other visit windows).

- **T6c cut at its start with the user (2026-12-17, MCL-Q222):** **T6c1** the tavern dialog read,
  drawn in `h3-ui` (the town's too) and recorded exact, with the week's rumour **modelled in the
  engine first** (the user's choice of three: the dialog draws the rumour it is given with play
  showing none under a stub, the engine's model now, the rumour left out and masked): **T6c1a**
  the engine's rumours (`new_day_week_events`' roll at 0x4C8D48: `rumour_pick_text` 0x4CCF20,
  0x4CCFB0 and 0x4CD170 read, the new game's draw; the rumour and the text rows' used flags in
  the state, told in the player's own view; `TWN-STUB-25` lifted; `cross-lane` adventure and
  server), **T6c1b** the dialog (0x5D7EC0 with `TAVERN.BIK`, the two offers, the selection, the
  hints, Recruit's disabled cases, the right-click hero popup) on that rumour; **the skewed text
  pick fixed in both rulesets** (the user's choice of three: faithful keeps it, fixed in both,
  kept in both): the marked flag's row, no quirk flag; the crash at 256 unused fixed. **T6c2**
  play (the hire through the engine, the Thieves' Guild button at level 0, a window game, sub2
  told). **T6c1a and T6c1b taken together** for the session of 2026-12-17 (one branch,
  `map-client/e24-m6-t6c1`, the engine first). **T6c1 done** 2026-12-17 (design §6.33, §6.34;
  the log's "M6 T6c1a", "M6 T6c1b"; MCL-Q223 answered: the leaders' shifted statistic and the
  Grail's column-only direction fixed in both, the Grail's terrain told).
- **T6c2 (next):** the map Tavern in play in place of its notice: the dialog hosted on
  `Decision::Tavern` (`Recruit(slot)` → `TavernAnswer::Hire`, Cancel → `Close`), the rumour asked
  by `GameQuery::Rumour` as it opens (protocol v149), the clip decoded (`h3_view::clip::Video`,
  frames named by `clip_picture`) and paused around the held hero screen and the guild window,
  the Thieves' Guild button (`Thieves` → `GameQuery::ThievesGuild` at level 0, sub2's window
  hosted over the map), the press samples from `Open::sounds`; **play shows the fixed profile for
  MCL-Q224 and MCL-Q225** (the user, 2026-12-17: each hint shown at once; the second offer's
  portrait drawn after a missing first; the recordings keep `Bugs::Original`); a window game;
  `MCL-STUB-7` narrowed; sub2 told of the hosting. The design: §6.34 ("What T6c2 needs").
  **Cut at its start with the user (2026-12-17, the Thieves' Guild button the seam):**
  **T6c2a** (branch `map-client/e24-m6-t6c2a`, **done** 2026-12-17: design §6.35, the log's
  "M6 T6c2a", `tavern.window.txt` exact) the dialog in play
  on `Decision::Tavern`: the rumour by `GameQuery::Rumour`, the clip running and paused around
  the held view-only hero screen, Recruit → `TavernAnswer::Hire`, Cancel → `Close`, the press
  samples, the fixed profile for MCL-Q224 and MCL-Q225, a window game, `MCL-STUB-7` narrowed,
  sub2 told; **the guild's button a tracked stub** (`MCL-STUB-110`: pressed, nothing opens).
  **T6c2b** (branch `map-client/e24-m6-t6c2b`, **done** 2026-12-17: design §6.36, the log's
  "M6 T6c2b", the level-0 still exact twice, `tavern.window.txt` exact; with the inbox's
  2026-12-16 reading, MCL-Q226 (a): the original's right press with an artifact held kept) the
  guild's button at level 0: a `Session` query for `GameQuery::ThievesGuild`
  asked as `Session::offer` is, sub2's `thieves_play::Hosted` over the dialog with the clip
  paused (`videos_pause`, `videos_resume`), the level-0 still recorded from a map Tavern
  (`h3map.py thieves`, the inbox's 2026-12-10 entry), the window game extended, `MCL-STUB-110`
  lifted.
- **T6d (the market) cut at its start with the user (2026-12-17), by map object** (four offered:
  by map object, by layer (all five screens read, drawn and recorded, then play), screen by
  screen, whole): the window (`market_window_run` 0x5EA130, one dialog a screen, its globals
  E08's `E08-trades.md` §3) built in `h3-ui` so that the town's Marketplace hosts it (M7), each
  piece read, drawn, recorded exact and put in play on `Decision::Market` in place of its notice:
  **T6d1** the Trading Post (kind 1, five Marketplaces, no hero): the window's frame and screens 0
  (resources for resources, `market_resources_create` 0x5DF5F0, `_redraw` 0x5EA6E0, `_proc`
  0x5ECFE0; `MarketAnswer::Trade`) and 1 (the transfer, `market_transfer_create` 0x5E16C0,
  `_redraw` 0x5EAF50, `_proc` 0x5ED550; `MarketAnswer::Transfer` to the window's recipients), the
  buttons between them, Leave; **T6d2** the Freelancer's Guild (kind 3, screen 4, creatures sold,
  `market_sell_creatures_create` 0x5E7C80; `MarketAnswer::Sell`); **T6d3** the Black Market (kind
  2, screen 2, an artifact bought, `market_buy_artifact_create` 0x5E3730; `MarketAnswer::Buy`) in
  play, and screen 3 (an artifact sold, the town's alone through the Artifact Merchants: the
  inbox's E09 T58b note, `MarketAnswer::SellArtifact`) recorded from a town for M7 to host.
  **T6d1 taken alone** for the session of 2026-12-17 (branch `map-client/e24-m6-t6d1`); done
  2026-12-18. **T6d2 taken whole** by the user for the session of 2026-12-20 (three offered:
  whole, read-drawn-recorded first with play after, whole with T6d3's reading; branch
  `map-client/e24-m6-t6d2`); done 2026-12-21. **T6d3 cut by the user at its start (2026-12-21),
  by screen** (three offered: the Black Market now, whole, the Black Market with screen 3's
  reading): **T6d3a** the Black Market (screen 2 read, drawn, recorded exact and in play: the last
  map market off `Notice::Market`), taken for the session of 2026-12-21 (branch
  `map-client/e24-m6-t6d3a`); **T6d3b** screen 3 (a town's artifact sale, never read yet: the
  hero's artifacts and their prices) read, drawn and recorded from a town for M7 to host.
  **T6d3b taken whole by the user (2026-12-21 evening)** (three offered: whole, drawn first with
  the town's recordings next, whole with kind 0's screens 0 and 2 recorded on the way; branch
  `map-client/e24-m6-t6d3b`): screen 3 read to the end (E09 T52's survey §2.4 has most of it:
  `market_sell_artifact_create` 0x5E5730's items, `_redraw` 0x5EBE80, `_slot` 0x5EA5D0, `_proc`
  0x5EDF60, `market_artifact_sale_rate` 0x5ECDC0; its hint and right press new), drawn in
  `h3_ui::market` (`Screen::SellArtifact`, the hero's 18 worn positions and five backpack places
  with the arrows), laid out by `h3_map_view::market` from `MarketWindow::artifact_sales` and the
  hero's artifacts, recorded exact twice from a town (a Marketplace with the Artifact Merchants,
  the harness's market opened from the town screen). **MCL-Q228 answered (a):** SoD's fifth misc
  position is not shown (the original's 18 frames; `TWN-QUIRK-20`'s sale reached after a move in
  the hero screen, as the original). T-20 (`TWN-QUIRK-18`, the price of the place shown) as
  MCL-Q217 (b): the engine's prices in play, the original's labels after a scroll under
  `Bugs::Original` for the comparisons.

## The HANDOFF's record of T1 to T6d (moved at M6 T6e, 2026-12-22)

**T1 done** (the army's parts: T1a #1406,
  T1b1 #1416/#1427, T1b2 #1438, T1c1 #1446, T1c2 #1456); **T2 done** (the recruit dialog: T2a
  #1463, T2b #1470); **T3 done** (the hero screen, 2026-12-06 to -08: T3a #1483 (protocol v114),
  T3b1 to T3b3 #1489 to #1519, T3c1a #1525, T3c1b #1530, T3c2a #1541, T3c2b1 #1550, T3c2b2 #1552:
  the moves in play, the held reads the `Host` seam's G read `MCL-STUB-106`); **T4 done**
  2026-12-09 to -10 (the meeting and a garrison's exchange, each piece cut with the user: T4a the
  exchange hosted as the army dialog; T4b1 #1569, T4b2a, T4b2b, T4b3a #1592 (protocol v133),
  T4b3b #1601 (`cross-lane`, MCL-Q212 to Q215), T4b4 #1605 the meeting in play (taken whole by the
  user: `crate::meeting_play`, the held reads of the hero dropped on, design §6.20); the log's
  entries, design §6.15 to §6.20). **T5** (the spell book and the casts on the map) **cut at its
  start with the user** 2026-12-10 into six (the queue's T5: T5a the move, T5b the book's facts,
  T5c the book drawn, T5d and T5e the casts recorded, T5f play; the information spells left to
  E12): **T5a done** #1610 (`h3_ui::book`, `cross-lane` into the client lane's `h3-view`, the
  battle unchanged); **T5b done** (the user's choice: a query asked as the book opens,
  `GameQuery::Book`, **protocol v135**, `h3_game::GameState::book_spells`, GAM-SPL-002;
  `cross-lane` into the adventure and server lanes', their inboxes told). **T5c** cut in two by
  the user (2026-12-10, design §6.21): **T5c1 done** (#1624: the book drawn from the cast button
  and the hero screen with its boxes, 32 recordings exact; the damage the engine's, the user's
  choice: `BookSpell::damage`, **protocol v138**, `cross-lane` into `h3-battle`, `h3-game`,
  `h3-protocol`, their inboxes told); **T5c2 done** (taken whole by the user: the book in play
  from the cast button and C and the hero screen's Spell Book through `Session::book`,
  `MCL-STUB-104` lifted; a cast closed and reported, `MCL-STUB-107`; one memory per play session,
  the battles' link `MCL-STUB-108`; design §6.22, `book.window.txt` 61 of 61 frames exact): **T5c
  done**. **T5d** cut in two by the user (2026-12-11, design §6.23): **T5d1 done**
  (every case that shows only the book's close and a box: Fly, Water Walk, Summon Boat's chance
  and refusals, the ground's; twelve recordings exact; `h3_map_view::casts` maps the engine's
  refusals and failures to the same boxes for T5f; the engine fixed, `cross-lane`, MCL-Q216:
  Summon Boat's 336 free after its draw). **T5d2** cut in two by the user (2026-12-11,
  design §6.24): **T5d2a done** (Town Portal's four refusals below Advanced, GENRLTXT 126, 125,
  136, 124, each a free OK box; four recordings exact; `casts::refused` maps the engine's
  `NoPoints`, `NoTown`, `InBoat`, `Occupied` for spell 9). **T5d2b** cut in two by the user
  (2026-12-14, design §6.25): **T5d2b1 done** (the landing: `hero_relocate` 0x41D930's drawing
  read, built, `cast-portal-lands` exact; the harness's `[[cast]]` `to` and `revealed`;
  MCL-Q219 found by the reading and confirmed by a run not kept: the traveller lands lifted and
  learns no guild spells at the landing, answered (a)); **T5d2b2 done** (taken whole by the
  user: the engine's fixes, `cross-lane`: the caster no obstacle to its own town, `h3-adventure`
  `state/portal.rs`, TWN-TPT-002; the traveller learns no guild spells at the arrival, `h3-game`
  `guild::learn_garrison`, TWN-TPT-003, TWN-GLD-005; `cast-portal-in-town` exact;
  `cast-portal-guild` not kept, the book's Escape close to T5f; design §6.26): **T5d done.**
  **T5e done** 2026-12-15 (taken whole by the user, built in two parts: Dimension Door's and
  Scuttle Boat's target dialogs, their cursors and boxes 732, 71, 339, 126, 338, eight
  recordings exact, design §6.27; Town Portal's town list from Advanced, `h3_ui::town_gate`
  shared with the Castle Gate (sub2's inbox told), the caster's own town listed, four
  recordings exact, design §6.28; the engine untouched). **T5f** (play) cut in two by the user
  (2026-12-15, by target): **T5f1 done** (the casts without a target through the session:
  `Session::cast`, `casts::played` turns the engine's answer into the loop's `live::Cast`,
  `Loop::add_cast`; Visions' 66, Disguise no box (the adventure lane told), View Earth and View
  Air a notice `MCL-STUB-109`; MCL-Q217 (b) built (`Bugs::Fixed` sets the adventure cursor, the
  comparisons keep the original's); the book's Escape close; `cast-visions`, `cast-disguise`,
  `cast-escape` exact; `book-casts.window.txt` 178 of 178 frames exact; `MCL-STUB-107` narrowed;
  design §6.29). **T5f2 done** 2026-12-16 (taken whole by the user: the casts with a target in
  play; the targets by `GameQuery::CastTargets`, the user's choice, protocol v145, its answer
  with the refusal the original shows before the dialog, `cross-lane` server; MCL-Q220 (a)'s
  engine change, `ADV-QUIRK-86` registered by the shared #1713, `cross-lane` adventure; the
  door's and the scuttle's dialogs and Town Portal's list from Advanced in play;
  `cast-door-own` exact; `book-targets.window.txt` 222 of 222 frames exact; `MCL-STUB-107`
  lifted; design §6.30): **T5 done.** **T6** (the other visit windows) **cut at its start with
  the user** 2026-12-16 by window, the four the town shares first (the queue's T6): T6a the
  Shipyard's boat dialog, T6b the University, T6c the map Tavern, T6d the market, T6e the Hill
  Fort, T6f the Altar of Sacrifice. **T6a and T6b done** 2026-12-16 (taken together by the user,
  branch `map-client/e24-m6-t6ab`; `h3_ui::shipyard`, `h3_ui::university`; MCL-Q221 (a) built,
  `cross-lane` into `h3-heroes`; design §6.31, §6.32). **T6c** (the map Tavern) cut with the user
  at its start 2026-12-17 (MCL-Q222): **T6c1 done** 2026-12-17 (branch `map-client/e24-m6-t6c1`,
  `cross-lane`): T6c1a the engine's rumours (the user's choice: modelled now; `h3_game::rumour`,
  GAM-RUM-001 to -005, `GameQuery::Rumour` **protocol v149**, game state hash **v51**, map import
  v41, adventure part v37, `StreamId::RUMOURS` by the shared #1726; MCL-Q223: the original's three
  skews fixed in both rulesets, the Grail's terrain told; `TWN-STUB-25` lifted; four week-step
  benches re-baselined, +4 to +9.5 %: the leaders' guild values; design §6.33) and T6c1b the dialog
  (`h3_ui::tavern`, `h3_map_view::tavern`, `hero::tavern` with `Screen::view_only`, `h3map.py
  tavern`, `TAVERN.BIK` on its measured clock; thirteen recordings exact twice; the town's visitor
  case a parameter for M7, sub2 told; MCL-Q224, MCL-Q225 answered (b) for play; design §6.34).
  **T6c2** (the map Tavern in play) cut with the user at its start 2026-12-17, the guild's button
  the seam (the queue's entry): **T6c2a done** 2026-12-17 (the dialog in play: `crate::tavern_play`
  mirroring the University's, the rumour by `GameQuery::Rumour` through `Session::rumour`,
  `TAVERN.BIK` on its clock, the held view-only hero screen, Recruit → `TavernAnswer::Hire` with
  the hired hero told to the map through `Closing::after`, Cancel → `Close`, the fixed profile
  for MCL-Q224 and MCL-Q225; the guild's button `MCL-STUB-110`; `tavern.window.txt` exact; design
  §6.35). **T6c2b done** 2026-12-17 (the guild's button at level 0: `Session::thieves_guild` by
  `GameQuery::ThievesGuild`, sub2's guild window made session-less (`thieves_play::Guild`) and
  hosted over the dialog with the clip paused, the level-0 still from a map Tavern exact twice,
  `MCL-STUB-110` lifted, `tavern.window.txt` exact; design §6.36): **T6c done.** With it the
  inbox's reading of a right press with an artifact held in the hero screen: the original does not
  abort the move, **MCL-Q226 answered (a): kept** (design §6.12). **T6d** (the market) cut with
  the user at its start 2026-12-17 **by map object** (the queue's T6 entry): **T6d1 done**
  2026-12-18 (the Trading Post: `h3_ui::market` with the frame and screens 0 and 1, the kind and
  its screens parameters for T6d2, T6d3 and M7's kind 0; `h3_map_view::market` laying out the
  engine's lots, the bar counting lots either way; `Notice::Trade` hosted by `crate::market_play`,
  `Notice::Market` left for the Black Market and the Freelancer's Guild; Max drawn with
  `TPMrkB.def`'s frames by name (`batch::FRAMES_BY_NAME`); 47 recordings exact twice,
  `market.window.txt` exact; design §6.37). **T6d2 done** 2026-12-21 (taken whole by the user:
  the Freelancer's Guild, screen 4 in `h3_ui::market` (`Screen::Sell`, the hero's army and its
  lots, kind 0's buttons 16 and 17 for M7's town guild); `h3_map_view::market` with the
  creatures' numbers (`market::Numbers`); a slot's right press its creature dialog held;
  `MarketAnswer::Sell` through `crate::market_play` on `Notice::Trade`, `Notice::Market` left for
  the Black Market; no engine change, no question; 38 recordings exact twice,
  `guild.window.txt` exact; design §6.38). **T6d3** cut by the user at its start 2026-12-21 by
  screen: **T6d3a done** 2026-12-21 (the Black Market: screen 2 in `h3_ui::market` with the stock
  and its prices, the town's Artifact Merchants' parameters for M7; `MarketAnswer::Buy` through
  `crate::market_play` on `Notice::Trade`, an entry's right press its artifact's box held; no map
  market left on `Notice::Market`; MCL-Q227 answered (a): a refused purchase leaves the window as
  it was; the purchase's SoD combination question `MCL-STUB-111`; 28 recordings exact twice,
  `black.window.txt` exact; design §6.39). **T6d3b done** 2026-12-21 (screen 3, a town's
  artifact sale: `Screen::SellArtifact` in `h3_ui::market`, laid out by `h3_map_view::market` from
  `artifact_sales` and the hero's worn positions (`hero::engine_worn`); T-20 the place shown in
  play, the original's labels under `Bugs::Original`; MCL-Q228 (a): SoD's fifth misc position not
  shown; 47 recordings exact twice from a Dungeon's Marketplace (`market-merchants`); `MCL-STUB-7`
  narrowed to a window with no screens; design §6.40): **T6d done**. **Next: T6e** the Hill Fort
  (offer a cut at its start if it grows). Left for M7 (sub2's inbox): a Conflux's Marketplace has
  no button 18 in the original, ours shows it.

## Inbox (done by T6g, 2026-12-22)

- 2026-12-21 (the adventure lane, E12 T35, `adventure/e12-t35`, `cross-lane` with the user's
  consent (E12 decision 79); **for you when you build the view of the world (`MCL-STUB-109`);
  nothing to change now**): ADV-QUIRK-88 (`quirk.adventure.world_view_hero_hides_object`,
  fix-optional). Under `faithful` (on) a `WorldViewed` view's `sights` hold at most one a tile: a
  hero stands for its tile and hides the object beneath (the original's, D-99). Under
  `strict-fixed` (off) a hero's tile may hold two sights, the object's (a mine, a town) then the
  hero's, in that order (VCMI's object list): a drawing keyed by tile must not assume one sight
  a tile. The wire's shape is unchanged (v147).

- 2026-12-17 (the adventure lane, E12 T34b, `adventure/e12-t34b`, `cross-lane` server; **for
  you to build: the view of the world**): **protocol v147**. View Earth and View Air are cast:
  listed, accepted without a target at their cost, and each tells its caster's owner alone
  `AdventureEvent::WorldViewed { hero, spell: WorldSpell, mastery, view: WorldView }` after its
  `SpellCast` (ADV-INF-010, -011). The view (`wire::game::world`) holds only what the viewer's
  team has not explored: `sights` (a symbol a tile: `SightKind::Pile`, `Mine` with their
  resource, `AbandonedMine` (the original's wood-pile symbol, `ADV-QUIRK-87`), `Artifact`, `Hero`,
  `Town`, each with its owner's colour or none); at Expert View Earth `grounds`/`ground` (each
  unexplored tile's terrain, road and river, packed as the views' tiles) and `flat` (the flat
  objects by type, anchor and masks); and `pictures: WorldPictures` when the session has the
  map's pictures (each shown tile's record whole in `palette`/`tiles`, the decoration standing
  there and the flat objects of the file in `objects` with their `templates`, in the map's
  order), kept by nobody. Nothing lasts: the fold changes nothing. The original's screen
  (`view_world_draw` 0x5FC4C0, E12-log T34a): black, then the explored map as usual and the shown
  ground, then the symbols (`VWsymbol.def`). Lifts `MCL-STUB-109` (play's notice); the minimap
  once after with the mines, heroes and towns (design note §48). Your comments naming
  `ADV-STUB-19` (`cast_play.rs`, `notice.rs`, `casts.rs`) are stale.
  *(Taken verbatim from the lane's inbox at T6d2, 2026-12-21: `MCL-STUB-109` is this
  sub-lane's; not queued yet, to plan after T6.)*

## Tasks (moved at M6 T6h, 2026-12-22)

### E24 M6 T6 — the other visit windows

- **Scope:** a Shipyard's boat (ADV-SHY-002, `AdventureCommand::BuildBoat`), a market
  (GAM-DEC-011; the inbox's E09 T58b note: a town's artifact sales), an Altar of Sacrifice with
  its level-ups drawn over it (GAM-DEC-012; the inbox's E08 T134a note), a Hill Fort
  (GAM-DEC-013, `hill_fort_dialog_proc` 0x4E8850), a University (GAM-DEC-006; the inbox's E09
  T59b1 note: a town's Magic University opens it too), a map Tavern (GAM-DEC-010,
  `map_tavern_hire` 0x4D7890); each built so that the town screen hosts the one it shares (the
  market, the Shipyard, the University, the Tavern: the parallel plan); read, recorded and
  compared. Likely cut at its start.
- **Cut at its start with the user (2026-12-16), by window, the four the town shares first (M7's
  T6e waits on them):** **T6a** the Shipyard's boat dialog (the map's and the town's:
  `shipyard_dialog_create` 0x5D1EF0, `visit_shipyard` 0x49E2E0, `town_screen_proc` 0x5D3711;
  `OfferKind::Boat` answered by `AdventureCommand::BuildBoat`, the town's `TownCommand::BuildBoat`
  hosted by M7); **T6b** the University (the map's and a Conflux's Magic University:
  `university_dialog` 0x5EF500 with its flag, `DecisionView::University`); **T6c** the map Tavern
  (the tavern dialog 0x5D7EC0 shared with the town's, its Thieves' Guild button at level 0, the
  inbox's 2026-12-10 entry); **T6d** the market (its five screens; cut again at its start);
  **T6e** the Hill Fort; **T6f** the Altar of Sacrifice with its level-ups (cut again at its
  start). Each piece read, drawn in `h3-ui` where the town shares it, recorded exact and put in
  play by one worker agent; each shared one's entry told in `../QUEUE-ARCHIVE.md`'s inbox as it merges.
  **T6a and T6b taken together** by the user for the session of 2026-12-16 (one branch,
  `map-client/e24-m6-t6ab`, two parts: the Shipyard first).
- **T6c** (the map Tavern) and **T6d** (the market): their cuts and pieces in full in
  `QUEUE-ARCHIVE.md` ("Tasks (moved at M6 T6e, 2026-12-22)").
- **From T6e on in parallel** (the user's instruction of 2026-12-21): one builder and one branch a
  task, each with its own ids (the HANDOFF), an integrator merging them one after another. **T6e**
  the Hill Fort (`map-client/e24-m6-t6e`); **T6f** the Altar of Sacrifice with its level-ups
  (`map-client/e24-m6-t6f`). Two tasks added:
  - **T6g** (`map-client/e24-m6-t6g`, **done** 2026-12-22: design §6.46, §6.47, the log's "M6 T6g")
    the view of the world: View Earth and View Air cast from play's book
    (`AdventureEvent::WorldViewed`, protocol v147), the original's screen read, drawn, recorded and
    played in place of `Notice::World`; `MCL-STUB-109` lifted, `-120` and `-121` new.
  - **T6h** (`map-client/e24-m6-t6h`) the combination's question after a gain (a purchase, a
    pickup, a reward: `MCL-STUB-111`) and the right presses over the army dialog's creature dialog
    (`MCL-STUB-101`).
- **Acceptance:** each in play in place of its notice (`MCL-STUB-7` lifted when none is left of
  M6's); their recordings exact; each shared one's entry told in `../QUEUE-ARCHIVE.md`'s inbox.
- **Depends on:** T1, T2 (done). **Status:** **T6a and T6b done** 2026-12-16 (design §6.31,
  §6.32; the log's "M6 T6a", "M6 T6b"; MCL-Q221 answered (a) and built); **T6c1 done**
  2026-12-17 (design §6.33, §6.34); **T6c2 done** 2026-12-17 (T6c2a, T6c2b; design §6.35,
  §6.36): **T6c done**; **T6d1 done** 2026-12-18 (`map-client/e24-m6-t6d1`: the Trading Post;
  design §6.37, the log's "M6 T6d1"); **T6d2 done** 2026-12-21 (`map-client/e24-m6-t6d2`: the
  Freelancer's Guild; design §6.38, the log's "M6 T6d2"); **T6d3a done** 2026-12-21
  (`map-client/e24-m6-t6d3a`: the Black Market's screen 2; design §6.39, the log's "M6 T6d3a";
  MCL-Q227 answered (a), `MCL-STUB-111` the purchase's combination question); **T6d3b done**
  2026-12-21 (`map-client/e24-m6-t6d3b`: the town's screen 3, an artifact sale, read, drawn and
  recorded from a Dungeon for M7; design §6.40, the log's "M6 T6d3b"; MCL-Q228 answered (a)):
  **T6d done**; **T6e done** 2026-12-22 (the Hill Fort; design §6.41, the log's "M6 T6e"; MCL-Q229
  to MCL-Q231 answered (b)); **T6g done** 2026-12-22 (the view of the world; MCL-Q245 to MCL-Q248
  answered as built, MCL-Q249 (b) queued below); **T6f done** 2026-12-22 (the Altar; design §6.43
  to §6.45, the log's "M6 T6f"; MCL-Q235 to MCL-Q239 answered and built; `MCL-STUB-115` new);
  **T6h done** 2026-12-22 (the combination's question after a gain and the creature dialog's right
  presses; design §6.48, §6.49, the log's "M6 T6h"; `MCL-STUB-111` and `-101` lifted, `-125` and
  `-126` new; MCL-Q255 answered (a), as built): **T6 done.**

## Moved at M6 T8 (2026-12-22)

### E24 M6 T7 — a whole game

- **Scope:** a hot-seat game that opens each of M6's windows through play, headless by a script
  and in the window by hand (as M5 T7: `h3_map_client::script`, `play --by-hand`), every command
  the engine's.
- **Acceptance:** the exit's game (the epic's M6 section).
- **Depends on:** T1 to T6 (done). **Status:** **done** 2026-12-22 (`map-client/e24-m6-t7`: T7a the
  script, T7b by hand in the window; design §6.55, the log's "M6 T7a" and "M6 T7b").

- 2026-12-22 (this lane, E24 M8 T9 fm2, **#1770**; **for `map-client-sub1`, with M6's closure**): the
  review's R4-4 (what is open as the viewer's own time runs out) is not fixed on M8's side: your
  `f8b1e8bba` (`map-client/e24-m6-t8-host`) fixes it whole (`dialogs::Attended`), the town screen, the
  hero screen and the host's dialogs too; it closes M8's finding when it merges. A trial merge of
  that branch with B conflicts in five files: `play.rs` (keep both mod lines), `play/tests/town.rs`
  (`with_drawn` as the base, `with_game` on it), `town_play.rs`'s `tick` (yours, with its tavern pass
  and fm2's `list_moved` check kept), `h3-map-view`'s `timeline/tests.rs` and `docs/stubs.toml`.
  *(Closed by M6's closure, T8, 2026-12-22.)*

### The profiles' next pass — MCL-Q249 (b)

- **Scope:** under `strict-fixed` (without `ADV-QUIRK-88`) the view of the world shows an explored
  tile's object and the hero over it both, as it does an unexplored one's: the window is given the
  game's profile (`GameManifest::profile`'s quirks) and play's own sights keep the object's symbol
  under the hero's. Where: `h3_map_view::world` (`world::told` and the sights of the viewer's own
  view), `crate::world_play` (`Hosted::open`); design-m6 §6.47.
- **Acceptance:** tested in both profiles; `faithful` unchanged (`h3map.py world --drawn` the same).
- **Depends on:** T6g. **Status:** done 2026-12-23 at T9 (`map-client/e24-m6-t9-rest2`).

### E24 M6 T9, the second pull request — the facts, the chat

- **Scope:** what T9 left to an engine or wire change the user agreed to (2026-12-22), and the exchange screen's
  chat, joined with what else of the review list was open (`map-client/e24-m6-t9-second`, protocol v166): all
  built but `MCL-STUB-142`, which waits for MCL-Q264 (`map-client/e24-m6-t9-swap`) and leaves this pull request.
  T9's five joined parts: done 2026-12-23 (the log's "M6 T9" entries).
- **Acceptance:** each as the original's, its stub gone; `h3map.py drawn` unchanged but where it says so.
- **Depends on:** `map-client/e24-m6-t9`. **Status:** done 2026-12-23 (the gates in the log).

### E24 M6 T9's rest — a drop onto a combination with both backpacks full, the network host's start question

- **Scope:** the original's swap with nothing lost: the artifact on, the combination on the cursor until it has a place,
  nothing sent before: one engine command, all of it or none, the read with the same list, the replay format's step
  (`MCL-STUB-142`, MCL-Q264). The wire tells a new game's artifact bonus's owner which artifact it was, so that a
  network game's host is asked (`MCL-STUB-148`, MCL-Q265 (1)). Both on `map-client/e24-m6-t9-swap`, which holds a draft
  of the read, not built.
- **Acceptance:** both backpacks at 64: the drop, the combination to each place the original lights, back onto its
  position, every close, the turn's time running out with it held, a refusal leaving both heroes as they were.
- **Depends on:** `map-client/e24-m6-t9-second`. **Status:** done 2026-12-23 (design-m6 §6.68, §6.69; protocol v167).

## The inbox's finished items (moved 2026-12-28, M6's closure: each looked at)

**The results.** Visions' popup, the heroes' quick view and Disguise's stacks are drawn since M6 T9 (design-m6 §6.58:
`popup_play`, `GameQuery::Monster`, `HeroInfo::quick`; the owner's own disguise MCL-Q291 (a)), one creature named in the
singular with them (MCL-Q200); the specialists' Upgrade is built (§6.71); MCL-Q185, R4-4 and the message box's API are for information, all in the code.

- 2026-12-23 (`map-client-sub1`, E24 M6 T9, `map-client/e24-m6-t9`; **for M8, nothing to do**): **MCL-Q185** is
  answered (a) by the user: the menus' music plays on in the network lobby, as built. Do not ask it again; take it
  off the HANDOFF's open questions when you next edit them.
- 2026-12-22 (`map-client-sub1`, E24 M6 T8, the user's answer to MCL-Q200; **for the adventure screen's
  monster popup with Visions**, `GameQuery::Monster`, protocol v144): once Visions tells the number, one
  creature is named in the singular; without it the size word and the plural, for one too. The names:
  `h3_map_view::creature` (`singular`, `plural`); the hint's and the questions' size words stay as they
  are (pinned: `hover/tests.rs`, `asks/tests.rs`).
- 2026-12-22 (`map-client-sub1`, E24 M6 T8, `map-client/e24-m6-closure`; **for this lane, M8 T9**): the
  review's **R4-4 is closed** by M6's closure (what is open as the viewer's own time runs out:
  `dialogs::Attended`, design-m6 §6.50, §6.56; played, `turn-ends.window.txt`): your HANDOFF can drop it.
- 2026-12-16 (the adventure lane, E12 T33, `adventure/e12-t33`; **for you to use when you
  choose; no protocol change**): Disguise on the hero quick view (ADV-INF-008). Another player's
  disguised hero's `HeroInfo::quick` now carries its stacks disguised (every stack the army's most
  valuable type, at Expert the owner's faction's best; from Advanced each count 0, at level 1 the
  first word), to every other team and, under `ADV-QUIRK-83` (on in `faithful`), to the owner's
  allies, whose army by slot is then withheld (`slots: false`) except while their open meeting
  holds the hero (the view true then). Told by `HeroGlanced` as before (the cast, a recast, the
  new day's clear). **A-72, `ADV-QUIRK-85`** (harmless, not reproduced): the original shows the
  owner its own disguised hero's popup disguised too; the engine builds no quick view for the
  owner. A faithful client may draw it with `h3_game::shown_stacks((core, part), (army,
  disguise, faction), level)` from the own hero's army, its `DaySpells::disguise` (v142) and the
  owner's faction (TWN-SET-001's resolved choice; read only at Expert, none for a player without
  one), at the level the original's popup uses for the owner (2).
- 2026-12-16 (the adventure lane, E12 T32, `adventure/e12-t32`, `cross-lane` with the user's
  consent; **changed in your crates (four reads), and for you to use when you choose**): the hero
  quick view, **protocol v146** (ADV-INF-007): another player's hero's right-click popup has its
  view in `HeroInfo::quick` (`wire::game::HeroQuickView`: `level` 0 nothing (the fringe:
  `tile_click_path` 0x40A6A8 sends an unexplored tile to `object_popup_text`), 1 the stacks packed
  with their words, 2 the counts too and `QuickFacts` (primary skills, spell points, morale and luck
  unclamped: the display's clamp yours); `army` the team's by slot), kept by `HeroGlanced` and its
  `HeroStackGlanced` stacks. `HeroInfo::army` is gone: an ally's army is `quick.army`; your four
  reads moved (`h3-map-client`'s `army.rs`, `h3-map-view`'s `hero.rs`, `creature.rs`,
  `town/played.rs`, and `tests/town_played.rs`). Disguise's stacks come with E12 T33.
- 2026-12-16 (the adventure lane, E12 T31, `adventure/e12-t31`; **for you to use when you choose**):
  Visions' monster popup has its engine and wire: **protocol v144**'s `GameQuery::Monster { hero,
  at }` → `GameAnswer::Monster { glance: Option<MonsterGlance> }` (`count`, `answer`: `Fight`,
  `Flee`, `Join`, `JoinForGold { price }`; `h3_game::monster_glance`, ADV-INF-006; E12 design
  §44). The original's `monster_popup` 0x417150 asks it for the screen player's **selected** hero
  only (the state keeps none: the client names it); `None` means the ordinary popup (the creature
  and its count's word, ADV-FOG-006). Batch MOB-1's row 5 recorded the window's lines (GENRLTXT
  245 whole with the fee, then the count and name: `experiments/results/E12-batch-MOB-1e.md`).
  On Easy in `faithful` the answer leaves out the visit's Diplomacy raise (`ADV-QUIRK-82`).
- 2026-12-04 (`map-client-sub1`, E24 M6 T1a, `map-client/e24-m6-t1a`, `cross-lane`; **for your
  next merge of `master`: an API change in `h3_ui::message`**): the battle's and the map's message
  boxes are one (`h3_ui::message`; `h3_view::message` its re-export) and the battle's stats dialog
  is `h3_ui::stats`. `message::layout` takes the battle's signature, `(layout, (medium, small),
  text, style, picture, (player, bugs))`: the map's callers pass `(font, font)` and `None`; the
  map's `[message]` names `spell_pictures`, `resources` and `cursor` too; `Open` runs on
  `h3_ui::input` (a click draws its button up first; `let_go(None)` never lets a button the mouse
  holds go). The map's frames as kept (`h3map.py drawn`).

- 2026-12-22 (the adventure lane, E12 T46, `adventure/e12-t46`, `cross-lane` with the user's
  consent, E12 decision 92; **yours to draw, when you want it**; for `map-client-sub2`, whose
  creature dialog it is; **built** 2026-12-28 before M6's closure, design-m6 §6.71, but for the Kingdom Overview's page,
  `MCL-STUB-7`'s): Gelu's and Dracon's Upgrade button away from a town. The engine's command is
  `Manage::Upgrade { hero, slot, target }` (protocol v156, GAM-MAN-004), refused `NoUpgrade` or
  `CannotPay`; the offer is `h3_heroes::upgrade_specialty(details, core)` with its
  `upgrade_target(core, creature)`, the price `h3_towns::upgrade_price`, the button disabled when
  the treasury is short, the question and its pictures the town's (`creature::Upgrade`). The
  original offers it over a stack of the screen's hero in the hero screen (0x4DDA3F, a garrison
  hero's too), of each own hero in the meeting (0x5AF459), of the row's hero on the Kingdom
  Overview's heroes page (0x51F02A) and of the hero's row in the army dialog and the garrison's
  exchange (0x5D4D21); never over the group's, the garrison's or an ally's (the engine refuses
  `AllyHero`), nor on a right click (survey `E09-hero-buildings.md` §8.5). `creature::upgrade`
  returns `None` there today, so nothing drawn changes until then.

## `map-client-sub1`, the last task: done entries (moved 2026-12-29, verbatim)

### L1 — The visits that tell nothing

- **Scope:** each class of the table below tells its find: its box with its picture and text, its gain on the resource bar and the hero's
  panel at once, its sound; the empty ones' boxes too. The two stubs beside it (`MCL-STUB-23`, `-25`). Probably two or three tasks:
  the way of telling with the safety net, then the classes in groups.
- **Question to settle first:** which milestone's recordings show each box (of the `find-…` sequences in
  `clients/map/sequences.toml`, `find-garden`, `find-shrine` and `find-witch-hut` by their names; none for the others), so that each is compared with the original and only the rest recorded anew, each with its sound.
- **Acceptance:** each class's box recorded and compared, exact twice; the bar equal to the engine's treasury after every visit, in play and over a
  server; no hidden information (another player's visit tells what it told before); the ledger's rows; a window game that visits them.
- **Status:** in progress (`map-client/e24-last-l1`).

The entry as it came (moved from the lane's inbox, 2026-12-28):

- 2026-12-28 (E22's session, the server lane, from the user's hand test of the Windows client package built from
  89ef0a8b8, a single game; **a bug of the map's play, for you; nothing changed in your paths**): in the user's words,
  "The resource bar does not update when visiting a water wheel (probably applies to other visitables too)." It applies to them too.
  **The engine's treasury is right, the map's bar stays too low**, by all that was missed and through later told gains
  (they add to what is shown), until the next turn's start or a town screen's close. Purchases read the session's view
  (`town_play::kingdom_bar`, `recruit_play`), so none is refused (read, not run).
  **Why** (class numbers the original's): `engine/visits.rs`'s `shown` has no branch for these classes. Then
  - (a) *entered* (109, 55, 39, 105): `laid_live`'s net (M5 T8, F3, R3-5) lays `Told::Levels { gain }`, and
    `timeline.rs`'s `Loop::tell_found` drops it: its branch with no box calls `self.gain(found.gain)` only inside
    `if !found.levels.is_empty()`. So `E24-design.md`'s "gives the panels what its events give at once" is not so.
  - (b) *taken from beside* (12, 29, 82, 86, 81, 93, 101's artifact): `told` gives `Told::Taken`, which holds no gain
    (the hero's skills still come, by `Gain::shown`).
  - (c) *an artifact alone* (22, 105), a skill or a spell alone, a Magic Well: `gain()` counts none, so no find at all;
    the hero's panel keeps its old skills or spell points.

  | Class | Gives | In play | The original's (`map.toml`) |
  |---|---|---|---|
  | 109 Water Wheel; 55 Mystical Garden | 500 or 1 000 gold; 5 gems or 500 gold | (a) | `visit_water_wheel`; `visit_garden` |
  | 39 Lean-to; 105 Wagon | a resource; a resource, an artifact or nothing | (a); (a) or (c) | `visit_lean_to`; `visit_wagon` |
  | 12 Campfire; 29 Flotsam | a resource and gold; wood and gold or nothing | (b) | `visit_campfire`; `visit_flotsam` |
  | 82 Sea Chest | 1 500 gold, 1 000 and an artifact, or nothing | (b) | `visit_sea_chest` |
  | 86 Survivor; 93 Spell Scroll; 101 with an artifact | an artifact | (b), only the box missing | `visit_shipwreck_survivor`; `visit_spell_scroll`; `visit_treasure_chest` |
  | 81 Scholar | a primary skill, a skill or a spell | (b), only the box missing | `visit_scholar` |
  | 22 Corpse | an artifact (backpack full: 1 000 gold) or nothing | (c); the gold (a), from beside: never told (read) | `visit_corpse` |
  | 49 Magic Well; 88 to 90 Shrines; 113 Witch Hut | spell points; a spell; a skill | (c) | `visit_magic_well`; `visit_shrine`; `visit_witch_hut` |

  **Each one's ADVEVENT box is missing too**, the empty ones' with them (`finds.rs` has `Well`, `Shrine`, `WitchHut`,
  which `visits.rs` never makes). The Windmill (112) and the piles (79) are told. Not checked: 62, 83's reward, 111.
  **Reproduced** headless without the original's files (throwaway tests, not committed; a play-level one needs them): each
  class visited in a `GameSession`, its record given to `visits::lay` (109: `ResourceGained` 500, `Levels` with 500; 12:
  400 gold and 4 wood, a bare `Taken`); `Loop` with a boxless find of 500 on 10 000: bar 10 000, after a told 100 more
  10 100; with a level-up or a box 10 500. `tests/engine.rs` pins the Wagon's `Levels` only at `visits::lay`.
  **No stub covers it** (`MCL-STUB-17`, the nearest, is lifted since M5 T9c3; `E24-archive.md` names only the Scholar's and
  the Scroll's boxes as passed over): build it or register one. **Proposed:** each class's find with its box and gain as
  the original's. As a safety net, `tell_found` gives `found.gain` without levels too, `Told::Taken` holds its gain, and
  after a visit that told nothing the bar is set from the engine's treasury. **Sounds:** none seen missing by reading:
  the visit's (`[map.sound]` `visits`) and the pickup's are played before and apart from the telling.

- 2026-12-23 (`map-client-sub2`, E24 M7, `map-client/e24-m7-answers`; **for the task that builds the quest log**
  (`MCL-STUB-103`, no milestone's yet)): the user's answer MCL-Q331 (b): the Quest Log of an ally's garrison
  hero's screen opens the **ally's** quests (`quest_log_open` 0x52E430 with the hero's owner, 0x4DD5BB), told by a
  query while a hero of the player's visits that town, as TWN-VEW-009 tells the hero (`cross-lane`;
  `docs/06-security.md`'s "Not shared" amended with it). It lifts `MCL-STUB-220` with `MCL-STUB-103`.
- 2026-12-22 (the ai lane, E31 T7e, AI-Q100; **for `MCL-STUB-5`, for your planning; nothing
  blocks**): the fair variant is the game's default computer player and the faithful original a
  game's option (AI-Q22, decision 3). Your stub's text and our entries of 2026-11-25 and
  2026-12-08 name `h3_game::computer::choose` and `h3_battle_ai::choose`, which are the faithful
  one's. When you lift `MCL-STUB-5`: host the computer colours with
  `h3_sim::computer::Host::new(seed, players, &seats, variant)`, `variant` the game's option or
  `Variant::default()` (fair), one for the game's life, kept in the save with each computer's
  `Memory`; `Seat::Neutral` in the same variant, so that the unowned sides (`host.rs`, `sides`)
  are played by it too (`h3_sim::computer::fight(variant, …)`: `choose_fair` or `choose`). A
  computer attacking a human (`MCL-STUB-13`) is a battle side of the same host. Auto Combat's
  sight for a human's side is your own decision and stays. A turn's cost: at most 50, 160, 200 and
  300 ms on average on S, M, L and XL, no turn past 1 s (ADR-0030 point 13).
- 2026-12-21 (`map-client-sub2`, E24 M7 T8c, `map-client/e24-m7-t8c`; **for you, when you plan
  the adventure screen's next work**): the user's hand test of kit `m7b`, part 8 (the shell, a
  hot seat on a shipped map): a right press on the hero list's and the town list's rows shows no
  quick view, nor one on the adventure map's objects ("probably a known gap"). Not M7's; no task
  of E24 holds them today. The facts are there for heroes (`HeroInfo::quick`, protocol v146, your
  inbox's 2026-12-16 entry of E12 T32); the original's `tile_click_path` 0x40A6A8 sends a right
  press to `object_popup_text`.
- 2026-12-08 (the ai lane, E31 T5c, `ai/e31-t5c`; **the host for `MCL-STUB-5`, for your
  planning; nothing blocks**): the original's computer seats of a game have one host type,
  `h3_sim::computer::Host` (your crate depends on `h3-sim` already): `Host::new(seed, players,
  &[Seat::Player(colour), …])` hosts each named colour with its memory and its seat stream under
  `seed` (`Seat::Neutral` too would play the unowned battle sides by the original's battle AI, as
  the system actor), `next(&state, &rules)` gives the next `(Actor, GameCommand)` of a hosted seat
  (a battle side it owns first, then each hosted colour's `h3_game::computer::choose`: its turn,
  its open decisions in any player's turn), `None` while none has one (a human is to move); apply
  it and ask again; `restarted(seed)` for a new game, `memory(colour)` for a save (ADR-0030 point
  5: a loaded game starts it empty). `AdventureEnv::with_computers` is its user in `h3-sim`
  (`settle`: a handed Ballista turn of a human's side answered first, then `next` until a human is
  to move). The faithful player: its turns take about 10 ms on a 36 × 36 map and about 300 ms on
  an XL map with eight computers in release (debug ten times more).
- 2026-12-06 (the adventure lane, F5, `adventure/f5`, `cross-lane` with the user's consent (ADV-Q69); **for your planning, MCL-Q87 (b) and MCL-Q39 (a)**): protocol v112: `AdventureCommand::Walk { hero, path }` beside `MoveHero` (its first step at once, the rest stepped by the server, `SystemCommand::Step`), a walk in progress the owner's decision (`Decision::Walk { hero }`, `GameEvent::WalkOpened`; `DecisionClosed` after its last step or its stop), stopped by `Answer::Stop {}` (on a pass node, a flyer over water or an object or a water walker on water, the walk goes on to the next tile the hero may stand on: ADV-MOV-013); `AdventureEvent::HeroStepped` carries `points` (the hero's points left after the step, `Some` for its owner alone; MCL-Q39 (a)). `MCL-STUB-24` can be lifted once the server streams walks (the server lane's inbox); the client keeps the destination and builds the route again after a stop (ADR-0017 point 12). Changed in your crate (`cross-lane`, the build only, no behaviour): `notice.rs` (`Notice::of` none for a walk; `closing` its `Stop`), `engine/played.rs` (`HeroStepped`'s pattern with `..`), `tests/engine.rs` (`points: None` in six literals).
- 2026-12-05 (the town lane, E09 T74, `town/e09-t74`, docs only; **for your planning, nothing blocks**): E09 increment 8 (design note `docs/epics/E09-design.md` §147, §153) gives the map client the puzzle map as a projection (T81): the count, the uncovered pieces and, for each view tile under no covered piece, its terrain and the non-flat objects' pictures, **by its place in the view; never its map coordinates and never the Grail's mark** (decision 284, the user: the place can only be inferred), so the window draws from the projection alone; the pieces' order and rectangles per faction are the town part's (T77a). Also: a dug Hole is an added object (T82); Town Portal's destinations at Advanced and Expert come from `legal_cast_targets` (T78); the Castle Gate's targets from the listing (T79); `ObeliskVisited` and `Dug` are new events.
- 2026-12-01 (the adventure lane, E10 T5; **a box and a screen of the original's, for your
  clients**): batch GAM-1 (survey `E10-teams.md` §10.1). (1) `ADV-QUIRK-62` (E10 decision 30): a
  human defeated in its own turn (GENRLTXT 96, `PlayerDefeated` told while it acts) keeps its map
  with End Turn alone until it presses it; the engine has already passed the turn (decision 19),
  so the client keeps the map before showing the next turn (row GAM-1-7). (2) Before a computer's
  siege of a human's town the original shows GENRLTXT 48 (a town under attack) to the town's owner
  (row GAM-1-8); no engine event names it: the battle's start does.
- 2026-11-25 (the ai lane, E31 T2a, `ai/e31-t2a`; **the entry point for `MCL-STUB-5`, for your
  planning**): the original's computer player is `h3_game::computer::choose(&GameState,
  &GameRuleset, PlayerId, &mut Memory, &mut Rng) -> Option<GameCommand>` (ADR-0030 point 2):
  one command a call, which the host applies as `Actor::Player(player)` and then calls again,
  for every computer colour each time the game changes (it answers that colour's open decisions
  in any player's turn; `None` outside its turn, while another player's level-up holds the game,
  and for a battle). A battle's computer side is the host's: `h3_battle_ai::choose(battle,
  rules.battle(), side, rng)` as the colour's `GameCommand::Battle`, for the side it owns while
  that side is to act (`OpenBattle::owners`, `side_to_act`). The host keeps one
  `h3_game::computer::Memory` per computer colour (a plain value: `Memory::encode` / `decode` for
  a saved game, ADR-0030 point 5) and a stream of its own per colour (never the game's; e.g.
  `Rng::for_stream(seed, StreamId::seat(index))`). A turn ends with the policy's `EndTurn`.
  `h3_sim::computer::play` is a host of every colour to read (`crates/h3-sim/src/computer.rs`).
  As of T2a a computer hero does nothing but its town's garrison moves (each hero done at once,
  `AI-STUB-2` until E31 T2i and T2j), and its decisions take `default_answer`; the commands are
  legal on every shipped map. For M4's review item 6 (how the original shows a computer's turn):
  `ai_hero_turn` 0x5261F0 selects and centres the hero when the viewer sees its tile or a
  neighbour and neither Blackout Computer nor a network game hides it (survey
  `E31-computer-player.md` §1.3 step 3).

## M8's closure (moved 2026-12-30, verbatim)

### The tasks' record of the queue's head

**M8** refined with the user
at T0 (2026-12-05): its scope, decisions, exit and task cut in the epic's M8 section. T1 cut in two by
the user at its start (2026-12-05): T1a (the inventory, design §8.2) done with T2a (the ADR draft,
accepted the same day) in one docs pull request; T1b (kept whole by the user) done 2026-12-06; T2b done 2026-12-07 (T2b1, T2b2, T2b3a, T2b3b1 2026-12-06, T2b3b2 and T2b3c 2026-12-07; its entry in `QUEUE-ARCHIVE.md`); T2c cut in three by the user at its start (2026-12-07): T2c1 done 2026-12-07 (its entry in `QUEUE-ARCHIVE.md`); T2c2 cut in two by the user at its start (2026-12-08): T2c2a done 2026-12-08, T2c2b (kept whole by the user) done 2026-12-08 (their entries in `QUEUE-ARCHIVE.md`); T2c3 cut in two by the user at its start (2026-12-08): T2c3a done 2026-12-08 (its entry in `QUEUE-ARCHIVE.md`), T2c3b (kept whole by the user) done 2026-12-08: **T2c done** (T2c's entry in `QUEUE-ARCHIVE.md`). T3 (the wire's gaps) cut in five by the user at its start (2026-12-08; design-m8 §8.11): T3a (the decision views, the session's `GameDecision`) done 2026-12-08; T3b (the map's texts and a guards' question's first stack, kept whole by the user) done 2026-12-08; T3c (a hero's facts, kept whole by the user, the session's `GameFacts`) done 2026-12-08; T3d (an own hero's army, kept whole by the user, the session's `GameArmies`) done 2026-12-09; T3e cut by the user at its start (2026-12-09): T3e1 (an own hero's details, the session's `GameDetails`; `Told::Ended` retired) done 2026-12-09, `SRV-STUB-10` deferred until a view needs it: **T3 done**; T4 (a headless client of a whole game) cut in three by the user at its start (2026-12-09; below): T4a done 2026-12-09, T4b and T4c (each kept whole by the user) done 2026-12-09: **T4 done** (its entry in `QUEUE-ARCHIVE.md`); T5 (the window's live play) cut in three by the user at its start (2026-12-09; below): T5a done 2026-12-09 (its entry in `QUEUE-ARCHIVE.md`), T5b cut in two by the user at its start (2026-12-10; below): T5b1 done 2026-12-10 (its entry in `QUEUE-ARCHIVE.md`), the user's addition T5b3 (kept whole by the user at its start) done 2026-12-10 (its entry in `QUEUE-ARCHIVE.md`), T5b2 cut in three by the user at its start (2026-12-10; below): T5b2b and T5b2a done 2026-12-10 (their entries in `QUEUE-ARCHIVE.md`), T5b2c cut in four by the user at its start (2026-12-10; below): T5b2c1 and T5b2c2 (kept whole by the user) done 2026-12-10, T5b2c3 cut in three by the user at its start (2026-12-10; below): T5b2c3a done 2026-12-10, T5b2c3b and T5b2c3c (each kept whole by the user) done 2026-12-11: T5b2c3 done; T5b2c4 cut in two by the user at its start (2026-12-14): T5b2c4a done 2026-12-14, T5b2c4b (kept whole by the user) done 2026-12-14: T5b done (its entry in `QUEUE-ARCHIVE.md`); T5c cut in three by the user at its start (2026-12-14; below): T5c1 done 2026-12-14, T5c2 (kept whole by the user) done 2026-12-15, the agent's addition T5c's check done 2026-12-15, T5c3 (kept whole by the user) done 2026-12-15: **T5 done** (its entry in `QUEUE-ARCHIVE.md`); T6 (battles over the wire) cut in three by the user at its start (2026-12-15; below): T6a done 2026-12-15, T6b cut in three by the user at its start (2026-12-15; below): T6b1 done 2026-12-15, T6b2 done 2026-12-15, T6b3 done 2026-12-16: **T6b done**; T6c (kept whole by the user) done 2026-12-17: **T6 done** (its entry in `QUEUE-ARCHIVE.md`).

### E24 M8 T10 — the review list's known differences made the original's (**done** 2026-12-23)

Its 19 items built the night of 2026-12-22 (the entry in `QUEUE-ARCHIVE.md`; design-m8 §8.55 to §8.60, the log's
"M8 T10" entries), and the user's answers of 2026-12-23 after it (the task bar's flash, no shield in a server's game, an
ally's town screen from afar). Left of it, each a stub: a town's own window open as a view opens (`MCL-STUB-93`) and the hero in
an ally's garrison (`-86`). Never compared: the audit's
table (d) for M8; the kit `m8-net` settles most.

### E24 M8 T11 — the others' turns shown at the start of one's own (**done** 2026-12-24)

The user's design (MCL-Q336), built the night of 2026-12-23 (its entry in `QUEUE-ARCHIVE.md`; design-m8 §8.64);
amended 2026-12-28 (MCL-Q193: attacked while waiting, the walks missed so far come before the battle).

### E24 M8 T9 — the closure (left: the user's part)

T7 and T8 are done (2026-12-22; their entries in `QUEUE-ARCHIVE.md`), and of T9 the review by seven
reviewers and its fixes (design-m8 §8.51). Left, in this order:

- **The user reads M8's review list** (the epic's "Review lists": 44 items, ten marked) and answers the
  questions it names; what changes is cut with the user.
- **The hand tests** on the user's PC: the kit `m8a` (two windows on a local server from the main
  menu, the milestone's exit) **played to its end 2026-12-22** (the log), a second look at its fixes left; and `m8-net` (two originals: 31 shots, against which T7c's to T7e's
  screens are then compared).
- **R4-4** (what is open as the viewer's own time runs out) with the sub-lane sub1's `f8b1e8bba` (the
  inbox); its look in the hand test after that merge.
- **M8 archived** (`E24-archive.md`) with its review list, the README's E24 row (a `shared/` pull request).

### The inbox's finished items, each looked at

- 2026-12-23 (`map-client-sub1`, E24 M6's hand kit `m6b`, `map-client/e24-waiting-view-fix`; **M8's code, mended here;
  one open question of yours**): another player's walker stayed lifted after its walk in a server's view, so it was drawn
  over the viewer's own hero chosen in the list and vanished at a click on the minimap. It goes back on its tile at its
  walk's end and at each move of the view (`Loop::rested`, `Loop::put_back`; design-m8 §8.24). Mended here because the kit
  shows it. **The two meet in `timeline.rs`** with `map-client/e24-m8-look2-walk` (a walk's points and fog step by step):
  few lines, each at a place that branch leaves alone (tried with `git merge-tree`: no conflict more by them); the one to
  look at by hand is `Loop::ai_on`'s two calls of `rested`. **MCL-Q336** is new and answered the same day: the task "E24
  M8 T11" above.
  *Done:* merged with the second look; MCL-Q336 built (T11, §8.64), the walks live since (§8.69).
- 2026-12-22 (`map-client-sub1`, E24 M6 T9, `map-client/e24-m6-t9-hand`; **for M8's T10: a known difference to build, and
  texts of yours to correct**; read, not recorded): **a network game's transfer has two windows, and design-m8 §8.40,
  §8.48 and §8.52 and `MCL-STUB-54` have them swapped.** The caller chooses (`network_game_send` 0x4CAFD0's third argument,
  tested at 0x4CB398; `network_game_receive` 0x4CBD40's fourth, at 0x4CBEA6):
  - *kind 0, at a game's start* (`new_game_start` 0x58C81A to 0x58C825), a load (`scenario_load_begin` 0x58C540) and a
    guest's join (`network_game_join` 0x589B64): **a dialog in the middle of the loading screen**, at (320, 220), its
    frame 192 x 192 (`network_text_dialog_build` 0x490820 with 160 x 160 from 0x557790, rounded up to 64 by
    `dialog_frame_build` 0x48FF00), the `ProgressBar` clip (63, 160 x 160) in it at (335, 235), its frame the share x 20,
    and over the clip GENRLTXT 99 (sending) or 100 (receiving) and the percentage on a second line (`medium_font`,
    colour 1, centred; `progress_step` 0x5574B0). **Ours shows none: missing.**
  - *kind 1, at the turns' changes* (`next_player_turn` 0x4C7654, `next_player_turn_network` 0x4F4E32, `network_message`
    0x405EA6): the clip in a window of its size in the corner at (622, 403), over the adventure screen.
  So the user's call stands and is the original's: the corner window belongs to the adventure screen, none of it over
  the loading screen. The drawing taken out (7331645297) has the clip and the texts; its place and frame are wrong. The
  kit `m8-net`'s shots `net-17` to `net-19` would show the dialog. `map.toml` is corrected.
  *Taken at M8's closure (2026-12-30):* design-m8 and `MCL-STUB-54` corrected (§8.71); the dialog is not built: the epic's L13.
- 2026-12-22 (E22's session, from `master`'s red client check at 89ef0a8b8; **a rare stall of a test, for you**):
  `two_seats_set_a_game_up_by_flags_and_play_it_a_drop_re_joined` ends with "nothing from the server in 60s" in 6 of
  136 runs, twelve at once on four cores (2.5 s alone). Read from the report of one: `headless.rs`' `hosts` sends
  `give_colours` from a view without the guest, who has joined on the server meanwhile; `h3_protocol::setup`'s
  `colours` takes the outdated list whole, the guest's slot has no colour, and the host waits for `begin_when` coloured
  slots for ever. Not of #1788. Proposed: `hosts` gives a held slot without a colour a free one. The window's flags
  send the same request (`network/setup.rs`), so a host who presses one as a guest comes may take their colour too, but
  sees it and can give it back (by reading, not tried). The red check itself was another race, a test's that counted on
  a slow answer, fixed by 6cad3bea8.
  *Done:* the host gives a held slot without a colour a free one (`setup::headless::coloured`, M8 T10); since 2026-12-30 an arrival changes nobody else's (MCL-Q130 (b)).
- 2026-12-15 (the adventure lane, E12 T30; **a flaky test, for you to look at**): `master`'s
  Clients run on 96bbdbe (#1700's merge, no client change) failed in `clients/scripts/check.sh` at
  `h3-map-client`'s `play::tests::a_server_s_turn_run_out_in_its_battle_has_the_server_play_it_out`
  (`play.rs:3002`, `assertion failed: !viewed.returned(62_000).unwrap()`); the next run, on 2dc8704,
  passed. A timing race in the test, it seems (job 152954174531's log).
  *Done:* the test waits for the turn's passing too (M8 T9, the review's R6-6).
