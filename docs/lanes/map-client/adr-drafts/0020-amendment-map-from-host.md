# ADR-0020 and ADR-0018 amendment (draft): a whole game's map from its host, its pictures over the wire

- Status: Accepted by the user on 2026-12-05 (E24 M8 T2: the six points accepted, its three
  questions answered, the first in the user's own words), from the user's decisions at E24 M8 T0
  (the epic's M8 section; design `docs/epics/E24-design-m8.md` §8.1). **Folded into ADR-0020
  point 8 and ADR-0018 points 8, 11 and 12** on 2026-12-06 (`shared/e24-m8-map-from-host`,
  #1474): the ADRs bind; this draft keeps the context, the alternatives and the user's answers.
- Amends: ADR-0020 point 8 (one input path: the view's art from the messages too); ADR-0018
  points 8 (what a stored map may reach), 11 (what the server loads) and 12 (the journal names a
  stored map). Lanes: the server lane's (the upload, the store, the wire's pictures), the
  adventure lane's (the pictures out of `h3_map`), this lane's (the view from the wire).

## Context

A whole game on a server is created from one of the server's map offers (`CreateMapGame`, E16 M5
T9a), and every map client draws the map from its own copy of the file: the static art (each
tile's terrain, river and road pictures with their flags; each object's template: its DEF, masks
and draw priority) comes from the raw `.h3m` (`h3_map::parse`), the live part from the wire
(`docs/epics/E24-map-client.md`, "How the viewer sees a map"). The engine's import keeps no
pictures, and must not: logic crates have no graphics concerns (AGENTS.md).

The user's decisions at M8 T0: the map comes from the game's host, as the original's TCP/IP host
picks a map of its own (a file of its own, or a random map its local configuration generates:
E14's generator or E30's), is transferred to the server at the game's start, kept there and
revealed to the players as they discover it; the only way custom scenarios play through a server.
And the pictures come from the server first: a guest needs no file of the map.

## Decision

1. **A whole game's map: the host's or the server's offer.** The client that creates a whole
   game (its host) may provide its map: the bytes of a map file of its own or of a random map its
   generator wrote (`h3_map::writer`). The server's `[[map]]` offers stay (tests, ranked
   play). A game from a host's map is never ranked (E28): its host knows the whole
   map, as the original's host does.
2. **The upload is untrusted input, refused whole.** The host sends the bytes before the game is
   created, in pieces within the frame bound, the whole within the server's configured bound (by
   default `h3_map::Limits`: 4 MiB compressed, 16 MiB inflated, and its counts); the server
   parses and imports them under a ruleset it allows for hosts' maps (its configuration names
   them; none: hosts' maps refused). Any refusal (a bound, the parse, the import, the ruleset's
   check, a setup the map cannot start) refuses the whole upload: no game, nothing stored or
   journaled. The map's identity is its content hash and the import's version, as an offer's.
3. **The map is kept with its game.** The server stores the bytes under their content hash in its
   data folder; the game's journal names the map by that hash, and restart and resume read it
   there (ADR-0018 point 12); a game whose stored map is missing or differs ends void. No client
   gets the file during play (point 6). After the game's end (the user, M8 T2): a **custom map**
   is served on request to whoever may fetch the game's replay (ADR-0018 point 8's rules); a
   **shipped map** (one of the original's, known to the server by a committed table of the shipped
   maps' names and content hashes: numbers, ADR-0009) is never served: the replay names it, and
   a client resolves it from its own installation by its hash.
4. **The pictures go over the wire as discovered.** `h3_map` gives the pictures beside the
   import's map (never in the engine's state): each tile's terrain, river and road pictures and
   flags, each object's template. The protocol's session keeps them beside the game and adds them
   to what it projects: a tile's with the tile when a viewer first sees it (its snapshot and its
   reveals), an object's template with the object, each template told once to a viewer, with the
   first object it sees that uses it. Nothing of a tile or an object the viewer has not seen; a
   random object's picture is the one it became (its drawn type's, from the client's own tables
   as today). This holds for every whole game, the server's offers' too, so no client needs a map
   file to play on a server. The wire's shape and its size on an XL map are the server lane's,
   measured as E16 M5 T7a1 measured the reveal.
5. **The view is built from the messages** (ADR-0020 point 8 widened from the live part to the
   static art): `h3_map_view` takes a view's pictures from its frames, the hot seat's too (its
   in-process session gives them as a server does). The original's recordings and the harness
   keep reading their map files (test tooling: a comparison with the original's memory needs its
   file).
6. **Who knows what of the map.** The host's own client knows its whole map (it has the file);
   every other client knows what its seat discovered while the game runs; the server keeps the
   file for the game, its restart and its verification, and after the end serves a custom map
   only (point 3).

## Consequences

- No client needs a copy of the map, so custom maps and random maps play through any server;
  the guests' view of the map is exactly what they discovered.
- The adventure lane: `h3_map` gives a picture layer beside `import_map`'s result (its parse
  already holds it; map files are already untrusted input, `h3_map::Limits` and the
  arbitrary-bytes property test), and the layer for a random object that changed type.
- The server lane: the upload's messages and bound, the store, the journal's map by hash (a
  journal format bump), the rulesets allowed for hosts' maps, the session's picture layer and the
  wire's fields (a protocol version bump), the table of the shipped maps' identities, a custom
  map's fetch after the end beside the replay's, the lobby's game from a host's map;
  `docs/06-security.md`'s rules for a client's map.
- A client that plays a finished game's replay resolves a shipped map from its installation by
  the replay's hash (the record player's and the replay viewer's, this lane's and the client
  lane's).
- This lane: the view's art from the messages (`h3_map_view::art` and `engine`), the hot seat's
  too; a record from a server needs no map file; the drawn checks as before (the captures keep
  their files).
- Costs: bigger snapshots and reveals (the pictures; their packing the server lane's); a stored
  file per game (bounded, deleted with the game's journal under the operator's retention); a
  second ruleset path on the server (a host's map beside the offers).
- Ranked games stay on the server's offers.

## Alternatives considered

- **The players' own files, checked by the offer's identity** (M5 T0's "the pictures later"): no
  custom map plays unless every guest has the file; the user chose the server's pictures (M8 T0).
- **The server generates a random map from the host's settings and seed:** a smaller upload, but
  the server runs the generator, and the host's settings and the generator's version travel and
  must match the server's; the generated file uploaded is one path for both kinds of map.
- **The pictures in the engine's state:** the wire would carry them with no session layer, but a
  logic crate would hold graphics (AGENTS.md's non-negotiables).
- **The whole picture layer at the join:** simpler, but a guest learns the whole map's terrain and
  every object's template, which the original's fog hides.
- **Every stored map served after the end, or none:** the first redistributes the original's
  shipped files, the second leaves a custom map's replay unplayable for anyone without it.

## The user's answers (2026-12-05, E24 M8 T2)

1. **The stored map's reach** (point 3; asked: (a) never served, (b) the archive serves it with
   the replay): the user's own answer, "a custom map is saved server-side and served on request,
   a shipped map is resolved by the client from its local install". Its timing (after the game's
   end, with the replay, never during play) is the agent's reading, *provisional*: the fog's rule
   of point 4 holds while the game runs.
2. **The rulesets for hosts' maps** (point 2): (a) as recommended: the server's configuration
   names them, the host picks one (none named: hosts' maps refused).
3. **A random map** (point 1): (a) as recommended: the host's generator writes it and the file is
   uploaded.
