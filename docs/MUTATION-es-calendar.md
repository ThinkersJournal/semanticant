# Mutation record: connector words in `semanticant-value` dates (es-calendar)

File mutated: `crates/semanticant-value/src/dates.rs`. Suite: the whole `semanticant-value` test suite (unit tests plus `tests/en_packs.rs`, which holds the Spanish calendar tests). 5 mutants: 4 caught, 1 missed, 0 unviable (each mutation applied exactly once).

| Mutant | Result |
|---|---|
| `connector_len` never matches (`if hit { 0 }`) | caught (2 tests fail) |
| day-month connector skip removed (`j += connector_len(..)`) | caught (2 tests fail) |
| month-year connector skip removed (`k += connector_len(..)`) | caught (2 tests fail) |
| month number off by one in the day-month-name reading | caught (2 tests fail) |
| connector accepted without checking the space after it (`t.get(i + 2).is_some()` for `is_some_and(Space)`, line 202) | **missed** |

## The missed mutant is equivalent

The check on line 202 only decides whether `connector_len` returns 2. If the token after the connector is not a space, the mutant returns 2 where the original returns 0, and every caller then requires a space at the position it lands on:

- day-month (line 390 then 391): the mutant moves `j` onto the non-space token and line 391 (`t.get(j)` must be a space) fails, so no date matches. The original leaves `j` on the space before the connector; the next token is the connector word, not a month name, so no date matches either.
- month-year (line 404 then 405): the mutant moves `k` onto the non-space token, line 405 sets `ok = false`, so no year is taken and `end` is unchanged. The original leaves `k` on the space before the connector; the year check then reads the connector word, which is not a 4-digit number, so no year is taken and `end` is unchanged.

Both paths return the same match, so no test can tell the mutant from the original. It stays in the count as missed.
