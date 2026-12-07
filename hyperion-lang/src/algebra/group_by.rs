use std::vec;

use pest::iterators::Pair;

use crate::{ast::FromPair, expression::Identifier, parser::Rule};

#[derive(Debug, Clone)]
pub struct GroupBy {
    pub columns: Vec<Identifier>,
    // If @WINDOW is present in group by
    pub window: bool,
    // If @KEY is present in group by
    pub key: bool,
}

impl GroupBy {
    pub fn new(columns: Vec<Identifier>, window: bool, key: bool) -> Self {
        Self {
            columns,
            window,
            key,
        }
    }
}

impl<'i> FromPair<'i> for GroupBy {
    fn from_pair(pair: Pair<'i, Rule>) -> Result<Self, crate::ast::ASTError> {
        let mut columns = Vec::new();
        let mut window = false;
        let mut key = false;

        for inner in pair.into_inner().into_iter() {
            match inner.as_rule() {
                Rule::aggregate_by_key => {
                    key = true;
                }
                Rule::aggregate_by_window => {
                    window = true;
                }
                Rule::IDENTIFIER => {
                    columns.push(Identifier::from_pair(inner)?);
                }
                _ => {
                    return Err(crate::ast::ASTError::UnexpectedRule {
                        expected: vec![Rule::aggregate_by_window, Rule::IDENTIFIER],
                        found: inner.as_rule().to_owned(),
                    });
                }
            }
        }

        Ok(Self {
            columns,
            window,
            key,
        })
    }
}
