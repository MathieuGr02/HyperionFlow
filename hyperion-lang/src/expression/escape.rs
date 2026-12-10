use std::fmt::Display;

use pest::iterators::Pair;

use crate::ast::FromPair;
use crate::error::ASTError;
use crate::parser::Rule;

#[derive(Debug, PartialEq, Eq, Clone)]
pub enum StoreIdentifier {
    SQL,
    MQL,
    CYPHER,
}

impl Display for StoreIdentifier {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            StoreIdentifier::SQL => "SQL",
            StoreIdentifier::MQL => "MQL",
            StoreIdentifier::CYPHER => "CYPHER",
        };

        write!(f, "{s}")
    }
}

impl<'i> FromPair<'i> for StoreIdentifier {
    fn from_pair(pair: Pair<'i, Rule>) -> Result<Self, ASTError> {
        match pair.as_rule() {
            Rule::SQL_IDENTIFIER => Ok(StoreIdentifier::SQL),
            Rule::MQL_IDENTIFIER => Ok(StoreIdentifier::MQL),
            Rule::CYPHER_IDENTIFIER => Ok(StoreIdentifier::CYPHER),
            _ => Err(ASTError::UnexpectedRule {
                expected: vec![
                    Rule::SQL_IDENTIFIER,
                    Rule::MQL_IDENTIFIER,
                    Rule::CYPHER_IDENTIFIER,
                ],
                found: pair.as_rule(),
                input: pair.as_str().to_string(),
            }),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Escape {
    store_identifier: StoreIdentifier,
    inner: String,
}

impl Escape {
    pub fn get_identifier(&self) -> &StoreIdentifier {
        &self.store_identifier
    }

    pub fn to_string(&self) -> String {
        self.inner.clone()
    }
}

impl<'i> FromPair<'i> for Escape {
    fn from_pair(pair: Pair<'i, Rule>) -> Result<Self, ASTError> {
        let mut inner = pair.into_inner();
        let identifier = inner.next().unwrap();
        let content = inner.next().unwrap().as_str();
        Ok(Self {
            store_identifier: StoreIdentifier::from_pair(identifier)?,
            inner: content.to_string(),
        })
    }
}
