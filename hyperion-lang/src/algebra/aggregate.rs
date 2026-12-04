use pest::iterators::Pair;

use crate::{
    ast::{ASTError, FromPair},
    expression::{alias::AliasExpression, identifier::Identifier},
    parser::{LangParser, Rule},
};

#[derive(Debug)]
pub struct Aggregate {
    pub expr: AliasExpression,
    pub by: Vec<Identifier>,
}
impl<'i> FromPair<'i> for Aggregate {
    fn from_pair(pair: Pair<'i, Rule>) -> Result<Self, ASTError> {
        let mut inner = pair.into_inner();
        let expr_clause = inner.next().unwrap();
        let by_clause = inner.next().unwrap();

        let alias = AliasExpression::from_pair(expr_clause)?;

        let mut targets = Vec::new();
        for target in by_clause.into_inner() {
            targets.push(Identifier::from_pair(target)?);
        }

        let agg = Aggregate {
            expr: alias,
            by: targets,
        };

        Ok(agg)
    }
}
