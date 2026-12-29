# Checklist

1. [ ] 30.12. The next rules of the tool, one head each: the frozen-folder exemption of `pattern-line` (a lock file with the folder hash), the Blinc rules, the line limit of other file kinds; then the other tool checks (licence, neutral check, program rule).
2. [ ] 30.12. The German-words rule: the word list is DATA (an object of its module), not code; the rule takes it as an input.
3. [ ] 30.12. A rule set is a profile object (a list of rule names); a Guard uses checks only through `fs-operator-guard`.
4. [ ] 30.12. The message keys of the findings (`file-too-long`, `module-doc-missing`, ...) become text objects of the translations.
5. [ ] 30.12. Pin `fs-core-operators` and `fs-object-finding` by the index when they are released (today by sha in `.fs/ci-patch.toml`).
6. [ ] 30.12. `code-in-program`: the input is path and text; the tool also refuses a binary by its magic bytes and a file with the execute bit. A byte input and a file-mode input are the next step of the input type. A prose file whose first line starts with `use ` counts as Rust (the tool's rule too): decide with the owner of the rule.
7. [ ] 30.12. The caller picks the repositories that are programs (the bare name rule `is_bare_program_name`, with the prefix and name lists as data): a rule of the repository name is its own check.
8. [ ] 30.12. The gate that uses these rules (A1 K1 on row 13918): a rule answers "no opinion" on a file it does not read (a `.toml`), so a gate must not fail every non-Rust file; it needs a COVERAGE rule: each covered file has at least one rule with an opinion. Write it where the gate is built.
9. [ ] 30.12. The word list of `german-word-in-name` is an object of the module that owns the tool data (with the other lists of the tool); the host reads it and hands it to `GermanWords::new`. Until then the tests carry a small list.
10. [ ] 30.12. The licence Check and the strict cross test (SPDX ids of the crates equal the files of `fs-data-licenses`; S 30.12.): both are inputs of one check here; the data layout comes from C10.
11. [ ] 30.12. `security-floor`: a finding carries no crate name or versions (only the message key `below-floor`): the finding needs named message arguments (crate, found version, floor) in `fs-object-finding` with the bounds A1 asked for (K2); the shrink-never comparison with the PINNED data and the walk of a tree (every `Cargo.toml` in path order, skipping `target` and `.git`) stay with the host.
