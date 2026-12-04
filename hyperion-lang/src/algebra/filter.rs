use crate::ast::LogicalExpression;

#[derive(Debug)]
pub struct Filter {
    pub expression: LogicalExpression,
}
