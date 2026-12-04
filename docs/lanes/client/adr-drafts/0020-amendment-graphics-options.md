# ADR-0020 amendment (draft): graphics options, the first one built

- Status: Draft, decided by the user on 2026-12-04 (E27 M5 T7, CLT-Q184, decision 116); goes into
  ADR-0020 through a `shared/` pull request at the next checkpoint.
- Amends: ADR-0020 point 9 (fidelity first: frames compared exactly), with the user's requirement
  of 2026-10-13 (`docs/epics/E17-clients.md`, "Decisions": graphics options, `faithful` the
  default and the reference; `docs/lanes/client/NOTES.md`, "Options and layouts").
- Detail: `docs/epics/E27-game-shell.md` decision 116, `docs/epics/E27-log.md` ("M5 T7").

## Context

The user asked at E17 M1 for graphics options: per effect, the original's way or another one,
`faithful` the default. None was built until E27 M5 T7, whose reviewers found that the original's
adventure map stands still under its dialogs (the system options' and Save's loops run the tick
alone: no objects' step, no idle redraw, no edge scroll), while the map client's play kept it
moving. The user chose to copy the stillness and to make the map's animation under a dialog an
option, the edge scroll stopped in every setting.

## Decision

1. A graphics option is a field of the client's settings (`settings.toml`, a `[graphics]` table),
   read by the windows and handed to what draws or steps: never a fork of the scene model or of
   the rules. A missing table or key is the default.
2. Every option's default is `faithful`, the original's behaviour; the comparisons with the
   original's captures (the harness's replays, `drawn`) run the defaults only.
3. An option changes how the client shows the game, never what the game is: no rule, no draw of
   the engine, no command depends on it, and a recorded replay plays the same with any setting.
4. The first option (*provisional* name `animated_map_under_dialogs`, default `false`): under a
   dialog play hosts (the system options, Save's screen) the adventure map's objects step and
   its idle redraws run, as they do outside a dialog. The edge scroll and a turn's expiry wait
   for the dialog's close whatever the option.
5. Later options (E29's HD, E32's modern effects) join the same table; their names and defaults
   are reviewed at the milestone that builds them.

## Consequences

- The settings file gains a table both clients read; the map client's play takes the options
  from its host, so the shell's window and `h3-map-view play` share one meaning.
- The comparisons cannot check a non-default option against the original; each option gets unit
  tests of its own and a look by the user.
