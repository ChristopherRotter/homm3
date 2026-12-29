# ADR-0033: Releases and the engine's identity (E22)

- Status: Accepted (user, 2026-12-22, SRV-Q45 point 7: the draft confirmed at E22 M1's checkpoint for
  the versions below 1.0, SemVer from 1.0 on added; numbered and moved here the same day); point 7
  amended 2026-12-28 (the user, Q2: the project's name)
- Date: 2026-12-21
- Deciders: the user (E22's decisions 4 to 8, SRV-Q42; SRV-Q43 to SRV-Q47) + the server lane's session
  (E22 M1 T1: the static build's trial)
- Working detail: [`docs/epics/E22-packaging-hosting.md`](../epics/E22-packaging-hosting.md), its log
  [`E22-log.md`](../epics/E22-log.md) (M1 T1, T2)

## Context

Operators and players will run builds they did not make. Three things follow: a build must say what
it is, a new build must not go on with a game the old one began under other rules, and the releases
need one answer to what they hold, where they come from and what their numbers mean.

ADR-0018 point 12 voids a game whose "engine or content identity changed". The content has an
identity, the ruleset's hash. The engine has none that the code compares: a journal's header names
the version that wrote it (`engine_version`), and `ReplayHeader::check` takes a difference as
informational. A build with a changed rule and no other bump therefore goes on with an old journal by
the new rules, and only a state hash may notice.

## Decision

1. **A release is one commit for everything**: server, portal, clients, packs. Parts of two releases
   are not made to play together before 1.0: a server greets only its own `PROTOCOL_VERSION`.
2. **Its number is the workspace's version. Below 1.0 it is `0.x.y`, and `x` is raised when a build
   could not go on with what the last release left open**, or could not talk to it; when one of these
   moved:
   - the protocol (`PROTOCOL_VERSION`),
   - the format of a journal, of a record or of the replays in them, or a hash's version,
   - the content of a pack (its hash ends the games on it),
   - a rule: anything that gives another state or other events for the same ruleset, state, seed and
     commands (a golden replay re-recorded, its hashes alone included; a quirk fixed; a draw moved).

   Else `y`: a repair of the shell (sockets, files, commands, packaging, text).

   **From 1.0 on the numbers follow [SemVer](https://semver.org)** (the user: "Once 1.0 lands, use
   SemVer"): the **major** number for what raises `x` below 1.0, one of the four above, or saved data
   the new build does not read; the **minor** for what is added and goes on working with the last
   release's games, data, servers and clients; the **patch** for a repair that adds nothing.

   In doubt the higher number: the price of a needless `x` or major is games ended with a warning,
   that of a missing one a game that changes its rules halfway. A release never repeats a number, and
   a rule that moves between a candidate (`-rc.1`) and its release needs a new `x`, or major, as well.
3. **The engine's identity** is the part of the version that promises the same rules: **`0.x` of
   `0.x.y`, and from 1.0 on the major version alone**. A build restores the games of every earlier
   build of its identity (not always the reverse: a later one may write what an earlier one does not
   read, and the way back is the backup); a journal whose header names another identity is void at the start, its reason in
   the log, as one with another format or content is. This is how the code keeps ADR-0018 point 12
   (`h3-server`'s `engine.rs`, E22 M1 T2). A pre-release's or a build's mark (`-rc.1`, `+b86ddf6`)
   counts for nothing: a candidate is of the release it precedes. A header without a version of
   three numbers has no identity, and its journal is void.
   Not the identity: the commit (a repair would end every game), the protocol's or a format's number
   (each is compared for itself). The wire's `engine` fields (the card's, the manifest's) stay the
   whole version, for people to read.
4. **Between releases the number stands still**, so two checkouts share an identity though rules
   moved between them. That is the developers' risk, as before; the commit in `h3-server --version`
   tells such builds apart.
5. **A build says what it is**: `h3-server --version` and the start's log line name the version, the
   commit (`-dirty` when the source was changed, `unknown` when the build was not told), the protocol
   and the two journal formats.
6. **An upgrade that changes the identity ends the games in progress, with a warning before**: a
   command lists the games a build would void, and the operator picks the moment.
7. **What a release holds**: a server's archive per target (x86_64 and aarch64 Linux, x86_64 Windows)
   and an image, each with all packs, the harvested ones too (ADR-0009, amendment 2), the licence,
   the notices and where the commit's source is; clients as portable archives, without an installer.
   Nothing of the original game. The project gets a name of its own before the first release (Q2).
   *Amended 2026-12-28 (the user, Q2):* it is **HoMMage**, "an unofficial rules engine for Heroes III";
   what a release leaves with a player or a host is called `hommage` (the programs `hommage` and
   `hommage-server`, the archives, the image, the service, the links' scheme `hommage://`, the player's
   folder); the repository, the crates and what is on the wire or in a file keep their names. The
   programs are passed on under GPL version 3, the source stays GPL-2.0-or-later (ADR-0009, SRV-Q43).
8. **Where it comes from**: GitHub Releases and GitHub's container registry, built by a workflow the
   user approves each time, the origin of each file attested by GitHub. No signing key is kept. A
   published release is never changed (GitHub's immutability, SRV-Q44), and **only the newest one gets
   fixes**.
9. **Linux programs are static (musl)**, linked by the toolchain's own linker; a Windows program needs
   the system's DLLs only. `packaging/build-server.sh` builds each from a clean checkout with the
   lockfile, no path of the building machine in it. The static program needs about twice glibc's
   processor time for the session's work alone and a quarter more for a whole command over a
   socket, for the most part musl's `memcpy` on x86_64, less its allocator (measured, `E22-log.md`
   M1 T1): accepted, since a command costs under half a millisecond and a person sends one every few seconds.
   No allocator is added.

## Consequences

- An operator can tell builds apart, and an upgrade within an `x` keeps its games.
- Before 1.0 most releases raise `x`: whole games that last for days end with them. Saved games across
  engine versions are ADR-0004's save format, later.
- Point 2 needs a check at the release, since nobody notices a missing `x`: every release carries its
  versions, its packs' hashes and its golden replays' (`versions.json`), and the release workflow (E22
  M3, `packaging/release/versions.py`) refuses a new `y` when one of them moved. A changed rule that
  no golden replay plays and no version was raised for stays a person's to see.
- From 1.0 on a changed rule needs a new major version. If that proves too coarse, the identity becomes
  a number of its own, raised with the rules; the comparison stays in one function.
- **Before 1.0 is released the protocol must learn to add**: today a server refuses every other
  `PROTOCOL_VERSION`, so any wire change would be a major one. And `versions.py`, which knows the major
  number already, counts an added pack as moved and does not tell a minor from a patch. Nothing is
  built for either yet.

## Alternatives considered

- **An engine number of its own** (as `PROTOCOL_VERSION`), raised by whoever changes a rule: exact
  between releases too, but every rule change of every lane would have to raise it, and a forgotten
  one is silent. Worth it if saved games come before 1.0.
- **The commit as the identity**: never wrong, ends every game at every repair.
- **The state hashes alone**: they stop a game that already went on by the new rules.
- **glibc of an old distribution** instead of musl: a bound on the systems it runs on, and an image
  with a C library in it. The fallback if the processor time ever matters more than one file for
  every system; before it, a `memcpy` of our own on x86_64 (no dependency, most of the difference)
  and an allocator such as mimalloc (MIT, but C, so a C compiler for each target).
- **A signing key of the user's**, an installer, the synthetic packs only, a new name before any
  release: not chosen by the user (SRV-Q42).
