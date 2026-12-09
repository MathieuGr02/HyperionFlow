use pest::iterators::Pair;

use crate::{ast::FromPair, error::ASTError, parser::Rule};

#[derive(Debug)]
pub enum Scan {
    SQLScan(SQLScan),
    MQLScan(MQLScan),
    CypherScan(CypherScan),
}

#[derive(Debug)]
pub struct SQLScan {
    pub table: String,
}

#[derive(Debug)]
pub struct MQLScan {
    pub collection: String,
}

#[derive(Debug)]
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
