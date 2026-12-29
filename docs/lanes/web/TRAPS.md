# Web lane — standing traps

Grouped by area. Read the group for the area your task touches; delete a trap when it stops applying, merge duplicates, add a new one under its area (a trap of every lane goes into `docs/HANDOFF.md` or the topic doc).

## The server, seen from a page

- A connection in no game and no queue closes 60 s after its hello whatever it sends (`lobby_timeout_ms`): connect, ask, close per view. A queued one closes after 300 s without a message: send `Ping`.
- Before 1.0 a server greets only its own `PROTOCOL_VERSION`, which moves with every lane's wire change.
- `BattleStarted` may name an enemy hero the player's view does not hold yet (a jump onto an exit where it stands out of sight; CLT-Q199 (a)): take names and portraits from the battle's `Snapshot`, never from the map's view at that event.

## Browsers in the cloud sandbox

- Chromium and a matching Playwright are preinstalled; never run `playwright install`. A pinned `@playwright/test` of another version starts `/opt/pw-browsers/chromium` (`executablePath`). Firefox and WebKit run in CI only.
