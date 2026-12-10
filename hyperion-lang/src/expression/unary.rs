use pest::iterators::Pair;

use crate::{ast::FromPair, error::ASTError, parser::Rule};

#[derive(Debug, Clone)]
pub enum UnExpOp {
    Avg,
    Sum,
    Max,
    Min,
    Count,
    // Single row
    Abs,
    Ceiling,
    Exp,
    Floor,
    Sign,
    Sqrt,
    Square,
}

impl<'i> FromPair<'i> for UnExpOp {
    fn from_pair(pair: Pair<'i, Rule>) -> Result<Self, ASTError> {
        match pair.as_str() {
            "AVG" => Ok(Self::Avg),
            "SUM" => Ok(Self::Sum),
            "MAX" => Ok(Self::Max),
            "MIN" => Ok(Self::Min),
            "COUNT" => Ok(Self::Count),
            "ABS" => Ok(Self::Abs),
            "CEILING" => Ok(Self::Ceiling),
            "EXP" => Ok(Self::Exp),
            "FLOOR" => Ok(Self::Floor),
            "SIGN" => Ok(Self::Sign),
            "SQRT" => Ok(Self::Sqrt),
            "SQUARE" => Ok(Self::Square),
            _ => Err(ASTError::NonExistingFunction(pair.as_str().to_string())),
        }
    }
}
