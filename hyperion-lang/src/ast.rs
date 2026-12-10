use std::vec;

use crate::{error::ASTError, parser::Rule};
use pest::iterators::Pair;

use hyperion_value::{Float, Integer, Value};

pub trait FromPair<'i>: Sized {
    fn from_pair(pair: Pair<'i, Rule>) -> Result<Self, ASTError>;
}

impl<'i> FromPair<'i> for Value {
    fn from_pair(pair: Pair<'i, Rule>) -> Result<Self, ASTError> {
        match pair.as_rule() {
            Rule::FLOAT => Ok(Value::Float(Float::from(
                pair.as_str().parse::<f64>().unwrap(),
            ))),
            Rule::INTEGER => Ok(Value::Integer(Integer::from(
                pair.as_str().parse::<i64>().unwrap(),
            ))),
            Rule::BOOL => match pair.as_str() {
                "TRUE" => Ok(Value::Boolean(true)),
                "FALSE" => Ok(Value::Boolean(false)),
                _ => Err(ASTError::UnexpectedRuleValue {
                    rule: pair.as_rule(),
                    value: pair.as_str().to_string(),
                }),
            },
            Rule::TEXT => Ok(Value::String(pair.as_str().to_string())),
            _ => Err(ASTError::UnexpectedRule {
                expected: vec![Rule::FLOAT, Rule::INTEGER, Rule::BOOL, Rule::TEXT],
                found: pair.as_rule(),
                input: pair.as_str().to_string(),
            }),
        }
    }
}
