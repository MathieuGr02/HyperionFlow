use thiserror::Error;

use crate::parser::Rule;

#[derive(Debug, Error)]
pub enum ASTError {
    #[error("Parsing error: {0}")]
    ParsingError(String),
    #[error("Missing rule: {0:?}")]
    MissingRule(Rule),
    #[error("Unexpected rule ({found:?}), expected ({expected:?}) for ({input})")]
    UnexpectedRule {
        expected: Vec<Rule>,
        found: Rule,
        input: String,
    },
    #[error("Unexpected value ({value}) for rule ({rule:?})")]
    UnexpectedRuleValue { rule: Rule, value: String },
    #[error("Function ({0}) doesn't exist")]
    NonExistingFunction(String),
}
