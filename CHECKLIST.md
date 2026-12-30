# Checklist

1. [ ] 30.12. The next rules of the tool, one head each: the frozen-folder exemption of `pattern-line` (a lock file with the folder hash), the Blinc rules, the line limit of other file kinds; then the other tool checks (licence, neutral check, program rule).
2. [ ] 30.12. The German-words rule: the word list is DATA (an object of its module), not code; the rule takes it as an input.
3. [ ] 30.12. A rule set is a profile object (a list of rule names); a Guard uses checks only through `fs-operator-guard`.
4. [ ] 30.12. The message keys of the findings (`file-too-long`, `module-doc-missing`, ...) become text objects of the translations.
5. [ ] 30.12. Pin `fs-core-operators` and `fs-object-finding` by the index when they are released (today by sha in `.fs/ci-patch.toml`).
6. [ ] 30.12. `code-in-program`: the input is path and text; the tool also refuses a binary by its magic bytes and a file with the execute bit. A byte input and a file-mode input are the next step of the input type. A prose file whose first line starts with `use ` counts as Rust (the tool's rule too): decide with the owner of the rule.
7. [ ] 30.12. The caller picks the repositories that are programs (the bare name rule `is_bare_program_name`, with the prefix and name lists as data): a rule of the repository name is its own check.
8. [ ] 30.12. The gate that uses these rules: a rule answers "no opinion" on a file it does not read (a `.toml`), so a gate must not fail every non-Rust file; it needs a COVERAGE rule: each covered file has at least one rule with an opinion. Write it where the gate is built.
9. [ ] 30.12. The word list of `german-word-in-name` is an object of the module that owns the tool data (with the other lists of the tool); the host reads it and hands it to `GermanWords::new`. Until then the tests carry a small list.
10. [ ] 30.12. The host of `licence-policy` reads the known ids from `fs-data-licenses` (`spdx/licenses.json`, `licenseId` of each entry; exceptions from `spdx/exceptions.json`) and the allowed ids from the policy object of `fs-module-licenses`, and runs `compare_with_spdx_crate` on the file names of `spdx/details/`; a licence file of a dependency (`license-file` only) and the licences of the whole dependency tree (the lock) are the next steps; the line of the finding is 1 (the line of the `license` key is a card).
11. [ ] 30.12. `security-floor`: a finding carries no crate name or versions (only the message key `below-floor`): the finding needs named message arguments (crate, found version, floor) in `fs-object-finding` with a bounded shape; the shrink-never comparison with the PINNED data and the walk of a tree (every `Cargo.toml` in path order, skipping `target` and `.git`) stay with the host.
12. [ ] 30.12. `security-floor`: a `[patch]` entry that carries a version is not judged; a crate name is compared in one normal form (`-` and `_` alike, as cargo does).
13. [ ] 30.12. Before a land head: the job `.github/workflows/shadow.yml` and `tests/shadow_run.rs` leave (they name session branches and run with the CI patch); the shadow run moves to the host that serves the proof run.
14. [ ] 30.12. A `[workspace.package]` with `license.workspace = true` gives no opinion (nothing to inherit from): a finding for a workspace that inherits from nothing.
16. [ ] 30.12. Data mode: a repository with scaffold.toml and no root Cargo.toml and any Rust file, Cargo.lock or Cargo.toml anywhere is a finding (GATES.md row 2).
17. [ ] 30.12. `blinc-patch` leftovers (GATES.md row 10): ONE fs-components tag/rev across all manifests of a program (needs a repository-level input), the cargo config `include` chain, the bypass check of `.cargo/config` when the lock holds Blinc (lock + config together), the `.fs-rules.toml` switch and the exemption of the fs-components repository read by the host instead of the flag `--blinc-program`. The approved Blinc file becomes a record of the tool data; the old Blinc URL goes after 2026-12-31.
18. [ ] 30.12. Rule `lock-sources`: every shared library in exactly one source per Cargo.lock; the list and the strict switch are data (GATES.md row 11).
19. [ ] 30.12. Rule `workflow-files`: every `.github/workflows/*.yml` parses; the schema of `workflows/` is data (GATES.md row 12).
20. [ ] 30.12. Rule `guarded-doors`: guarded doors (settings writes, run seats) only where the allow list says; list and exceptions are data of the tool, never of the repository under test (GATES.md row 14).
21. [ ] 30.12. Step `bin-build`: every binary crate builds with default features; rows = data (`data/platforms.toml`); it runs cargo, so it is a caller step with a small table reader, not a rule (GATES.md row 15).
22. [ ] 30.12. Tree guard: the caller compares `git status --porcelain` before and after its steps (GATES.md row 16).
23. [ ] 30.12. Tool crate `fs-neutral-check` as Check operators (GATES.md row 19): large port, start in a fresh context, one head per rule.
24. [ ] 30.12. Blueprint drift check stays out of this repository until the blueprint tool is replaced (GATES.md row 20): decide its owner.
25. [ ] 30.12. Package-name allowlist of the `apt-packages` input as a rule or one plain step (GATES.md row 21).
26. [ ] 30.12. Release job: publish the `fs-check-code` binary as an attested asset (`bin-<full sha>` release with SHA-256 list), downloaded and verified by C7's `actions/tool-bin`; shadow job beside the old gates, then one head per rule until the switch head (A2's CI plan).
28. [ ] 30.12. Extend `german-word-in-name` to file names, step ids, call targets and input keys; the shrink-only baseline of `check-english-names` is data (GATES.md row 29).
29. [ ] 30.12. Rule `crate-name` (GATES.md row 30): keyword in a crate name, a bare name only in a program repo, old names not reused; lists are data.
30. [ ] 30.12. Rule `crate-sources` (GATES.md row 31): one version and one source per own crate, no git dependency on an own repo in a library, no committed patch onto a neighbour.
31. [ ] 30.12. Decide at the switch whether `package-line` stays (GATES.md row 32).
32. [ ] 30.12. `check-pointers` is deleted with the last pointer row (GATES.md row 33).
33. [ ] 30.12. The architecture tests of `fs-release gate` as rules, one per test (GATES.md row 34).
34. [ ] 30.12. Workflow rules for platform-check, check-ci-tools, check-pin-chain and check-approval (GATES.md row 35).
27. [ ] 30.12. Re-read check.yml of fs-tool-release main (97e97714 or newer) against GATES.md: the checkout read for rows 1-35 was older.
35. [ ] 30.12. wasm32 gate as a plain caller step enabled by the list record (GATES.md row 36).
36. [ ] 30.12. Rule `core-family` (GATES.md row 37), rows = data/core-family.toml as records.
37. [ ] 30.12. Rule `contract-additions-only` (GATES.md row 40, S order: in this repository, NOT in fs-tool-release): the input is the block contract of the last released tag and of the head (the host reads both through git); only additions are green: a new optional slot with a default and a new state that is off by default are plainly green; a NEW PART is rare and green only with a reference to the advisor row that gives the reason (the head names the row number; the check reads the verdict file for it); a removed or changed slot, part or state, or a new REQUIRED slot, is a finding; engines ignore unknown optional slots. Shadow it against the history of the grid contract (every commit of the grid block contract between its releases) before it gates.
