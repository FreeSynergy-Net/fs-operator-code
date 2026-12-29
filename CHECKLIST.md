# Checklist

1. [ ] 30.12. The next rules of the tool, one head each: the frozen-folder exemption of `pattern-line` (a lock file with the folder hash), the Blinc rules, the line limit of other file kinds; then the other tool checks (licence, neutral check, program rule).
2. [ ] 30.12. The German-words rule: the word list is DATA (an object of its module), not code; the rule takes it as an input.
3. [ ] 30.12. A rule set is a profile object (a list of rule names); a Guard uses checks only through `fs-operator-guard`.
4. [ ] 30.12. The message keys of the findings (`file-too-long`, `module-doc-missing`, ...) become text objects of the translations.
5. [ ] 30.12. Pin `fs-core-operators` and `fs-object-finding` by the index when they are released (today by sha in `.fs/ci-patch.toml`).
