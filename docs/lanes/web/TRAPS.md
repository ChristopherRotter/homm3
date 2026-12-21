# Web lane — standing traps

Grouped by area. Read the group for the area your task touches; delete a trap when it stops applying, merge duplicates, add a new one under its area (a trap of every lane goes into `docs/HANDOFF.md` or the topic doc).

## The server, seen from a page

- A connection in no game and no queue closes 60 s after its hello whatever it sends (`lobby_timeout_ms`): connect, ask, close per view. A queued one closes after 300 s without a message: send `Ping`.
- Before 1.0 a server greets only its own `PROTOCOL_VERSION`, which moves with every lane's wire change.

## Browsers in the cloud sandbox

- Chromium and a matching Playwright are preinstalled; never run `playwright install`. A pinned `@playwright/test` of another version starts `/opt/pw-browsers/chromium` (`executablePath`). Firefox and WebKit run in CI only.

## Generated pictures

- The environment `homm3` holds the Gemini key as a network secret sent as `Authorization: Bearer`. So only the OpenAI-compatible endpoint works (`generativelanguage.googleapis.com/v1beta/openai/…`); the native `:generateContent` answers 401. Nano Banana 3 (`gemini-nano-banana-3`) is served by `chat/completions` with `"modalities": ["image", "text"]`; `images/generations` answers 404 for it. On the free tier its quota is 0 (429).
