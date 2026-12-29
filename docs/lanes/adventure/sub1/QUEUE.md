# Adventure sub-lane 1 — QUEUE

The tasks of `adventure-sub1`, in order (E34's batch A1). The task format, the runner/worker model and the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs". Each task's scope: `docs/epics/E34-hota.md`, "Wave 1". Other lanes write to the lane's inbox (`../QUEUE.md`); take from there what is of this scope.

## Tasks

- **A1.1 — Format 0x20.** *Acceptance:* the 69 shipped maps parse to their last byte (a check on the installation, `--with-original-data`), synthetic maps in the tests, `h3m.md` says every field. *Status:* `ready`.
- **A1.2 — The import and the census.** *Acceptance:* 69 of 69 import; what has no rule yet is a list by kind; a game on a HotA map plays a random agent's days and replays. *Depends on:* A1.1. *Status:* waiting.
- **A1.3 — The writer.** *Acceptance:* what it writes reads back equal; a map of 252 written, and opened by HotA under Wine. *Depends on:* A1.1. *Status:* waiting.
- **A1.4 — The event system** (HT-32). Refined when A1.1 has read its data. *Depends on:* A1.2. *Status:* waiting.
- **The checkpoint with the user.** *Depends on:* A1.1 to A1.4.
