use pest::iterators::Pair;

use crate::{
    algebra::GroupBy, ast::FromPair, error::ASTError, expression::alias::AliasExpression,
    parser::Rule,
};

#[derive(Debug, Clone)]
pub struct Aggregate {
    pub expr: AliasExpression,
    pub group_by: GroupBy,
}
impl<'i> FromPair<'i> for Aggregate {
    fn from_pair(pair: Pair<'i, Rule>) -> Result<Self, ASTError> {
        let mut inner = pair.into_inner();
        let expr_clause = inner.next().unwrap();
        let by_clause = inner.next().unwrap();

        let group_by = GroupBy::from_pair(by_clause)?;

        let alias = AliasExpression::from_pair(expr_clause)?;

        let agg = Aggregate {
            expr: alias,
            group_by,
        };

        Ok(agg)
    }
}
