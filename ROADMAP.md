# SemanticAnt roadmap

| row | state | owner | what |
|---|---|---|---|
| `SenseId` constructor | open; decided: `SenseId::from_raw` and `raw()` | semanticant lane | `SenseId` has no public constructor, so a `SenseInventory` outside `semanticant-lexicon` cannot mint ids. Decide what an external inventory (a database, a remote service) needs. A public API addition, so a minor version. |

## PR windows (one PR per day, 00:05Z; a delay in a merge moves a window by a day)

| window | branch | what |
|---|---|---|
| 2026-12-28 | `readme-r9-a` | README fresh-eyes fixes for lexicon and value (needs PR 15 merged) |
| 2026-12-29 | `readme-r9-b` | the same for core, text, pack and cues, with the round 9-12 records |
| 2026-12-30 | `readme-claims-part2b` | README claims, part 2b |
| 2026-12-31 | `readme-claims-part3` | README claims, part 3 |
| 2027-01-01 | `senseid-raw-b` | `SenseId::from_raw` and `raw()` (public API addition, minor version) |
