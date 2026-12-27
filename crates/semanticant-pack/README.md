# semanticant-pack

Loads [SemanticAnt](https://github.com/ThinkersJournal/semanticant) data packs. A pack is a directory with `pack.toml` and the data files it lists
(`Pack::file` gives the bytes, `Pack::text` UTF-8 text, `Pack::tsv` tab-separated rows; the loader has no JSON Lines reader). The loader parses the manifest, validates it (`semanticant_core::pack::Manifest::validate`: licence, source and
credit required; a listed name with `..` or an absolute path is refused), reads each listed file and verifies its SHA-256 before handing out any bytes. Unlisted files in the directory are ignored; a listed file that is a symlink, or is reached through a symlinked subdirectory of the pack directory (a Windows junction counts), is refused. The pack directory itself and `pack.toml` are not checked for links.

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
* `pack.manifest() -> &Manifest` (the `Manifest` type is in `semanticant_core::pack`), `pack.file(name: &str) -> Option<&[u8]>`, `pack.text(name) -> Option<&str>` (`None` if the file is unlisted or not UTF-8), `pack.tsv(name) -> Option<Vec<Vec<&str>>>` (one `Vec` of cells per line; blank lines and lines starting with `#` are skipped, a header row is returned like any other row).
* `PackError` variants: `Io`, `Toml`, `Field`, `Invalid(CoreError)`, `Missing`, `Symlink`, `ChecksumMismatch`.
* `sha256_hex(bytes: &[u8]) -> String` computes the lowercase hex digest of the raw bytes, which is what `sha256` in `pack.toml` must equal.
* `Manifest` is not re-exported here: naming the type needs a direct `semanticant-core` dependency. `kind` is a free-form string (the loader does no routing; the consumer crate checks it), `lang` and `retrieved` are optional, `schema` must be 1.
* File names are `/`-separated and relative; `pack.file()` matches them exactly, case included, while `open` follows the filesystem's case rules (subdirectories are allowed; empty names, a leading `/`, `\`, `:`, NUL and `.`/`..` segments are refused; duplicates are refused). The hash is SHA-256 of the raw bytes with no line-ending change, as 64 lowercase hex digits (uppercase is refused).
* `Pack` derives `Debug` and `Clone`; the crate has no feature flags. No JSON Lines reader: parse lines yourself from `pack.text(name)`.
* `PackError` implements `Debug`, `Display` and `std::error::Error` (so `?` into `Box<dyn Error>` works). Payloads: `Io { path: PathBuf, source: std::io::Error }` (also a missing `pack.toml`), `Toml(String)`, `Field(&'static str)` (a required key is missing, or a key has the wrong type), `Invalid(semanticant_core::CoreError)` (validation, a bad file name, or a bad checksum such as uppercase hex), `Missing(String)` (a listed file is not on disk), `Symlink(String)`, `ChecksumMismatch { file, expected, actual: String }`. `file`, like the `Missing` and `Symlink` payloads, is the file name as listed in the manifest; the `Field` string is the bare key name (`source`, `sha256`), never a dotted path. `PackError` derives only `Debug` (no `Clone` or `PartialEq`), is `Send + Sync`, and is not `#[non_exhaustive]`, so an exhaustive `match` compiles. `CoreError` converts into it (`Invalid`); `io::Error` does not. `source()` is the inner error for `Io` and `Invalid`, else `None`. `CoreError` is in `semanticant-core` (add it at `0.2`, the same version as this crate), not re-exported here. It implements `Debug`, `Clone`, `PartialEq`, `Eq`, `Display` and `Error`; its variants are `InvalidSpan { start: usize, end: usize }`, `InvalidLangTag`, `EmptyField(&'static str)`, `InvalidLicence`, `InvalidDate`, `InvalidChecksum`, `InvalidFileName`, `DuplicateFile` (each a `String` unless shown; the `String` is the offending input: the tag, expression, date, checksum or file name) and `UnsupportedSchema(u32)`; it is not `#[non_exhaustive]`. Another `u32` `schema` (negative or larger: `Field("schema")`), an empty or blank `name`, `version`, `kind`, `source`, `licence` or `credit` (`EmptyField(key)`), a bad `lang` (`InvalidLangTag`), duplicate file names (`DuplicateFile`) and `files = []` (`EmptyField("files")`) give `Invalid`; a missing `[provenance]` or `[[files]]` gives `Field("provenance")` or `Field("files")`.
* `Pack::open(dir)` takes `&Path` (a relative path is resolved against the current directory), reads `dir/pack.toml`, and does not accept a path to `pack.toml` itself. It is synchronous (`std::fs`). A listed directory or unreadable file is `Io` (`path` is `dir.join(name)`). A non-UTF-8 `pack.toml` (`InvalidData`) or nonexistent `dir` (`NotFound`) is `Io`.
* Manifest (`semanticant_core::pack::Manifest`, public fields, no accessors): `name`, `version`, `kind: String`, `schema: u32`, `lang: Option<LangTag>`, `provenance` (`source`, `licence`, `credit: String`; `url`, `retrieved: Option<String>`, both optional string keys of `[provenance]` in `pack.toml`), `files: Vec<FileEntry { name: String, sha256: Sha256Hex }>`; `pack.manifest().files` lists the files in `pack.toml` order. To build one by hand use struct literals (no `Default`, not `#[non_exhaustive]`): `semanticant_core::pack::{Manifest, FileEntry, Sha256Hex}` and `semanticant_core::Provenance`, with `sha256: Sha256Hex::parse(..)?` (`parse(&str) -> Result<Sha256Hex, CoreError>`; read it with `as_str()`; no `Display` or `PartialEq<String>`). `Manifest::validate(&self) -> Result<(), CoreError>` checks a hand-built one. These four types derive `Debug`, `Clone`, `PartialEq`, `Eq` (`Sha256Hex` also `Hash`). `LangTag` is `semanticant_core::LangTag` (`Debug`, `Clone`, `Eq`, `Hash`, `Ord`; `LangTag::parse(&str) -> Result<LangTag, CoreError>`, also `FromStr`, `Display`, `as_str()`; structural check only, no registry; stored as language lower, script Title, region UPPER). Validation requires `retrieved`, if set, to be `YYYY-MM-DD` with month 1-12 and day 1-31. Unknown TOML keys are ignored; `name`, `version` and `kind` only have to be non-empty (`version` is not checked as semver); `licence` is checked for SPDX shape, not looked up: tokens of ASCII letters, digits and `. - + :`, the upper-case operators `AND`, `OR` and `WITH`, and balanced parentheses, with an operand on each side of an operator (`MIT OR` and `()` are refused, as is `mit or apache-2.0`, whose lower-case `or` is no operator).
* `pack.file(name)` is `None` only for a name not in the manifest (exact match, no normalisation). `pack.tsv` strips `\r`, keeps empty cells and trailing tabs, skips whitespace-only lines, treats `#` as a comment only in column 0 (a UTF-8 BOM is kept, so `#` after one starts a row), and returns `None` for an unlisted or non-UTF-8 file; the cells borrow from the `Pack`. `Pack` is `Clone` (a deep copy), `Debug`, `Send` and `Sync`, not `PartialEq`.
* Also at the crate root: `Pack::from_parts(manifest: Manifest, files: HashMap<String, Vec<u8>>) -> Result<Pack, PackError>` (validates and checks hashes like `open`, for tests and in-memory packs), `parse_manifest(&str) -> Result<Manifest, PackError>` and `manifest_to_toml(&Manifest) -> String`. `parse_manifest` validates (errors: only `Toml`, `Field`, `Invalid`); `manifest_to_toml` does not, writes every set field, and its output for a valid manifest parses back to an equal one. In `from_parts`, a listed file absent from the map is `Missing(name)`, and map entries not in the manifest are silently dropped. Edition 2024, Rust 1.88.

Licence: MIT OR Apache-2.0.

Worked, tested example: ["Reading a pack" in the repository README](https://github.com/ThinkersJournal/semanticant#readme) (it runs as a doctest in CI).
