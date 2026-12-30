# Old gate -> rule or plain step

Source: `check.yml`, `scripts/gates.sh` and the scripts it calls, read at fs-tool-release main (30.12.2026). Status: `have` = a rule exists in this repository (shadow-proven for the three marked), `plain` = an upstream cargo tool without our code, `card` = a rule still to build (card number in CHECKLIST.md), `release` = not a check, belongs to the release half.

| # | Old gate (where) | New home | Status |
|---|---|---|---|
| 1 | identity: author and committer address of every commit of origin/main..HEAD (`identity-check`) | rule `commit-identity` over a commit list (host reads `git log` through `--identity ADDRESS BASE`) | have, shadow equal on 73 repos |
| 2 | data mode: a data repo without Cargo.toml must hold no Rust (`daten-modus`) | coverage rule + `code-in-program` | card 16 |
| 3 | fmt (`cargo fmt --check`) | plain `cargo fmt --check`; the check `format-diff` reads its report | plain, have |
| 4 | clippy pedantic | plain `cargo clippy ... -D warnings -W clippy::pedantic`; the check `clippy-lints` reads its report | plain, have |
| 5 | test (nextest, one profile file, pin) and doctest | plain `cargo nextest run` + `cargo test --doc`; the check `test-failures` reads the report; the profile rotation of check.yml stays in the caller | plain, have |
| 6 | rust-rules: line limit 300 | rule `file-length` | have, shadow identical on 44 repos |
| 7 | rust-rules: module doc | rule `module-doc` | have |
| 8 | rust-rules: Pattern line | rule `pattern-line` (frozen-folder exemption missing) | have, card 1 |
| 9 | rust-rules: no logic in lib.rs | rule `no-logic-in-lib` | have, shadow finds 4 more |
| 10 | rust-rules: Blinc lock, bypass, `[patch]`, cargo config (`check_blinc`) | rule `blinc-lock` over the root Cargo.lock (have, shadow equal on 60 locks, 10 with Blinc); rule `blinc-patch` over Cargo.toml and cargo config (patch/replace/paths/source, dependency pins; the host runs it with `--blinc-program` for a components-only repo that is not fs-components) | both have; one-tag-across-manifests, config `include` chain and lock bypass: card 17 |
| 11 | lock: one source per shared library in Cargo.lock (`gates-lock`, lock-sources.toml) | rule `lock-sources` (list = data) | card 18 |
| 12 | files: YAML of `.github/workflows` parses, schema of `workflows/` (`gates-files`) | rule `workflow-files` (parse with a Rust YAML reader; schema = data) | card 19 |
| 13 | licence: `cargo deny check licenses bans sources` with ONE policy (`licence-gate`) | plain `cargo deny` with the one policy file; plus rule `licence-policy` for the manifest field | plain + have (host data: card 10) |
| 14 | doors: guarded doors only where allow.toml says (`doors-gate`, crate fs-door-check) | rule `guarded-doors` (list and allow rows = data) | card 20 |
| 15 | bin-build: every binary crate builds with default features (`bin-build-gate`, fs-tool-bin-build) | plain `cargo check --bins` per crate from the table (rows = data); no rule: it runs cargo | card 21 |
| 16 | guard: the tree is the same before and after the run (`gates_guard_compare`) | the check job runs `git status --porcelain` after the steps (plain); no rule | plain, card 22 |
| 17 | clippy-windows, msrv (steps of gates.sh) | plain cargo steps in the caller (target and toolchain are inputs) | plain |
| 18 | program-code: a program repo holds no code (`fs-release check-program-code`, shrink-only stock list) | rule `code-in-program` (+ repository-name rule, card 7) | have, card 7 |
| 19 | neutral check: no toolkit names/types/units in contracts and data (`fs-neutral-check`) | rule set `neutral-*` in tool crate `fs-neutral-check` (large port, own head series) | card 23 |
| 20 | blueprint check `--drift` (`fs-blueprint`) | NOT a code check: stays with the blueprint tool until that tool is replaced | out of scope, card 24 |
| 21 | package names allowlist of `apt-packages` | one shell step or a rule over the workflow input; trivial regex | plain, card 25 |
| 22 | release plan probe (actions/plan on release.yml inputs) | release half, follows the kernel paper | release |
| 23 | security floor (not in check.yml today: the floor list) | rule `security-floor` | have |
| 24 | German words in names | rule `german-word-in-name` | have |
| 25 | licence second half: Cargo.lock licences against the `license-policy` record (C10's table: /srv/FreeSynergy/.scratch/c10/GATE-RULE-TABLE-licence-floor-lists-2026-12-30.md) | rule `licence` (= `licence-policy` here) over `fs-licenses-ids` | C10 ports it first |
| 26 | floor: no dependency below its first good version (`fs-tool-floor-check`, data/security-floor.toml) | rule `security-floor`, floor list as records | have, list = C10 |
| 27 | tool lists (crate-owners-pinned, crate-sources, crate-yanks, allowed-registries, ...) read by frozen-dependency, owner pin, registry allow | records of fs-module-repositories; rules `frozen-dependency`, `owner-pin`, `registry-allow` | C10 (one reader wave) |
| 28 | allow-list input steps of check.yml (test-env lines, package names) | input checks of the workflow, not rules over the checkout: rule `allowed-words` or removed with the step | decide with row 21 |
| 29 | `fs-release check-english-names` (no German word in file names, step ids, input keys, Rust item names; shrink-only baseline) | rule `german-word-in-name` extended to the other name kinds; the baseline = data | have for Rust names, card 28 |
| 30 | `fs-release check-crate-names` (keyword in crate name, bare `fs-<name>` only in a program repo, old names not reused) | rule `crate-name` over Cargo.toml names, lists = data | card 29 |
| 31 | `fs-release check-sources` (one version and source per own crate, no git dependency on an own repo in a library, no committed patch onto a neighbour) and the library-mode step `sources` | rule `crate-sources` over Cargo.toml and Cargo.lock | card 30 |
| 32 | step `package-line` (library mode): `cargo package --no-verify` of all publishable packages | plain cargo step; tied to the deleted fs-crates index, so decide at the switch whether it stays | plain, card 31 |
| 33 | `fs-release check-pointers` (every published row of the rename map has its generated pointer member) | not a rule: pointer crates are forbidden by the no-shim rule; delete when the last row is gone | card 32 |
| 34 | `fs-release gate` (architecture tests of CLAUDE.md 7a over the sources) | rules, one per test, each its own head | card 33 |
| 35 | `fs-release platform-check`, `check-ci-tools`, `check-pin-chain`, `check-approval` (workflow and pin checks over the checkout) | rules over workflow files (`workflow-files` family), data = platform rows | card 34 |
| 36 | `fs-ci wasm-check` (wasm32 build of the repos on the wasm list; list = data) | plain `cargo check --target wasm32-unknown-unknown` step in the caller, enabled by the list record | plain, card 35 |
| 37 | `fs-ci check-core-family` (data/core-family.toml: the repos of the core family hold together) | rule `core-family` over Cargo.toml, rows = data | card 36 |
| 38 | `fs-ci gate` profile signing: verifier minting (only the repo fs-kernel-signing) | stays a step of that one repo, belongs to the release half | release |
| 39 | `fs-release-chain check-frozen-dependency` | rule `frozen-dependency` over Cargo.toml/lock, records of fs-module-repositories (C10's row 27) | C10 |

Coverage: the caller needs the COVERAGE rule (CHECKLIST 8): every covered file has at least one rule with an opinion, and a rule that was left out is a failure. Without it a green run can mean "nothing looked".

| 40 | NEW gate (A1, user): contract diff against the last RELEASED contract: only additions are green (an optional slot with a default and a state off by default plainly; a new part only with the reference of the advisor row that gives the reason); a removed or changed slot, part or state is red. A released block contract is frozen; the grid first. | rule `contract-additions-only` over two versions of a block contract (the released one from the tag, the head one), as a Check in this repository, never in fs-tool-release | card 37 |

Sources of rows 36-39: C10, reading check.yml of fs-tool-release main 97e97714 (the local checkout read for rows 1-35 is older).
