# Fresh-eyes reader trial, round 10 (the six READMEs at `458e391`)

Round 10 reads the README text after the round-9 fixes (`readme-fixes-r9` at `458e3914c0da962d9ed086465ae0b7d110809d60`).
Same pipeline as round 9 (a fresh Sonnet reader per crate, model pinned, never Opus, given only that README; a separate
Sonnet adjudicator per crate, with the crate source and the published `ant-trace` 0.1.1 source unpacked from crates.io
into its own directory), with two differences that make the raw counts incomparable with round 9:

- the reader was told not to list anything the README already states anywhere in the file (round 9: list every guess);
- each reader wrote its own list to a file and the adjudicator read that file, so the adjudicators saw the readers'
  words and not the lane's paraphrase.

## Counts

| Crate | Reader raw | REAL | NOT-A-GAP | DUPLICATE | GUESS-OPEN |
|-------|-----------|------|-----------|-----------|------------|
| core | 10 | 0 | 10 | 0 | 0 |
| text | 14 | 0 | 14 | 0 | 0 |
| pack | 14 | 0 | 14 | 0 | 0 |
| lexicon | 15 | 3 | 12 | 0 | 0 |
| value | 15 | 2 | 13 | 0 | 0 |
| cues | 9 | 0 | 9 | 0 | 0 |
| **all** | **77** | **5** | 72 | 0 | 0 |

5 + 72 = 77. REAL by crate (core/text/pack/lexicon/value/cues) 0/0/0/3/2/0 (round 9: 1/2/3/4/4/2 = 16). REAL by kind:
BEHAVIOUR 4, DERIVE/TRAIT 1 (round 9: BEHAVIOUR 8, DERIVE/TRAIT 4, ERROR 2, SIGNATURE 1, EXAMPLE 1).

The stop rule (0 verified REAL, or two equal counts of the same kind) is not met: 5 is not 0, and BEHAVIOUR was 8 then 4.
The trial is not finished and is not called converged.

## The 5 REAL, and what was done

| Crate | # | Kind | Gap | README sentence and test |
|-------|---|------|-----|--------------------------|
| lexicon | 2 | BEHAVIOUR | `Pack::open` verifies every `sha256` before `from_pack` sees the pack | sentence added; the check itself is `semanticant-pack`'s, pinned there |
| lexicon | 10 | DERIVE/TRAIT | `Verdict<f64>` is `PartialEq` | sentence; `a_verdict_of_f64_compares_with_partial_eq` |
| lexicon | 11 | BEHAVIOUR | a CRLF row loads like an LF row | sentence; `crlf_rows_load_like_lf_rows` |
| value | 6 | BEHAVIOUR | numeric pack cells: plain decimal text, trimmed, `1e3` read, no `1,000`; word `value` digits only | sentence; `numeric_pack_cells_are_plain_decimal_text` |
| value | 10 | BEHAVIOUR | a parsed number keeps the scale of its digits (`1.50`) | sentence; `parsed_numbers_keep_the_scale_of_their_digits` |

The value sentence first said "no exponent"; its test failed (`1e3` is read, `Decimal::from_str` takes exponents) and
sentence and test were corrected to say so. Red first: with `Pack::tsv` split on `\n` instead of `lines()`, the CRLF test
fails; with `normalize()` applied in `scan_digits`, the scale test fails; with the `trim()` removed from the `factor` cell,
the numeric-cell test fails. The `PartialEq` test is a compile-time claim with no mutation.

## What this round does not establish

- 0 REAL for core, text, pack and cues is the adjudicators' label, model output, under a stricter reader prompt. Some of
  those labels rest on "the README implies it": text 10 (an abbreviation at the very end of the text keeps its
  `text.sentence.uax29` reason, "README line 18 implied"), text 8 (`AbbreviationSet` does not affect `tokens`), pack 8
  (`Pack::open` follows a symlinked pack directory). Round 9 labelled comparable cases REAL, so the zeros are softer than
  the number says; the lane did not re-read them.
- The raw counts are not comparable across the two rounds (77 against 277) because the reader prompt differs.
