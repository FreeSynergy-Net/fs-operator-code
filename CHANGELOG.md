# Changelog

Version = tag.

## 0.1.0

- **Changed: `no-logic-in-lib` also finds `pub(crate)`, `pub(super)`, `pub(in ..)`, `const`, `unsafe` and `extern` functions with a body; a file whose path cannot be the place of a finding (absolute, `..`, backslash, colon, empty) is refused by every rule as `No` with the code `path-bad` (a rule never makes up a place).**
- **Added: the rule `CodeInProgram` (`code-in-program`), ported from the specification `fs-program-rule` of the tool.** A file of a program repository is code when its path says so (Rust source, Cargo manifest, lock and config, toolchain file, `.gitmodules`, a script or source file of another language) or its first lines say so (Rust under another name, a shebang, a `.toml` with `[package]` or `[workspace]`); one finding at line 1 with the reason as message key.
- **Added (AI-written, Claude Sonnet 5.5): the first four rules of the coding rules checker as operators of the kind `Check`:** `FileLength`, `ModuleDoc`, `PatternLine`, `NoLogicInLib`, over `SourceFile` (path and text). A finding is data; a file the rule does not read (not Rust, generated, not below `src/`, a root module for the pattern line) gives `Outcome::Nothing`. Rows for the limits, the lines of the findings and the files left alone.
