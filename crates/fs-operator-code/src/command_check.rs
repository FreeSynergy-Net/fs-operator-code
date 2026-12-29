//! The one macro that makes a check over a tool run an operator of the kind `Check`: the operator name is the registry key, the answer of
//! the parser is a list of findings, or `None` when the run gave no answer to judge (the tool failed without saying why).
//!
//! Pattern: Macro as a template – the glue is written once, the parser of each tool stays in its own module. A run that failed and gave
//! no finding is a refusal (`tool-failed`), never a clean run.

macro_rules! command_check {
    ($check:ident, $name:literal, $parse:path) => {
        impl fs_core_operators::Operator for $check {
            type Input = crate::CommandReport;
            type Yes = Vec<fs_object_finding::Finding>;

            fn name(&self) -> &str {
                $name
            }

            fn version(&self) -> u32 {
                1
            }

            fn decide(
                &self,
                input: &crate::CommandReport,
            ) -> fs_core_operators::Outcome<Self::Yes> {
                match $parse(input) {
                    Some(list) if list.is_empty() && !input.succeeded() => {
                        fs_core_operators::Outcome::no($name, "tool-failed")
                    }
                    Some(list) => fs_core_operators::Outcome::Yes(list),
                    None => fs_core_operators::Outcome::no($name, "path-outside"),
                }
            }
        }

        impl fs_core_operators::Check<fs_object_finding::Finding> for $check {}
    };
}
