# Design round 1 — six directions

Epic E21, before its M1. Six directions that differ in structure and material, all drawn from the
same data (`data.js`, made by `make_data.py`). The user picks what to keep, mix or drop; round 2
builds on that. `index.html` is the gallery. What is binding for every round: `../BRIEF.md`.

## What every direction delivers

One folder with one `index.html` (its CSS and JavaScript inside; it loads `../data.js`), four views
switched by the page's own navigation and by the hash:

| Hash | View | Default theme |
|---|---|---|
| `#lobby` | the hall: open and running tables, the ranked queue as the one primary action | dark |
| `#ladder` | the standings of a ladder (switchable), the top table, the unranked players | dark |
| `#griffin` | the wiki's Griffin page: both stages' numbers, abilities, the rules behind them with ids and sources, the quirk flag, the modders' block | light |
| `#kit` | the direction's own sheet: the emblem set (unranked, bronze, silver, gold, platinum) at 16, 32, 64 and 160 px on both grounds, buttons, a panel, a seat chip in its states, the radius logic in one sentence, then two sentences: what this direction is best at, what it costs | dark |

A theme control: auto (each view's default), dark, light. Both themes are designed, not inverted.

## The six

| Folder | Idea |
|---|---|
| `floodlight` | A night broadcast: two beams of light cross the hall, results are lower thirds. |
| `liquid` | Liquid glass that really refracts, floating over slow pools of colour. |
| `window` | A modern stained-glass window; its panes are the navigation and throw light on the page. |
| `reeded` | Large type and gradients behind fluted glass, set like a printed programme. |
| `floor` | The hall seen from above: tables are glass hexes on a floor, and the floor is the map. |
| `altitude` | Rating is height: the ladder is an ascent through an atmosphere, uncertainty is mist. |
