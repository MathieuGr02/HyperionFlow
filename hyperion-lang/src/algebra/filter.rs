use pest::iterators::Pair;

use crate::{ast::FromPair, error::ASTError, expression_ast::LogicalExpression, parser::Rule};

#[derive(Debug, Clone)]
pub struct Filter {
    pub expression: LogicalExpression,
}

impl<'i> FromPair<'i> for Filter {
    fn from_pair(pair: Pair<'i, Rule>) -> Result<Self, ASTError> {
        let mut inner = pair.into_inner();
        let expr_ast = LogicalExpression::parse_pair(inner.next().unwrap())?;
        Ok(Filter {
            expression: expr_ast,
        })
    }
}
