//! Rows of the four rules: a clean file gives an empty list, a broken file gives its findings at the right line, a file the rule does not
//! read gives "no opinion" (never a clean list), and every rule names itself.
//!
//! Pattern: Table of cases – one source file in, the findings (place, level, rule, message key) out.

use fs_core_operators::{Check, Operator, Outcome, Unchecked, findings};
use fs_object_finding::{Finding, Level};
use fs_operator_code::{FileLength, ModuleDoc, NoLogicInLib, PatternLine, SourceFile};

fn run<C: Check<Finding, Input = SourceFile>>(
    rule: &C,
    path: &str,
    text: &str,
) -> Result<Vec<String>, Unchecked> {
    findings(rule, &SourceFile::new(path, text)).map(|list| {
        list.iter()
            .map(|f| format!("{} {} {} {}", f.place, f.level.word(), f.rule, f.text))
            .collect()
    })
}

fn lines(count: usize) -> String {
    let mut text = String::from("//! Pattern: x.\n");
    text.push_str(&"let a = 1;\n".repeat(count - 1));
    text
}

#[test]
fn file_length_reads_the_two_limits_and_leaves_generated_files_alone() {
    let rule = FileLength;
    assert_eq!(run(&rule, "src/a.rs", &lines(200)), Ok(vec![]));
    assert_eq!(
        run(&rule, "src/a.rs", &lines(201)),
        Ok(vec![
            "src/a.rs:201:1 warning file-length file-long".to_owned()
        ])
    );
    assert_eq!(run(&rule, "src/a.rs", &lines(300)).map(|l| l.len()), Ok(1));
    assert_eq!(
        run(&rule, "src/a.rs", &lines(301)),
        Ok(vec![
            "src/a.rs:301:1 error file-length file-too-long".to_owned()
        ])
    );
    for no_opinion in ["Cargo.toml", "src/generated/a.rs", "src/schema_capnp.rs"] {
        assert_eq!(
            run(&rule, no_opinion, &lines(500)),
            Err(Unchecked::NoOpinion),
            "{no_opinion}"
        );
    }
}

#[test]
fn module_doc_wants_the_doc_on_line_one_below_src() {
    let rule = ModuleDoc;
    assert_eq!(
        run(&rule, "crates/x/src/a.rs", "//! Doc.\nfn a() {}\n"),
        Ok(vec![])
    );
    let missing = Ok(vec![
        "crates/x/src/a.rs:1:1 error module-doc module-doc-missing".to_owned(),
    ]);
    assert_eq!(run(&rule, "crates/x/src/a.rs", "fn a() {}\n"), missing);
    assert_eq!(run(&rule, "crates/x/src/a.rs", "\n//! Doc.\n"), missing);
    assert_eq!(run(&rule, "crates/x/src/a.rs", ""), missing);
    for no_opinion in [
        "crates/x/tests/a.rs",
        "build.rs",
        "crates/x/src/a.toml",
        "crates/x/src/generated/a.rs",
    ] {
        assert_eq!(
            run(&rule, no_opinion, "fn a() {}\n"),
            Err(Unchecked::NoOpinion),
            "{no_opinion}"
        );
    }
}

#[test]
fn pattern_line_is_read_in_the_first_thirty_doc_lines_and_roots_are_exempt() {
    let rule = PatternLine;
    assert_eq!(
        run(&rule, "src/a.rs", "//! Doc.\n//!\n//! Pattern: Check.\n"),
        Ok(vec![])
    );
    let missing = Ok(vec![
        "src/a.rs:1:1 error pattern-line pattern-line-missing".to_owned(),
    ]);
    assert_eq!(run(&rule, "src/a.rs", "//! Doc only.\n"), missing);
    // a `Pattern:` outside the doc lines does not count
    assert_eq!(
        run(
            &rule,
            "src/a.rs",
            "//! Doc only.\n// Pattern: no\nfn a() {}\n"
        ),
        missing
    );
    // a line after the first thirty is not read
    let late = format!("//! Doc.\n{}//! Pattern: late.\n", "//! x\n".repeat(30));
    assert_eq!(run(&rule, "src/a.rs", &late), missing);
    // a file without a doc is the finding of module-doc, not of this rule
    assert_eq!(run(&rule, "src/a.rs", "fn a() {}\n"), Ok(vec![]));
    for root in ["src/lib.rs", "src/mod.rs", "src/main.rs"] {
        assert_eq!(
            run(&rule, root, "//! Doc only.\n"),
            Err(Unchecked::NoOpinion),
            "{root}"
        );
    }
    assert_eq!(
        run(&rule, "tests/a.rs", "//! Doc only.\n"),
        Err(Unchecked::NoOpinion)
    );
}

#[test]
fn no_logic_in_lib_finds_every_function_with_a_body_in_lib_and_mod() {
    let rule = NoLogicInLib;
    let clean = "//! Doc.\nmod a;\npub use a::A;\n";
    assert_eq!(run(&rule, "src/lib.rs", clean), Ok(vec![]));
    let logic = "//! Doc.\nmod a;\nfn b() {\n}\n    pub async fn c(x: u8) -> u8 {\n";
    assert_eq!(
        run(&rule, "src/mod.rs", logic),
        Ok(vec![
            "src/mod.rs:3:1 error no-logic-in-lib logic-in-lib".to_owned(),
            "src/mod.rs:5:1 error no-logic-in-lib logic-in-lib".to_owned(),
        ])
    );
    // the other spellings of a function with a body
    for line in [
        "pub(crate) fn a() {",
        "pub(super) fn a() {",
        "pub(in crate::x) fn a() {",
        "const fn a() {",
        "pub const fn a() -> u8 {",
        "unsafe fn a() {",
        "pub unsafe fn a() {",
        "extern \"C\" fn a() {",
        "pub extern \"C\" fn a() {",
        "pub const unsafe fn a() {",
        "async fn a() {",
    ] {
        let text = format!("//! Doc.\n{line}\n");
        assert_eq!(
            run(&rule, "src/lib.rs", &text).map(|l| l.len()),
            Ok(1),
            "{line}"
        );
    }
    // a declaration without a body on its line is no logic here (a trait method, a signature)
    assert_eq!(run(&rule, "src/lib.rs", "//! Doc.\nfn b();\n"), Ok(vec![]));
    assert_eq!(run(&rule, "src/a.rs", logic), Err(Unchecked::NoOpinion));
}

#[test]
fn a_path_that_cannot_be_a_place_makes_the_file_unchecked_never_a_made_up_place() {
    for path in [
        "/abs/src/a.rs",
        "src/../a.rs",
        "src\\a.rs",
        "src/a:b.rs",
        "",
    ] {
        let file = SourceFile::new(path, "fn a() {}\n");
        assert!(!file.has_valid_path(), "{path:?}");
        for refused in [
            ModuleDoc.decide(&file),
            FileLength.decide(&file),
            PatternLine.decide(&file),
            NoLogicInLib.decide(&file),
        ] {
            assert!(
                matches!(refused, Outcome::No(ref r) if r.code == "path-bad"),
                "{path:?}"
            );
        }
    }
}

#[test]
fn every_rule_names_itself_by_its_registry_key_and_is_pure() {
    assert_eq!(FileLength.name(), "file-length");
    assert_eq!(ModuleDoc.name(), "module-doc");
    assert_eq!(PatternLine.name(), "pattern-line");
    assert_eq!(NoLogicInLib.name(), "no-logic-in-lib");
    let file = SourceFile::new("src/a.rs", "fn a() {}\n");
    assert_eq!(ModuleDoc.decide(&file), ModuleDoc.decide(&file));
    assert!(
        matches!(ModuleDoc.decide(&file), Outcome::Yes(ref list) if list.len() == 1 && list[0].level == Level::Error)
    );
}
