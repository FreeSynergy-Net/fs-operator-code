//! The one macro that makes a rule an operator of the kind `Check`: the operator name is the registry key of the rule, the answer of the
//! rule is `Some(list)` (a yes; empty is clean) or `None` (no opinion, `Outcome::Nothing`).
//!
//! Pattern: Macro as a template – the glue of the trait impls is written once, the logic of a rule stays in its own module.

macro_rules! check_rule {
    ($rule:ident, $name:literal, $apply:path) => {
        impl fs_core_operators::Operator for $rule {
            type Input = crate::SourceFile;
            type Yes = Vec<fs_object_finding::Finding>;

            fn name(&self) -> &str {
                $name
            }

            fn version(&self) -> u32 {
                1
            }

            fn decide(&self, input: &crate::SourceFile) -> fs_core_operators::Outcome<Self::Yes> {
                match $apply(input) {
                    Some(list) => fs_core_operators::Outcome::Yes(list),
                    None => fs_core_operators::Outcome::Nothing,
                }
            }
        }

        impl fs_core_operators::Check<fs_object_finding::Finding> for $rule {}
    };
}
