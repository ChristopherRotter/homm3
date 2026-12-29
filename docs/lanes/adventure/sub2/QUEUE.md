# Adventure sub-lane 2 — QUEUE

The tasks of `adventure-sub2`, in order (E34's batch A2). The task format, the runner/worker model and the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs". Each task's scope: `docs/epics/E34-hota.md`, "Wave 1". Other lanes write to the lane's inbox (`../QUEUE.md`); take from there what is of this scope.

## Tasks

Every task's acceptance: each rule read in `HotA.dll` and compared with the wiki, a rule id with its source, tests, the variant `hota` in the pack; SoD's hashes and replays stay.

- **A2.1 — The switches' registry, starting armies, map dwellings** (HT-42, HT-60). *Status:* `ready`.
- **A2.2 — Movement and guards** (HT-56, HT-57, HT-39). *Status:* `ready`, after A2.1.
- **A2.3 — Months, taverns, offered skills, SoD's objects** (HT-34, HT-58, HT-59, HT-47). *Status:* `ready`, after A2.1.
- **A2.4 — The new objects' visits** (HT-22, HT-23; HTA-STUB-9, -7, -1). *Status:* `ready`, after A2.1.
- **A2.5 — Ships and the Airship** (HT-24, HT-26). *Status:* `ready`, after A2.1; the battle on ships after the battle lane's B7.
- **A2.6 — The setup, Frederick** (HT-12, HT-64, HT-11). *Status:* `ready`, after A2.1.
- **A2.7 — The skills on the map** (HT-40, HT-44). *Depends on:* the hota lane's H1. *Status:* waiting.
- **The checkpoint with the user.** *Depends on:* A2.1 to A2.7.
