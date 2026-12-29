# Changelog

Version = tag.

## 0.1.0

- **Added (AI-written, Claude Sonnet 5.5): the first four rules of the coding rules checker as operators of the kind `Check`:** `FileLength`, `ModuleDoc`, `PatternLine`, `NoLogicInLib`, over `SourceFile` (path and text). A finding is data; a file the rule does not read (not Rust, generated, not below `src/`, a root module for the pattern line) gives `Outcome::Nothing`. Rows for the limits, the lines of the findings and the files left alone.
