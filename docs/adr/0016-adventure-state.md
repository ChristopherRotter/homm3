# ADR-0016: Adventure state: persistent grids, object kinds and fog of war

- Status: Accepted (2026-10-10)
- Date: 2026-10-09
- Deciders: user + adventure lane (refinement 2026-10-07/08, decisions 1, 6 and 7 of the epic)

<!-- Decisions only. The reasoning is in docs/epics/E08-adventure-map.md. Longer than 80 lines
     because it covers decisions 1, 6 and 7 at once. -->

## Context

Search and batched self-play fork the state all the time (`docs/07` §6). A SoD map has up to
144×144 tiles on two levels plus a layer per player, so a fork must not copy map-sized data
(E08 decision 6, a hard requirement). The original has about 200 object classes; `docs/03`
left open whether objects are a closed enum or data-driven primitives. No logic crate holds an
`Arc` yet.

## Decision

1. **Three kinds of storage in `AdventureState`.**
   - **The static map**, one block behind an `Arc` per game, never written after setup:
     dimensions and levels, terrain, roads and rivers per tile, the static data of every object
     (position, template masks, kind and parameters), the tile masks of objects that can never
     change.
   - **Persistent structures** for map-sized data that changes. A per-tile layer (fog per
     player, tile overlays) is a wide, shallow grid: an `Arc` to a table of leaves, a leaf being
     a block of tiles (a bitset or a value block, for example 8×8). Uniform leaves share one leaf
     through an `Option` or a sentinel held by the grid, never a static. Per-object state is a
     chunked table of the same shape in one dimension. A write copies at most the table and one
     leaf (`Arc::make_mut`, `alloc::sync::Arc`; `Arc`, not `Rc`, so a game stays `Send`).
     Per-object state of increment 2 is whether the object is still on the map; increment 3
     adds a guarding object's **army left** (a monster's count, an object's guards), written when
     a battle it survives ends (its static part keeps what setup drew; a monster keeps the
     survivors of all its stacks, an upgraded stack's as its own creature: A-6 fixed). Per-player
     state of object types (a Cartographer kind bought, the keys held) is a plain array per
     player. A removal clears the object's tiles in a persistent occupancy layer (a grid as the
     fog's) that the movement rules read; the static map keeps every footprint.
   - **Plain arrays** for the small, hot parts: heroes on the map, their armies with the army's
     formation, movement points.
   - **Increment 7's block** (E08 decision 133: bounded only by the map's objects, never by the
     original's 32 marks per class, A-17, or 400 reward records, A-19), behind one `Arc`, none
     until the first visit that writes one: **per object**, an object **emptied** (a Corpse,
     Wagon, Lean To or Warrior's Tomb searched, a Pyramid looted) beside the removal, and the
     **army left** by a battle (a box's, an event's, a guarded artifact's or scroll's guards,
     besides a monster's) in a table of leaves whose copy on a write is bounded, not the whole
     map's (one ordered map behind an `Arc` copied every entry: 16.5 M instructions with 41 472
     entries, measured); **per hero, by hero id**, the **once-per-hero marks** (which objects of
     the once-per-hero classes the hero has visited), a bit set by object index kept beside the
     heroes on the map, not in them, so a hero that leaves the map keeps its marks (the original's
     hero record) and a fork does not copy one set per hero; **per player**, its **knowledge of
     objects** (the original's team marks: which objects a hero of the player has visited), a bit
     set by object index. A fork costs one reference count more; a write copies the block's
     handles and one table and leaf of the set it changes (1 to 3 thousand instructions with eight
     heroes and players on the XL map's 41 472 objects, measured in E08 T55b). The **reward
     records** are static (the static map), one per box or event, never shared (A-19 not
     reproduced).
   - **Increment 8's boats** (E08 decision 164: no original bound; the original's 64 records are
     not reproduced, `ADV-QUIRK-32`): boats are no objects of the static map, because they move.
     Each boat is a record (its type, which is appearance only; its facing; its owner and last
     captain, kept and read by no rule until Summon Boat; whether a hero is aboard) in a
     persistent table by boat index, and the tiles where an empty boat lies are a persistent
     per-tile layer (a bitset grid as the fog's) that the movement rules and the reachable-tiles
     query read; a boat with a hero aboard lies on its hero's tile, which the hero on the map
     holds. A fork costs two reference counts; a boarding, a landing or a boat leaving the map
     writes one record and one leaf.
   - **Increment 9's owned objects, the week and the month's monsters** (E08 decision 192):
     - **Owners**: every ownable object (the mines, the abandoned mines, the Lighthouses, the
       Shipyards; the dwellings come with increment 10) has an owner or none, held in one block
       by ownable index (the static map lists the ownable objects in object order), shared by
       forks and copied at a flag. The owners at load come from the setup.
     - **A mine's guards** are the armies on objects (the table increment 3 made for the armies
       battles leave): what a Leave Guards dialog leaves there and what a battle leaves of them;
       an abandoned mine's Troglodytes drawn when the game is built are what the build drew for
       it (as increment 7's draws), the table overriding them once written.
     - **The weekly objects' contents** (the Windmill's resource and amount, the Water Wheel's
       gold, the Mystical Garden's gift and whether it is full): one block by weekly index (the
       static map's list of them), written at a visit (emptied) and at every new week (all of
       them).
     - **A monster's fraction** (the original's sixteenths, ADV-MON-013): a persistent table by
       object index beside the armies on objects, none for a fraction of 0; the count as it
       stands stays the armies' table's or the static map's.
     - **Objects added in play** (the month's monsters, ADV-MON-014): records appended after the
       static map's objects, so an added object's index follows theirs and every table by object
       index serves it unchanged; the layer of objects that left the map (increment 2) becomes
       the layer of the objects' **live presence**: the objects that left and the objects added,
       with the tiles each blocks, is visited from or guards. A fork costs a reference count; a
       month's spawn writes one block and the tiles' leaves it touches.
     - **A Shipyard's boat tile** is computed once when the game is built (ADV-SHY-001) and kept
       with the static map: the original never moves it.
   - **E09's towns** (E09 increment 1; E09 decisions 2, 17; ADR-0028 point 2): a town object's
     static part holds its template masks and its `TownId` (ADR-0028 point 3); a random town is a
     town of its drawn faction from the build on (its picture is the client's, from the faction
     the game shows). Towns are **ownable objects**: their owners in the owners' block by
     ownable index with the mines', the owners at load the setup's. A town's **garrison** is its
     army on objects (the table increment 3 made, a mine's guards' since increment 9): the
     setup's (its random stacks resolved when the game is built, ADR-0017 point 4) until a rule
     writes it: **from E09's increment 3** a neutral town's garrison week (the game writes the
     stacks `h3-towns`' rule returns, through the town module's writer; TWN-GRO-006; batch
     TWN-3's TWN-3-4 confirmed the reading, E09 T23). No other town state is the adventure's: its
     record (faction, buildings) is `h3-towns`', which the game composes with it.
     **E09's increment 2** (E09 decision 46) gives a town object's static part its **boat
     spot**, fixed when the game is built with the Shipyards' boat tiles (ADV-SHY-001's step,
     after every object is placed) and never moved: from the town's entrance, the first of the
     kind `Town`'s offsets (the adventure part: the original's (−1, +2), then (+1, +2), column and
     row; `town_boat_spot` 0x5C0C90, survey `E09-construction.md` §2.5) on the entrance's level
     that is a tile of the map on water that no object blocks or is visited from (a boat's tile
     allowed, the state's boats being no objects); none: the town has no water. It is held for
     every town, whatever its faction; the game reads it at the build (ADR-0017 point 4: a
     Shipyard forbidden without it) and for the town events' Shipyard; increment 5's town boat
     is built on it. No other town state becomes the adventure's.
     **E09's increment 3** (E09 decisions 73, 81): the game reads, for a town's growth and its
     Portal, **each dwelling's owner and its kind's creatures** in object order
     (`StaticMap::dwellings`, `AdventureState::owner`; ADR-0028 point 6): the external dwellings
     count by their first creature (the original's record +4, `town_change_owner` 0x4C62B5), the
     Portal draws one of the owner's dwellings (classes 17 and 20; never a Refugee Camp), then one
     of its kind's creatures. No adventure state is added for growth. A town's record holds its
     **garrison hero**, if one stands: the whole record of the hero on the map (point 3) moved
     into the town's (`Holds::Town`), its tile the entrance's, unread while it stands there. The
     town's garrison is empty while a garrison hero stands (the hero took it in, point 3);
     recruits and a neutral week never reach such a town's own garrison.
   - **Increment 10's dwellings and Refugee Camps** (E08 decision 231):
     - **Owners:** the dwellings are ownable objects (point 4), their owners in the owners' block
       by ownable index with the mines', the owners at load the setup's.
     - **A dwelling's week:** its counts as they stand and its guards as they stand (the kind's
       full guards, a battle's survivors, or none once beaten) in one block by **dwelling index**
       (the static map's list of dwellings in object order), **none while every dwelling is as its
       week began** (when the game is built and after each week's step, which writes none: every
       dwelling refilled at once); a visit that changes a dwelling makes or copies the block.
       Equality and the hash read the counts and guards as they stand, so no block and a block of
       full entries are one state (point 2). Not the armies on objects: a dwelling's guards are
       not an army a battle or a dialog left on the map but the week's.
     - **A Refugee Camp's creature and count:** one block by camp index, drawn when the game is
       built and at every week's step, lowered by a purchase; none for a map without camps.
     - **A random dwelling** is resolved when the game is built into the static map: the drawn
       dwelling type, that type's own footprint as its masks, its anchor moved as the original
       moves it (the moved anchor may lie one column past the map's right edge, holding only a
       free cell); from then on it is a dwelling like a placed one.
   - **Increment 11's channels** (E08 decision 260):
     - **The channels are static**, built with the game into the static map from its typed
       objects, without a draw: for each one-way channel its exits' visitable tiles, for each
       two-way channel its members', one list of every Whirlpool's tiles with each tile's
       Whirlpool, and the gates' pairs; each list in the original's walk order (level, row,
       column: the tile index). They are shared by forks behind the static map's `Arc`, read by a
       jump's visit alone and never by the reach, and follow from the objects the static map's
       hash covers. No new per-game block: a jump writes the hero's tile, a Whirlpool its army, a
       reveal its owner's explored tiles. The Whirlpools' list holds a tile a map-placed boat
       stands on, which the original's leaves out for good (A-43 not reproduced, E08 decision
       280: an empty boat's tile is skipped at the draw while it stands there, point 4).
     - **The surfaces** are checked when the game is built: a monolith's or a gate's visitable
       tile on water, or a Whirlpool's on land, is refused (A-42: a jump between surfaces would
       put a hero in a boat on land or a walker on water; none on the shipped maps).
   - **Increment 12's objects** (E08 decision 295):
     - **A garrison's army** is written on its object when the game is built, in the table of the
       armies on objects (as a town's garrison), its **owner** in the ownable objects' block, its
       **removable flag** static (the object's own: a capture keeps it), so the static map's. No
       new block for garrisons.
     - **The Fountains of Fortune's values**, one per fountain in the static map's fountains'
       order, a block drawn when the game is built and at each week's step; none for a map
       without one (batch E12's E12-12: unchanged on days 2 to 7, new at each week's start).
     - **The Magic Springs' entrances**, a "full" bit per entrance (each Spring's two), a block
       that stands only while some entrance is emptied: none when the game is built and after
       each week's step (as increment 10's dwellings' week). By entrance, not the original's
       counter mod 32 (D-62; E12-9: each entrance once a week on its own).
     - **The kind marks** (E08 decision 302): in the per-player block of object types (beside the
       Cartographer types bought and the keys), the types whose kind a team's visit marked, each
       with its player bits, set for every player of the visitor's team. None until a first mark.
     - **Every visit's effect is the hero on the map's** (point 3; E08 decision 307): its battle
       bonuses and its day's and week's marks, not the hero's details (ADR-0013 point 1): none
       carries over to a hero that leaves the map and is hired again.
     - **The day of the week** is the game's calendar's: an input of the adventure's command
       application (ADR-0017 point 1), never copied into the adventure's state.
   - **Increment 13's objects** (E08 decision 333): **no new block.**
     - **What the build drew** for a creature bank is the static map's: the level's index and the
       artifacts in the draw's order (relics first), beside every other object's drawn contents;
       the level's resources and creature are read from the kind by the index, never copied.
     - **Its guards as drawn** (split and upgraded) are the object's guards, as a guarded pile's,
       in the static map; a battle's survivors are its **army left** in increment 7's block (none
       after a draw).
     - **Looted** is its **emptied** mark in increment 7's block, as a looted Pyramid's: a bank
       never leaves the map.
     - **A team's visit** is the per-player **knowledge** of objects in increment 7's block, set
       for every player of the visitor's team.
   - **Increment 14's objects** (E08 decision 361): **no new block.**
     - **What the build drew** for a Black Market is the static map's: its seven artifacts in the
       draw's order (three treasures, three minors, one major; an entry the pool could not fill
       left out), beside every other object's drawn contents.
     - **Its sold entries** are a map in increment 7's visits block, by object index a bit per
       entry, absent for a market nothing was bought at; a purchase copies the block once.
     - **Nothing else:** the Trading Posts, the Freelancer's Guild, the Altar of Sacrifice, the
       Hill Fort and the War Machine Factory keep no state (no visit limit, no owner, no week);
       the Altar's and the Hill Fort's visits set increment 12's kind marks.
   - **Increment 15's objects** (E08 decision 394): **no new object block.**
     - **A prison's prisoner** is its drawn content in the static map (its `HeroId`; the hero's
       details are the game's store); the freeing removes the object (increment 2's occupancy).
     - **The Market of Time** keeps no state.
     - **The heroes' day spells** are one block of their own by hero id (point 3; E08 T142a's
       call, as built: a field on the hero on the map would cost every fork).
   - **E09's increment 6** (TWN-STK-001, -002; E09 decision 212): the adventure state holds **the
     merchants' stock** (one entry per class of the town part's `merchants_stock`, each an artifact
     or empty; at most `MAX_STOCK`, 8) and **the artifact pool's marks** (ADV-OBJ-006's bans and
     given marks by artifact, two bits each), kept from the build instead of dropped with
     `resolve_rewards`' local pool (D-32: the stock avoids the map's artifacts while the pool lasts,
     confirmed by batch TWN-6's TWN-6-8); both in the adventure state hash, both shared until
     written (the marks change only at the build and at each month's draw, the stock also at a
     purchase). The town lane's code lives in `h3-adventure`'s `src/town*`; the fields and the hash
     are the adventure lane's (`cross-lane`). A loaded game keeps them (the state is the save).
   - **E09's increment 7** (the buildings for heroes and the map; E09 decisions 246, 250 call 4;
     design note `E09-design.md` Part I §123, §127): **the once-per-hero marks** take the town
     objects too (`Visits::mark` with the town's object index; TWN-ONC-001), no new field, kept
     through dismissal, defeat and re-hire as every mark by hero id (batch TWN-7's TWN-7-2,
     E09 T64: kept through dismissal and re-hire). **The towns' sea points**, per player
     (TWN-LHT-001; T-30 confirmed by batch TWN-7's TWN-7-6): a derived value the game sets at the
     new game, a build, a capture and a town's loss (ADR-0017 point 10), never read from the town
     store, in the adventure state hash (v32), shared until written; the adventure lane's fields
     (`cross-lane`, T67a, T68).
   - **E09's increment 8** (travel and the Grail; E09 decisions 283, 287 calls 5, 6; TWN-GRL-001,
     TWN-OBL-001; design note `E09-design.md` Part J §143, §146, §148, §149): **the Grail's
     place** (its tile and level, or none; `StaticMap::grail`) is static: drawn once at the new
     game (ADR-0017 points 1 and 4) and written into the static map **before it is shared**,
     never after; the import's Grail object is read into the setup (`MapSetup::grail`, in
     `AdventureSetup::map`; E09 T77b; point 4). **The obelisks' numbering** is the static map's too: at the new game the
     `Obelisk` objects by their entrance tile (level, then row, then column), the first
     `obelisks` (48) each its index, **the count n** the number numbered, never recounted.
     **Dynamic, in the adventure state hash, shared until written:** the Grail's **presence**
     (buried until dug) and **the obelisks' marks**, one byte of colours per numbered obelisk, a
     bit per player, none until the first visit (the table's shape T80's). **A dug Hole** is an
     object added in play as the month's monsters (`add_object`: a record after the static map's
     objects, its tiles in the live presence layer). The adventure state hash v33 (the presence,
     the marks; T80); the adventure lane's fields (`cross-lane`, T80, T82).
   - **E10's increment 1** (the teams and the game's end; E10 decisions 2, 10; design note
     `E10-design.md` §2, §3): the **teams** (a team per player, from the setup) are static: in
     the shared static part, hashed once; `AdventureState::allied(a, b)` reads them (a player
     with itself included). The explored layers are kept **per team** (point 5). *As built (E10
     T3a):* `StaticMap::teams` by player (an entry past the game's players allied with nobody),
     out of the content hash, written by the adventure state hash after the player count (v31);
     the seats' teams checked dense by the build (`SetupError::Team`); the reach and the moves
     read the mover's team layer once (`passage::Side`, measured: every workload within ±0.5 %).
   - **E12's increment 2, the quests** (ADV-QST-001; design note `E12-design.md` §18): a quest
     object's static contents are `Holds::Quest` (the mission, the deadline as the last valid day or
     none, a Seer's reward as a one-part reward record or none). Its dynamic part is one block
     indexed by the quest objects' places, `quests` (copy on write as the other blocks): **held**
     (the quest not yet completed; cleared for everyone at completion), **visited** (one bit per
     player, set at each of its heroes' visits before the check; per player, not per team; none at
     an expired guard's visit, a priced question's once the game knows whether the treasury pays,
     `quest_priced`), and a defeat mission's **record** (a hero mission's players, one bit each; a
     monster mission's first player; only a quest still held records, and the block is copied only
     when a record changes). The adventure state hash v34 (E12 T14a).
   - **E12's increment 4, the patrols** (GAM-HER-007; design note `E12-design.md` §61; E12 T40): the
     static map holds the placed heroes' and prisoners' patrols by `HeroId`
     (`Patrol { centre, radius }`, from the setup), beside the seats' kinds: a patrol never changes,
     a defeat and a hire included (`ADV-QUIRK-93`), so the state keeps nothing. The table enters the
     map's content hash only when it is not empty.

   A fork is `Clone`: a few reference increments plus the plain arrays. The structures are
   hand-rolled in `h3-adventure` (no persistent-collections dependency) and move to the kernel
   only if a second context needs them. The leaf size is chosen by benchmark in T5, against a
   flat per-player copy as the baseline.
2. **Nothing sees the sharing.** Equality, the canonical state hash, `Clone`, `Debug` and the
   debug serialization (ADR-0003 point 12) see content only. The hash walks tiles and objects in
   canonical order, so equal content hashes equal however it is shared. Pointer identity
   (`ptr_eq`, `as_ptr`) never enters logic or the hash; the persistent types may use it only as
   a shortcut that cannot change a result (equal pointers, equal content), and `check-arch`
   rejects the tokens elsewhere. Two property tests prove copy-on-write (T5): a write through a
   fork never reaches its parent or a sibling; equal content compares and hashes equal whatever
   the sharing.
3. **Heroes on the map** are an adventure type (ADR-0013 point 1): `HeroId`, owner `PlayerId`,
   tile and level, army and its formation, movement points. A hero's details are `h3-heroes`'
   model (ADR-0013 point 2), kept in the game's store: the adventure reads them by reference (the
   game passes the store to its commands and queries) through `h3-heroes`' derivations, and
   returns what a visit changes in a hero as typed hero changes in its outcome, which the game
   applies (ADR-0017 points 1 and 10; no adventure profile, E08 decision 25). The adventure owns
   the hero on the map and its army; a battle's outcome reaches them through the game's
   infallible application (ADR-0017 point 11). From increment 5 a hero's **day's points** (the
   land table at its army's slowest speed, with the hero's bonuses) and **scouting radius** come
   from its details through `h3-heroes` (ADR-0013 point 13), set when the game builds the state,
   after the levels at load (ADR-0017 point 1), and the points again at each turn start of its
   owner (ADV-MOV-002); a gain in the day changes neither the points left nor the explored tiles.
   From increment 6 a hero on the map holds its army (at most the ruleset's seven slots, at least
   one stack), its **formation** (loose or tight) and its **tactics flag** (on at the start, the
   original's +0x48 = 2), besides its tile and points. Its owner **manages the army**: a stack
   moved onto another slot merges into one of its creature, fills an empty slot or swaps; a split
   leaves both stacks non-empty (the original's dialog's bounds, A-16's included, refuse only a
   split's 0 or full count, which a move covers where the original's click allows it: E08
   decision 98); a stack is dismissed while its army keeps another. Between two armies a hero's
   last stack never merges away nor moves to an empty slot (it may swap). The armies are the
   hero's own, the two heroes of a meeting, or the hero and the group of an army dialog (a small
   army of the decision, seven slots, no hero, none of whose stacks is protected); counts keep
   their full width (A-15 fixed). A stack's count never passes the ruleset's cap (an adventure
   parameter, 1 000 000; E08 decisions 109, 114): a merge past it is refused, a split's count
   keeps both stacks within it, a group that joins or is raised takes a free slot when its
   creature's stack cannot take it whole, else finds no room (E08 decision 115); a setup's
   stacks and groups above it are invalid, and later rules that add creatures keep it. The
   formation and the flag change at no cost. The adventure
   validates and applies these commands; the game routes them and checks the turn and the
   decision (ADR-0017 points 1 and 6). From increment 7 a visit's changes to the hero come back
   as hero changes (ADR-0013 points 2 and 15); its morale and luck bonuses are the details' (from
   increment 12 the hero on the map's, below). The once-per-hero marks are the adventure's (point
   1).
   From increment 8 a hero on the map may be **in a boat** (it holds its boat's index) and keeps
   its **day's maximum**, the points its turn started with on its surface. The turn start sets the
   day's points and the maximum by the hero's surface: on land the land points (ADR-0013 point
   13.1), in a boat the sea points (ADR-0013 point 13.6). **Boarding** (a step from land onto an
   empty boat's tile) and **landing** (a step from a boat onto a free coastal tile) end the move;
   at the visit that follows the step the hero's maximum becomes the new surface's, computed then
   from its details and army, and its points become 0, or with free boarding (ADR-0013 point
   13.7; the Admiral's Hat) the points left × the new maximum ÷ the old one, truncated, the points
   left being those after the step's own drop to 0 (D-41, the original's order, confirmed by
   batch E8). The original keeps the old maximum without the Hat (A-28, `ADV-QUIRK-31`): not
   reproduced, no flag (E08 decision 166). Boarding clears nothing the engine holds yet (the
   original clears the Fly and Water Walk spells' levels; the spells come later); a hero in a
   boat neither flies nor water-walks, whatever it wears. A hero that leaves the map takes its
   boat (the boat leaves with it).
   From increment 9 an owned mine's visit by its owner opens the **Leave Guards** dialog: the
   army dialog of increment 6 between the hero's army and the mine's guards (merge, swap, split;
   the hero's last stack stays), whose group is kept as the mine's guards when it closes, never
   lost. Every player's hero gets it (the original shows it to a human only; a computer player's
   handling is E10's). A hero standing on an owned object's entrance hides it: a step onto that
   tile meets or fights the hero, the object is not visited and its owner does not change. A
   hero does not revisit the object it stands on (the original has no revisit command).
   **E09's towns:** a town's **visiting hero** is the hero standing on its entrance (the
   original's `hero_show`, survey `E09-towns.md` §7.3), never a stored field: an entering hero,
   the main town's hero, a hero moved into a town at the import. A garrison hero (the town
   screen's swap) comes with E09's increment 3. A hero on a town's entrance hides the town as on
   an owned object's: a step onto the tile meets it (its own team) or attacks the town (another
   team, point 4).
   **From E09's increment 7** (TWN-VIS-002 amended; E09 decision 240; `TWN-QUIRK-25`; design
   note `E09-design.md` Part I §121 call 8, §132): a hero on a town's entrance is its visitor
   only when it is of the town owner's team or the town is neutral
   (`AdventureState::town_visitor`, `besieges`); another team's hero on a player's own town's
   entrance (a crafted save, a guard battle's aftermath: the import refuses the map, ADR-0015
   point 4) is met as any hero on the map: no service, gain, learning or siege; a step onto it by
   another team's hero is a field battle against it alone (GAM-BAT-004).
   From increment 10 **an own dwelling's visit opens no Leave Guards dialog**: a dwelling holds
   none of its owner's troops (E08 decision 238). Creatures a dwelling gives (free or hired) join
   the hero's army where the room rule puts a join (a stack of the type within the stack's most,
   else the first free slot; ADV-ARM-007); with no room they do not join (the free ones stay
   counted; no merge of the hero's stacks: D-52 as the original, confirmed by batch E10's E10-3).
   From increment 11 **a jump moves a hero without a step** (point 4): its tile becomes the exit,
   its points and the day's maximum are kept, and a hero in a boat jumps with its boat (an aboard
   boat's record keeps the tile it was boarded on). A Whirlpool's loss lowers or empties one stack
   of the army and never empties the army.
   From increment 12 a visit may raise a hero's points left **and** its day's maximum together
   (the movement objects, the Stables' first visit of a week), so a later boarding or landing
   converts by the raised maximum, or set the points left to 0 and keep the maximum (the Swan
   Pond; batch E12's E12-13 and E12-15: the original's, VCMI's maximum anew not). A hero on the
   map also holds **its battle bonuses** (moved from the details, E08 decisions 306, 307): the
   morale and the luck no once-mark names (a Pandora's Box's, an event's), each held saturating,
   and **a short list of once-marks**, each the mark (a `u8` the content names) and the morale
   and luck its visit gave, sorted by mark and unique, with no fixed count; a visit adds its pair
   only while its mark is not listed. They last until the end of the hero's next battle, which
   clears them but the marks the part names as outliving a battle under the profile (the Sirens'
   with `ADV-QUIRK-46` off: A-44, decision 308; E12-8 and E12-11). And **its timed marks**: the
   object types whose day's or week's mark it holds (the Magic Well's, the Stables'), each kind
   naming its lifetime, dropped at the next day's or week's start; the week marks' kinds' points
   are added to its day's land points (`h3-heroes`' input, ADR-0013 point 13; E12-10, E12-14).
   Each is dropped when the hero leaves the map. **From E09's increment 7 the Stables' week
   mark** is one for the map's Stables and the town's (TWN-STB-001; E09 decision 245 (3); design
   note `E09-design.md` §121 call 3, §124): the town's visit sets it (ADR-0017 point 10) with the
   same lifetime and week points (`week_land_points`, `drop_timed_marks`); confirmed by batch
   TWN-7's TWN-7-3 (E09 T64: +400 at once and on the land days, none at sea, cleared on day 8).
   **From E09's increment 8** (TWN-TPT-003, TWN-CGT-001, TWN-DIG-001; E09 decisions 285, 287
   calls 1, 2, 9; design note `E09-design.md` Part J §144, §145, §149): **Town Portal's and the
   Castle Gate's moves** put the hero on the destination town's entrance by the adventure's
   **`arrival`** (increment 11's move without a step: `HeroTeleported`, no guard test, no visit
   at the exit), so it is that town's **visitor** (above: a town of its team); Town Portal's
   points less the binding's (point 4), at least 0, the gate's none; the day's maximum untouched
   by either; the game composes the rest (the spell points, the learning, the gate's visit;
   ADR-0017 point 10). **The dig**, **`AdventureCommand::Dig { hero }`** (as `Revisit`;
   `ADV-STUB-23` lifted), the hero's owner's in its turn with no decision open; each refusal
   typed, free and changing nothing, in the original's order: `NotFullDay` (the points left not
   equal to the day's maximum), `BackpackFull` (the core's `HeroParams::backpack`, 64, whether or
   not the Grail lies there), `Water` (a hero in a boat), `NotDiggable` (point 4); which context
   checks the backpack is T82's, the order kept. Then **a Hole always** on the hero's tile (point
   1), on the Grail's tile with the Grail present the presence cleared (the artifact and the
   finder the game's, ADR-0017 point 10), **the points 0** found or not, the maximum unchanged;
   one dig a hero a day follows from the test. **The day's maximum** moves only at the turn's
   start and with the visits that raise it (the Stables and the like): **no artifact move**
   changes the points or the maximum (`TWN-QUIRK-33`, T-39 fixed by construction, decision 285:
   the engine has no hero screen), so a hero that has not moved digs after any artifact move.
   Batch TWN-8's TWN-8-5 (E09 T75) confirmed the refusals and the Hole (a full backpack on the
   Grail's tile refused, nothing spent, the Grail kept; a dig a Hole and the points 0, the
   maximum kept) and observed T-39 (the Boots taken off: 2 600 points over a maximum of 2 000,
   the dig refused), not followed.
   The army commands
   gain **one owner rule** for the armies they name (E08 decision 299, D-61): each army has a
   **bar owner**: a hero's army its
   owner, a map garrison's (the reference `MapGarrison`) its owner when removable
   and none when not, a town's garrison its town's owner (E09's), an army dialog's group its
   owner. A command takes a stack only from a bar of the acting player; into a bar of another
   owner, none included, it only moves or splits a stack into an **empty** slot, never merges
   into, swaps with or dismisses that bar's stacks; a hero's last stack never leaves its army; a
   stationary army may be emptied (E12-1 and E12-3: an own removable garrison emptied, a
   non-removable one's merge and takes refused). Each refusal is typed and changes nothing. The
   Sirens' visit lowers stacks and never empties a slot; the Stables' changes a slot's creature,
   its count kept.
   **E12's increment 4** (GAM-TEM-003, ADV-GAR-003; `ADV-QUIRK-90`; design note `E12-design.md` §62;
   E12 T41): in an open meeting whose visitor's owner's seat is no human's, with
   `quirk.adventure.computer_takes_from_allies` on (`faithful`), an ally's hero's bar counts as the
   visitor's owner's: the army commands and the artifact moves between the two heroes and within
   each are taken as between two own heroes. A hero's last stack still never leaves it; the ally's
   formation, tactics flag, dismissals and assemblies stay refused (`AllyHero`). For a human's seat,
   and with the flag off, gifts only.
   **The reference to a map garrison** (E12 decision 88; design note `E12-design.md` §66; since
   E12 T44, in place of E08 decision 305's by object): `ArmyRef::MapGarrison` names the garrison of the
   actor's open exchange, without an index; the game holds the index in its decision and hands it in
   beside each command (`h3_adventure::Beside::Garrison`, as the army dialog's group).
   **E09's increment 3, the garrison hero** (TWN-ROW-002 to -005; survey `E09-growth.md` §9,
   §10): a hero of the town's owner moved into a
   town's garrison **keeps its whole record** (its army, its points and day's maximum, its
   formation and tactics flag, and from E08's increment 12 its battle bonuses and timed marks: the
   original keeps the hero record whole, `town_visitor_to_garrison` 0x4B9FC0; batch TWN-3's
   TWN-3-6 saw its points refilled at its owner's turn, E09 T23); the record leaves the heroes on
   the map for the town's (point 1), so it has no tile, reach, meeting or visit, is not the town's
   visitor (TWN-VIS-002) and is not among a player's heroes on the map (their most, the part's 8,
   counts only those). E08 decision 307's drop "when a hero leaves the map" does not apply: the
   record moves, it is not dropped. Three moves, each the town owner's in its turn (the
   adventure's town module checks the town, the game the turn): **the visitor enters** the
   garrison when none stands (the town's garrison joins the hero's army all or nothing, by
   `army_absorb` 0x44B620's steps: each garrison stack in slot order onto the hero's stack of its
   creature, else into the first empty slot, else the hero's own two stacks of one creature
   merged, the later into the earlier, and the slot tried again; refused, typed, when none frees a
   slot, so when the two armies' creatures counted once exceed the slots); **the garrison hero
   leaves** onto a free entrance, refused while the owner has its most heroes on the map or its
   army holds no stack; **the two swap** (both the owner's), each keeping its army. **The army
   references** (agreed with E08's increment 12; its decision 305): a town's **upper bar** is
   `ArmyRef::Garrison(town)` without a garrison hero and `ArmyRef::Hero(the garrison hero)` with
   one, its lower bar the visitor's `ArmyRef::Hero`; `ArmyRef::Hero` resolves to a garrison
   hero's army too. **The one owner rule** (E08's) takes a town's garrison's bar owner as its
   town's owner; a garrison hero's is its owner, so its last stack never leaves its army (the
   original's town screen keeps it, 0x5C7436). `ArmyCommandError::Garrison` stays for a town's
   garrison the game does not admit (ADR-0017 point 6). **The hire dialog's** source and target
   gain a town's (E08 T95b built them to be extended): `HireSource::Town { town, index }`,
   `HireSource::Portal { town }` and `HireTarget::Garrison(town)`, the town's upper bar's army
   (batch TWN-3's TWN-3-6: a purchase joins the garrison hero's army); the adventure gives the
   room of the target (the room rule ADV-ARM-007, ADV-HIR-002) and joins the creatures into it,
   the counts being the town's (ADR-0028 point 6).
   **E09's increment 4** (TWN-TAV-003, -006; E09 decisions 109, 111, 112): **a hero placed in
   play**. The adventure **places** a hero the game hires (ADR-0017 point 1): onto a town's
   entrance, where it becomes the town's visitor (the original's `hero_place` 0x4D7900, `hero_show`;
   batch TWN-4's TWN-4-2, E09 T34: each hired hero on its town's entrance as the visitor, with the
   army it was offered with), or onto the adventure map's Tavern's visited tile (point 4), refused,
   typed, when a hero already stands there; the hero joins its owner's heroes on the map with the
   **away record** the game gives (its army, its points left and the day's maximum, its formation
   and tactics flag; no battle bonuses, no timed marks). No reveal: neither hire reveals around the
   hero (the reading: `town_tavern_hire` 0x5C12E0 and `map_tavern_hire` 0x4D7890 read whole, no
   reveal call; the town's own radius and the visitor's walk explored the tiles), and nothing is
   visited. **A hero that leaves the map** (a battle's, a capture's empty garrison hero's, a
   dismissal's) **hands back its away record** to the game (its army, points, formation and tactics
   flag as they were; its battle bonuses and timed marks dropped, E08 decision 307), which keeps or
   clears its parts by the leave's kind (ADR-0017 point 11). A dismissal removes a hero on the map
   as a lost hero's removal does: its boat freed (ADV-SEA-006), the object under it restored (a
   town's visitor gone), told as `HeroRemoved` to its owner and to the players that see its tile.
   The adventure checks the dismissal's map half (the hero not on a town's entrance); the game the
   rest (its player, its last hero, ADR-0017 point 1). The setup's stand rule (ADV-MAP-001's
   `StandError::Visited`) is unchanged: only a hire places a hero on a tile its object is visited
   from.
   From increment 15 a hero holds its **day spells** (`DaySpells`): the Fly and Water Walk levels
   (none, or 0 to 3 by the cast's mastery) and the day's Dimension Door casts. They are kept in
   **one block by hero id**, not on the hero on the map (E08 T142a's call: a field there costs
   every fork): absent while no hero has any, an entry never empty, in hero id order, hashed last
   in the adventure state (adventure state hash v29); a hero keeps its entry into a town's
   garrison the same day, as the original's record does. Its flying and water-walking levels for
   its steps are the best of its details' (`h3_heroes::movement`, the artifacts') and its day
   spells'. The adventure's start of the day drops the block; boarding clears Fly and Water Walk;
   nothing else but a cast writes them. Batch E15
   read them so (E08 T139a, survey `E08-spells.md` §18: E15-11, boarding cleared Fly; E15-12, Water
   Walk cast aboard and kept after landing, A-49; E15-6, the day's doors counted).
   **E12's increment 3** (ADV-INF-004; design note `E12-design.md` §42; E12 T28b): `DaySpells`
   also holds the **Visions** and **Disguise** levels (`visions`, `disguise`: none, or 0 to 3 by
   the cast's mastery on its ground), hashed after the doors as Fly's level (adventure state hash
   v36). A later cast overwrites (a lower one lowers: the original's, not VCMI's maximum; no recast
   refused); a boarding keeps both; a hero keeps them into a town's garrison and off the map the
   same day; the start of the day drops them with the block; the owner is told a change as
   `DaySpellsChanged`. A Visions creature is not stored: the hero's Visions level
   (`h3_adventure::VisionsReach::level_of`, E12 T29a) is its day's, raised to 3 while its army
   holds a creature of the adventure part's `visions_creatures` (the AB pack's Rogue).
   From increment 15 a hero on the map also holds **its place in its owner's list of heroes**
   (`listed`, from 0; E08 decision 413, GAM-HER-003): an owner's heroes on the map hold the places
   0 to n − 1 in the order they joined the map; a town's garrison heroes are in no list (their
   place 0, unhashed). The adventure sets the place whenever a hero joins the map (a caller's
   value replaced): the setup's heroes take theirs in the setup's order (the game's start list,
   ADR-0017 point 4), each hero that joins later (a hire, a garrison hero stepping out, a freed
   prisoner) the end; a hero that leaves the map (a battle's loser, a retreat or surrender, a
   dismissal, a visitor going into a garrison) leaves it and the heroes after it move up, so a
   state's list has one encoding. The state hash holds each hero on the map's place (adventure
   state hash v28). `AdventureState::hero_list(player)` and `listed_hero(player, n)` read it.
4. **Map objects are closed behaviour kinds with data parameters** (as abilities, ADR-0012;
   answers the `docs/03` question). An object is its static part (position, template masks of
   blocked and visitable tiles, object type), a kind from a closed enum in `h3-adventure` with
   typed parameters, and per-kind state (point 1). The import maps the original's class and
   subclass numbers to object-type keys; it is the only place that knows them. An object type
   (adventure ruleset part, `adventure.toml`, sources per type) names its kind, the kind's
   type-level parameters and two visit properties: **entered** or **visited from a neighbouring
   tile**, and **visitable from above** or not. Instance parameters come from the map and are
   validated at setup. A rule with a rule id reads the kind; a new behaviour is a new variant
   plus its rule; no scripting, no code keyed by names or class numbers outside the import's
   mapping. **Since E12's increment 1** the adventure part also holds one list of class numbers,
   **`scenery`** (class ranges per pack, their union, a class twice an error), which the import
   alone reads: data from the executable's decoration flag (`object_classes_decoration`
   0x63A854, checked by the original-data step), so that HotA's and WoG's packs add their own
   (E12 decision 24). A class without a type is a `Blocker` (its blocked and visitable tiles
   block) only when it is scenery (E12's listed classes all typed by its increment 3, E12 T27a:
   `LISTED_BLOCKERS` gone); any other
   is refused at the import (ADR-0015 point 4, the class rule).
   - **Visits.** A blocked tile cannot be entered. An entered object's visitable tile is
     entered by a step, which visits it and ends the move. A step toward a neighbour-visited
     object's visitable tile visits it from the tile the hero stands on: the step's price is
     paid as if taken (ADV-MOV-006's rule included), the hero does not move, the move ends. A
     path continues past no visitable tile, except where the object lets its owner's or key
     holder's heroes pass (the border gate). An object not visitable from above is neither
     entered from nor left toward the three tiles above its visitable tile.
   - **Random contents are resolved when the game is built**, from the setup stream in object
     order (ADR-0017 point 4), into the static map: a type gives the draw (a random
     resource's resource, a pile's amount, a campfire's content). A rule that draws at a visit
     draws from the visitor's stream (ADR-0017 point 4); increment 2 has none. Increment 11's
     jump is the first visit that draws (below).
   - A tile holding another player's hero is visited from a neighbouring tile, and the visit is
     a battle at once; an own hero is met (increment 6, below); a hero's own tile is always
     leavable.
     **Since E12's increment 1, a hero standing on a Sanctuary's entrance** (the kind
     `Sanctuary`, below) **is neither met nor fought by a hero of another owner** (an ally's
     included, the original's owner test, ADV-OBJ-011; batch MOB-1's row 6): for every step of
     another owner's hero its tile is as an object's blocked tile, neither a pass nor a stop, a
     walker's, a water walker's and a flyer's alike (E12 decision 43, batch MOB-1's row 7: the
     original offers a human's flyer no path over it). The reach, `MoveHero` and the computer's
     search hold the same rule.
   - **Increment 2's kinds** (E08 decision 13): `Blocker`; `Pickup` (resources gained, then the
     object leaves: piles, random resources, campfires); `RevealTerrain` (a price, a set of
     terrains on every level, once per player and type: the Cartographers); `RevealArea` (a
     radius around the visited tile, every visit: the Redwood Observatory, the Pillar of
     Fire); `KeyTent`, `KeyGuard`, `KeyGate` (a key colour: the tent gives the key, the guard
     leaves the map for everyone when a key holder accepts, the gate lets key holders pass).
   - **Increment 3's kinds** (E08 decisions 19, 22, 23, 26): **`Monster`** (classes 54, 71–75,
     162–164): a level range for a random monster (the type's), else the creature as instance
     data; a count (drawn at setup from the creature's adventure-map range when the map gives
     none); a disposition, whose aggression is drawn at setup; never flees; no growth
     (increment 5); a treasure of resources. Visited from a neighbouring tile, also from above.
     It **guards** the eight tiles around its visitable tile on its level, of its own water
     status (the original's 3 × 3 scan and its order): a step onto a guarded tile ends the move
     and visits the guard; a path continues past no guarded tile but its start. **The
     monster's answer** (ADV-MON-007) is the adventure's rule, from the visiting hero's army and
     details (Attack, Defense, Diplomacy's join bonus, through `h3-heroes`), the monster and
     the game's difficulty (a static input of the adventure's setup): a battle or an offer
     (join, join for gold, pursue); the monster leaves after a declined pursuit or when it
     joins. A joining group becomes one stack of the hero's army (with a stack of its
     creature, else in a free slot) and its treasure's resources go to the owner; with
     neither, the join offer was skipped as declined until increment 6 (below). **The
     split** (ADV-MON-009): a monster's stacks in its battle follow from its count and the
     visitor's army by the original's table and two draws, in `faithful` the original's
     generator seeded from the tile, written as the rule (`ADV-QUIRK-6`, fix-optional), in
     `strict-fixed` from the attacking player's stream. **Guarded objects** (ADV-PIK-004): a
     pile's guards from the map (up to seven stacks, an optional question); a question is an
     offer, none a battle at once; the guards fight unsplit; a won battle picks the pile up.
     **`Ground`** (Cursed Ground, Magic Plains, SoD's special grounds): no visit; a battle on
     one of its tiles is fought on its battlefield (ADR-0017 point 11). Random contents of
     increment 3 are drawn at setup, in object order, from the setup stream; the import refuses
     what increment 3 cannot represent (a treasure with an artifact, a count above 4 095).
   - **A hero's passage** (increment 5) depends on how it moves: walking, flying (a flying level
     from its details) or water walking (a water-walking level); a hero that does both flies.
     **A walking hero** moves as above. **A flying hero** also passes over blocked tiles, water,
     guarded tiles and the visitable tiles of objects and heroes (on water, from increment 8,
     only an empty boat's and a boat's hero's: D-46, increment 8's kinds), never over rock and
     never over an **unexplored** tile: moves stay on explored tiles for every hero (A-13 fixed
     for now, `ADV-QUIRK-15`). **Provisional** (the user at ADV-Q20 and ADV-Q21): "probably fix, but
     gameplay impacts have to be considered (wide obstacle ranges become impassable); perhaps
     deserves a compromise, like allowing to route to the closest unexplored, but free hex; TBD
     later anyway". The compromise, and with it `ADV-QUIRK-15`'s class, is decided later; until
     then nothing hidden enters the legal moves. A flyer is attacked by a guard and visits an
     object or a hero only at its move's end, and a step down onto the visitable tile of an
     object not visited from above stays impossible. **A water-walking hero** also passes over
     water that holds no object; on land, and for the guards, it is a walking hero.
   - **A move ends only on a tile a hero may stop on** (D-25): a free land tile, or a visit made
     from such a tile (an entered object, or a neighbour's object or hero visited from it); from
     increment 8 also an empty boat's tile (a boarding) and, for a hero in a boat, every water
     tile and a landing's free coastal tile (increment 8's kinds). A
     tile only passed over (blocked, water, a visitable tile flown over, a tile a flight enters by
     a step up off the visitable tile of an object not visited from above) is never a move's end
     nor the tile a visit is made from. The **reachable-tiles query** keeps two kinds of node per
     tile for a flying or water-walking hero, one it may stop on and one it passes, and one kind
     for a walking hero (its search unchanged); a path follows each node's predecessor of its
     kind. Its destinations, and the env's mask (ADR-0017 point 8), are the tiles a hero may stop
     on.
   - **The step's price** follows the hero: its Pathfinding level, Nomads in its army, flying and
     water walking (the original's `step_cost` 0x4B1740). A flying step costs the lesser of the
     fly and the walking price from a land tile no object blocks, and the fly price from water and
     from a blocked tile, in every profile (D-24: the original's rule, batch E5's E5-4 and ADV-Q22;
     `ADV-QUIRK-16` withdrawn). One fix-optional quirk: the drop to 0 after a step prices the
     cheapest step without the artifacts' flying and water walking (A-12, `ADV-QUIRK-17`). Cursed
     Ground takes the native price away (D-23, confirmed in SoD by batch E5's E5-6).
   - **Increment 6's visits.** A hero visited from the neighbouring tile (a step toward it, at the
     step's price, the move ending) is attacked when another player's (GAM-BAT-004) and **met**
     when its owner's: the outcome reports the meeting, which the game opens as its owner's
     decision (ADR-0017 point 6). The cases of an object under the visited hero and of tops not
     visited from above stay as for the battle's visit. A join that finds no room is offered as
     any join; accepted, it reports the group, which the game holds as the army dialog's
     decision (ADV-MON-008 amended).
   - **Increment 7's kinds** (rewards on the map; the import maps classes 4, 5, 6, 22, 23, 26,
     32, 39, 41, 47, 51, 61, 63, 65 to 69, 81, 88 to 90, 93, 100 to 102, 104, 105, 107, 108 and
     113):
     - **Pickups that go to the hero:** a **treasure chest** (gold drawn, or a treasure artifact;
       gold asks gold or experience), a **placed or random artifact** (a random one drawn at the
       build by its classes), a **Spell Scroll** (its spell from the map). A guarded artifact
       always asks (D-29), a guarded scroll only with a text; a win picks it up. A **monster's
       treasure artifact** goes to the hero after a win or a join (the import takes it: the 8
       refused maps move on).
     - **Teachers:** the once-per-hero gifts (Marletto Tower, the Garden of Revelation, the
       Mercenary Camp, the Star Axis, the Arena, the Library of Enlightenment, the Schools of
       Magic and War, the Learning Stone, the Tree of Knowledge), the **Shrines**, the **Witch
       Hut**, the **Scholar** and the **University**. **Finds** emptied by a visit: the Corpse,
       the Wagon, the Lean To and the Warrior's Tomb. **Pandora's Box** (a reward record, a
       question, guards announced) and the **Pyramid** (a drawn spell, a question at every visit,
       a monster battle with a second creature, a looted Pyramid's luck).
     - **Events:** a reward record with its colours, computer flag and removal flag. An event is
       no visitable object: nothing is drawn or observed of it (point 6); a hero that **enters
       its tile by a step** fires it when the hero's owner's colour is in its colours (a player
       that is not human, ADR-0017 point 1's flag, only with the computer flag), and **the move
       ends there**: the rest of the path is dropped, the move's outcome, never a rejection. Its
       guards fight at once (no question); without the removal flag it fires again at every later
       entry, never for a hero that starts its move on it. **The reachable-tiles query never
       reads events** (blind, in every profile, no flag): batch E7's row E7-23 showed the
       original's path crossing a hidden event, and the original's placement clears an event
       tile's entrance bit, so its pathfinder never stops there (E08 decision 131: A-23
       withdrawn, T58). A step into a firing event mid-path ends the move there, as at the path's
       end.
     - **Visits.** A question is a pending decision of the visitor's owner (ADR-0017 point 6). A
       refusal (a full backpack, no spell book, too little Wisdom, a known spell or skill, eight
       skills, a price the owner cannot pay, a mark already set, an emptied find) is the visit's
       outcome, never a rejected step, and changes nothing but the visitor's owner's knowledge,
       which the original records first. When the hero cannot receive an artifact (ADR-0013
       point 15.4; under A-25's flag a full backpack, whatever the free positions), a placed
       artifact or a scroll refuses the visit, a chest's artifact turns into its gold choice, a
       Corpse's into gold and a Wagon's into its resources, a Tomb's is left, and a box's, an
       event's or a monster's is lost (survey `E08-rewards.md` §8.2). After a won guards' battle
       the visit's rest (the pickup, the rewards, the spell) comes after the battle's levels (the
       original's order).
     - **Random contents of increment 7 are drawn when the game is built**, from the setup
       stream in object order, the random artifacts first: the random artifacts and a chest's, a
       Corpse's, a Wagon's and a Tomb's artifact from one pool of the ruleset's artifacts that
       are placed at random (never one banned, placed or drawn before, until the pool is
       exhausted: D-32), a chest's gold, the Tree's price, a Shrine's spell (no spell of its level
       repeated until each is out: D-34), a Witch Hut's skill, a Scholar's kind and reward, a
       University's four skills, the finds' contents, the Pyramid's spell. The scenario's bans
       (skills, spells, artifacts) are static inputs. Nothing a visit does draws.
     - **No original bound** (E08 decision 133): a mark per object (A-17), a record per box or
       event (A-19); the import refuses a box's or an event's creature list longer than an army
       (A-24). An RoE map's Witch Hut without a mask takes the original's fixed 14 skills (mask
       0xEFBF) under `faithful` and every skill but Leadership and Necromancy under
       `strict-fixed` (A-21, `ADV-QUIRK-21`, a quirk with a flag).
   - **Increment 8's kinds and the sea** (the import maps classes 8, 29, 59, 82, 86, 124 and
     225):
     - **Boats** (class 8) become boats (point 1), never objects; the import takes the template's
       subclass as the type, no owner, the original's facing 2, nobody aboard, and refuses two
       boats on one tile, a boat off water, on a tile an object blocks or is visited from, or
       under a hero. **Any hero boards any empty boat.** **A hero placed on water** is refused by
       the import (`Unsupported`, D-44, E08 decisions 163 and 178: batch E8's E8-5 showed the
       original keeping it on foot without a boat; no shipped map has one).
     - **The sea's pickups** are visited from the neighbouring tile and leave the map at their
       visit, without a question: **Flotsam** (29: nothing, 5 wood, 5 wood and 200 gold, or 10
       wood and 500 gold, a quarter each), the **Sea Chest** (82: nothing 20 %, 1 500 gold 70 %,
       1 000 gold and a treasure artifact 10 %), the **Shipwreck Survivor** (86: a treasure,
       minor, major or relic artifact at 55, 20, 20 and 5 %) are finds that leave, their contents
       drawn when the game is built from the setup stream in object order (the random artifacts'
       pool of increment 7); a hero that cannot receive the artifact gets the chest's 1 500 gold
       instead of both its parts, and loses the survivor's (`ADV-QUIRK-22`'s test). The **Ocean
       Bottle** (59) is a **message**: its visit tells the visitor's owner which object's message
       it read (the map's text, or the original's default by the bottle's column, are the
       client's: the engine holds no text) and it leaves; every visitor reads it, a computer
       player's too (A-27, `ADV-QUIRK-30`, not reproduced, no flag; E08 decision 166).
     - **Favorable Winds** (225) is a **ground of the sea**: it lies on its picture's tiles, is
       never visited and is no battlefield; a boat's step from a tile it tops costs two thirds of
       the step's price, truncated (66, 93 diagonally), as does the drop's cheapest step from
       such a tile. **Holes** (124) lie on their picture's tiles, are never visited and only
       forbid a landing there. From E09's increment 8 (TWN-DIG-001; design note `E09-design.md`
       Part J §149) a Hole is also **added by a dig** (point 1), of the same kind and rules as
       the map's, on the digging hero's tile.
     - **A hero's passage in a boat** (the fourth mode beside walking, flying and water walking):
       water steps only, at water's price from the source tile (100, 141 diagonally, Favorable
       Winds as above), with neither roads, nor native terrain, nor Pathfinding; a diagonal step
       from water to water only when both side tiles are water (a diagonal landing needs no such
       test: E08 T66b's reading of 0x4B2867 and 0x481CDB); never onto an empty boat's tile nor a
       blocked water tile; onto land only by a **landing** onto a **free coastal tile** (the
       map's coast flag; no object blocking it or visited from it, no event, no hole, no hero:
       D-42, the original's class 3, with the wiki). The diagonal exception (ADV-MOV-005)
       compares the points left with water's price, never the winds' (D-43). The drop to 0 after
       a step prices the cheapest step from the new tile as the original's `cheapest_step_from`
       (100 at sea, 66 on Favorable Winds; on the coast its road's price, else the native price).
     - **From land onto water:** an empty boat's tile is a step for every mode from a stop node,
       so from land (boarding: the move ends there; no guard attacks on it; a flight or a water
       walk over water boards no boat, the boat being on the original's list of classes not
       entered, 0x63AA58, and a flight passes over it from land or water, batch E8c's E8-17d and
       E8-17e); a hero in a boat is visited from a stop node (a battle or a meeting); an object's
       visitable tile on water (a pickup, a monster, any class but a hero, a boat and the
       Shipwreck) is visited only from a boat (D-45 reverted by batch E8's E8-7), and a flight
       neither ends on nor passes over it (D-46, the original's code, confirmed by batch E8c's
       E8-17a and E8-17b, E08 decisions 179, 180; since E12 T47 a computer seat's flight passes
       over one an object is entered from and, off the shore, a monster's, under AI-QUIRK-1's flag
       and in no listing, as the original's: `ADV-QUIRK-92`, E12 decisions 94, 95); plain water and
       an object's blocked cell stay a flight's pass, plain water a water walk's. Batch E8 confirmed D-41 to D-43 (E08 decision
       162).
     - **At sea**, an object visited from the neighbouring tile is visited from the boat's water
       tile, an entered one is entered; another hero in a boat is met or attacked from the
       neighbouring water tile; a boat never reaches a hero on land; a step onto a guarded water
       tile is attacked at once; an event on water fires for a boat's step and ends the move
       there. A landing's guards attack after the landing, at the monster's tile as any guards
       (batch E8's E8-15).
     - **The reachable-tiles query** searches a hero in a boat over one node per tile (every water
       tile a stop; the landing a leaf from which no path goes on, as boarding is from land); a
       walking hero's search tests a boat only on a water neighbour, so its cost stays
       (`bench-check`). Today's reach only: the multi-day path's next day at the sea's maximum is
       not the engine's.
   - **Increment 9's kinds** (the import maps classes 42, 53, 55, 87, 109, 112 and 220; 220 as
     53's subclass 7, as the original's `object_class_values`):
     - **Ownable kinds** are entered (the visit ends the walk on the entrance). **Flagging**
       (ADV-OWN-001): a visit flags a neutral object or another team's for its visitor's owner,
       never an own or allied one (allies come with E10's teams: until then a team is one
       player); nothing is paid. The owners at load are the map's; the import refuses an owner
       colour no player of the scenario plays (an invalid map, ADV-OWN-002), and an ownable
       object whose entrance lies on water (`Unsupported`: how a hero reaches it was not read;
       none of the shipped maps has one). A defeated player's objects become neutral, a mine
       keeping its guards (ADV-OWN-004), with E10's defeat.
     - **Mines** (`mine`: its resource and daily amount, the type's battle terrain if any;
       ADV-MIN-001, -002): an own mine's visit opens the Leave Guards dialog (point 3), an ally's
       does nothing; another's with guards asks first (a guarded pile's question, ADR-0017 point
       6), then fights them: a **neutral mine's single stack** as a wandering monster (split by
       the army ratio table, its draws by the profile, `ADV-QUIRK-6`; D-47: batch E9 showed the
       original splitting an abandoned mine's Troglodytes in every run, VCMI's single stack
       wrong), any other guards as an army without a hero, their owner's or none (an owned
       mine's played by its owner, batch E9); a win clears the guards and flags the mine; a
       loss, a retreat or a surrender leaves the guards' survivors on the mine and its owner
       unchanged. A battle on a crystal, gold or abandoned mine's entrance is fought on its
       type's battle terrain (the subterranean, GAM-BAT-001 amended), whatever lies under it.
       The guards' slot is the slot the stack holds (A-29 fixed: the original reads slot 0,
       which only E10's defeat can leave empty).
     - **The abandoned mine** (`abandoned_mine`; ADV-MIN-003): its resource drawn when the game
       is built among the map's set (equal chances; the original draws at the map's load), its
       guards drawn then too: the kind's creature (Troglodytes), 100 to 200 inclusive (D-48 as
       read); its daily amount its drawn resource's mine's. The import refuses an empty set or a
       bit past the seven resources (A-31: an input bound, no flag).
     - **Lighthouses** (`lighthouse`, the points it adds; ADV-OWN-005): flagged by a visit; each
       Lighthouse a player owns adds the kind's points (500) to the day's sea points of that
       player's heroes (ADR-0013 point 13.6), read where the day's sea maximum is computed. From
       E09's increment 7 (TWN-LHT-001; T-30 `fix-optional`, `TWN-QUIRK-24`; E09 decisions 241,
       245 (6); design note `E09-design.md` §127) `sea_day_points` adds the player's towns' sea
       points (point 1) after its owned Lighthouses', read at a turn's start in a boat and at
       boarding, as theirs (E08), so a build changes no hero already at sea. T-30 confirmed by
       batch TWN-7's TWN-7-6 (E09 T64: 1 500 + 3 × 500 with a rival's and two neutral towns).
     - **Shipyards** (`shipyard`: the boat's price and type, the offsets; ADV-SHY-001 to -003):
       the boat tile is the first of the kind's twelve offsets around the entrance, on its level,
       that is water no object blocks and no object is visited from, when the game is built; none
       found, the Shipyard never builds. Its visit flags it, then makes the boat offer for the
       price (ADR-0017 point 6) unless the tile is missing or holds a boat or a hero (the visit
       tells its owner why); an accepted offer pays and puts an empty boat of the kind's type on
       the tile, owned by the builder (ADV-SEA-001's record). An own or allied Shipyard also
       builds without a visit (`BuildBoat`, ADR-0017 point 1), under the same refusals.
     - **The weekly objects** (`windmill`, `water_wheel`, `garden`; ADV-WEK-001 to -003):
       entered, as the mines (the user at ADV-Q39, E08 decision 214: the original's classes 55,
       109 and 112 are on neither its "never entered" nor its "from above" list, and batch E9's
       hero stood on a Windmill's entrance), owned by nobody, never asking. **Their contents are
       the object's, one a week:** the week's first visit, by any player's hero, takes them and
       empties the object for every player; every later visit that week, by any player, finds it
       empty and is told so (the user at ADV-Q38, E08 decision 201: never once per player;
       batch E9 confirmed it). A visit also marks the visitor's team (the Garden's too, where
       the original marks its visitor alone: `ADV-QUIRK-35`, not reproduced, E08 decision 222),
       a mark no week clears and that never gates the gain: the original keeps it for its hint
       only (ADV-VIS-006). The contents when the game is built and at every
       new week, visited or not, drawn in object order: the Windmill one of its resources
       (mercury to gems) and an amount of 3 to 6, both drawn; the Water Wheel its first week's
       gold (500) at the build, its later gold (1 000) every week; the Garden full with one of
       its two gifts (5 gems or 500 gold), drawn.
     - **The week's step** (ADR-0017 point 3): the weekly objects' contents as above, then
       **every wandering monster grows** unless it does not grow (ADV-MON-013): its count kept in
       the original's sixteenths (the count × 16 plus the fraction), a tenth of that value added,
       truncated, the result capped at 4 000 × 16 (A-32: a larger stack from the map becomes
       4 000 at its first week; no flag; batch E9's E9-10); a battle's survivors keep the
       fraction (D-49, confirmed by batch E9's E9-9). A monster's fraction is kept apart from its
       count: a battle writes the count as before, the week reads both.
     - **The month's step** (ADR-0017 point 3), in a month of a creature (ADV-MON-014): every
       land tile of both levels in level, row and column order that no object blocks or is
       visited from, with no event and no hero, gets a monster with one chance in 200: the
       month's creature, a count of twice a draw from the creature's adventure-map range, an
       aggression drawn 1 to 10, growing, fleeing as any, without treasure (D-50 as read). It is
       an object added in play (point 1) and guards as any monster from then on.
   - **E09's kind `Town`** (increment 1; classes 98, and 77 resolved; E09 decisions 11, 13, 16;
     the type's visit properties: **entered, not visitable from above**, so no flyer comes down
     onto the gate from the three tiles above and a hero leaves it as off every such object). The
     step onto a town's entrance (survey `E09-towns.md` §7.1), its outcome composed by the game
     (ADR-0017 point 10):
     - a town of the visitor's **own or an allied** team (allies with E10's teams: until then a
       team is one player) is **entered**: the visit ends the walk on the entrance and changes
       nothing (no service in increment 1); **never captured**;
     - a town of **another team or none** that is **defended** (a visiting hero, or a creature in
       its garrison) is **visited from the tile before** (the step paid, the hero stays, as a
       monster) and the visit is a **siege**: against the visiting hero with the garrison merged
       into its army first (TD-7 by the reading, each stack's AI value, survey §9.2; confirmed by
       batch TWN-1's row 3, survey §15; what stays in the garrison does not fight and is lost
       with the town), else against the garrison as an army without a hero (E08's
       `Defender::Garrison`), the defending side the town's owner's (the neutral seat for none).
       A siege of a town whose visitor is an ally's hero is a **typed refusal**, a stub until
       E10 (E09 decision 16).
       **From E09's increment 3** a town with a **garrison hero** (survey `E09-towns.md` §9.1;
       TWN-SIE-001 amended): with a visitor too, the visit is **a battle against the visitor, not
       a siege** (the gate tile's battlefield, no town bonuses; ADR-0023 point 1), the garrison
       not merged, and the town is never taken by it (the attacker stays outside; a beaten
       visitor leaves the map); without a visitor, a **siege against the garrison hero** with its
       own army; a win captures the town and sends the beaten garrison hero to the pool. The
       garrison's merge into a lone visitor's army (TD-7, TWN-SIE-002) happens only without a
       garrison hero. **T-5** (`TWN-QUIRK-11`, the original's, E09 decision 12): a garrison hero
       whose army is empty (a defence won by summoned creatures alone) does not defend: the
       first visitor of another team enters and captures the town without a battle, the garrison
       hero back to the pool with its artifacts, no experience given;
     - an **undefended** town of another team or none is **entered and captured**.
     - **Capture** (a town is never flagged; ADV-OWN-001's flagging is the other ownable kinds'):
       the owner changes, the garrison is emptied, the reveal of point 5; `h3-towns`' part of it
       (the Capitol's limit) is the game's composition. **After a siege won the attacker stays
       on the tile it attacked from** (survey §7.1, confirmed by batch TWN-1's row 4) and enters
       by a later step, which finds the town its own; a defender's win or a battle with no
       winner changes no owner, the survivors staying in the armies that fought (the visitor's,
       or the garrison as a mine's guards).
     - **E09's increment 2 adds no visit rule**: a build is the town command (ADR-0017 point 1),
       never a step, and needs no hero in the town (the original builds from the town list).
     - **E09's increment 5** (TWN-GLD-005; TD-27, E09 decision 170): the step that **enters** a
       town (one of the team, or an undefended one it captures) and a `Revisit` of a town of the
       team name the town in the visit's outcome (`AdventureOutcome::town_entered`, beside
       `capture`), which the game composes as the town's visit (ADR-0017 point 10: the Vortex,
       then the town's heroes learn; the original's `town_visit` 0x4AAFD0 opens the town screen
       and teaches at its end). The adventure gives nothing itself and holds no guild fact; the
       outcome is not state (no hash moves). A siege names no town entered (the attacker stays
       outside); the game teaches after its battle. Batch TWN-5 confirmed the triggers (E09 T44,
       survey `E09-guild.md` §21, TWN-5-5: a visit and an opening give the Vortex, a turn's
       start never).
     - **E09's increment 6** (the town's trades; E09 decisions 209, 210, 212; `cross-lane`, the town
       lane's changes in the adventure lane's paths) adds no visit rule: every trade is a town
       command (ADR-0017 point 1). A town is **a place** of two of E08's visits: `MarketVisit` (a
       map object as today or the town by `TownId`; its hero none possible at a town) and
       `UniversityVisit` (the same place, the hero, the skills and the price as the game names
       them; no mark at a town). **The market's checks** (`markets.rs`) take the window as the game
       resolves it, the screens, the count and the stock: from the map object as today (its kind's
       screens, the count 5, its own stock and sold bits) or from the town (ADR-0028 point 2's
       screens and count, the merchants' stock of point 1); every refusal of E08 stands (`Screen`
       for a trade the town does not offer), and the map's markets keep every answer and view byte
       for byte (their replays are the oracle). **The sale's rate** (ADV-MKT-002 amended):
       `MarketParams::artifact_sale(count, cost, take)` beside the other three rates (ADR-0017
       point 10); `MarketOffers` gains the sale's places with their prices. **The pool kept**
       (ADV-OBJ-006 amended): the picker reads and writes point 1's marks; in this increment only
       the merchants' draws read them after the build. **The town's boat** (TWN-SHY-001;
       TWN-SET-011 amended): the adventure gives the town's boat spot (E09's increment 2's, fixed at
       the build; TD-31 the original; point 1's "increment 5's town boat" is this one) and refuses
       it while an empty boat or a hero stands on it (`BoatSpotTaken`; T-21 fixed by ADV-SHY-003's
       rule), a missing spot defensive (a standing Shipyard always has one); E08's `launch` puts an
       empty boat of the town part's type there, its builder the actor. The docked ship (building
       20) is the spot's occupancy, derived from the boats and heroes there, never stored (T-27).
       Batch TWN-6 confirmed the spot (E09 T54, survey `E09-trades.md` §14, TWN-6-6: one fixed tile,
       TD-31, VCMI's second tile refuted; the original launching a second boat onto the first,
       T-21).
     - **E09's increment 7** (TWN-VIS-002 amended; E09 decision 240; `TWN-QUIRK-25`; design note
       `E09-design.md` §132): "a town of another team or none that is defended (a visiting
       hero…)" reads the visitor of point 3; a step onto another team's hero on an own town's
       entrance is point 3's field battle, not the town's entry or siege.
   - **E09's kind `Tavern`** (increment 4; class 95; E09 decision 106; survey `E09-tavern.md` §3):
     **visited from a neighbour** (its entrance blocked, VCMI's `blockVisit`), not visitable from
     above as the template says, no owner, no mark, no draw. A step toward its entrance from a
     neighbouring tile visits it (the move ends, the hero stays on the tile before) and the visit's
     outcome (ADR-0017 point 10) opens **the game's tavern decision** for the visitor's owner
     (ADR-0017 point 6): every hero visits, the original's computer's own paths being E13's. A hero
     standing on the entrance (a hero hired there) hides the Tavern: a step onto that tile meets or
     fights the hero, as on an owned object's entrance (point 3), and a `Revisit` of a hero standing
     on it visits nothing (the original's case 95 skips the visit when the visitor stands on the
     visited tile, 0x4AA183). The import maps class 95 to it (the 93 Taverns on 47 shipped maps,
     survey §1); the writer writes it.
   - **E09's kind `DenOfThieves`** (increment 4; class 97; E09 decision 99; survey `E09-tavern.md`
     §6): an **entered** object (its template's entrance passable, visited from the sides and below,
     not from above), no owner, no mark, no draw, no parameter: every visit (a step onto its
     entrance, a `Revisit`) is the same. The visit's outcome (ADR-0017 point 10) asks the game for
     the **Thieves' Guild at everything** for the visitor's owner (`visit_object`'s case 97: its
     message, then `thieves_guild_new` 0x5C8190 with 99; batch TWN-4's TWN-4-7, E09 T34: the
     message, then all nine rows), which the game tells it (ADR-0017 point 2); the adventure holds
     nothing of it. The import maps class 97 to it (227 Dens on 107 shipped maps, survey §1); the
     writer writes it.
   - **E09's kind `Obelisk`** (increment 8; class 57; TWN-OBL-001; TD-42; E09 decision 287 call 5;
     design note `E09-design.md` Part J §142, §143, §146): visited from its entrance (an ordinary
     visited object, its step's price), no owner, no draw; the import maps class 57 to it (today
     an untyped blocker; its tiles its template's); the part's parameter **`obelisks`** (the cap,
     48). **A visit:** when the visitor's player's bit is clear, the bits of **every player of the
     visitor's team** are set (humans and computers alike) and `ObeliskVisited { obelisk, first:
     true }` is told to the team; else `first: false`, nothing changes. A team's marks v: the
     numbered obelisks with its player's bit. An Obelisk past the 48th is not numbered and its
     visit is a repeat's (`TWN-QUIRK-32`, T-38 fixed by construction: no index read past the
     table).
   - **The Grail object** (class 36) is **no map object** (E09 decisions 283, 287 call 5; design
     note `E09-design.md` Part J §143, §148): the import reads its anchor and its radius's low
     byte into the setup, the last in the file winning, and places nothing (today an untyped
     footprint).
   - **Diggable** (TWN-DIG-001; design note `E09-design.md` Part J §148, §149): a tile neither
     rock nor water, under no blocking object, no object's entrance and no Hole (the map's or a
     dug one); no road or river test. The Grail's draw reads the same test at the new game
     (TWN-GRL-001: the static map and the map's Holes; a hero or a boat judged by what lies
     under it).
   - **E12's increment 1** (ADV-OBJ-009 to -011; design note `E12-design.md` §1 to §6):
     - **The Sign** (class 91) is a type of the kind `Message` with `leaves` false: entered, not
       visitable from above, no owner, no mark; every visit (a `Revisit` too) tells the visitor's
       owner `MessageRead`; its text is the map's, the client's to show (a Sign without one: the
       original's default by its column).
     - **The kind `Sanctuary`** (class 80; tag 54, no parameter): entered, not visitable from
       above, no owner, no mark, no limit, no price; every visit tells the visitor's owner
       `MessageRead` (the client shows its fixed text); its passage is the "Visits" line above.
       The computer's search keeps the original's two sites (in the threat run its empty
       entrance a flight only) and a computer's hero on it does not step off; a hero of another
       owner on its entrance is a leaf in every mode, where the reading's modes 3 to 5 go past an
       enemy's (a recorded deviation, E12 decision 43, as D-46's).
   - **E12's increment 2** (ADV-QST-002 to -008; design note `E12-design.md` §19 to §23):
     - **The kind `SeerHut`** (class 83; tag 55): entered, not from above, no owner. **The kind
       `QuestGuard`** (class 215; tag 56): visited from a neighbouring tile and from above,
       blocking until removed (as the border guard). Adventure part v32.
     - **The visit**, every visit (a hut's `Revisit` too), in the original's order: no quest
       (none, or completed): a hut tells the empty message and sets the bit, a guard does
       nothing; the deadline passed (the calendar's day above it): a hut as with no quest, a guard
       tells its expired text and nothing more, blocking for ever; else the proposal text while
       the visitor's player has not visited, the progress text when the check fails, the bit
       set, the check on the visiting hero (nine missions: level, primary skills as shown,
       defeat a hero by the player's record, defeat a monster by the record, artifacts worn or in
       the backpack and never a part inside an assembled combination, creatures of the exact
       type, the owner's resources, the hero's type, the hero's owner); passing, the question (an
       offer, ADR-0017 point 6). *As built (E12 T15a, decision 52):* a resources mission counts as
       met here, its amounts the question's price, which the game checks before the question opens
       and pays at its acceptance (ADR-0017 point 10; the context never sees a treasury): such a
       visit tells its text and sets the bit only once the game knows whether the treasury pays
       (`AdventureState::quest_priced`). Accepted: the take (artifacts from the backpack first,
       then the worn ones; creatures slot by slot), then a hut's reward record or a guard's removal
       for everyone (the hero staying beside it), then the quest no longer held. **A creatures
       mission never leaves a hero without a creature** (A-68 fixed, `ADV-QUIRK-77`): its check
       fails when the take would empty the army, unless a hut's reward is creatures. The take comes first: a reward that
       cannot be given is lost with the price, a `fix-optional` quirk (`ADV-QUIRK-81`,
       `quirk.adventure.seer_reward_lost`, E12 decision 48): off, a hut whose reward its record
       would give nothing of (a spell, a secondary skill, an artifact) asks no question.
     - **The defeat records** (ADV-QST-008): after every battle (A-69 fixed, `ADV-QUIRK-78`: a
       battle with no human side too), a side's win or a draw sets the owner's bit in each hero
       quest of the other side's hero's type; a monster mission records the first player whose
       hero won or drew its battle, let it flee or took it into its army (matched by the object, not
       the original's tile: a creature month's newcomer is another object; E12 T16).
     - **The computer's search** passes a Quest Guard in its modes from 4 only: none or expired
       stops it, one its player has not visited passes with no check and no cost (as read), a
       visited one passes when the check holds, its price added (ADV-QST-007; `AI-STUB-23`
       lifted, E12 T18a, measured). The computer's Seer's Hut value and answer are `h3-game`'s
       (CPU-OBJ-015, E12 T18b; ADR-0017 point 6).
   - **E12's increment 3** (ADV-INF-001 to -003, -012; design note `E12-design.md` §36 to §39):
     three kinds, each entered, not visitable from above (one refusal for the three), a radius of
     0 refused, no owner, no mark, no price, no limit of days; adventure part v34 (E12 T24a). A
     computer's hero's visit is a human's.
     - **`EyeOfTheMagi`** (class 27; tag 57, no parameter): every visit (a `Revisit` too) tells
       the visitor's owner `MessageRead`, nothing else (D-96: entered, the reading and batch
       MOB-1's row 3); its effect the Sign's (`Effect::Message(false)`; E12 T24b). Its own kind
       and not `Message`, because rules read it beyond its visit.
     - **`HutOfTheMagi { radius }`** (class 37; tag 58; the pack's 10; `Effect::RevealEyes`, E12
       T24b): every visit reveals the radius around **every Eye of the map, both levels**, to the
       visitor's team (point 5): a rule whose target is map-wide, the Eyes found by the kind at
       the visit (`AdventureState::magi_eyes`: the static map's Eyes still on the map, in object
       order; no list kept, no link by subclass). One `TilesRevealed` (the tiles new to the team
       after the step's own scouting, 0 too) to the visitor's owner.
     - **`CoverOfDarkness { radius }`** (class 15; tag 59; the pack's 20; `Effect::Hide`, E12
       T25): every visit tells the visitor's owner `MessageRead` and names the hide in its outcome
       (`AdventureOutcome::cover`: the tile, the radius); the game hands it to
       `AdventureState::hide_visited` with the towns' sight (ADR-0017 point 10), which hides the
       radius from every team but the visitor's, then every player's owned things re-reveal
       (point 5); one body with the Necropolis' day (TWN-COV-001: `hide_around`, to which
       `hide_covered` hands its towns' disks).
   - **Increment 10's kinds** (the import maps classes 17, 20, 78 and 216 to 218; every one
     entered, none visitable from above):
     - **Dwellings** (`dwelling`: one to four creatures in the original's order, its own
       footprint; ADV-DWL-001, -002): when the game is built and at every new week each count is
       its creature's growth (set, never added; no week's or month's kind applies) and the guards
       are, for each creature of the part's guard level (5) or more, a stack of the guard factor
       (3) times its growth, in creature order (ADV-DWL-002, -003). **The visit** (ADV-DWL-004):
       one of the visitor's team (an ally's from E10's teams) skips the guards and the flag;
       another team's or a neutral one with guards standing asks first (the question shows the
       first stack's creature and the size word of the guards' total), then fights them **unsplit,
       unowned, without a hero** (the neutral seat plays them, whoever owns the dwelling: E08
       decision 238; ADR-0017 point 11); a loss, a retreat, a surrender or a draw leaves the
       survivors as its guards until the week's step and its owner unchanged; a win clears them
       and, after the winner's levels, the rest of the visit flags it (ADV-OWN-001, the reveal of
       point 5); an unguarded one is flagged at once. Then the **hire question**: on the visitor's
       own dwelling the creatures of the part's free level (1) or less join free, all of each, the
       count set to 0 (none without room, the count kept); with a creature above that level the
       **hire dialog** opens (ADR-0017 point 6: a pending decision); on an ally's the dialog opens
       read-only. A purchase (ADV-HIR-002) takes a creature of the source, an amount from 1 to its
       count and room in the army, lowers the count and adds the creatures; the price (the
       creature's cost times the amount) is the game's to check and pay.
     - **Random dwellings** (`random_dwelling`; ADV-DWL-005): the map's faction set and level
       range (217's level and 218's faction normalised into them); when the game is built a
       faction is drawn uniformly from the set, a level uniformly from the range, and the part's
       table names the dwelling type for the faction and level (one per faction and level: the
       original's unupgraded creature's dwelling, the Golem Factory for the Tower's level 3). The
       import refuses an empty set (A-34), a town identifier no town of the map has (A-35), a
       level past 6 or a lowest level above the highest, classes 18 and 19 and a dwelling subclass
       past its table (A-36): input bounds, no flag. **A random dwelling tied to a town** (216 or
       217 whose identifier a town of the map has; the last such town in object order, as the
       original searches its list from the end) is typed with that town's `TownId`, takes the
       town's faction (drawn first, ADR-0017 point 4) and draws only its level (E09 T11, E09
       decision 39; `random_dwellings_resolve` 0x502B60). A hero on a random dwelling's visitable
       tile is refused by the setup (the draw would block it).
     - **The Refugee Camp** (`refugee_camp`: its levels; ADV-RFG-001): not ownable, no guards; its
       creature drawn among the random monsters of levels 1 to 7 (ADV-MON-003's set) and its count
       that creature's growth, when the game is built and every week. Any player's visit: a count
       of 0 is told as deserted; else the hire question naming its creature, then the hire dialog;
       no flag, no free creatures.
     - **The week's step:** every dwelling refilled before the weekly objects' contents; the camps
       drawn with the weekly objects in one pass in object order; then the monsters' growth
       (ADR-0017 point 3). A defeated player's dwellings become neutral, keeping their guards
       (ADV-OWN-004, with E10's defeat).
     Batch E10 (E08 T90, T91; survey `E08-dwellings.md` §16) confirmed what it tested of this as
     the original's: the guards and counts at load and each week, the unowned battle, the flag,
     the free creatures and D-52, the dialog's bound and the ally's read-only dialog, the random
     dwellings' types and moved anchors, the camp. The import's refusals and the defeat were not
     in it.
   - **Increment 11's kinds** (the import maps classes 43, 44 and 45 by subclass, 103 and 111;
     every one entered, none ownable, only the Whirlpool visitable from above):
     - **Monoliths** (`monolith`: a channel number and a way; ADV-TEL-001, -004): an `entrance`
       (43) jumps to one of its channel's `exit` monoliths (44), a `two_way` monolith (45) to
       another of its channel's; an `exit` leads nowhere, told to its visitor's owner. A one-way
       channel and a two-way channel of one number are distinct.
     - **The Subterranean Gate** (`subterranean_gate`; ADV-TEL-002, -005): paired when the game
       is built, in the walk's order each unpaired gate with the unpaired later gate of another
       level at the least truncated distance (an integer square root of the squared column and row
       distances), the first on a tie (D-56); one without a pair leads nowhere. Its jump draws
       nothing; a hero of the mover's team on the pair is met and the mover stays, an enemy hero
       fought.
     - **The Whirlpool** (`whirlpool`: a divisor, the original's 2; ADV-TEL-006): first the loss,
       unless the hero is protected (`h3-heroes`' `whirlpool_protection`, from the core artifact
       effect kind `whirlpool_protection`: the Sea Captain's Hat's, the Admiral's Hat's through
       its part): the occupied slot with the least creature fight value × count (a 64-bit product
       without the original's bound, A-38), the first on a tie, keeps its count divided by the
       divisor, rounded down, a lone stack at least one (D-54, D-55); every hero alike (A-40 not
       reproduced). Then the jump over the other Whirlpools' tiles (D-57), a hero in a boat with
       its boat.
     - **The exit** (ADV-TEL-003): a monolith's or a Whirlpool's candidates are its channel's
       tiles, in walk order, on which a hero of another team stands, or no hero and no empty boat
       stands and which the visit does not exclude (a two-way monolith its own tile, a Whirlpool
       its own six). None: no jump (the hero stays; a Whirlpool's loss is taken); one: no draw;
       else one uniform draw from the visitor's stream (the random contents' bullet above;
       ADR-0017 point 4). No command names an exit (D-53).
     - **The battle at an exit:** an enemy hero on the exit (a monolith's, a gate's, or a
       Whirlpool's drawn tile: A-37 fixed so, E08 decision 265) is fought first, as a visit's
       battle with another player's hero, the mover attacking from the entrance; the tiles within
       1 of the exit are revealed to the mover's owner before it (point 5). The jump to that exit
       is the visit's rest after a won battle (ADR-0017 points 6 and 11); a lost battle ends it.
     - **The arrival** (ADV-TEL-007): no guard test and no visit at the exit, the hero's scouting
       radius revealed (point 5); the move ends. The step onto the entrance is a path's last: no
       path goes through a teleporter (D-58), and the reach meets an entrance as any entered
       object's tile, a destination, never its exits.
     - **A guard is met first** (E08 decision 279, for every entered kind, not only the
       teleporters; ADV-MON-006): a step onto a guarded tile that holds an entered object's
       visitable tile meets the guard first (its answer, its battle and the winner's levels); the
       tile's own visit, a jump among them, comes after it as a visit's rest, only for a hero
       still on the tile (ADR-0017 point 6), as an event's on a guarded tile already does.
     - **The import** refuses a monolith subclass past 7 (A-39: the original writes past its
       eight lists): an input bound, no flag.
     - **The revisit** (ADV-TEL-008; E08 decision 268, the original's space key): a hero standing
       on the visitable tile of an entered object whose kind has a built visit may visit it again
       (ADR-0017's `Revisit`): the kind's own visit with what it opens, as the step onto the tile
       gives it, but without a step (no points spent or required, the points and the day's
       maximum kept, no step's reveal or event) and without the guard's test (the original tests
       a guard only at a step's end: batch E11's E11-19, a revisit beside a guard). Every entered
       kind alike: a two-way monolith or a gate leads back and a Whirlpool takes its loss again, a
       one-way exit tells "leads nowhere" again, a weekly object tells it was visited; a
       neighbour-visited object, a boat or a tile without an object has no revisit.
     Batch E11 (E08 T99 to T101; survey `E08-teleporters.md` §15) confirmed every row of it as
     the original's but one: D-53 to D-58 as the original (no path through a teleporter, the
     gates' truncated distance, the weakest stack by fight value × count, the loss rounded down,
     the Whirlpools' draw over every listed tile, uniform), A-37, A-38 and A-41 as read, the
     arrival without a battle, the Hats' protection and the revisit at no points. E11-19 went
     against the design's call (a jump dropping the entrance's guard): the guard was fought
     first and the jump given after the win, which decision 279 adopted for every entered kind
     (above). A one-way exit's arrival beside a guard is batch E11c's (before the jump is built).
     The import's refusals and the surfaces' check were not in it.
   - **Increment 12's kinds** (the import maps 33 and 219 by subclass and the fifteen bonus
     classes; of the fifteen only the Buoy visitable from above):
     - **The garrison** (`garrison { anti_magic }`; ADV-GAR-001): ownable, entered, visitable from
       above (the original's class list: a horizontal one entered from above and below, a
       vertical one from the sides). The import reads its owner (a colour the map does not play
       refused), its army (a count of 0 an empty slot; a **random stack refused**,
       `ImportError::RandomStack`) and its removable flag (RoE maps: removable). Its kinds 33.0
       and 33.1 in the base pack, 219.0 and 219.1 in the AB pack.
     - **Its visit** (ADV-GAR-002): a garrison of the visitor's team opens the **exchange**
       (ADR-0017 point 6); another team's or a neutral one holding a creature is fought at once,
       **without a question**, its army as it stands, unsplit (its owner's side without a hero, or
       unowned guards); won, or holding nothing, it is **flagged** for the visitor's owner (the
       flag's reveal), its army empty, then the exchange (after a battle, once the winner's levels
       are answered); lost, its survivors stay. A defeated player's garrisons become neutral with
       their armies (E10's defeat).
     - **The passage** (ADV-GAR-004, ADV-OBJ-003 amended; D-59 the original): a garrison of the
       mover's team is crossed by a path and a move **without a visit**, as a border gate by its
       key's holders (a tile like any other, on the way or at the end, the search going on from it
       in every direction); the one at the move's end is visited. Every other garrison is a
       destination. Every player's path as a human's (the computer's, E10's).
     - **The anti-magic battle** (ADV-GAR-005; D-60 the original): a battle whose tile is an
       anti-magic garrison's entrance, its own or a hero's standing on it, is fought without magic
       (the battle's setup flag, ADR-0017 point 11).
     - **The bonus kinds** (ADV-BON-001; all in the base pack; by the original's class lists,
       `object_classes_not_entered` 0x63AA58 and `object_classes_from_above` 0x63AB00, the Buoy,
       the Mermaids and the Sirens visited from a neighbour, the Buoy from above too, the twelve
       others entered, none from above; the three on water, reached from a boat; E08 decision 317,
       batch E12): **`bonus`** (ten classes: a once-mark, the morale and luck by the day of the
       week, the movement added to the points left and the day's maximum or the points drained,
       the kind mark), **`fountain_of_fortune`** (a once-mark and the luck values its weekly draw
       picks among, equal chances), **`magic_well`** (a day mark), **`magic_spring`** (per
       entrance), **`stables`** (a week mark, its points, the upgrade's two creatures),
       **`sirens`** (a once-mark, the kept ratio 7 / 10). The amounts are parameters (the
       original's immediates), as the Whirlpool's divisor.
     - **Their visits** (ADV-BON-002 to -008): the hero's mark set gives nothing; else a `bonus`
       adds the day's morale and luck with its mark (the amounts kept on it), then its movement;
       a Fountain of Fortune its value's luck (its knowledge marked for the team at every visit);
       a Magic Well the spell points to the hero's maximum and the day mark, a full hero refused
       **unmarked**; a Magic Spring's entrance, full and the hero below twice its maximum, twice
       the maximum, the entrance emptied (D-62: each entrance apart); the Stables at the week's
       first visit their points now and to each day's land points until the week ends (the week
       mark with its points), and at **every** visit every slot of Cavaliers made Champions when
       the army holds one (D-63); the Sirens each stack above one creature **trunc(count × 0.7)**
       by the double product (`kernel::num`, D-64), in full width (A-45 fixed), the lost hit
       points as experience with the Learning factor, the mark either way, cleared at the next
       battle's end only under `ADV-QUIRK-46` (A-44, `fix-optional`, on in `faithful`). The kind
       mark is set where the original's handler sets it (on the gain path for most, on every
       visit for the Spring, also when full for the Well; increment 7's kinds as read, some before
       a refusal).
     - **The draws:** the Fountains' values are drawn when the game is built (the setup stream,
       the first week's walk with the weekly objects, in object order) and at each week's step
       (the game's stream, the weekly pass, in object order), uniformly among the kind's values.
     - `Revisit` visits an entered one again under its rules (no step, no points), the twelve
       entered bonus kinds among them (batch E12 revisited the Wells and the Idol so), never the
       Buoy, the Mermaids or the Sirens (neighbour-visited).
     Batch E12 (E08 T110, T111; survey `E08-garrisons-bonuses.md` §15) confirmed every row of it
     as the original's: D-59 (E12-1, E12-2: the team's garrison crossed with no visit, an empty
     neutral one a destination), D-60 (E12-4: the battle's tile decides, also for a hero standing
     on the entrance), D-62 to D-64 (E12-9, E12-10, E12-7), A-44's faithful side (E12-8), the
     garrison fought at once and unsplit (E12-6), the Idol's and the Temple's days and the
     Fountain's weekly values (E12-11, E12-12), the Well's refusal unmarked (E12-14) and the kind
     mark before a refusal (E12-17: increment 7's School of War). Beyond the rows it corrected the
     fifteen's visit modes: the hero stood on the Wells and the Idol and visited the Sirens, the
     Buoy and the Mermaids from the neighbouring water, as the class lists above say, not the
     templates' blocked tiles (ADV-Q51, E08 decision 317).
   - **Increment 13's kinds** (the import maps class 16 by subclass 0 to 6 and 85, 24, 84 and 25
     at subclass 0; another subclass is refused, no body is read):
     - **The bank** (`bank`; ADV-BNK-001): one kind for the eleven (the Cyclops Stockpile, the
       Dwarven Treasury, the Griffin Conservatory, the Imp Cache, the Medusa Stores, the Naga Bank,
       the Dragon Fly Hive, the Shipwreck, the Derelict Ship, the Crypt, Dragon Utopia), all in the
       base pack, with its **question** (attack: class 16 and Dragon Utopia; search: the Crypt and
       the two sea banks), one to four **levels** as data (a chance, one to four guard creatures
       with counts, an upgrade chance, resources, a reward creature and count, artifact counts by
       class: the original's `CrBanks.txt` with the executable's creature tables, D-65 the
       original), a search kind's **looted** once-bonus, the sea banks' **deck** and the
       Shipwreck's **coast**. Its visit mode is the original's class lists' (E08 decision 317's
       rule): **the Shipwreck visited from a neighbour** and from above, **the ten others
       entered** (the hero stands on the entrance), none from above. Not ownable, not weekly.
     - **The draw** (ADV-BNK-002), when the game is built, from the setup stream in object order
       with increment 7's rewards: the level (one draw over the chances); the artifacts, **relics
       first**, then majors, minors and treasures (D-68 the original), from the one pool of the
       random artifacts, chests and finds; the guards split by the original's rule for the
       level's number of creatures (five stacks for one, the Crypt's two fixed patterns, none from
       four on); the upgrade of the rule's slot by its chance, for a creature with an upgrade.
       Never again.
     - **The visit** (ADV-BNK-003; D-66 the original): an attack kind marks the visitor's team at
       once, tells a looted one so and does nothing more, else asks (a pending offer of the
       visitor's owner; declined, nothing more); a search kind asks first, looted or not, and only
       a yes marks the team; a looted one's search gives its once-bonus (−1 morale until the end
       of the hero's next battle, once per kind while the mark is held). `Revisit` visits an
       entered bank again under these rules.
     - **The battle** (ADV-BNK-004): a yes fights at once the guards as they stand, unowned and
       without a hero, at the entrance's tile; the battle is marked as a bank's by its cause (the
       visit's yes), never by the tile, so a battle between heroes on an entered bank's entrance
       is ordinary; the sea banks' on the sea terrain's deck, from the coast too. Lost or
       retreated, the survivors stay as its guards and it is not looted; with no guards standing,
       a yes gives the reward at once. The battle's setup and its rules are ADR-0017's (point 11)
       and ADR-0022's (point 8).
     - **The reward** (ADV-BNK-005; D-67 the original, as corrected): won, the reward is the
       visit's rest of a won guards' battle, **after the winner's levels** (ADR-0017 point 6, E08
       decision 342): the creature onto the army or into the army dialog, the artifacts in the
       record's order (relics first), the resources; then the bank is looted.
     - **The Shipwreck's passage** (ADV-MOV-009, ADV-SEA-002 amended; ADV-STUB-12 lifted): its
       water entrance is, for a hero not in a boat, a step from a stop node on land (the visit
       from the coast) and a flight's pass from land or water, as an empty boat's tile (the
       original's class 85 tests); a hero in a boat visits it from the water. The Derelict Ship
       stays a sea object visited only from a boat (D-46).
     Batch E13 (E08 T120, T121; survey `E08-banks.md` §14) confirmed every row of it as the
     original's: the kinds, levels and draws in the walk's order (E13-1), D-65 (E13-1, E13-10: the
     Naga Bank without gems, the Imp Cache's 2 Mercury), D-66 (E13-2, E13-8, E13-11 and E13-12's
     Shipwreck: a declined attack kind marked at once, a declined search kind not, a looted search
     asked and its −1 once per kind, `Revisit` asking again), D-68 (E13-1, E13-7: relics first),
     D-67's correction (E13-6: the levels, then the reward and its army dialog), the survivors as
     its guards after a retreat, an upgraded stack as its own creature (E13-9), the deck from the
     coast and from a boat (E13-5) and the Shipwreck's water entrance a flight's pass and a visit
     from the coast and from above, never a water walk's (E13-12).
   - **Increment 14's kinds** (the import maps classes 2, 7, 35, 99, 106, 213 and 221 at subclass
     0, 221 to 99's type with its class kept for its picture; another subclass is refused, no body
     is read). **Every one is entered** (the original's class lists, E08 decision 317's rule: the
     hero stands on the entrance, the move ends there, `Revisit` visits it again), none from
     above; visited every time, by every player (the original's human-only branches are the
     computer player's behaviour, E10's):
     - **The market** (`market`; ADV-MKT-001): the screens it shows (resources for resources,
       resources to a player, resources for an artifact, creatures for resources), the count of
       Marketplaces it trades as (5 for every map object) and a Black Market's stock classes. The
       base pack's Trading Post (99, 221; trade and transfer) and Black Market (7; purchase), the
       ab pack's Freelancer's Guild (213; sale).
     - **The rates** (ADV-MKT-002): the adventure part's market parameters (two value tables by
       resource, three factor tables by the count 1 to 10) and one computation in `h3-adventure`
       that the town's Marketplace reuses with its own count (E08 decisions 361, 370): each step
       as the original stores it, binary32 products and quotients rounded half up at the x87's 53
       bits, computed exactly in integers (`h3_kernel::arith::X87`, as quirk Q-0005's rates); a
       rate is a lot (so many given for one, or one for so many). D-71 the original's (E08
       decision 365).
     - **The Black Market's draw** (ADV-MKT-006), when the game is built, from the setup stream in
       object order with increment 7's rewards and increment 13's banks: one artifact per stock
       class in order from the one pool of the random artifacts, chests, finds and banks (the bans
       and the map's artifacts marked). Never again (no restock).
     - **The Altar of Sacrifice** (`altar`; ADV-ALT-001 to -003): the experience by artifact class
       (1 000, 1 500, 3 000, 6 000, a special one 0), the artifacts never sacrificed (the Spell
       Book, the Catapult), the most per sacrifice (23), a creature's experience (5 × ⌊AI value /
       40⌋) and the factions whose heroes sacrifice artifacts or creatures (by the hero's class's
       faction: Castle, Rampart, Tower artifacts; Inferno, Necropolis, Dungeon creatures;
       Stronghold, Fortress, Conflux both). Each item's experience is the hero's gain
       (HER-EXP-001) truncated per artifact and per stack (D-73 the original's); the special
       artifacts go for 0 beside others (D-72 the original's, A-47 accepted: E08 decision 367);
       a sacrifice of no experience is refused; the army keeps one creature. Its visit sets the
       team's kind mark.
     - **The Hill Fort** (`hill_fort`; ADV-HFT-001, -002): a stack of a creature with an upgrade
       in the enabled packs upgrades for the cost difference times the count, the gold alone
       scaled by the creature's level (free at 1, 25, 50 and 75 % at 2 to 4, whole from 5) and
       rounded down once per stack (D-74 the original's). The four elementals have an upgrade only
       under the ab pack, so with the base pack alone none upgrades, on every map alike (E08
       decision 378: the original's game version 0, which skips them, is the scenario dialog's,
       never the map's format; an RoE campaign's in the Complete edition, the recorded
       deviation). Its visit sets the team's kind mark.
     - **The War Machine Factory** (`war_machine_factory`; ADV-WMF-001): the war machines it sells
       (the Ballista, the First Aid Tent, the Ammo Cart, never the Catapult), each at its
       creature's cost, one of each the hero lacks, bought as its artifact into its position; the
       visit asks the hire question, and its yes opens increment 10's hire dialog with the factory
       as its source.
     - **A Black Market's purchase** is refused before paying when the hero cannot receive the
       artifact (no position takes it and the backpack is full: A-46 fixed, E08 decision 366).
     Batch E14 (E08 T129a, T129b, T130; survey `E08-trades.md` §21) confirmed every row of it as
     the original's: the seven entered, none from above, `Revisit` opening each again (E14-16);
     the rates and D-71 (E14-1, E14-5: 10 Pixies 170 gold, 2 Vampires 2 wood; a wood 75 gold, 833
     gold a wood, 3 mercury a gem), the guild's last creature kept (E14-2), the transfer 1 : 1 to
     the other player (E14-6); the draw three, three and one from the allowed pool, never
     restocked, a sold entry left empty (E14-3); A-46 as read (E14-4: the price paid, the artifact
     lost, the entry emptied; the engine refuses it); the Altar's screens by faction (E14-7), its
     values (E14-8), D-72 and A-47 (E14-9: the special ones for 0 beside a treasure, the Catapult
     refused), D-73 (E14-10: 21), the last creature kept (E14-11), a level-up with the Altar
     beneath (E14-17); the Hill Fort's prices and D-74 (E14-12: free, 125, 37, 56, 2 000 gold and
     2 gems, four Air Elementals 25), its states (E14-13); the factory's machines (E14-15). E14-14's
     RoE-format map played at the game's version SoD and upgraded its Air Elementals, as the
     packs' rule above (E08 decision 378).
   - **Increment 15's kinds:** `prison` (class 62; visited from a neighbour, by every player; its
     visit's outcome names the prisoner, the game decides: the eight heroes, the store; freed, the
     hero is placed on the entrance with a full day's land points, nothing revealed or visited) and
     `empty` (class 50, the Market of Time: entered, never visited, the move ending on its entrance).
   - **The adventure spells** (the adventure part's `[[spell]]` bindings of five core spells to a
     closed `AdventureSpell`; `[params.spells]`: the door's points by mastery, the target window
     9 × 8, the most boats): each cast is checked by the adventure after the game's checks
     (ADR-0017 point 1) and applied infallibly; a charged failure (Summon Boat's and Scuttle Boat's
     chance, a boat not found or not created, the door's wrong or hidden target) is an accepted
     command. Summon Boat's choice by `ADV-QUIRK-53` (the reading's order, or the straight
     distance on the hero's level), A-49 accepted, `ADV-QUIRK-54` (a re-cast) and `ADV-QUIRK-55` (the
     door's wrong target charged) fix-optional, the window's extra row fixed (`ADV-QUIRK-56`). No
     spell book is needed for a cast on the map (ADR-0013 point 17.3). From E09's increment 8
     (TWN-TPT-001, -002; E09 decision 287 call 1; TD-40; design note `E09-design.md` Part J
     §142, §144; `ADV-STUB-20` lifted) the part binds **six** core spells; the sixth behaviour,
     **`AdventureSpell::TownPortal`** (spell 9), has its **points per mastery** in
     `[params.spells]` beside the door's (300, 300, 300, 200: required and spent). After the
     game's gates (ADR-0017 point 1), in the original's order, each refusal typed, free and
     changing nothing: the points below the binding's at the mastery; no town of the hero owner's
     team; the hero in a boat; then the destination. **At Advanced and Expert** the target is the
     entrance of a town of the hero owner's team (own or an ally's, never neutral) on which no
     hero stands (a garrison hero no obstacle), else `Target`; **below Advanced** no target
     (`Target` with one): the team's town whose entrance minimises dx² + dy² from the hero's
     tile, **the level ignored**, the first in `TownId` order on a tie (TD-40), refused when a
     hero stands on its entrance (no fallback). Then the arrival (point 3). Batch TWN-8's TWN-8-3
     confirmed TD-40 (E09 T75: the tie to the first town in order, the nearer town on the other
     level at Basic; at Advanced and Expert the list of the team's towns without a visitor, an
     ally's chosen).
   - **The flight over the unexplored** (`ADV-QUIRK-15`, reclassified fix-optional, E08 decision
     399): on (`faithful`), the original's: an unexplored tile is passable only flying, never a
     stop, refused when truly rock. Off (`strict-fixed`), the compromise: an unexplored tile is
     assumed flyable at a pass's price, never a stop; the move walks step by step, each step
     revealing; a step whose revealed tile the hero may not pass is not made, the move ending on
     the last stop node reached, charged only the steps up to it (the passes after it free, their
     reveals kept), the rest dropped (E08 decision 407). Walkers and water-walkers
     never enter an unexplored tile in either setting.
   - **E12's increment 4, a computer's moves** (ADV-MOV-015, -016; design note `E12-design.md` §55
     to §57; E12 T38, T39):
     - **Into the fog** (`ADV-QUIRK-89`). With `quirk.adventure.computer_moves_into_the_fog` on
       (`faithful`), `MoveHero` of a hero whose owner's seat is no human's (`Seat::human`), refused
       by the rule above, is checked again as if every tile were explored (`Side::revealed`), the
       end of a walk and of a flight included; refused there too, the first reason is given. The
       reachable tiles, the route and the listing keep the explored rule for every player: such a
       move is taken when asked for, never offered, and a move they offer stays as offered. Off,
       and for a human's seat, moves stay as above.
     - **A flight's stop** (`AdventureCommand::FlyTo`, ADR-0017 points 1 and 13; as built by T39): a
       flying hero's walk with its player's stop in one command: nothing visited there and, under
       `ADV-QUIRK-72`, no guard's attack, where the walk could go on. Any player's.
     - **No hero stands where none may stop.** The original's computer flyer whose step in
       mid-flight is not paid stays over water or an obstacle with 0 points; here the flight is not
       made and the points are lost (`ADV-QUIRK-91`, `exploit-fix`).

   This amends this point's rule that the legal moves never depend on a hidden tile: it holds
   under `strict-fixed`; under `faithful` the flight's reach, the door's targets (`ADV-QUIRK-51`)
   and Scuttle Boat's (`ADV-QUIRK-52`) read the hidden truth, as the original's (the user's flags,
   E08 decisions 399, 402; E08 decision 7: the AI trains under the profile played).
   Batch E15 (E08 T139a; survey `E08-spells.md` §18) confirmed every row of it as the original's:
   the prison visited from the neighbour, its prisoner on the entrance facing right with a full
   day's points, last in its owner's list (E15-1), the eight heroes on the map with garrisons not
   counted (E15-2), the Market of Time entered and never visited (E15-3); the ground's and the
   anti-magic garrison's refusals (E15-4), the door's casts a day by the mastery on a raising
   ground (E15-5) and its points (E15-6), its charged failure on water (A-52, E15-7), its hidden
   targets (A-53, E15-8: a click on a hidden blocked tile is no cast and reveals nothing) and the
   window's extra row (A-54, E15-16); Summon Boat's last boat first, from another level (E15-9a),
   and its owner test, the player's boat over another player's nearer one (E15-9b; D-75); Scuttle
   Boat's hidden empty boat a target, nothing revealed at its sinking (A-50, E15-10); Fly's
   re-cast free and without effect, a cast aboard refused (A-51, E15-11); the flight through the
   unexplored at the hidden truth's prices (A-13, E15-13); no path over hidden water for a
   water-walker (D-78, E15-14); a worn scroll's spell cast without a book (D-79, E15-15).
   - **E10's increment 1** (the teams and a defeated player's objects; E10 decisions 15 to 17;
     design note `E10-design.md` §4, §5, §7, §11): "a team is one player" ends; every rule naming
     the team reads the teams (an ally's ownable not flagged, a mine's Leave Guards its owner's
     alone, an ally's dwelling's dialog read-only, an ally's Shipyard's boat, a team's garrison
     exchanged and passed, the visit marks the team's, a monolith's exit holding a hero of the
     team no candidate). A step toward a hero of the team **meets** it (ADR-0017 point 6), an
     enemy's is a battle as before. A town of the team is entered, never besieged; the siege of a
     town whose visitor is the owner's ally follows the original as read by E10 T3c (no longer a
     refusal). A **defeated player's** Shipyards, mines, Lighthouses, dwellings and garrisons
     become neutral (a mine's guards and a garrison's army kept; ADV-OWN-004), each told as
     freed, and its heroes leave the map (a boat with them), by an infallible step the game calls
     (ADR-0017 point 1). *As built (E10 T3b2, T3c1, T4):* the visit marks are the team's where
     the original's tile bits are (the objects of the survey's 0x4FBF90 callers: each ally told
     part by part, `ObjectKnown`), the Corpse's, the Lean To's, the Spring's and the University's
     the player's own (`Find::team`, adventure ruleset part v27); the siege of an ally's visitor
     merges the garrison into the visitor's army, the defending side the town owner's (its seat,
     funds, human flag and colour), the hero's own facts its owner's; the freed objects in the
     order Shipyards, mines and Lighthouses, dwellings, garrisons (`free_owned`).
5. **Fog of war.** Each player has an explored layer (a bitset grid). An explored tile stays
   visible with its current content until a rule clears it (a Cover of Darkness: the Necropolis
   building's at the day's start, the object's at its visit): no line-of-sight memory (VCMI, survey `E08-adventure-core.md` §2). Reveals set disk-shaped areas;
   clearing is supported. A hero reveals with its radius (ADR-0013 point 13.4) when the game is
   built and around each step's tile; a radius grown in the day shows at the hero's next step
   (the original's, `ADV-QUIRK-18`, fix-optional): `strict-fixed` also reveals around every hero
   for its owner at each new day's start (D-26). The original's own new-day reveal around
   everything a player owns follows a Cover of Darkness's hide and comes with it (E09). From
   increment 9 a **flag** reveals the tiles within 3 of the object's entrance to its new owner
   (its team from E10; ADV-FOG-002's disk), and the start of the game reveals the same around
   every object owned at load, a Lighthouse too, as the original does (batch E9's E9-4 and E9-6;
   its `reveal_owned` from `adventure_manager_start`, as VCMI: A-33 withdrawn). From E09 a
   change of a **town's owner** reveals to the new owner the tiles within the town's **reveal
   radius** of its entrance (`h3-towns`' derivation: 5; a Tower with its Lookout Tower 20; a
   Tower with the Grail every tile of every level; survey `E09-towns.md` §8.3), its team's from
   E10; the start of the game reveals the same around every town owned at load, with the other
   owned objects. From increment 10 a **dwelling's flag** reveals as a mine's (within 3 of its
   entrance, to its new owner's team), and the start of the game reveals the same around every
   dwelling owned at load. From increment 11 a **jump** reveals the tiles within the hero's
   scouting radius of the exit to its owner, as a step's reveal; an exit a hero occupies first
   reveals the tiles within 1 of it to the mover's owner (the original's, before the battle or the
   meeting: batch E11's E11-7). From increment 12 a **garrison's flag** reveals its radius (the
   flag radius, 3) around its entrance for its new owner, and an owned garrison at the start for
   its owner, as every ownable object's (batch E12's E12-5: radius 3, not 2 or 4). The
   **fringe** is the hidden tiles touching an explored tile (the reveal's shape: ADV-Q5). A viewer
   sees on explored tiles the public part of their content; on the fringe terrain, roads and rivers,
   plus object appearance under the `faithful` profile once `ADV-QUIRK-1` is confirmed (Q30's rule:
   until then the clean behaviour only); nothing else of a hidden tile. Shared vision of allies
   comes with teams (E10).
   From increment 15 three reveals: a door's arrival reveals around it by the scouting radius
   (increment 11's jump; batch E15's E15-8); under `strict-fixed` a door's failed cast onto a hidden
   tile, and every Scuttle Boat cast onto a hidden tile, reveal **that tile** for the caster's team
   (E08 decisions 399, 402); under `faithful` neither reveals, as the original's (E15-8, E15-10).
   **E10's increment 1** (GAM-TEM-002; design note `E10-design.md` §3): **each team has an
   explored layer**: every reveal (a step's, a placement's, a flag's, a town's, a jump's, a
   door's, the Cartographer's, `strict-fixed`'s new day's, the failed casts' tiles) writes its
   team's, every hide clears every team's but the town owner's; a viewer reads its team's, the
   fringe its team's. "Shared vision of allies comes with teams" is built.
   **From E09's increment 7** (TWN-COV-001; E09 decisions 242, 245 (7), 247; design note
   `E09-design.md` Part I §121 call 6, §128, §129) **the fog may lose tiles**: on every new day
   (never day 1) after the day's town work and before the income (ADR-0017 point 3), each town
   with a standing `cover` building, whatever its owner, clears from the explored tiles of every
   team but its owner's (every team's for a neutral town) the tiles of its level with
   dx² + dy² ≤ (radius + 0.5)² around it (420 for 20); confirmed by batch TWN-7's TWN-7-7 (E09
   T64; TD-34, TD-35: nothing on day 1, from day 2 the disc round the entrance hidden for every
   other team, kept round the allies' objects). Once after all the hides, **every
   player's owned objects re-reveal** around themselves as the original's `reveal_owned`
   (ADV-OWN-002 widened: the start's reveal with the heroes' scouting radius added; T69 checks the
   kinds against survey `E09-hero-buildings.md` §6.2), each for its team. A **town's build** of a
   building with a `reveal` role (the Lookout Tower's 20) reveals at once for the owner's team,
   E09's increment 1's town reveal (`TownReveal`; TWN-SGT-001), `reveal_owned` staying the new
   game's and `capture_town` the capture's.
   **From E09's increment 8** (TWN-TPT-003, TWN-CGT-001; design note `E09-design.md` Part J
   §144, §145, §153): Town Portal's and the Castle Gate's **arrival** reveals the tiles within the
   hero's scouting radius of the destination's entrance for its team, as a jump's (increment 11)
   and a door's (increment 15). A dug Hole is seen as an added object under the fog's rules
   (point 6).
   **E12's increment 3** (design note `E12-design.md` §38 to §40, §43, §48): the Hut of the
   Magi's visit reveals for the visitor's team, as an observatory's (each Eye's disk, E12 T24b).
   **The fog may lose tiles inside a command**, not only at the day's start: a Cover of
   Darkness's visit (a move's, or a held visit's rest after its guard's battle; E12 T25) hides
   its disk from every other team, then every player's owned things re-reveal as at the day's (a
   radius grown in the day shows there at once); `h3-map`'s isolation and view properties allow
   exactly the loss `TilesHidden` tells (E12 T27a). Visions' reach, View Earth and View Air reveal
   nothing: no explored tile is set by a spell of information (E12 T34c's golden).
6. **Information hiding.** `observe` and `project` take the viewer (ADR-0004 point 6). An
   event's visibility is resolved when it is emitted, with the state at hand: it carries the
   players who may see it (a move per step, since the fog changes during it), so `project`
   needs no state and a viewer learns of a move only where it can see it.
   **A step seen at one end is told whole** (amended 2026-12-29 for E24 L6; the user, MCL-Q44 (a),
   2026-12-22: the original draws a hero stepping out of the fog and back into it, `step_seen`
   0x480000): a viewer that sees the hero on the tile a step leaves or enters is told both tiles
   and which of them it sees. The other is a neighbour of the one it sees; nothing else of it is
   told (no terrain, no object, nothing that stands there), the viewer's observation holds the hero
   only while it sees his tile, and a step neither of whose tiles shows him stays untold. A
   **jump** (a teleporter, Dimension Door, Town Portal, a gate, a summoned boat) is no step: each
   viewer is told the ends it sees and nothing of the other, so no hidden exit is learned
   (A-41 stays not reproduced).
   **A computer player's turn** tells two things more (the same amendment; the user, MCL-Q43 (a)
   and MCL-Q45 (a), 2026-12-22): every viewer the **level of its hourglass**, 0 to 9, the share of
   its heroes' movement used up as the original's panel shows it (`status_other_turn_step`
   0x4536F0), never the points or the heroes' number; and, **in a game on one
   machine only** (a single game, a hot seat), the players that see the hero **which hero's turn
   it is**, one that stands still too (the original's view goes to him, `ai_hero_turn` 0x5261F0;
   not in a network game, 0x5262C4, so a server never tells it).
   Object contents beyond their appearance, other players' private state and all RNG state stay
   hidden. An object is shown whole (its type, its tiles, the viewer's own state of its type)
   once the viewer has explored any tile it covers (VCMI's `isVisibleFor`), or on the fringe
   under `ADV-QUIRK-1`; tiles show live occupancy. Contents (amounts, a campfire's resource) and
   other players' purchases and keys are never shown; an object's removal is seen by the players
   that have explored a tile it covered. Of a monster a viewer sees its creature and its count
   as the original's word (few … legion), never the count, aggression, flags or treasure; of
   another player's hero its identity, owner, class and its army's creatures with their words;
   of a battle nothing but its owners' (each its side's observation, ADR-0013 point 9), whose
   effects reach other viewers as removals where they see the tiles. The observation is materialised per viewer as flat planes; the env's encoding (T9)
   reads those, never the grids. T8 writes the viewer knowledge list into `docs/06-security.md`
   (the adventure epic owns it), including the fringe case of a public appearance with hidden
   contents. From increment 6 a hero's army, formation, flag and details are its owner's only,
   so every management change, a meeting and an army dialog are told to the owner alone; another
   player learns of a meeting only the step it sees (a step is a step), and of the group only the
   monster's leaving where it sees the tiles. From increment 7 chests, scrolls and boxes look
   alike; an artifact lying on the map is named by its picture, one the map places and, *since E24
   L5 (amended 2026-12-29; ADV-PIK-007, MCL-Q3)*, the one a random artifact became as the game was
   built, whose picture the original draws (0x4C9990): its identity is public where the object is
   seen (`ObjectView::artifact`), a player's world holds it, its guards stay hidden until its
   question; every other content and every other draw stays hidden until a
   visit. A visit tells its visitor's owner what the original's dialog shows and records the
   owner's **knowledge** of the object (a Shrine's spell, a hut's skill, a Tree's price, a
   University's skills, a find emptied, a Pyramid looted), which that player's observation shows
   from then on, *told to it after the command since E24 L5 (`ObjectKnown`, `HeroMarked`), and as
   its team's own last visit left the object: a find that another team empties later is told to
   nobody else and stays as it was in this knowledge until the next visit (R-l5-3)*. A hero's
   once-per-hero marks and bonuses are its owner's. An **event is never
   observed**, not even by its visitor's owner after it fired; its firing is told to the visitor's
   owner alone, its removal to no one. Removals of picked-up objects are seen where the tiles
   are, as a pile's. The legal moves never depend on an event (A-23 withdrawn), so they reveal
   nothing of one before it fires. From increment 8 a viewer sees on its explored tiles every
   **empty boat**: its tile, type and facing, never its owner or captain; of every hero it sees
   whether it is in a boat (its boat's type: the original draws the hero's flag on it); an own
   hero's day's maximum is its owner's, and since E24 M6 T9 whether it can still move today
   (ADV-MOV-018: its points against the price of a step from its own tile, nothing around it read),
   told with them (`MovementChanged`). The sea's pickups look alike to every viewer until a
   visit, as the chests; their contents stay hidden. A boarding, a landing and a boat leaving
   with its hero are seen where their tiles are; a bottle's message is told to its visitor's
   owner alone. From increment 9 every viewer sees an **owned object's owner** where it sees the
   object. A mine's daily production, and so an abandoned mine's drawn resource, is its owner's
   team's knowledge, never another's; a mine's guards are seen as the original's hint shows them
   (the size word of their total count, every stack counted, an upgraded one too, and their
   creature only when all are of one), their stacks and counts by the owner's team. A Shipyard's
   boat tile is static and its owner's team's (E08 decision 229: public until E08 T87a; the team
   has explored every offset, so the tile tells no other viewer which earlier offsets were land
   or held an object). A weekly object's **visited mark** is its visitor's
   team's (a Garden's too, E08 decision 222), kept through the weeks (the original's hint reads
   "visited" from it, never "emptied"); its contents are never shown, before a visit or after. A
   month's monster is seen as any monster where its tile is; a monster's fraction is never shown
   (its word follows its count). A flag, a built boat and an added monster are seen where their
   tiles are; a mine's income, a weekly object's gain and the guards' exchange are told to their
   owner alone. From E09 (E09 decision 11; the original's levels, survey `E09-towns.md` §12) a
   viewer that has explored a tile of a **town** sees the town as an owned object (its type,
   tiles, `TownId`, owner) and, through the game, its **public facts**: its faction, whether it
   has a Capitol and a fort and the fort's level, its name, and whether it is defended where the
   step tells it (the cursor; *amended 2026-12-29, E24 L5, MCL-Q37 (a), TWN-VEW-010:* told with a
   hero's moves, for its owner alone, for every town **and map garrison** of another team or none
   whose entrance it has explored and which an army defends, at every garrison level, 0 too: the
   attack's cursor of 0x40EAD7 and 0x40EB40, nothing of the army itself). Its **garrison** another team's viewer sees by its **level**, the
   number of its own towns with a Tavern: none at 0, the stacks' creatures at 1, with their size
   words at 2 or more. The counts, the hall, the income, the silo's resources and the garrison
   hero's mark are the **owner's team's**, or a viewer's whose hero within reach has expert
   Visions or a Rogue (the creature) in its army (survey §12.3; Visions when it is placed, E08's
   "Not placed yet"). The visiting hero is seen as any hero. Every other building and every
   derived fact (the Escape Tunnel, ADR-0023 point 2) stays the owner's. A capture is seen where
   its tiles are; its reveal is told to the new owner alone. `docs/06-security.md` lists it (E09
   T8c; the design note gives the words).
   **From E09 increment 2** (E09 decision 47, the original's views): a town's **buildings** (its
   ever-built and forbidden sets, so its standing ones) are its **owner's**, as the town screen
   opens from the town list at any time; a player one of whose heroes enters an **ally's** town
   learns them at that visit, as the original's town screen opens for an allied town (survey
   `E09-towns.md` §7.2), told by the entering step to that player alone (with E10's teams: until
   then no town is an ally's). **Whether a town was built in today** is public where the town is
   seen (the popup's portrait, survey §12.3); its fort and Capitol stay public as the picture
   shows them, changing with a build. The boat spot is told to no one in increment 2 (whether
   the town may build a Shipyard is in its owner's buildings). The game composes these views
   (ADR-0017 point 2); `docs/06-security.md` lists them (E09 T15).
   **From E09 increment 3** a town's view at the level that shows its garrison's army
   (TWN-VEW-001, level 3) shows a garrison hero and its army as the garrison; its owner sees its
   garrison heroes among its own heroes, each with its town in place of a tile, and nobody sees
   one on the map.
   **From E09 increment 4** a hired hero's appearance is told as a hero's coming into sight: to its
   owner, and to every player that sees its tile (ADV-FOG-004, ADV-FOG-005, as a step's `seen_to`),
   by the game's `HeroHired` (ADR-0017 point 2), which names the hero, its type, its owner and its
   tile, so a viewer's fold adds it as the map shows it (no gap of `SRV-STUB-3`'s kind); its tavern
   slot is named to its owner alone. The owner's own view of the hero (its army, formation and
   tactics flag, its details) is the tavern slot's view it held with the parts that view did not
   show (`HiredPartSeen`, to the owner alone: E09 decision 141, ADR-0017 point 2), its points told
   by `MovementChanged` as for any own hero. A dismissal is told as a removal (`HeroRemoved`, as a
   battle's loser: its owner and the players that see its tile). A Den of Thieves' visit tells the
   visitor's owner alone (the guild's view is the viewer's, ADR-0017 point 2). The away records are
   the game's and never shown but as the tavern slots' views.
   From increment 10 every viewer that sees a **dwelling** sees its type (so its name and
   creatures; a random dwelling's drawn type, footprint and moved anchor, as the original draws
   it) and its owner; **never its counts or guards** (the original's hint and popup show neither,
   batch E10's E10-10). A **Refugee Camp** shows its type only, never its creature or count, and
   no knowledge of it is kept after a visit. The guards' question (its creature and size word),
   the hire question (a camp's creature), the free creatures joined or refused, the dialog's
   counts and costs and the purchases are told to the visitor's owner alone. A flag is seen where
   its tiles are, its reveal told to the new owner; the guards' battle is seen as any battle; the
   week's refill and the camps' draws are told to no one. `docs/06-security.md` lists it (E08
   T92).
   From increment 11 every viewer that sees a **teleporter** sees its type (a monolith's channel:
   the picture's colour), never a channel's exits or a gate's pair. A **jump** is seen as a step's
   two ends by the players that see the hero on either (a new event with the step's fields and
   projection): a viewer that sees one end only is told that one, so no viewer learns a hidden
   exit (A-41 not reproduced: the original's view moves to the exit, batch E11's E11-18). A jump's
   reveals are told by the explored tiles alone. A Whirlpool's loss and "leads nowhere" are told
   to the visitor's owner alone; a battle at an exit is seen as any battle, a meeting at a gate as
   any meeting; a revisit is told only by what its visit tells (no step). `docs/06-security.md`
   lists it (E08 T102).
   From increment 12 every viewer that sees a **garrison** sees its type and owner, and **its army
   at the viewer's level** (the town's garrison levels: the owner's team or Visions at level 3 in
   reach of the entrance all, else by the viewer's towns with a Tavern), the game's view (ADR-0017
   point 2); its removable flag only the owner's team. Every viewer that sees a **bonus
   visitable** sees its type; a viewer's team's **kind marks** are its own; a Fountain of
   Fortune's knowledge is by object, its **value never**; a Spring's entrances' state never (a
   weekly object's contents never show). A hero's marks and their amounts are its owner's (its own
   hero's view on the map). The exchange's moves, the movement gains, the Sirens' losses, the
   Stables' upgrade and a refused visit are told to the visitor's owner alone; a garrison's changed
   army to every viewer that sees it, at its level. Batch E12's E12-16 read the hint so (the name
   and "not visited" before a visit; the bonus line and "visited" for the visitor after; nothing
   over an unexplored tile). `docs/06-security.md` lists it (E08 T112).
   From increment 13 every viewer that sees a **creature bank** sees its type, and by its team's
   visit mark what the original's hint shows: not visited; visited and looted or with no guards
   standing; or the word of the guards' total count with their creature when every stack is of
   one (as a mine's guards, without their stacks). The mark and that view are live for every team
   that visited (a battle's survivors, the loot). The level, the counts, the upgrade, the
   artifacts and the reward stay hidden until the battle and the win. A looted visit, the offer,
   the reward and the once-bonus are told to the visitor's owner alone; a team's new marks to its
   players; the hint's change to the players whose team visited it. Batch E13 read the hint so
   (E13-2: the size word and the creature for the visitor's team, "not visited" for the other;
   E13-9: by the survivors). `docs/06-security.md` lists it (E08 T122).
   From increment 14 every viewer that sees a **market**, an **Altar of Sacrifice**, a **Hill
   Fort** or a **War Machine Factory** sees its type, the same to all (no owner); the market's rates
   are the ruleset's, public. **A Black Market's stock** is server-only but in its visitor's open
   decision, whose view shows the seven with the sold ones empty to the owner alone; a viewer keeps
   nothing of a market it visited (the original shows the stock only in the window). The Altar's
   and the Hill Fort's kind marks are increment 12's (told to the team that gains one). A trade's,
   a sacrifice's and an upgrade's changes are the game's events to the owner; a transfer shows
   its recipient its gain alone. `docs/06-security.md` lists it (E08 T131).
   From increment 15 a viewer that sees a prison sees its type, never its prisoner (batch E15's
   E15-1: the original's popup names the prison alone); a freed prisoner arrives as a hired hero
   does (its owner and the tile's viewers). A hero's day spells are its owner's; other viewers see
   their effects only (a door's jump by its two ends, a boat's leave, arrival, creation or sinking
   by its tiles). A failed cast and its reason are the caster's. `docs/06-security.md` lists it
   (E08 T140).
   **From E09's increment 6** (TWN-VEW-005; design note `E09-design.md` Part H §101, call 6) **the
   merchants' stock** is seen only in its window: the market view (GAM-DEC-011's `MarketView`) of
   a town's window shows it with its prices to the window's owner alone, as a Black Market's,
   beside the artifact sale's places; no event tells anyone else that a purchase emptied an entry.
   The boat at a town's spot is the map's view (fog as ever). `docs/06-security.md` lists it (E09
   T55a: the stock's projection, the town commands' validation lines).
   **E10's increment 1** (GAM-TEM-004; design note `E10-design.md` §6, §11): a viewer sees a
   hero of its team at the popup's top level (the exact army, as Visions' level 2), a town and a
   garrison of its team at level 3, a mine of its team's resource; a player whose hero enters an
   ally's town learns its buildings at that visit (built). A freed ownable is told to the players
   that see it and to its old owner. `docs/06-security.md` lists it (E10 T2). *As built (E10 T3b2,
   T3c2):* `PlayerView::team`; each ally's hero's army exact (`HeroInfo::army`), each slot a
   command changes told to the owner's allies after it (`HeroStackSeen`; since E12 T32 the
   army by slot in the quick view, `HeroInfo::quick`, told by `HeroGlanced`, E12's increment 3
   below); a player whose hero
   visits an ally's town sees its buildings while the hero stays, told at the entering, at every
   change and at the leaving (TWN-VEW-004).
   **From E09's increment 7** (TWN-VEW-006; E09 decision 247; design note `E09-design.md` Part I
   §129, §133) each team is told the tiles it lost, a new adventure event **`TilesHidden`**, to
   that team alone; the re-reveals as E08's (the explored tiles). A hero's marks of towns are its
   owner's, seen in its visit view as E08's marks; the towns' sea points are their player's. The
   protocol's fold and the server's projection follow; `docs/06-security.md` lists a team's lost
   tiles (E09 T65).
   **From E09's increment 8** (TWN-PUZ-001, -002, TWN-VEW-007; E09 decisions 278, 284; calls 7, 8;
   design note `E09-design.md` Part J §146, §147, §148, §153): **the Grail's place is in no
   view**, a player's or a spectator's: no observation, projection, protocol message or event
   carries it; it can only be inferred (decision 284). **The puzzle map** is a projection for a
   viewer player, never a command and never a draw: the state is the same whether or not, and how
   often, a player looks (`TWN-QUIRK-28`, T-34 fixed in every profile, decision 278; ADR-0017
   point 4). It carries the count (the viewer's team's marks v of n, the pinned table), the
   uncovered pieces (the first c ranks of the viewer's colour's walk, through the viewer's chosen
   faction's order) and, for each **view tile whose centre lies in no covered piece's
   rectangle**, its terrain, **by its place in the view**, and, for each **view tile an uncovered
   piece touches** (amended 2026-12-29 for E24 L8, protocol v171: until then the centres' tiles
   alone; MCL-Q557 (a), the user, the same day), its terrain's picture and the pictures of the
   non-flat objects drawn there (no rivers, roads, flat objects, heroes or shroud), each object
   whole by its anchor's place in the view, also where its other cells lie under covered pieces;
   for such a tile off the map the frame of the map's edge drawn there. Never the origin's map
   coordinates and **never the Grail's tile** (no mark, even with every piece uncovered or after
   the dig; T-41 does not arise), never a tile no uncovered piece touches; without obelisks, or
   on a map without a Grail, the pieces and no map. The new events: **`ObeliskVisited {
   obelisk, first }`** to the visitor's team; **`Dug { hero, found }`** to the viewers that see
   the tile, `found` to the hero's team alone; the Hole's addition as an added object's. Each
   player sees its own count and puzzle; the env's observation carries the same projection; the
   protocol's fold and the server's projection follow; `docs/06-security.md` lists the puzzle
   masked and the Grail's place never sent (T76). Batch TWN-8 confirmed the count and the order
   (E09 T75): TWN-8-1 TD-43 (6, 14, 23, 34 and 48 pieces at v = 1 to 5 of n = 5, each set
   holding the one before), TWN-8-2 TD-44 (each colour its own marks and walk, through the
   faction's one table).
   **E12's increment 2, the quests** (ADV-QST-011; design note `E12-design.md` §25, §29): a
   quest's facts (the mission, the deadline, a hut's reward) and the shown text reach the
   visitor's owner alone with its visit (`QuestShown`, `QuestCompleted`, the question); the
   viewer's **quest log** lists the held quests its player has visited, by type and anchor, with
   their facts (expired ones kept, completed ones gone). The visited bits, the defeat records and
   other players' quests are in no view. The texts (the map's, the defaults, the hut's empty
   message, the Seer's name) are the client's. *As built (E12 T15a, T17):* `QuestShown` names
   the text shown (proposal, progress, empty, expired) and no fact; the facts reach the visitor's
   owner in the question (`OfferKind::Quest`: the reward and the price) and in its quest log
   (`AdventureState::quest_log`, `MissionView`: a hero target by its type, a monster by its
   creature and anchor, never a hero id or an object index), the huts first, each in the map's
   order; a quest object's own view shows its type and nothing of its quest. The game carries the
   log in `GameObservation::quests` (ADR-0017 point 2); a property checks that no viewer's
   observation or log tells another player's visited bits or the records.
   **E12's increment 3** (ADV-INF-001 to -011; design note `E12-design.md` §40, §42 to §48; E12
   decisions 16 to 21):
   - **The objects:** the Eye's and the Cover's message and the Hut's count are the visitor's
     owner's; `TilesHidden` is told to each team that lost tiles at a Cover's visit as at the
     day's; what a viewer no longer sees leaves its view (`AdventureReveal::lost`).
   - **The day levels** of Visions and Disguise are the owner's (its own hero's view,
     `DaySpellsChanged`); other viewers see their effects only.
   - **The quick view** of another player's hero (the original's popup; level 1 was named here
     since E08 and is now built: `h3_game::HeroQuickView { level, stacks, facts, army }`, E12
     T32): **level 0** on a tile the viewer has not explored, the fringe's too (nothing: the
     original opens no hero popup on an unexplored tile, read at T32, so a hero drawn on the
     fringe under `ADV-QUIRK-1` shows none); **level 1** to every other viewer that sees the
     hero: the creatures packed in slot order, each with its count's size word; **level 2**
     (`QUICK_TOP`) to the owner's team and to a viewer whose own hero's Visions reach holds the
     hero's tile at level 2 or more: each count (its word kept), the primary skills, the spell
     points, morale and luck (`QuickFacts`); the team's army by slot within it (GAM-TEM-004
     amended); never experience, secondary skills, artifacts or spells. The owner's views are the
     hero screen's (no quick view for the owner, nor of a garrison hero).
   - **Disguise** (`h3_game::shown_stacks`, E12 T33) replaces the quick view's types (below
     Expert every stack the army's most valuable by AI value, the first in slot order on a tie,
     `ADV-QUIRK-84`; at Expert the most valuable creature of the owner's faction but the war
     machines, the highest id on a tie, a factionless owner's the most valuable factionless one,
     as read at T33) and, from Advanced, its counts (0) for every other team's viewer, and for an
     ally only under `ADV-QUIRK-83` (`fix-optional`, on in `faithful`: batch MOB-1's row 4); the
     team's army by slot is withheld while disguised to it. An ally whose open meeting holds the
     hero sees it true (the original opens no popup over its exchange screen; E12 T33's call,
     confirmed by the user at T35). The owner's views stay true (A-72: `ADV-QUIRK-85`, harmless,
     not reproduced; a faithful client may draw it with `shown_stacks`). The facts are never
     disguised.
   - **Visions' top level** of a town or a map garrison: a hero of the viewer's whose reach
     (`h3_adventure::VisionsReach`) holds the entrance at level 3, by a Visions creature or an
     Expert cast (TWN-VEW-003, ADV-GAR-006; E12 T29b); a change of reach is told by the views it
     flips (E12 T30).
   - **A wandering monster's count and answer** under Visions are not in any view: a query
     (`monster_glance`, ADR-0017 point 2).
   - **View Earth and View Air** tell the caster's owner at every cast, by an event
     (`WorldViewed`, a head), the world view of the tiles its team has not explored (the fringe's
     included), built from the state by **`AdventureState::world_view((core, part), player,
     (effect, mastery))`** (the core for `ADV-QUIRK-88`'s flag, E12 T35) (`state/world_view.rs`, E12 T34a): **`WorldView { sights, ground, flat }`**.
     The sights (`WorldSight { pos, kind, owner }`, in tile order) by mastery, Basic's at 0:
     Earth the resource piles, from Advanced the mines and the abandoned mines
     (`SightKind::AbandonedMine`, never its drawn resource: `ADV-QUIRK-87`, the client draws the
     wood pile's symbol; E12 decision 75); Air the artifacts but Spell Scrolls, from Advanced the
     heroes on the map, at Expert the towns; each with its owner, never which hero, faction or
     amount. A hero on an object's entrance stands for the tile under `ADV-QUIRK-88`
     (`fix-optional`, on in `faithful`: the hero's sight from Advanced Air, the object beneath
     never; the original's symbol reads the tile's class, D-99), `strict-fixed` showing both; an
     empty boat never lies on an entrance. At Expert Earth `ground` (`WorldGround { pos, terrain,
     road, river }`) for every unexplored tile and `flat` (`FlatObject`) for each object still on
     the map of a type the packs mark flat (`[adventure_flat] types`, adventure part v36) with an
     unexplored tile (E12 decisions 73, 74); the decorations stay the session's pictures
     (ADR-0017 point 2). Nothing is kept and the state's hash does not move.
   `docs/06-security.md` lists it (E12 T22; as built, E12 T35).
   **E12's increment 4** (design note `E12-design.md` §69): a hero's patrol is its owner's alone
   (`OwnHeroView::patrol`, and `HiredPart::Patrol` for a hero that joins it; E12 T40). A computer
   seat's move into the fog tells its player what the tile holds by its acceptance; nothing offers
   it, and no human's seat has it. An open exchange, its events and its commands name the garrison
   by type and anchor or by the exchange, never by index (E12 decision 88; since E12 T44).
   `docs/06-security.md` lists it (E12 T37; as built, E12 T45).

## Consequences

- A fork barely grows with map size; T5 measures it on 36×36 and 144×144 (E08 decision 11).
  Hot reads pay an indirection per leaf; T5 measures that against the flat copy, and a grid
  that loses on hot reads goes back to the user.
- `arch.toml` forbids the pointer-identity tokens in logic crates outside the persistent module
  `crates/h3-adventure/src/persistent.rs` (E08 T2). On acceptance `docs/03` gains the terms static map, explored, fringe, object kind,
  blocked and visitable tile.
- Object behaviour grows by variants with rule ids; the import's class mapping is the only place
  that knows the original's class numbers; a monster's split generator lives in its rule, not
  the kernel. In `faithful` a split needs no player's dice (the same tile and armies split the
  same way, as the original's); in `strict-fixed` it costs the attacker two draws.
- Increment 5 reaches every caller of the query and of `MoveHero` (the env's mask,
  `legal_moves`, the properties' plans); a walking hero's search keeps its cost (`bench-check`), a
  flyer's or water walker's holds a second node layer. The state keeps no new field: the passage
  and the prices are rules over the hero's details.
- The legal moves stay a function of the explored tiles alone (ADV-MOV-008, `docs/06-security.md`)
  at A-13's price: a flight over a wide range of obstacles stops at its unexplored edge until it
  is explored. The compromise (a route to the closest unexplored but free tile) would let a flight
  end there and must then settle what that tells the player of the hidden tiles it crosses.
- Increment 6: `HeroOnMap` gains the flag (the adventure state hash and its version). The army
  commands touch only armies; a meeting's artifact moves are the store's (ADR-0013 point 14), so
  the game checks both before applying either. The original's human-only reading of the flags
  (the formation and the tactics phase for a human player's side) has no counterpart: the engine
  has no computer player (E08 decision 16); E10 decides for its computer players.
- Increment 7: the adventure state grows by one block (the state hash and its version); the army
  left changes its storage; `fork-xl-144` moves by a reference count at most once a reward was
  visited. The callers of the reachable-tiles query (`legal_moves`, the env's masks, the
  properties' plans) do not change for events (A-23 withdrawn). The monster battle gains a second
  creature (the Pyramid's), which `split` lays out by the original's order table (ADV-MON-012).
  The import maps 31 more classes and reads the scenario's spell and artifact bans.
- Increment 8: the adventure state grows by the boats (a table and a grid), the hero's boat and
  its day's maximum (the state hash and its version); `fork-*` moves by two reference counts.
  The reachable-tiles query gains a search for a hero in a boat and the boat rows in the
  others; its callers (`legal_moves`, the env's masks, the properties' plans) see boarding and
  landing tiles among the destinations. The import maps seven more classes; the battle's
  battlefield reads the heroes' boats (ADR-0017 point 11). The env's observation encoding gains
  the boats and the in-boat flag (the AI lane's, ADR-0017 point 8). D-46 narrows increment 5's
  flight (ADV-MOV-009): a flight no longer crosses a water tile an object other than a boat or a
  boat's hero is visited from.
- Increment 9: the adventure state gains the owners, the weekly contents, the monsters'
  fractions and the objects added in play (state hash); the part gains six kinds and the
  week's, the month's and the Shipyard's parameters (part version); the import types seven
  classes and refuses three inputs (map import version). A day's start writes every growing
  monster and every weekly object once a week: a fork after it shares nothing of those tables
  until the next fork copies them again (the `day-start-xl-144` workload measures it).
- E09's increment 1: the adventure state hash and ruleset part (the town type and its kind) and
  the map import bump (the adventure lane's, `cross-lane`); the replays with a town re-recorded.
  The adventure never reads a town's buildings: the game passes it the reveal radius and adds the
  public facts to the observation.
- E09's increment 2: the adventure ruleset part bumps (the kind `Town`'s offsets); the static
  map's hash holds the town's boat spot as it holds a Shipyard's (its encoding unchanged; the
  states of maps with towns move, so the replays are re-recorded with the game's bumps). A
  shipped town whose faction has a Shipyard and no water loses a custom set's built Shipyard at
  the build (the census of the build task counts them, E09 design §32).
- Increment 10: the map's dwellings, random dwellings and camps become typed objects, so the
  shipped maps' static maps change (map import v16) and so do the golden replays on maps that hold
  them; the adventure part gains three kinds, `[params.dwellings]` and the random dwellings' table
  (ruleset part v16); the state gains the dwellings' and camps' blocks (adventure state hash v20).
  E09 bumps the same three; the second to merge bumps again. A week's step refills every dwelling
  by writing one field; a fork costs nothing more for a map whose dwellings are untouched this
  week, one reference count otherwise. The hire dialog's purchase rule is the map's, reused by
  E09's town recruitment (its increment 3) for the hero's or the garrison's army.
- Increment 11: the five classes become typed objects (adventure ruleset part v18; the map import
  bumps once more, v21, after E09's v20; the adventure state hash unmoved), so on 146 of the 160
  shipped maps the reach gains the entrances as destinations and the golden replays on maps that
  hold them change; the jump's draw gives `AdventureState::apply` the visitor's stream; the
  Whirlpool's protection is a core artifact effect kind (pack format v51, core ruleset hash v52).
  Decision 279's order (the guard first) changes every entered kind's visit on a guarded tile, not
  only the teleporters'.
- Increment 12: the seventeen classes become typed objects (adventure ruleset part v20, map import
  v22, adventure state hash v22: the heroes' bonuses and timed marks, the fortunes, the springs,
  the kind marks), so on 159 of the 160 shipped maps their entrances become destinations and the
  passages' garrisons crossable; the army commands gain the owner rule the town's rows reuse; the
  adventure's command application takes the day of the week.
- Increment 13: the five classes become typed objects (adventure ruleset part v21, map import
  v24, adventure state hash v26: the banks' draws and guards in the static map), so on 148 of the
  160 shipped maps their entrances become destinations (ten kinds entered, the Shipwreck visited
  from a neighbour or the coast) and a flight crosses a Shipwreck's water tile.
- E09's increment 4: the kinds `Tavern` and `DenOfThieves` bump the adventure ruleset part and the
  map import (classes 95 and 97, the town lane's task, `cross-lane`, after increment 13's v24); the
  adventure state hash does not move (neither kind holds state; the away records are the game's). A
  hire's placement and a dismissal's removal reuse a hero's arrival and a lost hero's removal (no
  new event of the adventure's); the census counts the shipped maps that import whole once both
  classes do (E09 design §78).
- Increment 14 (E08 T127b, T131): the seven classes are typed by five kinds of two packs, all
  entered; the market's rates live in the adventure part and `h3-adventure` and serve the town's
  Marketplace (E09 increment 5), so the town lane reads them through `h3-game` and `h3-towns`
  needs no rate; a Black Market's stock is the static map's with its sold entries in the visits
  block (adventure state hash's next version); the Hill Fort's elementals follow the enabled packs,
  not the map's format (batch E14, E08 decision 378); 1 058 objects on 148 shipped maps stop being
  inert blockers.
- Increment 15 (E08 T137b, T140): 89 prisons on 41 shipped maps and the one Market of Time stop
  being inert; the passage's row for unexplored tiles gains its two settings on the reach loop
  (measured at T142); the hygiene property holds under `strict-fixed` only, and its plans run that
  profile.
- E09's increment 7: the explored layers shrink for the first time: the client's fog, the
  server's projection, the env's observation and the AI's memory (E31) are told (T65, T69); the
  Cover's daily hide on a map-sized grid is measured at T69 (the bench). The adventure state hash
  moves once (v32).
- E09's increment 8: the static map gains one value written before it is shared (the Grail's
  place); the adventure state hash moves once (v33: the presence, the marks), so every golden's
  state hash moves, while a map draws its Grail after the setup's other draws (ADR-0017 point 4)
  and nothing else of its setup moves. The masked puzzle is built per viewer on request and at a
  change of its marks, never per step (its cost measured with T81); the map client draws it
  from the projection alone (E24).

## Alternatives considered

- A quadtree: pointer chasing on hot reads, disk-shaped reveals fragment it, the observation
  needs flat planes.
- An undo log instead of forks: may still serve tree search later; batched RL needs
  independent copies.
- Flat per-player copies: a fork costs the whole map; kept as T5's baseline.
- A persistent-collections crate: a dependency whose sharing, ordering and hashing we must
  control anyway.
- Objects as data-driven predicates: Tier 4 by the back door (ADR-0012). Code per original
  class: 200 match arms keyed by numbers.
- The split from the tile in every profile: predictable, so an attacker tunes its army to it
  (the user, ADV-Q13); monsters as their own context: they are map objects with a visit, the
  battle is the game's; a monster's exact count shown: the original shows the word only.
- Increment 5 (ADV-Q21): VCMI's layered pathfinder (a node per tile and layer: more than the
  original's two nodes per tile, which suffice until boats bring the sea's layer); the original's
  flight over unexplored tiles (A-13: the legal moves would depend on hidden terrain; kept as the
  basis of a later compromise); a flyer's visit from its tile refused inland (A-14, withdrawn by
  the user); a reveal at once when the radius grows (VCMI's for a skill: it rewards swapping
  radius artifacts between heroes).
- Increment 6 (ADV-Q24): exchanges whenever two heroes stand side by side, without a meeting (the
  original exchanges only in the meeting a step opens, which costs the step's points); one answer
  naming what to dismiss and where the group goes (a fraction of the original's dialog); VCMI's
  split bounds, or a flag for A-16.
- Increment 7 (ADV-Q28, ADV-Q29): the original's bounds (32 marks per class, 400 records) or a
  smaller bound of the engine's (E08 decision 133); the marks on each hero on the map (a fork
  copies a set per hero, 453 instructions with eight heroes against 19 for one block, measured,
  and a hero that leaves the map loses them); events as visitable objects (the original never
  draws them); A-23, an event's tile as a stop (withdrawn: the original's pathfinder never stops
  there, batch E7's E7-23 and the re-read, E08 T58); VCMI's side of the disputes (batch E7
  showed the code's side on every row, E08 T58).
- Increment 8 (ADV-Q32, ADV-Q34, ADV-Q35): boats as objects of the static map (they move) or as
  a plain array (a fork copies every record, and decision 164 allows a boat on every water tile,
  the XL map's 41 472); the original's 64 boats (`ADV-QUIRK-32`); a hero placed on water given a
  boat (VCMI; batch E8's E8-5 showed the original's hero on foot, D-44); VCMI's flyer or water
  walker taking a pickup or fighting a monster on water (D-45, reverted by E8-7) and its flight
  over an object on water (D-46: batch E8c showed the code's side).
- Increment 9 (ADV-Q36 to ADV-Q38): the owners as a per-tile layer (an XL map has at most a
  few hundred ownable objects, so a flag copying the block costs less than a grid's leaf, and
  the views read every owner); the month's monsters in a table of their own as the boats (a
  monster is the same kind wherever it came from; the boats' table exists because a boat
  moves); the weekly contents drawn in the original's tile walk (no draw is the original's
  anyway, ADR-0003's streams; object order is the setup's); a weekly object's contents once per
  player (VCMI's; decision 201); VCMI's neutral mine guards as one stack (D-47: batch E9 showed
  the split) and its whole-number growth (D-49: batch E9 showed the sixteenths).
- E09: a stored visiting hero (a second record of what the hero's tile already says); capture as
  a flag (ADV-OWN-001's step: a town's capture empties the garrison, reveals by the town's radius
  and leaves the attacker outside after a siege, none of which a flag does); the ally's defence
  built now (no teams until E10; TWN-Q2, E09 decision 16).
- E09's increment 2: the boat spot's offsets in the town part and the spot computed by the game
  from the static map's tiles (the map's terrain and objects are the adventure's facts, as a
  Shipyard's tile is); a spot only for the factions with a Shipyard (the adventure would read the
  town part); an ally's visitor seeing the buildings in its observation while it stands on the
  entrance (more than the original's town screen shows: it closes, and an ally cannot open it
  from the town list).
- Increment 10 (ADV-Q41 to ADV-Q43): an owned dwelling's guards on its owner's side (VCMI; the
  agent's first proposal of a flag, E08 decision 234: rejected by the user, decision 238, as the
  owner never puts them there, where an owned mine's guards are its owner's because Leave Guards
  puts them there); a dwelling's guards in the armies on objects as a mine's (the week's refill
  would clear every dwelling's entry of a table shared with the monsters and mines, where one
  field resets them all); a resolved random dwelling keeping the random dwelling's 2 × 2 (decision
  236: the original's entrance moves with the draw, batch E10's E10-7); the free creatures merging
  two of the hero's stacks first (VCMI's `mergeOnRecruit`; decision 235, D-52, confirmed by
  E10-3); the original's derivation of a random dwelling's dwelling (the last class-17 subclass
  listing the creature) instead of the part's table (the same outcomes as data, checked against
  the derivation by a test).
- Increment 11 (ADV-Q45 to ADV-Q47): VCMI's paths through two-way monoliths and gates with the
  exit named by the command (D-53, D-58), its weakest stack by AI value and the last slot on a tie
  (D-54), its loss of `max(1, ⌊n / 2⌋)` (D-55), its squared distance for the gates (D-56) and its
  Whirlpool draw in two steps (D-57); A-37's tile not a candidate, or VCMI's stay without a
  battle; A-38's lone stack past the bound kept as a `fix-optional` flag; the protecting
  artifacts as the Whirlpool kind's parameter; an exit on the other surface no candidate instead
  of A-42's refusal; a jump dropping the entrance's guard (the design's call before batch E11's
  E11-19) or the guard first for the teleporters only (decision 279); A-43's list reproduced, or
  a placed boat on a Whirlpool refused when the game is built (decision 280).
- Increment 12 (ADV-Q49 to ADV-Q51): VCMI's passage through any empty garrison with a visit on
  the way (D-59), its magic forbidden only against the garrison's own army (D-60), its merge into
  an ally's stack (D-61), its one refill a week for a Spring (D-62), its Stables giving nothing
  while the week's bonus holds (D-63), its ceil(count × 0.3) drowned (D-64); the Sirens' revisit
  reproduced with no flag or always fixed (A-44); the kind marks left for E24; a garrison's
  exchange as the Leave Guards dialog's copied group instead of a direct reference; the Springs by
  the original's counter; one kind per bonus class instead of six; the visit marks in the hero's
  details as the original's records keep them (a fixed set of 32 once-marks with their amounts,
  the day's and the week's marks beside them); the fifteen's visit modes from the templates'
  blocked tiles (the design before batch E12, ADV-Q51).
- Increment 13 (ADV-Q53): VCMI's Naga Bank gems and an Imp Cache without its 2 Mercury (D-65), a
  mark at every visit and a looted search's morale without a question (D-66), the artifacts
  treasure first (D-68); the banks' visit modes from the templates' blocked entrance (the survey
  before T118b1); the levels' stacks pre-split in the data (VCMI's form) instead of the original's
  split rule; two kinds (attack, search) instead of one; a bank offer kind beside `Fight` and
  `Search`; the bank battle marked by its tile, as the anti-magic garrison's.
- E09's increment 4 (`TWN-Q16`): the adventure map's Tavern left to E08's trades and services (E09
  decision 106); the Tavern visited from above, as its template says (the original blocks its
  entrance, VCMI's `blockVisit`).
- Increment 14 (ADV-Q57, ADV-Q58, ADV-Q59): the rates in the core ruleset (`h3-content`, a
  `shared/` change and ADR-0015 point 3 amended), so `h3-towns` could read them, not chosen as the
  trade and the treasury are `h3-game`'s for both lanes (increment 10's hire dialog the
  precedent); finite rate tables compiled into the part (they grow with the content and need the
  same computation to check them); a Black Market's last seen stock kept by its visitor (a
  snapshot that grows stale as others buy; the original shows nothing); VCMI's roundings (D-71,
  D-73, D-74) and its machines refused at the Altar (D-72); an RoE map's Hill Forts marked by the
  import so its elementals never upgrade (T127b's call, withdrawn by batch E14's E14-14, E08
  decision 378: the original's game version is the scenario dialog's, from the players' editions,
  so the Complete edition plays an RoE-format map at SoD's and upgrades them; the packs decide, E08
  decision 104).
- Increment 15 (ADV-Q63): the flight kept fixed (no unexplored tile ever entered; A-13's option A)
  and the original's alone (option B, no flag); the door's and Scuttle Boat's hidden targets refused
  (explored tiles only); a failed door revealing nothing; Summon Boat by VCMI's whole rule (any
  owner, no last boat first: refuted by batch E15's E15-9b); the door's window with the extra row
  kept; the Market of Time as an inert blocker with an entrance (no kind).
- E10 increment 1 (ADV-Q65): an explored layer per player with each reveal written to every
  member (the original's bits; the same views with fixed teams, n writes and n layers hashed).
- E09's increment 7 (`TWN-Q39`, `TWN-Q40`): a separate cover layer over a fog that only grows
  (decision 247); VCMI's Cover, on day 1 too and re-revealing the hidden player's own objects
  only (decision 242); VCMI's T-29 fix alone, or the engine's siege kept (decision 240).
- E09's increment 8 (`TWN-Q43`, `TWN-Q44`): the Grail's place in the adventure state, or the
  presence and the marks in the static map (decision 283); the original's puzzle with its mark,
  or unmasked (decision 284); the view sent with its map coordinates (call 8); the Grail object
  kept as an untyped footprint (call 5); the original's hero screen moving the day's maximum at
  an artifact move (T-39, decision 285).

## Revision history

- 2026-10-10: Accepted (E08 T1a draft; the T1b survey's findings on fog folded into point 5).
- 2026-10-11: point 1: the leaf size, measured against a flat per-player copy (E08 T5b,
  `02-architecture.md` §8): 32 × 32 tiles (the user). Full leaves share one leaf held by the
  grid, empty leaves are none.
- 2026-10-12: point 4 rewritten (object types with their kinds and visit properties, visits,
  random contents at setup, increment 2's kinds), points 1 and 6 extended (per-object and
  per-player object state, the occupancy layer; what a viewer sees of objects) (E08 T11b, the
  user at ADV-Q10; survey `E08-objects.md`).
- 2026-10-14 (E08 T18a; the user at ADV-Q12 and ADV-Q13): points 1, 4 and 6 extended and point 3
  amended for increment 3: a guarding object's army left, the heroes' formation, a hero's
  details read by reference and changed through hero changes, enemy heroes visited from a
  neighbour as a battle, the monster and ground kinds, guarded tiles, the monster's answer, the
  split by the profile (`ADV-QUIRK-6`), guarded piles, what a viewer sees of monsters, heroes and
  battles (drafted in E08 T17b, #181; survey `E08-battles.md`).
- 2026-10-22 (E08 T35a; the user at ADV-Q20 and ADV-Q21): points 3, 4 and 5 amended for E08
  increment 5, the hero's movement and scouting: the day's points and the radius from the details
  through `h3-heroes`, set after the levels at load and at each turn start; a hero's passage by
  walking, flying or water walking (A-13 fixed for now and provisional, with the user's words), a
  move's end only where a hero may stop (D-25), the query's two kinds of node, the step's price
  by the hero (`ADV-QUIRK-16`, `-17`; D-23 by batch E5); the radius's reveals (`ADV-QUIRK-18`,
  D-26). Drafted in E08 T34b (#375; survey `E08-hero-movement.md`).
- 2026-10-22 (E08 T41's shared part; ADV-Q22, E08 decision 85): point 4's step price corrected:
  a flying step costs the lesser of the fly and walking prices from every land tile no object
  blocks, in every profile (`ADV-QUIRK-16` withdrawn, its flag retired); Cursed Ground confirmed
  by batch E5.
- 2026-10-23 (E08 T45; the user at ADV-Q24 and ADV-Q25): points 3, 4 and 6 amended for E08
  increment 6, army and hero management: the hero's formation and tactics flag, the owner's army
  commands within a hero, between two met heroes and with an army dialog's group (a hero's last
  stack, the split's bounds with A-16 by E08 decision 98, A-15 fixed); an own hero met by a step
  toward it, a join without room offered and held as the army dialog; management, meetings and
  the group's army told to the owner alone. Drafted in E08 T44b (#412; survey `E08-army.md` §1–§4).
- 2026-10-24 (E08 T50's shared part; the user at T50's start, E08 decisions 109, 114, 115):
  point 3: a stack's count cap, a ruleset parameter of 1 000 000 (the original's 16-bit limits
  do not bind): merges refused past it, the split's count within it, a joining or raised group
  to a free slot else no room, setups above it invalid.
- 2026-10-27 (E08 T59; the user at ADV-Q28, ADV-Q29 and ADV-Q30): points 1, 3, 4 and 6 amended
  for E08 increment 7, rewards on the map: one block for objects emptied, the army left, the
  once-per-hero marks by hero id and each player's knowledge, bounded by the map alone (E08
  decision 133); visits' hero changes; the 31 classes' kinds (pickups, teachers, finds, Pandora's
  Box, the Pyramid, events that stop a move and that the reachable-tiles query never reads), their
  refusals (A-25's full backpack), their draws at the build, A-21's Witch Hut mask; the knowledge
  in the observation, events never observed. Drafted in E08 T55b (#484; survey `E08-rewards.md`
  §1–§9, §13); batch E7's outcome (T58, §15: A-23 withdrawn) and decision 145 folded in.
- 2026-10-29 (E08 T70 `shared/`; the user at ADV-Q32 to ADV-Q35): points 1, 3, 4 and 6 amended
  for E08 increment 8, boats and the sea: boats as records with a tile layer (no original bound),
  a hero in a boat with its day's maximum, boarding and landing with the Admiral's Hat's
  conversion, the boat's passage, the free coastal tile, Favorable Winds and holes, the sea's
  four pickups visited only from a boat, no flight over an object's tile on water but a boat's, a
  hero placed on water refused; what a viewer sees of boats. Drafted in E08 T66b (survey
  `E08-sea.md`); batches E8 and E8c's outcome (T69, T69b: §15, §16) folded in.
- 2026-10-30 (E08 T81a `shared/`; the user at ADV-Q36 to ADV-Q38, E08 decisions 192–204):
  points 1, 3, 4, 5 and 6 amended for E08 increment 9, mines, the week and owned objects: the
  owners, a mine's guards, the weekly contents, the monsters' fractions and the objects added in
  play; Leave Guards; the kinds mine, abandoned mine, Lighthouse, Shipyard, Windmill, Water Wheel
  and Garden with flagging, the boat tile and the week's and month's steps; the flag's and the
  start's reveal; owners public, a mine's production its owner's. Drafted in E08 T77b (survey
  `E08-economy.md`); batch E9's outcome (T80, §19: D-47, D-49 and A-32 confirmed, A-33
  withdrawn) folded in.
- 2026-10-31 (E08 T83a; the user at ADV-Q39, E08 decision 214): point 4's weekly objects are
  entered, not visited from the neighbouring tile (the original's class lists and batch E9's
  E9-8); a wording correction, no rule changed elsewhere.
- 2026-10-31 (E08 T83b2b's `shared/` part; the user at T83b2b's start): point 6's mine guards
  corrected to what the original's hint shows (`mine_hint_text` 0x40D670 with
  `army_description_text` 0x40ABE0, as the map client lane read them, E24 design §4.12): every
  viewer sees the size word of the guards' total count, every stack counted (an upgraded one
  too), and their creature only when all stacks are of one; the owner's team their stacks and
  counts; not each stack's creature and word.
- 2026-11-03 (E09 T4a `shared/`; the user at TWN-Q1 to TWN-Q4, E09 decisions 2, 11, 13, 16, 17,
  21): points 1, 3, 4, 5 and 6 amended for E09 increment 1, towns on the map: a town object's
  `TownId`, owner and garrison (its record `h3-towns`', ADR-0028); the visiting hero, the hero on
  the entrance; the kind `Town` (entered, not visitable from above), its step (entered, a siege
  of a defended town with the garrison merged, an undefended one captured, the ally's siege a
  typed refusal), capture with the attacker outside after a siege; the reveal by the town's
  radius; the town's public facts and the garrison by the viewer's taverns. Drafted in E09 T2a
  (survey `E09-towns.md` §7 to §9, §12); batch TWN-1 (T3c, survey §15) confirmed TD-7 and the
  siege's aftermath.
- 2026-11-03 (E08 T87a `shared/`; the user at ADV-Q40, E08 decision 229): point 6's Shipyard's
  boat tile shown only to its owner's team, not public: the team has explored every offset (a
  flag's reveal, an owned object's at the start), while to another viewer the tile told which
  earlier offsets were land or held an object (E08 T86b1's view property found it).
- 2026-11-03 (E08 T92 `shared/`; the user at ADV-Q41 to ADV-Q43, E08 decisions 231, 235–238, 241):
  points 1, 3, 4, 5 and 6 amended for E08 increment 10, dwellings and hiring: the dwellings'
  owners, their week's block, the camps' block, a random dwelling resolved into the static map; no
  Leave Guards at a dwelling, the room rule for its creatures; the kinds dwelling, random dwelling
  and Refugee Camp with the guards' question and unowned battle, the flag, the free creatures, the
  hire dialog, the import's bounds and the week's step; a dwelling's flag and the start's reveal;
  a dwelling's type and owner public, its counts and guards and a camp's creature hidden. Drafted
  in E08 T88b1 (survey `E08-dwellings.md`); batch E10's outcome (T91, §16: every row as read, D-52
  confirmed) folded in.
- 2026-11-07 (E08 T102 `shared/`; the user at ADV-Q45 to ADV-Q47, E08 decisions 260, 264–268,
  272, 279, 280): points 1, 3, 4, 5 and 6 amended for E08 increment 11, the teleporters: the
  static channels and the gates' pairs, the surfaces' check, A-43 not reproduced; a jump moves a
  hero without a step; the kinds monolith, Subterranean Gate and Whirlpool with the drawn exit,
  the battle at an exit, the arrival and the Whirlpool's loss, the guard met first for every
  entered kind, the import's bound, the revisit of an entered object; a jump's reveals; a
  teleporter's type public, a jump seen as a step's two ends. Drafted in E08 T98b1 (survey
  `E08-teleporters.md`; the revisit by T98b2); batch E11's outcome (T101, §15: every row as read
  but E11-19, the guard first) folded in.
- 2026-11-07 (E09 T15 `shared/`; the user at `TWN-Q9` and `TWN-Q10`, E09 decisions 39, 46–48):
  points 1, 4 and 6 amended for E09 increment 2, construction with the town events: a town
  object's boat spot, fixed when the game is built (`TWN-STUB-2`'s Shipyard half); a random
  dwelling tied to a town typed with its town's `TownId` and faction (E09 T11, `ADV-STUB-13`
  lifted); no visit rule for a build; a town's buildings its owner's and an ally visitor's, its
  day's mark public where it is seen. Drafted in E09 T13 (design note `E09-design.md` §28, §31);
  batch TWN-2 (T14c, survey `E09-construction.md` §13) changed nothing here.
- 2026-11-12 (E09 T24 `shared/`; E09 decisions 73, 80 to 83, `TWN-Q14`; E08 decision 305): points
  1, 3, 4 and 6 amended for E09 increment 3 (growth's inputs, the garrison hero, the army
  references, the hire dialog's town sources, the visit of a town with a garrison hero). Drafted
  in E09 T22a and T22b; batch TWN-3's verdicts (E09 T23) cited. E08's T112 adds its increment 12
  text to points 1, 3, 4 and 6 before this (merge order, the second rebases).
- 2026-11-12 (E08 T112 `shared/`; the user at ADV-Q48 to ADV-Q51, E08 decisions 295, 299–302,
  305–309, 317): points 1, 3, 4, 5 and 6 amended for E08 increment 12, garrisons and the bonus
  visitables: a garrison's army, owner and static removable flag, the Fountains' values, the
  Springs' entrances and the kind marks; the raised day's maximum, the battle bonuses (moved from
  the details) and the timed marks on the hero on the map, the army commands' one owner rule (in
  point 3 before E09's garrison hero, whose clause on this text is dropped); the kinds garrison,
  bonus, Fountain of Fortune, Magic Well, Magic Spring, Stables and Sirens with their visits, the
  passage, the anti-magic battle, the import's refusal of a random stack; a garrison's flag
  reveal; a garrison's army by the viewer's level, a Fountain's value and a Spring's state
  hidden. Drafted in E08 T108b (survey `E08-garrisons-bonuses.md`); batch E12's outcome (T111,
  §15: every row as read) folded in, the fifteen's visit modes by the original's class lists
  (ADV-Q51).
- 2026-11-16 (E08 T122 `shared/`, `cross-lane`; the user at ADV-Q52 to ADV-Q55, E08 decisions
  333, 335 to 339, 342, 343, 348): points 1, 4 and 6 amended for E08 increment 13, creature banks:
  the banks' draws, guards, loot and team marks in the existing blocks; the kind bank with its
  question, levels, looted once-bonus, deck and coast, its draw, visit, battle start and end, its
  reward after the winner's levels, the Shipwreck's coast passage; what a viewer sees of a bank
  by its team's visit. Drafted in E08 T118b1 (survey `E08-banks.md`; the reward corrected by
  T118b2); batch E13's outcome (T121, survey §14: every row as read) folded in.
- 2026-11-16 (E09 T35a `shared/`; E09 decisions 99, 105, 106, 109, 111, 112, 118, 119; `TWN-Q16` to
  `TWN-Q18`): points 3, 4 and 6 amended for E09 increment 4, the Tavern: a hero placed by a hire
  with the game's away record and handed back at a leave, the dismissal's removal; the kinds
  `Tavern` (visited from a neighbour) and `DenOfThieves` (entered, the Thieves' Guild at
  everything); a hired hero's appearance, a dismissal and a Den's view told; the Consequences and
  Alternatives. Drafted in E09 T33a and T33b (design note `E09-design.md` Part F); batch TWN-4's
  outcome (T34, survey `E09-tavern.md` §14: every row as read) folded in; placed after E08 increment
  13's text (T122, merged first).
- 2026-11-17 (E09 T38a1 `shared/`; E09 decision 141, `TWN-Q22`): point 6's increment 4 part: the
  owner's view of a hired hero is its tavern slot's with the parts that view did not show
  (`HiredPartSeen`; ADR-0017 point 2).
- 2026-11-19 (E08 T131 `shared/`; E08 decisions 361, 365 to 367, 370 to 373, 378; ADV-Q56 to
  ADV-Q59): points 1, 4 and 6 amended for increment 14, the trades and services: no new block (a
  Black Market's stock in the static map, its sold entries in the visits block); the kinds
  `market` (with the rates, the draw, the purchase), `altar`, `hill_fort` and
  `war_machine_factory`, all entered; the views; the Consequences and Alternatives. Drafted in
  E08 T127b (design note `E08-design.md` §1 to §12, survey `E08-trades.md`); batch E14's outcome
  (T130, survey §21: every row as read but the Hill Fort's RoE mark, withdrawn, decision 378)
  folded in; placed after E09 increment 4's text.
- 2026-11-20 (E09 T45 `shared/`; E09 decisions 170, 175, 177, `TWN-Q31` to `TWN-Q33`): point 4's
  kind `Town` amended for E09 increment 5, the mage guild: the town entered named in the visit's
  outcome (`AdventureOutcome::town_entered`, not state). Drafted in E09 T43 (design note
  `E09-design.md` §89); batch TWN-5's outcome (T44, survey `E09-guild.md` §21: every row as read)
  folded in.
- 2026-11-22 (E08 T140 `shared/`; E08 decisions 394, 399 to 403, 407, ADV-Q63): points 1, 3, 4, 5
  and 6 amended for increment 15, the Prison, the Market of Time and the adventure spells. Drafted
  in E08 T137b (design note `E08-design.md` §1 to §13); batch E15's outcome (T139a, survey
  `E08-spells.md` §18: every row as read; D-79, no book on the map) folded in.
- 2026-11-25 (E09 T55a `shared/`; E09 decisions 206, 207, 209, 210, 212 to 217; `TWN-Q35` to
  `TWN-Q37`): points 1, 4 and 6 amended for E09 increment 6, the town's trades: the merchants'
  stock and the pool's marks in the state; a town as the market's and the University's place, the
  checks with a resolved window, the sale's rate, the pool kept, the town's boat; the stock seen
  only in its window. Drafted in E09 T53 (design note `E09-design.md` Part H §104, §107, §108,
  §111, §112, §114), accepted at `TWN-Q37`; batch TWN-6's outcome (T54, survey `E09-trades.md`
  §14: every row as read) folded in.
- 2026-11-27 (E08 T145 `shared/`; E08 decision 413, T142a's call): points 1 and 3 amended for
  increment 15 as built: the heroes' day spells as one block by hero id (point 1's line, point
  3's paragraph); each hero on the map's place in its owner's list of heroes (point 3). Drafted in
  E08 T141a (`docs/lanes/adventure/adr-drafts/0016-0017-hero-list.md`, deleted).
- 2026-11-27 (E10 T2 `shared/`; E10 decisions 2, 10, 15 to 17, ADV-Q65): points 1, 4, 5 and 6
  amended for E10 increment 1, the teams and a defeated player's objects; an alternative. Drafted
  in E10 T1b (design note `E10-design.md` §2 to §7, §11;
  `docs/lanes/adventure/adr-drafts/0016-e10-increment-1.md`, deleted); as built at T7.
- 2026-12-01 (E09 T65 `shared/`; E09 decisions 239 to 254; `TWN-Q39` to `TWN-Q41`): points 1,
  3, 4, 5 and 6 amended for E09 increment 7, the buildings for heroes and the map: a hero's marks
  of towns as E08's once-per-hero marks and the towns' sea points per player in the state; a
  town's visitor only of the owner's team or at a neutral town (T-29's fallback,
  `TWN-QUIRK-25`), the Stables' one week mark; the towns' sea points after the Lighthouses' (T-30,
  `TWN-QUIRK-24`); the fog may lose tiles (the Cover of Darkness, every player's re-reveal), the
  Lookout's reveal at the build; `TilesHidden`; the Consequences and Alternatives. Drafted in E09
  T63 (design note `E09-design.md` Part I §121, §123, §124, §127 to §129, §132, §133), accepted
  at `TWN-Q41`, with batch TWN-7's verdicts (E09 T64).
- 2026-12-01 (E10 T7 `shared/`; E10 decisions 20 to 24): points 1, 4 and 6 as built for E10
  increment 1: the teams in the static map and the state hash, the team's layer read once a
  search; the team's knowledge and the player's own finds, the siege of an ally's visitor, the
  freed objects' order; the team's views of its heroes' armies and an ally's town's buildings
  while its visitor stays.
- 2026-12-06 (E09 T76 `shared/`; E09 decisions 276 to 291; `TWN-Q43` to `TWN-Q45`): points 1,
  3, 4, 5 and 6 amended for E09 increment 8, travel and the Grail: the Grail's place and the
  obelisks' numbering in the static map, the presence and the marks in the state, a dug Hole an
  added object; Town Portal's and the Castle Gate's arrival as the visitor, the dig and its
  refusals, no artifact move changing the day's maximum (T-39, `TWN-QUIRK-33`); Town Portal the
  sixth adventure spell (TD-40), a dig's Hole, the kind `Obelisk` (`TWN-QUIRK-32`), the Grail
  object read into the setup, the diggable test; the arrival's reveal; the Grail's place in no
  view, the masked puzzle, `ObeliskVisited` and `Dug`; the Consequences and Alternatives.
  Drafted in E09 T74 (design note `E09-design.md` Part J, §141 to §160), accepted at
  `TWN-Q45`, with batch TWN-8's verdicts (E09 T75).
- 2026-12-07 (E12 T6 `shared/`; E12 decisions 22, 24, 36, 38 to 40; ADV-Q71): point 4's scenery
  list (class numbers as the part's data, read by the import alone), the Sign and the kind
  `Sanctuary`, a hero on a Sanctuary met by no hero of another owner. Drafted in E12 T5 (design
  note `E12-design.md` §1 to §8), accepted at ADV-Q71; batch MOB-1's row 6 may turn the owner
  test into the team test (E12 decision 22).
- 2026-12-08 (E12 T11 `shared/`; E12 decisions 22, 42, 43): point 4 as built for E12 increment 1:
  the owner test kept (batch MOB-1's row 6: an ally not met); a hero of another owner on a
  Sanctuary's entrance is as an object's blocked tile for every step, a flight's too (batch
  MOB-1's row 7, D-98), and a leaf of the computer's search in every mode (the reading's modes 3
  to 5 a recorded deviation).
- 2026-12-09 (E12 T13 `shared/`; E12 decisions 12 to 14, 46 to 48; ADV-Q73): points 1,
  4 and 6 for E12's increment 2, the quests. Drafted in E12 T12 (design note `E12-design.md` §18
  to §35), accepted at ADV-Q73.
- 2026-12-11 (E12 T20 `shared/`; E12 decisions 52, 54): points 1, 4 and 6 as built for E12's
  increment 2 (the audit): the visited bit at an expired guard and a priced question, only held
  quests recording, a resources mission's amounts as the question's price (the game's), the take's
  order, a monster target matched by its object, the computer's Seer's Hut in `h3-game`, the
  texts without facts and the quest log's views.
- 2026-12-14 (E12 T22 `shared/`; E12 decisions 7, 15 to 21, 59 to 66; ADV-Q75): points 3 to 6
  for E12's increment 3, the information objects and the four spells (adventure part v34,
  adventure state hash v36). Drafted in E12 T21 (design note `E12-design.md` §36 to §53),
  accepted at ADV-Q75; built by E12 T24a to T34c, rewritten as built by E12 T35, 2026-12-21.
- 2026-12-21 (E12 T35 `shared/`; E12 decisions 67 to 77; the user at T35's review): points 3 to 6
  as built for E12's increment 3 (the audit): the day levels' fields and their tell, the kinds'
  effects and `magi_eyes`, the Cover's outcome and `hide_visited`, the fog lost inside a move or a
  held visit; the quick view's level 0 on the fringe, Disguise's types as read (a factionless
  owner's), an ally's open meeting true; the world view as built (`world_view`, `WorldView`,
  `SightKind::AbandonedMine`, `ADV-QUIRK-87`, the ground and the flat types of decisions 73 and
  74), a hero on an entrance under `ADV-QUIRK-88` (D-99 made `fix-optional`).
- 2026-12-22 (E12 T37 `shared/`; E12 decisions 27, 81 to 90; ADV-Q76): points 1, 3, 4 and 6 for
  E12's increment 4: the patrols, a computer's exchange with an ally's hero, its move into the fog,
  the flight's stop, the map garrison's reference without an index. Drafted in E12 T36b (design note
  `E12-design.md` Part G), accepted at ADV-Q76; built by E12 T38 to T41 and T44, each rule written as
  built with its task.
- 2026-12-22 (E12 T45; E12 decisions 82 to 88, 91; ADV-Q78): points 1, 3, 4 and 6 as built for
  E12's increment 4 (the audit): the explored rule asked first and a computer's refused move checked
  again for `Side::revealed`, so that a listed move stays as listed; the flight's stop a walk and its
  stop (`FlyTo { hero, path, stop }`), not a path's end; the patrol told to a hero's new owner
  (`HiredPart::Patrol`); the map garrison handed in as `Beside::Garrison`, the ally's hero as
  `Beside::Ally`.
- 2026-12-22 (E12 T47; E12 decisions 94, 95; ADV-Q80, ADV-Q81): point 4, a computer's flight over the
  water an object is entered from and, off the shore, a monster's, checked where its move into the fog is.
- 2026-12-22 (E24 M6 T9 `shared/`; `MCL-STUB-145`, the user's consent of the same day): point 6, whether
  an own hero can still move in its owner's view, told with its movement.
- 2026-12-29 (E24 L6 `shared/`): point 6, a step seen at one end told with both its tiles (MCL-Q44 (a), 2026-12-22,
  with the user's consent to this amendment, 2026-12-28); the level of a computer player's hourglass (MCL-Q43 (a))
  and, in a game on one machine alone, the computer's hero whose turn it is (MCL-Q45 (a)), by his answers of 2026-12-22.
- 2026-12-29 (E24 L5 `shared/`; MCL-Q3, MCL-Q37 (a), MCL-Q42 (a), the user's answers): point 6, which artifact a
  random one became is public where it is seen, as a placed one; a visit's knowledge told to its visitor's
  owner, a find's emptying as its team's own last visit left it; the defended towns and map garrisons
  the cursor names.
- 2026-12-29 (E24 L8 `shared/`): point 6, the puzzle map's pictures told of every view tile an uncovered piece touches,
  each object whole, and the map's edge's frame off the map (protocol v171), by the user's answer of the same day
  (MCL-Q557 (a)): decision 284 widened, never the Grail's place.
