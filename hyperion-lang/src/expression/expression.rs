use std::fmt::Display;

use hyperion_value::Value;

use crate::{
    arena_tree::Ref,
    expression::{BinExpOp, Escape, Identifier, NullExpOp, Placeholder, UnExpOp},
};

#[derive(Debug, Clone)]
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
    /// Placeholder expression
    Placeholder(Placeholder),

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
            Expression::Placeholder(_) => ExpressionType::Placeholder,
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
    Placeholder,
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
            ExpressionType::Placeholder => "PLACEHOLDER",
            ExpressionType::NullaryExpression => "NULLARY",
            ExpressionType::UnaryExpression => "UNARY",
            ExpressionType::BinaryExpression => "BINARY",
        };

        write!(f, "{s}")
    }
}
