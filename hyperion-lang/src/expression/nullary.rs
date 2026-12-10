use pest::iterators::Pair;

use crate::ast::FromPair;
use crate::error::ASTError;
use crate::parser::Rule;

#[derive(Debug, Clone)]
pub enum NullExpOp {
    CurrentTimestamp,
}

impl<'i> FromPair<'i> for NullExpOp {
    fn from_pair(pair: Pair<'i, Rule>) -> Result<Self, ASTError> {
        let identifier = pair.into_inner().next().unwrap();

        match identifier.as_str() {
            "CURRENT_TIMESTAMP" => Ok(NullExpOp::CurrentTimestamp),
            _ => Err(ASTError::NonExistingFunction(
                identifier.as_str().to_string(),
            )),
        }
    }
}
