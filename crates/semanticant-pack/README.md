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

Licence: MIT OR Apache-2.0.

Worked, tested example: ["Reading a pack" in the repository README](https://github.com/ThinkersJournal/semanticant#readme) (it runs as a doctest in CI).
