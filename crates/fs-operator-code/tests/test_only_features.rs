//! Rows of the rule `test-only-feature`: a normal, build or target dependency, `[workspace.dependencies]` and `default` may not reach a listed
//! feature, a dev-dependency may, and a feature that forwards a listed one is listed too.
//!
//! Pattern: Table of cases – a graph and a list in, the findings out.

use std::collections::BTreeMap;

use fs_core_operators::{Operator, Outcome};
use fs_operator_code::{
    DependencyDeclaration, DependencyKind, FeatureGraph, PackageInfo, TestOnlyFeatures,
    WorkspaceEntry,
};

const LIST: &str = "[[feature]]\npackage='kit'\nfeature='fake'\nreason='tests only'\n";

fn dependency(
    kind: DependencyKind,
    features: &[&str],
    uses_default: bool,
) -> DependencyDeclaration {
    DependencyDeclaration {
        name: "kit".to_owned(),
        rename: None,
        kind,
        target: None,
        features: features.iter().map(|f| (*f).to_owned()).collect(),
        uses_default,
    }
}

fn package(name: &str, member: bool, dependencies: Vec<DependencyDeclaration>) -> PackageInfo {
    PackageInfo {
        name: name.to_owned(),
        manifest: format!("crates/{name}/Cargo.toml"),
        member,
        dependencies,
        features: BTreeMap::new(),
    }
}

fn run(graph: &FeatureGraph) -> Vec<String> {
    let rule = TestOnlyFeatures::parse(LIST).expect("a list");
    match rule.decide(graph) {
        Outcome::Yes(found) => found
            .iter()
            .map(|f| format!("{} {} {}", f.place, f.rule, f.text))
            .collect(),
        _ => vec!["refused".to_owned()],
    }
}

#[test]
fn only_a_dev_dependency_may_switch_a_listed_feature_on() {
    let mut graph = FeatureGraph::default();
    graph.packages.push(package(
        "a",
        true,
        vec![dependency(DependencyKind::Development, &["fake"], true)],
    ));
    assert_eq!(run(&graph), Vec::<String>::new());
    graph.packages.push(package(
        "b",
        true,
        vec![dependency(DependencyKind::Normal, &["fake"], true)],
    ));
    graph.packages.push(package(
        "c",
        true,
        vec![dependency(DependencyKind::Build, &["fake"], true)],
    ));
    assert_eq!(
        run(&graph),
        [
            "crates/b/Cargo.toml:1:1 test-only-feature kit/fake",
            "crates/c/Cargo.toml:1:1 test-only-feature kit/fake"
        ]
    );
    // a package that is not a member is not judged
    graph.packages[1].member = false;
    graph.packages[2].member = false;
    assert_eq!(run(&graph), Vec::<String>::new());
}

#[test]
fn the_workspace_table_and_default_are_read() {
    let mut graph = FeatureGraph::default();
    graph.workspace.push(WorkspaceEntry {
        key: "kit".to_owned(),
        package: "kit".to_owned(),
        features: vec!["fake".to_owned()],
        default_on: false,
    });
    assert_eq!(run(&graph), ["Cargo.toml:1:1 test-only-feature kit/fake"]);
    let list = "[[feature]]\npackage='kit'\nfeature='default'\nreason='x'\n";
    let rule = TestOnlyFeatures::parse(list).expect("a list");
    graph.workspace[0].features.clear();
    graph.workspace[0].default_on = true;
    assert!(matches!(rule.decide(&graph), Outcome::Yes(found) if found.len() == 1));
}

#[test]
fn a_feature_that_forwards_a_listed_one_is_listed_too() {
    let mut forwarding = package("kit", true, vec![]);
    forwarding
        .features
        .insert("extras".to_owned(), vec!["fake".to_owned()]);
    let mut graph = FeatureGraph::default();
    graph.packages.push(forwarding);
    graph.packages.push(package(
        "b",
        true,
        vec![dependency(DependencyKind::Normal, &["extras"], false)],
    ));
    assert_eq!(
        run(&graph),
        ["crates/b/Cargo.toml:1:1 test-only-feature kit/extras"]
    );
    // a feature of another package that switches it on through `dep/feature`
    let mut outer = package(
        "outer",
        true,
        vec![dependency(DependencyKind::Normal, &[], false)],
    );
    outer
        .features
        .insert("all".to_owned(), vec!["kit/fake".to_owned()]);
    graph.packages = vec![outer, package("c", true, vec![])];
    graph.packages.push(package("d", true, vec![]));
    graph.packages[2].dependencies.push(DependencyDeclaration {
        name: "outer".to_owned(),
        rename: None,
        kind: DependencyKind::Normal,
        target: None,
        features: vec!["all".to_owned()],
        uses_default: false,
    });
    assert_eq!(
        run(&graph),
        ["crates/d/Cargo.toml:1:1 test-only-feature outer/all"]
    );
}

#[test]
fn a_list_that_is_empty_or_wrong_cannot_be_read() {
    for bad in [
        "",
        "[[feature]]\npackage='k'\nfeature='f'\n",
        "[[feature]]\npackage='k'\nfeature='f'\nreason='x'\nmore=1\n",
        "x = 1\n",
    ] {
        assert!(TestOnlyFeatures::parse(bad).is_err(), "{bad}");
    }
}
