use std::fmt::Display;

use crate::parser::Rule;
use hyperion_value::Value;
use pest::iterators::Pair;

use crate::{
    arena_tree::Ref,
    ast::{ASTError, FromPair},
    expression::{BinExpOp, Escape, Identifier, NullExpOp, UnExpOp},
};

#[derive(Debug)]
pub enum Expression {
    // Leaf node expressions
    /// Escape expression
    /// Defines an expression where the query parsing is escaped and a raw query is defined
    Escape(Escape),
    /// Literal expression
    /// Defines a literal value, i.e. a string or integer etc.
    Literal(Value),
    /// Identifier expression
    /// Defines a identifier, i.e., a column or table etc.
    Identifier(Identifier),

    /// Nulary expression
    Nullary { op: NullExpOp },

    /// Unary expression
    /// Represents the expression:
    /// A
    /// |
    /// B
    UnaryExpression { op: UnExpOp, expr: Ref },
    /// Binary expression
    /// Represents the expression:
    ///  A
    /// / \
    /// B  C
    BinaryExpression {
        op: BinExpOp,
        left_expr: Ref,
        right_expr: Ref,
    },
}

impl Expression {
    pub fn get_type(&self) -> ExpressionType {
        match self {
            Expression::Escape(_) => ExpressionType::Escape,
            Expression::Literal(_) => ExpressionType::Literal,
            Expression::Identifier(_) => ExpressionType::Target,
            Expression::Nullary { op: _ } => ExpressionType::NullaryExpression,
            Expression::UnaryExpression { op: _, expr: _ } => ExpressionType::UnaryExpression,
            Expression::BinaryExpression {
                op: _,
                left_expr: _,
                right_expr: _,
            } => ExpressionType::BinaryExpression,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum ExpressionType {
    Escape,
    Literal,
    Target,
    NullaryExpression,
    UnaryExpression,
    BinaryExpression,
}

impl Display for ExpressionType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            ExpressionType::Escape => "ESCAPE",
            ExpressionType::Literal => "LITERAL",
            ExpressionType::Target => "TARGET",
            ExpressionType::NullaryExpression => "NULLARY",
            ExpressionType::UnaryExpression => "UNARY",
            ExpressionType::BinaryExpression => "BINARY",
        };

        write!(f, "{s}")
    }
}

pub enum AggOp {
    Avg,
    Sum,
    Max,
    Min,
    Count,
}

impl<'i> FromPair<'i> for AggOp {
    fn from_pair(pair: Pair<'i, Rule>) -> Result<Self, ASTError> {
        match pair.as_str() {
            "AVG" => Ok(Self::Avg),
            "SUM" => Ok(Self::Sum),
            "MAX" => Ok(Self::Max),
            "MIN" => Ok(Self::Min),
            "COUNT" => Ok(Self::Count),
            _ => Err(ASTError::NonExistingFunction(pair.as_str().to_string())),
        }
    }
}
