# Fresh-eyes README trial, round 12

README text at `85c0548`. Same reader prompt as rounds 10 and 11 (round 9 used a different prompt, so its raw counts are not comparable). Readers wrote their own gap lists; a separate adjudicator per crate labelled each gap against the README and the source. Labels are model output: only the REAL lines were re-read against source by the lane.

| Crate | Raw | REAL | NOT-A-GAP |
|---|---|---|---|
| core | 10 | 0 | 10 |
| text | 8 | 0 | 8 |
| pack | 7 | 0 | 7 |
| lexicon | 9 | 4 | 5 |
| value | 14 | 2 | 12 |
| cues | 10 | 0 | 10 |
| **Total** | **58** | **6** | **52** |

All six REAL gaps are BEHAVIOUR. Counts across rounds 10, 11, 12: 5, 12, 6. The stop rule (0 verified REAL, or two equal counts of the same kind) is not met.

## Fixed (one README sentence each, with a test)

- lexicon: depth is the shallowest path to a root; the common ancestor used is the one with the highest score, ties broken by smaller summed edge count, then lower id (listed first in `senses.tsv`); descendants are all transitive hyponyms; the deepest depth is the greatest depth of any sense in the inventory.
- lexicon: JaroWinkler and DamerauLevenshtein score two empty strings 1 and an empty against a non-empty string 0.
- lexicon: files are read as UTF-8 with no byte-order-mark handling; a BOM stays in the first key.
- value: an omitted `offset` column is 0.
- value: a conversion result is `Decimal::normalize`d (`1.50` becomes `1.5`), unlike `parse_numbers`, which keeps the scale.
- text (from round 11 spot-check): an abbreviation at the end of the text merges nothing and keeps `text.sentence.uax29`; `AbbreviationSet` changes only `sentences`.

## Red-first

Each mutation applied to one source line in a scratch worktree holding the new tests turned the named test red, and the test is green unmutated: offset default `ZERO`→`ONE`, `out.normalize()`→`out`, depth `.min()`→`.max()`, deepest depth `.max()`→`.min()`, tie-break `s.0 < bs.0`→`>`, JaroWinkler both-empty `1.0`→`0.0`. The first depth test was too weak (`.min()`→`.max()` stayed green because each root appears once among the ancestors); it was strengthened with a second root and redone. The BOM sentence has no source line to mutate (it documents the absence of handling).

## Not done

Pack 8 (symlinked pack directory) was read, not run. 52 NOT-A-GAP labels stand on the adjudicators' reading. Round 13 only if pm-ants asks.
