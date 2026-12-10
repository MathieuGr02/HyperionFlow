use pest::iterators::Pair;
use tracing::trace;

use crate::{ast::FromPair, error::ASTError, expression::escape::StoreIdentifier, parser::Rule};

#[derive(Debug, Clone)]
pub enum Print {
    SQLPrint(SQLPrint),
    MQLPrint(MQLPrint),
    CypherPrint(CypherPrint),
}

impl Print {
    pub fn get_store_identifier(&self) -> StoreIdentifier {
        match self {
            Print::SQLPrint(_) => StoreIdentifier::SQL,
            Print::MQLPrint(_) => StoreIdentifier::MQL,
            Print::CypherPrint(_) => StoreIdentifier::CYPHER,
        }
    }
}

#[derive(Debug, Clone)]
pub struct SQLPrint {
    pub table: String,
}

#[derive(Debug, Clone)]
pub struct MQLPrint {
    pub collection: String,
}

#[derive(Debug, Clone)]
pub struct CypherPrint {}

impl<'i> FromPair<'i> for Print {
    fn from_pair(pair: Pair<'i, Rule>) -> Result<Self, ASTError> {
        trace!(pair = ?pair, "Parsing print");

        let mut inner = pair.into_inner();

        let identifier = inner.next().unwrap();
        let target = inner.next().unwrap().as_str().to_string();

        let print = match identifier.as_rule() {
            Rule::SQL_IDENTIFIER => Print::SQLPrint(SQLPrint { table: target }),
            Rule::MQL_IDENTIFIER => Print::MQLPrint(MQLPrint { collection: target }),
            Rule::CYPHER_IDENTIFIER => Print::CypherPrint(CypherPrint {}),
            _ => {
                return Err(ASTError::UnexpectedRule {
                    expected: vec![
                        Rule::SQL_IDENTIFIER,
                        Rule::MQL_IDENTIFIER,
                        Rule::CYPHER_IDENTIFIER,
                    ],
                    found: identifier.as_rule(),
                    input: identifier.as_str().to_string(),
                });
            }
        };

        Ok(print)
    }
}
