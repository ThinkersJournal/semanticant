# SemanticAnt roadmap

| row | state | owner | what |
|---|---|---|---|
| `SenseId` constructor | open; decided: `SenseId::from_raw` and `raw()` | semanticant lane | `SenseId` has no public constructor, so a `SenseInventory` outside `semanticant-lexicon` cannot mint ids. Decide what an external inventory (a database, a remote service) needs. A public API addition, so a minor version. |
