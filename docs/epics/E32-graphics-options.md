# E32 — Graphics options: the original's look or a modern one, per effect

Status: **draft** (2026-12-21, the refinement; `(open: D<n>)` marks what waits for the user); M1
refined, M2 to M5 sketched. Lanes: **client** (M1, the epic file) and **map-client** (its screens).
Split from E29 by the user (2026-11-30, E29 decision 4). Follows E17 and E27.

## Goal

The player chooses, effect by effect, whether the client draws it the original's way or a modern
one: shadows first, then colour depth, blends and fades. `faithful` stays the default and the only
setting the reference frames check. An option changes how a frame is drawn, never what the game is.

## Decisions

Settled before this draft:

1. **`faithful` is every option's default** and the only setting compared with the original's
   captures (ADR-0020 point 9; the user, 2026-10-13, `epics/E17-clients.md`, "Decisions").
2. **An option is a field of `settings.toml`'s `[graphics]` table**, handed to what draws or steps;
   no rule, command, recorded replay or hash depends on it (the draft
   `lanes/client/adr-drafts/0020-amendment-graphics-options.md`, points 1 to 3 and 5).
3. **The draw list names what is drawn, the compositor decides how** (`lanes/client/NOTES.md`,
   "Options and layouts"). Finer dissolves and blended palette cycles need more moments than the
   timeline has: the exception, settled in M4.
4. **The first option is built:** `animated_map_under_dialogs` (E27 decision 116).
5. **No float arithmetic in drawing** (`lanes/client/TRAPS.md`; `clippy.toml`): every blend, blur and
   ramp here is integer arithmetic. SDL's own scaling is at the adapter's edge.

To be settled with the user:

6. (open: D1) **The shadow first, in the 16-bit frame as it is; the 24-bit frame is a later
   milestone (M3).** The shadow's code darkens by n/256 of a channel, so it serves both frames. The
   24-bit frame touches both clients' drawing code and waits for E24's end.
7. (open: D2) **"Modern" keeps the original's art**: the same sprites, places and shapes, better
   arithmetic. Upscaled or redrawn sprites and a modern text renderer are not this epic's.
8. (open: D3) **One window-scaling option is E32's** (any size that fits, filtered), since it is how
   our client shows its frame. HD's resolutions and layouts stay E29's.
9. (open: D4) **Options live in the settings file, with a key that flips the look in the window**,
   until a screen of the client's own (M5) offers them. The original's dialogs get no new item: they
   are compared to the pixel.

## What is known (the code, 2026-12-21)

- **The frame** is `h3_render::screen::Screen`, a `Vec<u16>` in 5-6-5 (`FORMAT` in `h3-view`'s and
  `h3-map-view`'s `compose.rs`). `PixelFormat` refuses more than 16 bits. Palettes are converted to
  it before drawing (`ScreenPalette`, `[u16; 256]`), each channel cut to its top bits.
- **The window already takes 8 bits a channel** (`0x00RRGGBB`, `Widening`, `h3-sdl`'s texture), so a
  24-bit frame needs no change in the adapter.
- **What else holds 16-bit pixels:** the drawers (`blit.rs`, `h3-map-view/src/draw.rs`), `text.rs`,
  `tint.rs`, `recolour.rs`, `dissolve_rect` (its 32-bit product would lose an 8-bit red), `faded`
  (`h3-view/src/shell/start.rs`), the clips (`clip::Video`), about 20 places that touch raw pixels
  outside `h3-render`, and the shell's `narrowed` (`h3-client/src/shell.rs`: play's last frame back
  in 5-6-5).
- **Two compositors:** the battle's draws each frame whole; the map's `Composer` keeps its frame,
  moves its pixels and redraws only changed cells (E24 design §4.2, §4.3). An effect there must not
  read neighbouring screen pixels, nor reach outside the rectangles the composer computes.
- **The settings:** `Graphics` sits in `h3-map-client/src/dialogs.rs`; the shell and the map's play
  read it, the battle client does not yet. The comparing commands read no `[graphics]` table and
  compare in 5-6-5 (`clients/capture/h3cap.py`).

### The effects

| Effect | The original | Modern | Where | Frame | Client | Size |
|---|---|---|---|---|---|---|
| Sprites' shadows | body ½, border ¾ of each channel, hard edge; overlaps darken again (E17 design §3.3) | the same mask, soft edge; overlaps not darker | `blit` `Shadowed`, the map's `shadow_pass` | 16 bits do | both | M |
| Path arrows' shadows, the unexplored edge | the same two levels (0x47E820) | the same soft mask | the map's `draw::shadows` | 16 do | map | S |
| Dialogs' shadows | two strips 8 wide, darkened twice inside (`vShow`) | a soft falloff | `h3-ui` (`shadow_draws`), `darken` | 16 do | both | S |
| Active and marked stack's outline | one colour of eight, a step each 100 ms | soft edge, blended pulse | `blit`, `h3-view` | 16 do | battle | S |
| Colour depth | palettes and 24-bit pictures cut to 5-6-5 | their full colours | all of `h3-render` and its users | **24** | both | L |
| Half blends (some spells, the walking hero) | each side halved, the low bit lost | the exact mean | `Translucent`, the map's `blend` | 24 | both | S |
| Glows, petrified, clone, the count box's tint | computed on 16-bit values | the same formulas on 8 bits | `recolour`, `tint` | 24 | battle | M |
| Dissolves | eight steps | exact, more steps in the same time | `dissolve_rect`, both timelines | 24 finer | both | M |
| Fades | channels shifted 0, 1, 2 bits, then black, 50 ms each | an even ramp in the same time | `faded`, both timelines | 24 finer | both | M |
| Water, lava, rivers | the palette rotates a step every 200 ms | blended between two steps | `h3-map-view` | 24 finer | map | M |
| The window's scaling (ours, ADR-0024 point 3) | integer, nearest: 1× on 1080 lines, 2× on 1440 | any size, filtered | `h3-sdl` | any | both | S |

`Draw::Darken` also dims disabled scroll bars and the battle behind its result window: those are not
shadows and stay as they are.

## M1 — The modern shadow in battle (refined; client lane)

It needs neither E24 nor E29 and can start at any time. Sounds: none (no option plays a sample).

- **T1 — The options' home.** `Graphics` moves to `h3-ui`, pure (`read` from text; the file stays the
  adapters'); the battle's window, the shell and the map's play take it from there; `h3-view`'s
  `compose` receives it. The new option (*provisional*: `modern_shadows`, a boolean, `false`) and a
  window key that flips it live. A test holds that every comparing command (`drawn`, `render`, the
  replays) composes with the default. The map-client lane's inbox gets the move (`cross-lane`).
  *Synthetic data alone.*
- **T2 — The look, by stills, then the user.** A scratch prototype draws three or four recorded
  battle situations as the original, with overlaps not darker, and with two soft edges, each in the
  16-bit and in a 24-bit frame, side by side in `clients/out/`. The user picks the look and sees what
  the 24-bit frame gives. *Needs the user's files.*
- **T3 — Built.** The soft mask is worked out once per DEF frame at the loading checkpoint, from its
  runs of 1, 4, 6 and 7, inside the frame's own canvas (no rectangle grows). A coverage plane beside
  the frame lets a shadow darken a pixel only up to the strongest one there; a sprite's own pixels
  clear it. The faithful path keeps its code and its bits. Tests: mirrored, clipped, two shadows over
  each other, a shadow over a body, an outlined stack; a property: a modern shadow never brightens.
  A battle frame's cost is measured against `master`, both settings. *Synthetic sprites; `drawn` run
  locally with the user's files.*
- **T4 — The closure.** The README's options, the amendment draft's point for this option, one short
  part in the next hand-test kit (none of its own), M2 refined. *Needs the user's files for the look.*

Exit: the option works in the battle viewer and in the shell's battles; with it off every recorded
battle capture is as before; the user has accepted the look.

## M2 to M5 — Sketched

- **M2 — The other shadows** (map-client lane, once E24 is closed; the dialogs' part either lane's):
  the map's objects, heroes, boats and arrows, the unexplored edge, the dialogs' shadows, under the
  same option; the map's cost per frame measured.
- **M3 — The full-colour frame** (both lanes, after E24, before E29's M2 so that the layouts are built
  on the final frame): first the ADR-0020 point 3 amendment draft (a second frame format of 8 bits a
  channel, for non-default options only), then `h3-render`, the battle, the map, the shell, the clips.
  The faithful frame stays 16-bit and bit-identical. Option: full colours; the half blends and the
  palette effects come with it.
- **M4 — Smoother steps and the window:** fades, dissolves, the outline, the water, each an option of
  its own, dropped if its stills or clips do not convince the user; the scaling option (open: D3)
  with an ADR-0024 point 3 amendment draft (the pointer's mapping and the hardware cursor follow the
  scale; the read-back checks keep the integer one).
- **M5 — The options' screen** (open: D4): the client's own screen, new design in E28's look, for
  every client option: these, CLT-Q25's step back, E29's interface extras. With its "Sounds:" line.

## Non-goals

- HD's resolutions, layouts, interface extras and its own cosmetic fixes (E29).
- The asset fixes' `faithful`/`fixed` profile (ADR-0020 point 6) and the drawing bugs' switch (`Bugs`):
  separate from the options.
- A GPU renderer, shaders, in-between frames of an animation, a changed speed; any change to an
  engine crate, the protocol or a record.

## Exit criteria

- Every option is off by default; with all off every capture comparison of both clients passes
  unchanged, and the faithful composition costs no more than before.
- Every option works in the battle, the map and the shell where the effect appears, has unit tests on
  synthetic sprites (the pure crates at 100 %) and was accepted by the user by eye.
- The ADR amendments drafted here are in ADR-0020 and ADR-0024.

## Risks

- **No reference exists** for a modern look: only the user's eye checks it. Hence stills first and one
  effect at a time.
- **Two copies of every drawer would drift apart** (M3): one body serves both frame formats, or it is
  not built.
- **Conflicts with E24's running tasks** in the common crates: M1 stays in `h3-ui`, `h3-render` and the
  battle but for T1's move; M2 and M3 wait.
- **Blended water** redraws many map cells every frame instead of every 200 ms: measured first.

## Dependencies

E17 and E27 (done); E24 closed for M2 and M3; E28's look for M5. No new crate is planned.

## Later (other epics)

- E29: HD's resolutions, layouts and extras; its survey classes HD's scalers and says whether D3's
  option covers them.
- Not placed (D2): a modern text renderer (the text amendment's draft names it for alphabets
  Windows-1252 lacks; a font and a rasteriser are a dependency decision) and upscaled sprites.
