use std::fmt::Display;

use hyperion_value::Value;
use pest::iterators::Pair;

use crate::{
    arena_tree::Ref,
    ast::{ASTError, FromPair},
    parser::Rule,
};

#[derive(Debug, PartialEq, Eq, Hash, Clone)]
pub struct Identifier {
    pub(crate) inner: String,
}

impl Identifier {
    pub fn new(s: impl Into<String>) -> Self {
        Self { inner: s.into() }
    }
}

impl From<&str> for Identifier {
    fn from(value: &str) -> Self {
        Self {
            inner: value.to_string(),
        }
    }
}

impl From<String> for Identifier {
    fn from(value: String) -> Self {
        Self { inner: value }
    }
}

impl ToString for Identifier {
    fn to_string(&self) -> String {
        self.inner.clone()
    }
}

impl TryFrom<Pair<'_, Rule>> for Identifier {
    type Error = ASTError;

    fn try_from(value: Pair<'_, Rule>) -> Result<Self, Self::Error> {
        match value.as_rule() {
            Rule::TARGET => Ok(Identifier {
                inner: value.as_str().to_string(),
            }),
            _ => Err(ASTError::ParsingError(format!(
                "Error parsing pair to target"
            ))),
        }
    }
}

#[derive(Debug)]
pub enum Expression {
    // Leaf node expressions
    /// Escape expression
    /// Defines an expression where the query parsing is escaped and a raw query is defined
    Escape(String),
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

#[derive(Debug)]
pub enum NullExpOp {
    CurrentTimestamp,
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
            _ => Err(ASTError::ParsingError(format!(
                "Aggregate function {} doesn't exist",
                pair.as_str()
            ))),
        }
    }
}

#[derive(Debug)]
pub enum UnExpOp {
    // Single row
    Abs,
    Ceiling,
    Count,
    Exp,
    Floor,
    Sign,
    Sqrt,
    Square,
}

impl<'i> FromPair<'i> for UnExpOp {
    fn from_pair(pair: Pair<'i, Rule>) -> Result<Self, ASTError> {
        match pair.as_str() {
            "ABS" => Ok(Self::Abs),
            "CEILING" => Ok(Self::Ceiling),
            "COUNT" => Ok(Self::Count),
            "EXP" => Ok(Self::Exp),
            "FLOOR" => Ok(Self::Floor),
            "SIGN" => Ok(Self::Sign),
            "SQRT" => Ok(Self::Sqrt),
            "SQUARE" => Ok(Self::Square),
            _ => Err(ASTError::ParsingError(format!(
                "Unary function {} doesn't exist",
                pair.as_str()
            ))),
        }
    }
}

#[derive(Debug)]
pub enum BinExpOp {
    // Boolean expressions
    Eq,
    Geq,
    Leq,
    Between,
}

impl Display for BinExpOp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            BinExpOp::Eq => "EQ",
            BinExpOp::Geq => "GEQ",
            BinExpOp::Leq => "LEQ",
            BinExpOp::Between => "BETWEEN",
        };

        write!(f, "{s}")
    }
}
