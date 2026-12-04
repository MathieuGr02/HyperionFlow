use std::vec;

use pest::iterators::Pair;

use crate::{ast::FromPair, expression::Identifier, parser::Rule};

#[derive(Debug)]
pub struct GroupBy {
    pub columns: Vec<Identifier>,
    pub window: bool,
}

impl<'i> FromPair<'i> for GroupBy {
    fn from_pair(pair: Pair<'i, Rule>) -> Result<Self, crate::ast::ASTError> {
        let mut columns = Vec::new();
        let mut window = false;

        for inner in pair.into_inner().into_iter() {
            match inner.as_rule() {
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

        Ok(Self { columns, window })
    }
}
