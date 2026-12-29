# fs-operator-code

The checks over source code: each rule of the coding rules checker as one pure operator of the kind `Check` (`fs-core-operators`). A source file (its path and its text, read by the host) goes in, the list of findings (`fs-object-finding`) comes out; an empty list is a clean file, a file a rule does not read gets "no opinion" (never a clean answer).

Rules: `file-length` (more than 300 lines an error, more than 200 a warning), `module-doc` (a `//!` doc on line 1 below `src/`), `pattern-line` (a `Pattern:` line in the module doc), `no-logic-in-lib` (no function with a body in `lib.rs` or `mod.rs`), `code-in-program` (a program holds no code: by path, by the first lines), `german-word-in-name` (no German word in a file or folder name; the word list is data handed to the rule), `security-floor` (no repo depends on a version of our crates below the floor; the rows are data), `licence-policy` (the SPDX expression of a manifest is valid, known and allowed; both id lists are data) and the strict cross test of the licence data against the `spdx` crate. Built beside the old tool and not used by it yet.

Written with AI help (Claude Sonnet 5.5).

## The host

`crates/fs-tool-check-code` is the host of the checks: `fs-check-code <checkout> [--program] [--licences KNOWN ALLOWED EXCEPTIONS] [--floor FILE] [--german-words FILE]` reads the checkout (Rust sources, `Cargo.toml`, `Cargo.lock`; every file with `--program`), runs the rules and prints `path:line:column level rule key` per finding. It ends with 0 only when there is no error, no refusal and every rule ran: a rule whose data was not given is printed as `NOT RUN`.
