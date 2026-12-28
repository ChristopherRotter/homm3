# The portal's design — what binds every round

The user's design brief (2026-10-23, kept whole in `brief-2026-10-23.md`), E21's epic and the
user's answers of 2026-12-21 (WEB-Q2), combined. Where they disagree, this file is the outcome.

## The place

The web portal of one server for a headless rules engine of Heroes III: a **tournament hall**.
The lobby and the ladders lead; the wiki is the hall's library. Players are hobbyists who know the
game very well. A deliberate departure from the original's look. The site is not affiliated with
the game's owner and never looks as if it were.

## Taste

- **Wanted:** frosted, fluted or liquid glass, used as a material with a light source, an edge and
  a thickness; colour gradients, as light with a cause. Atmosphere, depth, a picture.
- **Unwanted:** Bootstrap; anything that reminds of a business dashboard: a sidebar with a grid of
  equal cards, a row of figure tiles, donut charts, white cards with a grey hairline and a 12 px
  radius, pill badges on everything, a plain striped table. No parchment, bevels, gold frames,
  scrolls or gothic letters. No purple-blue gradient hero. No emoji as icons.
- **From round 1 (the user, 2026-12-28):** the base is `floodlight`; from `floor` the hex hall, the
  reachable cells, the plain readable tables and the emblems; from `liquid` the glass and the table
  list; from `altitude` the vertical ladder. Out: `window` (distracting, hard to read), `reeded`
  (not inspiring), any dial or gauge, a background that keeps moving.
- **From round 2 (the user, 2026-12-28):** the lobby opens with the featured match and the hall follows;
  the ladder is true to scale. The tier bands and the starting rating are the operator's (WEB-Q3): a
  page takes both from the server; by default 1200, 1500, 1800 and a start of 1200.
- **Corners:** neither sharp everywhere nor round everywhere. Each role has a reason, stated in a
  sentence.
- **The accent** appears on links, focus, chart lines and the one primary action of a screen.
  Selected is a neutral inversion. Tier colours and state colours are never the accent.
- **Voice:** technical with dry wit: exact labels and units; understatement in quirk pages, news and
  empty states. No slogans.
- **Type:** Archivo (display; its width axis is there to be used), IBM Plex Sans (text), JetBrains
  Mono (numerals: tabular, large). A change needs a reason.
- **Themes:** lobby and ladders dark by default, wiki and news light, both fully designed.

## Facts a screen must respect

- **Ranked tables show no names, factions or tiers until the game starts** ("Player", a generic
  mark); the server will enforce it. Casual tables may show who sits there.
- **Create and Join hand over to the native client by a link**; the page then shows the table fill.
  No game is played in the browser. Only the ranked queue lives on the web (a waiting room with a
  countdown and "Start the game" at the end).
- **Ladders are single battles today** (1v1). Whole-game ladders (1v1, 2v2, free for all) come
  later: designed now, shown as not open yet.
- **No key fingerprint on a player.** A player's key is shown to its owner only (ADR-0019 point 1:
  the same password is the same key on every server, so it would link accounts). A *server* has a
  public key, and shows it.
- A player is unranked while the deviation is above 150. Ladders print `±` by default.
- Every percentage has its sample size next to it; every statistic names its ruleset.
- Bots are players with a mark of their own.
- Colour is never the only sign. Text on glass keeps 4.5:1 against the lightest and the darkest
  thing that can lie behind it.
- All artwork is original. Nothing is copied or traced from the game. Players are invented.

## Technique (prototypes)

Plain HTML, CSS and JavaScript, no framework; fonts from Google Fonts here, self-hosted later.
`backdrop-filter` on a dozen surfaces at most, never per row. Motion stops under
`prefers-reduced-motion`, glass turns solid under `prefers-reduced-transparency`. 360 px to
1 920 px wide. Keyboard: a visible focus, real buttons and links.
