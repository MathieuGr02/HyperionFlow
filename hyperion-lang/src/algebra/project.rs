use pest::iterators::Pair;

use crate::{
    ast::{ASTError, FromPair},
    expression::alias::AliasExpression,
    parser::Rule,
};

#[derive(Debug)]
pub struct Project {
    pub expressions: Vec<AliasExpression>,
}

impl<'i> FromPair<'i> for Project {
    fn from_pair(pair: Pair<'i, Rule>) -> Result<Self, ASTError> {
        let mut expression = Vec::new();
        for inner in pair.into_inner().into_iter() {
            let pair = inner.into_inner().next().unwrap();
            let alias = AliasExpression::from_pair(pair)?;
            expression.push(alias);
        }

        Ok(Self {
            expressions: expression,
        })
    }
}
