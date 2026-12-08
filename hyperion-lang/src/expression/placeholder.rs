use pest::iterators::Pair;

use crate::{
    ast::{ASTError, FromPair},
    expression::Identifier,
    parser::Rule,
};

#[derive(Debug)]
pub struct Placeholder {
    identifier: Identifier,
}

impl<'i> FromPair<'i> for Placeholder {
    fn from_pair(pair: Pair<'i, Rule>) -> Result<Self, ASTError> {
        let mut inner = pair.into_inner();

        let identifier = inner.next().unwrap();
        let identifier = Identifier::from_pair(identifier)?;

        Ok(Self { identifier })
    }
}

impl From<&str> for Placeholder {
    fn from(value: &str) -> Self {
        Self {
            identifier: Identifier::from(value.to_string()),
        }
    }
}

impl Placeholder {
    pub fn as_str(&self) -> &str {
        self.identifier.as_str()
    }
}
