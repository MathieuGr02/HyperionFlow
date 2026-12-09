use pest::iterators::Pair;

use crate::{ast::FromPair, error::ASTError, parser::Rule};

#[derive(Debug)]
pub enum Print {
    SQLPrint(SQLPrint),
    MQLPrint(MQLPrint),
    CypherPrint(CypherPrint),
}

#[derive(Debug)]
pub struct SQLPrint {
    pub table: String,
}

#[derive(Debug)]
pub struct MQLPrint {
    pub collection: String,
}

#[derive(Debug)]
pub struct CypherPrint {
    pub graph: String,
}

impl<'i> FromPair<'i> for Print {
    fn from_pair(pair: Pair<'i, Rule>) -> Result<Self, ASTError> {
        let mut inner = pair.into_inner();

        let identifier = inner.next().unwrap();
        let target = inner.next().unwrap().as_str().to_string();

        let print = match identifier.as_rule() {
            Rule::SQL_IDENTIFIER => Print::SQLPrint(SQLPrint { table: target }),
            Rule::MQL_IDENTIFIER => Print::MQLPrint(MQLPrint { collection: target }),
            Rule::CYPHER_IDENTIFIER => Print::CypherPrint(CypherPrint { graph: target }),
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
