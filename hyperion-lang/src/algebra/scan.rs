use pest::iterators::Pair;

use crate::{ast::FromPair, error::ASTError, expression::escape::StoreIdentifier, parser::Rule};

#[derive(Debug, Clone)]
pub enum Scan {
    SQLScan(SQLScan),
    MQLScan(MQLScan),
    CypherScan(CypherScan),
}

impl Scan {
    pub fn get_store_identifier(&self) -> StoreIdentifier {
        match self {
            Scan::SQLScan(_) => StoreIdentifier::SQL,
            Scan::MQLScan(_) => StoreIdentifier::MQL,
            Scan::CypherScan(_) => StoreIdentifier::CYPHER,
        }
    }
}

#[derive(Debug, Clone)]
pub struct SQLScan {
    pub table: String,
}

#[derive(Debug, Clone)]
pub struct MQLScan {
    pub collection: String,
}

#[derive(Debug, Clone)]
pub struct CypherScan {}

impl<'i> FromPair<'i> for Scan {
    fn from_pair(pair: Pair<'i, Rule>) -> Result<Self, ASTError> {
        let mut inner = pair.into_inner();
        let identifier = inner.next().unwrap();
        let target = inner.next().unwrap().as_str().to_string();

        let scan = match identifier.as_rule() {
            Rule::SQL_IDENTIFIER => Scan::SQLScan(SQLScan { table: target }),
            Rule::MQL_IDENTIFIER => Scan::MQLScan(MQLScan { collection: target }),
            Rule::CYPHER_IDENTIFIER => Scan::CypherScan(CypherScan {}),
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

        Ok(scan)
    }
}
