# semanticant-pack

Loads [SemanticAnt](https://github.com/ThinkersJournal/semanticant) data packs. A pack is a directory with `pack.toml` and the data files it lists
(`Pack::file` gives the bytes, `Pack::text` UTF-8 text, `Pack::tsv` tab-separated rows; the loader has no JSON Lines reader). The loader parses the manifest, validates it (`semanticant-core::pack::Manifest::validate`: licence, source and
credit required; no path escapes), reads each listed file and verifies its SHA-256 before handing out any bytes. Unlisted files in the directory are ignored; symlinks are refused.

```toml
schema = 1
name = "demo-abbreviations"
version = "1.0.0"
kind = "abbreviations"
lang = "en"

[provenance]
source = "Hand-written example"
licence = "MIT OR Apache-2.0"
credit = "SemanticAnt authors"
retrieved = "2026-11-18"

[[files]]
name = "abbr.tsv"
sha256 = "<64 lowercase hex>"
```

## API at a glance

Add `semanticant-pack = "0.2"`; everything is at the crate root (`use semanticant_pack::{Pack, PackError};`), no feature flags.

* `Pack::open(dir: &Path) -> Result<Pack, PackError>`: loads and verifies the whole pack, or returns nothing.
* `pack.manifest() -> &Manifest` (the `Manifest` type is in `semanticant-core::pack`), `pack.file(name: &str) -> Option<&[u8]>`, `pack.text(name) -> Option<&str>` (`None` if the file is unlisted or not UTF-8), `pack.tsv(name) -> Option<Vec<Vec<&str>>>` (one `Vec` of cells per line; blank lines and lines starting with `#` are skipped, a header row is returned like any other row).
* `PackError` variants: `Io`, `Toml`, `Field`, `Invalid(CoreError)`, `Missing`, `Symlink`, `ChecksumMismatch`.
* `sha256_hex(bytes: &[u8]) -> String` computes the lowercase hex digest of the raw bytes, which is what `sha256` in `pack.toml` must equal.
* `Manifest` is not re-exported here: naming the type needs a direct `semanticant-core` dependency. `kind` is a free-form string (the loader does no routing; the consumer crate checks it), `lang` and `retrieved` are optional, `schema` must be 1.
* File names are `/`-separated, relative, case-sensitive and exact (subdirectories are allowed; empty names, a leading `/`, `\`, `:`, NUL and `.`/`..` segments are refused; duplicates are refused). The hash is SHA-256 of the raw bytes with no line-ending change, as 64 lowercase hex digits (uppercase is refused).
* `Pack` derives `Debug` and `Clone`; the crate has no feature flags. No JSON Lines reader: parse lines yourself from `pack.text(name)`.

Licence: MIT OR Apache-2.0.

Worked, tested example: ["Reading a pack" in the repository README](https://github.com/ThinkersJournal/semanticant#readme) (it runs as a doctest in CI).
