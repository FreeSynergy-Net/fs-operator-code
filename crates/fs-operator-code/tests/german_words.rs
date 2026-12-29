//! Rows of the rule `german-word-in-name`: a path part that is a word of the list is a finding per part; the text of the file is not read;
//! an empty list gives no opinion (never a clean answer).
//!
//! Pattern: Table of cases – a path in, the number of findings out, with a small list that stands for the data.

use fs_core_operators::{Operator, Outcome};
use fs_operator_code::{GermanWords, SourceFile};

fn count(rule: &GermanWords, path: &str, text: &str) -> usize {
    match rule.decide(&SourceFile::new(path, text)) {
        Outcome::Yes(list) => list.len(),
        other => panic!("an answer with a list: {:?}", other.forget()),
    }
}

fn rule() -> GermanWords {
    GermanWords::new(["testlauf", "zweig", "Ordner", "uebergabe"])
}

#[test]
fn a_part_of_the_path_that_is_on_the_list_is_one_finding_each() {
    let rule = rule();
    assert_eq!(count(&rule, "scripts/testlauf.sh", ""), 1);
    assert_eq!(count(&rule, "workflows/testlauf-ende.yaml", ""), 1);
    assert_eq!(count(&rule, "zweig/Ordner/uebergabe.md", ""), 3);
    assert_eq!(
        count(&rule, "a/ZWEIG_x.rs", ""),
        1,
        "the list is compared in lower case"
    );
}

#[test]
fn english_names_and_the_text_of_a_file_are_clean() {
    let rule = rule();
    assert_eq!(count(&rule, "scripts/test-run.sh", ""), 0);
    assert_eq!(
        count(&rule, "docs/branch-folder.md", "Der Zweig und der Ordner"),
        0
    );
    assert_eq!(
        count(&rule, "testlaufx/a.rs", ""),
        0,
        "a part must equal a word, not contain one"
    );
}

#[test]
fn an_empty_list_has_no_opinion_and_a_bad_path_is_refused() {
    let none = GermanWords::new([]);
    assert!(none.is_empty());
    assert!(matches!(
        none.decide(&SourceFile::new("zweig.rs", "")),
        Outcome::Nothing
    ));
    let refused = rule().decide(&SourceFile::new("/abs/zweig.rs", ""));
    assert!(matches!(refused, Outcome::No(ref r) if r.code == "path-bad"));
    assert_eq!(rule().name(), "german-word-in-name");
    assert_eq!(rule().len(), 4);
}
